#[cfg(test)]
mod memory;
use application::Store;
mod application;
mod events;
mod postgres;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use contracts::Request;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::env::var;
#[derive(Clone)]
struct Context {
    pool: PgPool,
    scheduling: bool,
    secret: String,
}
async fn execute(
    State(ctx): State<Context>,
    headers: HeaderMap,
    Json(req): Json<Request>,
) -> (StatusCode, Json<Value>) {
    let actor = headers
        .get("x-actor")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if actor.is_empty()
        || headers.get("x-internal").and_then(|v| v.to_str().ok()) != Some(ctx.secret.as_str())
        || req.op().scheduling() != ctx.scheduling
    {
        return (StatusCode::FORBIDDEN, Json(json!({"error":"forbidden"})));
    }
    let v = ctx
        .pool
        .execute(actor, &req)
        .await
        .unwrap_or_else(|_| json!({"error":"unavailable"}));
    let code = match v["error"].as_str() {
        None => 200,
        Some("forbidden") => 403,
        Some("not_found") => 404,
        Some("unavailable") => 503,
        Some("invalid_draft") => 422,
        _ => 409,
    };
    (StatusCode::from_u16(code).unwrap(), Json(v))
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (scheduling, db, port) = match std::env::args().nth(1).as_deref() {
        Some("replay") => {
            let path = std::env::args()
                .nth(2)
                .ok_or_else(|| anyhow::anyhow!("Expected a corrected event file"))?;
            return events::replay(&var("BUS_URL")?, &std::fs::read(path)?).await;
        }
        Some("scheduling") => (true, "SCHEDULING_DATABASE", 18083),
        Some("enrollment") => (false, "ENROLLMENT_DATABASE", 18084),
        _ => anyhow::bail!("Expected scheduling, enrollment or replay"),
    };
    let pool = PgPool::connect(&var(db)?).await?;
    postgres::migrate(&pool, scheduling).await?;
    tokio::spawn(events::run(pool.clone(), scheduling, var("BUS_URL")?));
    let app = Router::new()
        .route("/execute", post(execute))
        .with_state(Context {
            pool,
            scheduling,
            secret: var("INTERNAL")?,
        });
    axum::serve(
        tokio::net::TcpListener::bind(("127.0.0.1", port)).await?,
        app,
    )
    .await?;
    Ok(())
}

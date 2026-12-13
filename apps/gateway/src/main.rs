use axum::{
    Extension, Json, Router,
    extract::{Path, RawQuery, Request, State},
    http::{StatusCode, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use contracts::{OPS, find, parse};
use identity::{Claims, Issuer};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::*,
    service::RequestContext,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use serde_json::{Value, json};
use std::{env::var, sync::Arc, time::Duration};

struct App {
    issuer: Issuer,
    internal: String,
    base: String,
    scheduling: String,
    enrollment: String,
    http: reqwest::Client,
    quota: redis_kit::Store,
    max: u64,
}
#[derive(Clone)]
struct Gateway(Arc<App>);
#[derive(Clone)]
struct Actor(Claims, &'static str);

fn failure(status: u16, code: &str) -> Response {
    (
        StatusCode::from_u16(status).unwrap(),
        Json(json!({"error":code})),
    )
        .into_response()
}
async fn auth(State(g): State<Gateway>, mut request: Request, next: Next) -> Response {
    let mcp = request.uri().path().starts_with("/mcp");
    let (aud, client) = if mcp {
        ("ronda-mcp", "agent")
    } else {
        ("ronda-rest", "web")
    };
    let token = request
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    let user = match token {
        Some(t) => g.0.issuer.verify(t, aud, client).await,
        None => None,
    };
    let Some(user) = user else {
        let mut r = failure(401, "unauthorized");
        let challenge = if mcp {
            format!(
                "Bearer resource_metadata=\"{}/.well-known/oauth-protected-resource/mcp\"",
                g.0.base
            )
        } else {
            "Bearer".into()
        };
        r.headers_mut()
            .insert("www-authenticate", challenge.parse().unwrap());
        return r;
    };
    request.headers_mut().remove("authorization");
    request
        .extensions_mut()
        .insert(Actor(user, if mcp { "mcp" } else { "rest" }));
    next.run(request).await
}
impl Gateway {
    async fn execute(&self, Actor(user, channel): &Actor, id: &str, args: Value) -> (u16, Value) {
        let trace = uuid::Uuid::new_v4().to_string();
        let Some(op) = find(id).filter(|o| *channel != "mcp" || o.tool) else {
            return (404, json!({"error":"not_found"}));
        };
        let result = async {
            if !user.realm_access.roles.contains(op.role)
                || !user.scope.split_whitespace().any(|s| s == op.permission)
            {
                return (403, json!({"error":"forbidden"}));
            }
            let command = match parse(id, args) {
                Ok(v) => v,
                Err(e) => return (400, json!({"error":e})),
            };
            let unavailable = (503, json!({"error":"unavailable"}));
            match self
                .0
                .quota
                .limit(&format!("{}:{id}", user.sub), self.0.max, 60)
                .await
            {
                Ok(None) => {}
                Ok(Some(wait)) => return (429, json!({"error":"rate_limited","retry_after":wait})),
                Err(_) => return unavailable,
            }
            let service = if op.scheduling() {
                &self.0.scheduling
            } else {
                &self.0.enrollment
            };
            let Ok(response) = self
                .0
                .http
                .post(format!("{service}/execute"))
                .header("x-internal", &self.0.internal)
                .header("x-actor", &user.sub)
                .header("x-trace", &trace)
                .json(&command)
                .send()
                .await
            else {
                return unavailable;
            };
            let status = response.status().as_u16();
            match response.json().await {
                Ok(value) => (status, value),
                Err(_) => unavailable,
            }
        }
        .await;
        eprintln!(
            "trace={trace} op={} channel={channel} actor={} result={}",
            op.id, user.sub, result.0
        );
        result
    }
}
async fn read(
    State(g): State<Gateway>,
    Extension(actor): Extension<Actor>,
    Path(id): Path<String>,
    RawQuery(q): RawQuery,
) -> Response {
    let Some(op) = find(&id) else {
        return failure(404, "not_found");
    };
    if op.write {
        return failure(405, "method_not_allowed");
    }
    let Ok(args) = (op.query)(q.as_deref().unwrap_or("")) else {
        return failure(400, "invalid_request");
    };
    respond(&g, &actor, &id, args).await
}
async fn rest(
    State(g): State<Gateway>,
    Extension(actor): Extension<Actor>,
    Path(id): Path<String>,
    Json(args): Json<Value>,
) -> Response {
    let Some(op) = find(&id) else {
        return failure(404, "not_found");
    };
    if !op.write {
        return failure(405, "method_not_allowed");
    }
    respond(&g, &actor, &id, args).await
}
async fn respond(g: &Gateway, actor: &Actor, id: &str, args: Value) -> Response {
    let (status, body) = g.execute(actor, id, args).await;
    let wait = body["retry_after"].as_u64();
    let mut response = (StatusCode::from_u16(status).unwrap(), Json(body)).into_response();
    if let Some(wait) = wait {
        response.headers_mut().insert("retry-after", wait.into());
    }
    response
}
impl ServerHandler for Gateway {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(
            "Start with read access. Confirm the workshop, time and effect before every write.",
        )
    }
    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let tools = OPS
            .iter()
            .filter(|o| o.tool)
            .map(|o| {
                let mut tool = Tool::new(o.id, o.about, (o.input)().as_object().unwrap().clone());
                tool.output_schema = Some(Arc::new(o.tool_output().as_object().unwrap().clone()));
                tool
            })
            .collect();
        Ok(ListToolsResult::with_all_items(tools))
    }
    async fn call_tool(
        &self,
        req: CallToolRequestParams,
        ctx: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        let actor = ctx
            .extensions
            .get::<Parts>()
            .and_then(|p| p.extensions.get::<Actor>())
            .ok_or_else(|| ErrorData::invalid_request("unauthorized", None))?;
        let (status, v) = self
            .execute(
                actor,
                &req.name,
                Value::Object(req.arguments.unwrap_or_default()),
            )
            .await;
        Ok(if status == 200 {
            CallToolResult::structured(v)
        } else {
            CallToolResult::structured_error(v)
        })
    }
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = router(
        var("GATEWAY")?,
        var("QUOTA").unwrap_or("120".into()).parse()?,
        "quota",
    )
    .await?;
    axum::serve(tokio::net::TcpListener::bind("127.0.0.1:18082").await?, app).await?;
    Ok(())
}
async fn router(base: String, max: u64, prefix: &str) -> anyhow::Result<Router> {
    let issuer = Issuer::load(var("ISSUER")?).await?;
    let metadata = json!({"resource":format!("{base}/mcp"),"authorization_servers":[issuer.url],"scopes_supported":["read","enroll","cancel"],"bearer_methods_supported":["header"]});
    let g = Gateway(Arc::new(App {
        issuer,
        base,
        scheduling: var("SCHEDULING_URL").unwrap_or_else(|_| "http://127.0.0.1:18083".into()),
        enrollment: var("ENROLLMENT_URL").unwrap_or_else(|_| "http://127.0.0.1:18084".into()),
        internal: var("INTERNAL")?,
        max,
        quota: redis_kit::Store::new(&var("RATE_URL")?, prefix, Duration::from_secs(2))?,
        http: reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(8))
            .build()?,
    }));
    let handler = g.clone();
    let service: StreamableHttpService<Gateway, LocalSessionManager> = StreamableHttpService::new(
        move || Ok(handler.clone()),
        Default::default(),
        StreamableHttpServerConfig::default()
            .with_stateful_mode(false)
            .with_json_response(true),
    );
    let app = Router::new()
        .route("/api/{operation}", get(read).post(rest))
        .nest_service("/mcp", service)
        .route_layer(middleware::from_fn_with_state(g.clone(), auth))
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(move || async { Json(metadata) }),
        )
        .with_state(g);
    Ok(app)
}

#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/support/mod.rs"]
mod support;

#[tokio::test]
#[ignore = "requires the local environment"]
async fn shared_quota_is_scoped_by_actor_and_operation() -> anyhow::Result<()> {
    use rmcp::ServiceExt;
    use support::{call, key, token, transport_at};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let app = router(base.clone(), 2, &format!("quota:{}", key())).await?;
    let task = tokio::spawn(async move { axum::serve(listener, app).await });
    let browser = token("ana", "web", "read").await;
    let peer = ().serve(transport_at(&base, token("ana", "agent", "read").await)).await?;
    let http = reqwest::Client::new();
    let search = || {
        http.get(format!("{base}/api/search_workshops"))
            .bearer_auth(&browser)
    };
    assert_eq!(search().send().await?.status(), 200);
    let result = peer.call_tool(call("search_workshops", json!({}))).await?;
    assert!(result.structured_content.unwrap()["items"].is_array());
    let limited = search().send().await?;
    assert_eq!(limited.status(), 429);
    let retry = limited.headers()["retry-after"].to_str()?.parse::<u64>()?;
    assert!((1..=60).contains(&retry));
    assert_eq!(limited.json::<Value>().await?["retry_after"], retry);
    let rejection = peer.call_tool(call("search_workshops", json!({}))).await?;
    assert_eq!(rejection.is_error, Some(true));
    let body = rejection.structured_content.unwrap();
    assert_eq!(body["error"], "rate_limited");
    assert!(
        body["retry_after"]
            .as_u64()
            .is_some_and(|v| (1..=60).contains(&v))
    );
    let independent = peer
        .call_tool(call("list_my_enrollments", json!({})))
        .await?;
    assert!(independent.structured_content.unwrap()["items"].is_array());
    let other = http
        .get(format!("{base}/api/search_workshops"))
        .bearer_auth(token("bruno", "web", "read").await)
        .send()
        .await?;
    assert_eq!(other.status(), 200);
    peer.cancel().await?;
    task.abort();
    Ok(())
}

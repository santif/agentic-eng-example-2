use crate::postgres;
use anyhow::Result;
use contracts::Published;
use jetstream_kit::{Bus, delay};
use serde_json::Value;
use sqlx::{PgPool, Row};
use std::time::Duration;
use tokio::time::sleep;

const SUBJECT: &str = "scheduling.workshop.published.v1";
const DEAD: &str = "quarantine.published.v1";
pub async fn run(pool: PgPool, scheduling: bool, url: String) {
    let mut attempt = 0;
    loop {
        if let Ok(bus) = Bus::connect(&url, "RONDA", vec![SUBJECT.into(), DEAD.into()]).await {
            attempt = 0;
            let _ = if scheduling {
                send(&pool, &bus).await
            } else {
                consume(&pool, &bus).await
            };
        }
        sleep(delay(attempt)).await;
        attempt += 1;
    }
}
async fn send(pool: &PgPool, bus: &Bus) -> Result<()> {
    loop {
        let row=sqlx::query("SELECT id,payload,floor(extract(epoch FROM now()-created))::bigint AS age FROM outbox WHERE sent IS NULL ORDER BY created LIMIT 1").fetch_optional(pool).await?;
        if let Some(row) = row {
            let id = row.get::<&str, _>("id");
            eprintln!("outbox_age_seconds={}", row.get::<i64, _>("age"));
            bus.publish(
                SUBJECT,
                id,
                &serde_json::to_vec(&row.get::<Value, _>("payload"))?,
            )
            .await?;
            sqlx::query("UPDATE outbox SET sent=now() WHERE id=$1")
                .bind(id)
                .execute(pool)
                .await?;
        } else {
            sleep(Duration::from_millis(250)).await;
        }
    }
}
async fn consume(pool: &PgPool, bus: &Bus) -> Result<()> {
    let mut q = bus.queue("enrollment", SUBJECT).await?;
    loop {
        let Some(msg) = q.next().await? else { continue };
        let (lag, redelivery) = q.metrics().await?;
        eprintln!("consumer_lag={lag} redelivery={redelivery}");
        let event = serde_json::from_slice::<Published>(msg.payload())
            .ok()
            .filter(|e| e.valid() && msg.header("Nats-Msg-Id") == Some(e.event_id.as_str()));
        if let Some(e) = event {
            if postgres::receive(pool, e).await.is_ok() {
                msg.ack().await?
            } else {
                msg.retry().await?
            }
        } else {
            msg.quarantine(bus, DEAD, "invalid_event").await?
        }
    }
}

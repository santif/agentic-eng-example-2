use crate::application::Store;
use anyhow::{Result, ensure};
use contracts::Published;
use jetstream_kit::{Bus, Delivery, delay};
use serde_json::Value;
use sqlx::{PgPool, Row};
use std::time::{Duration, Instant};
use tokio::time::sleep;

const SUBJECT: &str = "scheduling.workshop.published.v1";
const DEAD: &str = "quarantine.published.v1";

async fn connect(url: &str) -> Result<Bus> {
    Bus::connect(url, "RONDA", vec![SUBJECT.into(), DEAD.into()]).await
}

pub async fn run(pool: PgPool, scheduling: bool, url: String) {
    if scheduling {
        tokio::spawn(monitor_outbox(pool.clone()));
    }
    let mut attempt = 0;
    loop {
        let started = Instant::now();
        if let Ok(bus) = connect(&url).await {
            let _ = if scheduling {
                send(&pool, &bus).await
            } else {
                consume(&pool, &bus).await
            };
        }
        if started.elapsed() >= Duration::from_secs(60) {
            attempt = 0;
        }
        let wait = delay(attempt);
        eprintln!("event_link=unavailable retry_ms={}", wait.as_millis());
        sleep(wait).await;
        attempt = attempt.saturating_add(1);
    }
}

async fn monitor_outbox(pool: PgPool) {
    loop {
        if let Ok(age)=sqlx::query_scalar::<_,i64>(
            "SELECT coalesce(floor(extract(epoch FROM now()-min(created))),0)::bigint FROM outbox WHERE sent IS NULL"
        ).fetch_one(&pool).await {
            eprintln!("outbox_age_seconds={age}");
        }
        sleep(Duration::from_secs(5)).await;
    }
}
async fn send(pool: &PgPool, bus: &Bus) -> Result<()> {
    loop {
        let row = sqlx::query(
            "SELECT id,payload FROM outbox WHERE sent IS NULL ORDER BY created LIMIT 1",
        )
        .fetch_optional(pool)
        .await?;
        if let Some(row) = row {
            let id = row.get::<&str, _>("id");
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
        let msg = q.next().await?;
        let (lag, redelivery) = q.metrics().await?;
        eprintln!("consumer_lag={lag} redelivery={redelivery}");
        if let Some(msg) = msg {
            handle(pool, bus, msg, DEAD).await?;
        }
    }
}

#[derive(Debug, PartialEq)]
enum Failure {
    Retry,
    Quarantine(&'static str),
}

fn database_failure(code: &str) -> Failure {
    match code.get(..2) {
        // Connection, rollback (including serialization and deadlock), resource
        // exhaustion, operator intervention and system errors can clear on retry.
        Some("08" | "40" | "53" | "57" | "58") => Failure::Retry,
        _ if code == "55P03" => Failure::Retry,
        Some("22") => Failure::Quarantine("invalid_data"),
        Some("23") => Failure::Quarantine("constraint_violation"),
        _ => Failure::Quarantine("projection_error"),
    }
}

fn classify(err: &anyhow::Error) -> Failure {
    use sqlx::Error::*;
    match err.downcast_ref::<sqlx::Error>() {
        Some(Io(_) | Tls(_) | PoolTimedOut | PoolClosed | WorkerCrashed) => Failure::Retry,
        Some(Database(db)) => database_failure(db.code().as_deref().unwrap_or_default()),
        _ => Failure::Quarantine("projection_error"),
    }
}

async fn handle(pool: &PgPool, bus: &Bus, msg: Delivery, dead: &str) -> Result<()> {
    let event = serde_json::from_slice::<Published>(msg.payload())
        .ok()
        .filter(|e| e.valid() && msg.header("Nats-Msg-Id") == Some(e.event_id.as_str()));
    let Some(event) = event else {
        return msg.quarantine(bus, dead, "invalid_event").await;
    };
    match pool.receive(event).await {
        Ok(()) => msg.ack().await,
        Err(err) => match classify(&err) {
            Failure::Retry => msg.retry().await,
            Failure::Quarantine(reason) => msg.quarantine(bus, dead, reason).await,
        },
    }
}

pub async fn replay(url: &str, corrected: &[u8]) -> Result<()> {
    let bus = connect(url).await?;
    let queue = bus.queue("review", DEAD).await?;
    let msg = queue
        .next()
        .await?
        .ok_or_else(|| anyhow::anyhow!("No quarantined event is ready"))?;
    repair(&bus, msg, SUBJECT, corrected).await
}
async fn repair(bus: &Bus, msg: Delivery, subject: &str, corrected: &[u8]) -> Result<()> {
    let event: Published = serde_json::from_slice(corrected)?;
    ensure!(event.valid(), "Invalid corrected event");
    ensure!(
        msg.header("Original-Id") == Some(event.event_id.as_str()),
        "Event identity mismatch"
    );
    msg.replay(bus, subject, corrected).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::postgres::PgPoolOptions;
    use std::env::var;
    use uuid::Uuid;

    #[test]
    fn retry_only_recoverable_failures() {
        for code in [
            "08006", "40001", "40P01", "55P03", "57014", "57P01", "53300",
        ] {
            assert_eq!(database_failure(code), Failure::Retry);
        }
        assert_eq!(
            database_failure("23505"),
            Failure::Quarantine("constraint_violation")
        );
        assert_eq!(
            database_failure("22001"),
            Failure::Quarantine("invalid_data")
        );
        assert_eq!(classify(&sqlx::Error::PoolTimedOut.into()), Failure::Retry);
        assert_eq!(
            classify(&anyhow::anyhow!("invariant")),
            Failure::Quarantine("projection_error")
        );
    }

    fn sample() -> Published {
        Published {
            version: "WorkshopPublished.v1".into(),
            event_id: Uuid::new_v4().to_string(),
            workshop_id: Uuid::new_v4().to_string(),
            title: "Weaving".into(),
            organizer: "organizer".into(),
            capacity: 2,
            starts_at: 1,
        }
    }
    async fn received(pool: &PgPool, e: &Published) -> Result<bool> {
        Ok(
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM inbox WHERE id=$1)")
                .bind(&e.event_id)
                .fetch_one(pool)
                .await?,
        )
    }
    #[tokio::test]
    #[ignore = "requires PostgreSQL and JetStream"]
    async fn quarantine_recovery_and_replay() -> Result<()> {
        let pool = PgPool::connect(&var("ENROLLMENT_DATABASE")?).await?;
        let name = format!("REPAIR{}", Uuid::new_v4().simple());
        let topic = format!("{name}.published");
        let dead = format!("{name}.quarantine");
        let bus = Bus::connect(&var("BUS_URL")?, &name, vec![topic.clone(), dead.clone()]).await?;
        let q = bus.queue("projection", &topic).await?;
        let review = bus.queue("review", &dead).await?;
        let mut invalid = sample();
        invalid.capacity = 0;
        let mut duplicate = sample();
        pool.receive(duplicate.clone()).await?;
        duplicate.event_id = Uuid::new_v4().to_string();
        let next = sample();
        for e in [&invalid, &duplicate, &next] {
            bus.publish(&topic, &e.event_id, &serde_json::to_vec(e)?)
                .await?;
        }
        for _ in 0..3 {
            handle(&pool, &bus, q.next().await?.unwrap(), &dead).await?;
        }
        assert!(!received(&pool, &invalid).await?);
        assert!(!received(&pool, &duplicate).await?);
        assert!(received(&pool, &next).await?);
        // Reopen the durable queue after the broker deduplication window.
        drop(review);
        sleep(Duration::from_secs(6)).await;
        let review = bus.queue("review", &dead).await?;
        for (mut event, reason) in [
            (invalid, "invalid_event"),
            (duplicate, "constraint_violation"),
        ] {
            let held = review.next().await?.unwrap();
            assert_eq!(held.header("Reason"), Some(reason));
            assert_eq!(held.header("Original-Id"), Some(event.event_id.as_str()));
            assert_eq!(held.payload(), serde_json::to_vec(&event)?);
            event.capacity = 1;
            event.workshop_id = Uuid::new_v4().to_string();
            repair(&bus, held, &topic, &serde_json::to_vec(&event)?).await?;
            let repaired = q.next().await?.unwrap();
            assert_eq!(
                repaired.header("Nats-Msg-Id"),
                Some(event.event_id.as_str())
            );
            handle(&pool, &bus, repaired, &dead).await?;
            assert!(received(&pool, &event).await?);
        }
        let limited = PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_millis(250))
            .connect(&var("ENROLLMENT_DATABASE")?)
            .await?;
        let occupied = limited.acquire().await?;
        let pending = sample();
        bus.publish(&topic, &pending.event_id, &serde_json::to_vec(&pending)?)
            .await?;
        handle(&limited, &bus, q.next().await?.unwrap(), &dead).await?;
        assert!(!received(&pool, &pending).await?);
        drop(occupied);
        let retry = q.next().await?.unwrap();
        assert_eq!(retry.header("Nats-Msg-Id"), Some(pending.event_id.as_str()));
        handle(&limited, &bus, retry, &dead).await?;
        assert!(received(&pool, &pending).await?);
        assert!(review.next().await?.is_none());
        bus.delete_stream().await?;
        Ok(())
    }
}

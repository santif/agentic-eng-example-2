use super::application::*;
use anyhow::Result;
use contracts::*;
use enrollment::{Enrollment, EnrollmentStatus};
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub async fn migrate(pool: &PgPool, scheduling: bool) -> Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::raw_sql(include_str!("../migrations/common.sql"))
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(if scheduling {
        include_str!("../migrations/scheduling.sql")
    } else {
        include_str!("../migrations/enrollment.sql")
    })
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}
impl Store for PgPool {
    async fn execute(&self, actor: &str, req: &Request) -> Result<Value> {
        let op = req.op();
        let mut tx = self.begin().await?;
        let args = req.args();
        let intent = args["intent"].as_str().unwrap_or_default();
        if op.write {
            let lock = json!([actor, op.id, intent]).to_string();
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
                .bind(lock)
                .execute(&mut *tx)
                .await?;
            if let Some(row) = sqlx::query(
            "SELECT fingerprint,result FROM receipts WHERE actor=$1 AND operation=$2 AND intent=$3",
        )
        .bind(actor)
        .bind(op.id)
        .bind(intent)
        .fetch_optional(&mut *tx)
        .await?
        {
            return Ok(if row.get::<Value, _>("fingerprint") == args {
                row.get("result")
            } else {
                json!({"error":"intent_conflict"})
            });
        }
        } else {
            sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
                .execute(&mut *tx)
                .await?;
        }
        let id = Uuid::new_v4().to_string();
        let selected: Option<String> = match req {
            Request::Cancel(c) => Some(
                sqlx::query_scalar("SELECT workshop FROM bookings WHERE id=$1 AND actor=$2")
                    .bind(&c.enrollment_id)
                    .bind(actor)
                    .fetch_optional(&mut *tx)
                    .await?
                    .unwrap_or_default(),
            ),
            Request::Draft(_) => Some(id.clone()),
            _ => args["workshop_id"].as_str().map(str::to_owned),
        };
        let query = if op.write {
            "SELECT * FROM workshops WHERE id=$1 FOR UPDATE"
        } else {
            "SELECT * FROM workshops WHERE $1::text IS NULL OR id=$1"
        };
        let mut data = Records::new();
        for row in sqlx::query(query)
            .bind(&selected)
            .fetch_all(&mut *tx)
            .await?
        {
            data.insert(
                row.get("id"),
                Record {
                    owner: row.get("organizer"),
                    card: serde_json::from_value(row.get("card"))?,
                    rows: vec![],
                },
            );
        }
        if !op.scheduling() && !matches!(req, Request::Get(_) | Request::Search(_)) {
            for row in sqlx::query(
                "SELECT * FROM bookings WHERE $1::text IS NULL OR workshop=$1 ORDER BY seq",
            )
            .bind(&selected)
            .fetch_all(&mut *tx)
            .await?
            {
                let status = match row.get::<&str, _>("status") {
                    "confirmed" => EnrollmentStatus::Confirmed,
                    "waiting" => EnrollmentStatus::Waiting,
                    _ => EnrollmentStatus::Cancelled,
                };
                data.get_mut(row.get::<&str, _>("workshop"))
                    .unwrap()
                    .rows
                    .push((
                        row.get("id"),
                        Enrollment {
                            id: row.get("id"),
                            actor: row.get("actor"),
                            status,
                        },
                    ));
            }
        }
        // Read the decision time after acquiring the lock, even in a long transaction.
        let now: i64 =
            sqlx::query_scalar("SELECT floor(extract(epoch from clock_timestamp()))::bigint")
                .fetch_one(&mut *tx)
                .await?;
        let result =
            decide(&mut data, actor, req, now, id).unwrap_or_else(|error| json!({ "error":error }));
        if op.write {
            if result.get("error").is_none() {
                let r = &data[selected.as_ref().unwrap()];
                let w = &r.card.workshop_id;
                sqlx::query("INSERT INTO workshops(id,organizer,card) VALUES($1,$2,$3) ON CONFLICT(id) DO UPDATE SET card=excluded.card").bind(w).bind(&r.owner).bind(json!(r.card)).execute(&mut *tx).await?;
                if matches!(req, Request::Publish(_)) {
                    let event = r.event(Uuid::new_v4().to_string());
                    sqlx::query("INSERT INTO outbox(id,payload) VALUES($1,$2)")
                        .bind(&event.event_id)
                        .bind(json!(event))
                        .execute(&mut *tx)
                        .await?;
                }
                for (i, (key, a)) in r.rows.iter().enumerate() {
                    sqlx::query("INSERT INTO bookings(id,workshop,actor,seq,status) VALUES($1,$2,$3,$4,$5) ON CONFLICT(id) DO UPDATE SET status=excluded.status WHERE bookings.status<>excluded.status")
 .bind(key).bind(w).bind(&a.actor).bind(i as i64).bind(status(a.status)).execute(&mut *tx).await?;
                }
            }
            sqlx::query("INSERT INTO receipts(actor,operation,intent,fingerprint,result) VALUES($1,$2,$3,$4,$5)").bind(actor).bind(op.id).bind(intent).bind(&args).bind(&result).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(result)
    }
    async fn receive(&self, event: Published) -> Result<()> {
        let mut tx = self.begin().await?;
        if sqlx::query("INSERT INTO inbox(id) VALUES($1) ON CONFLICT DO NOTHING")
            .bind(&event.event_id)
            .execute(&mut *tx)
            .await?
            .rows_affected()
            == 1
        {
            let r = project(event);
            sqlx::query("INSERT INTO workshops(id,organizer,card) VALUES($1,$2,$3)")
                .bind(&r.card.workshop_id)
                .bind(&r.owner)
                .bind(json!(r.card))
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env::var, time::Duration};
    use tokio::time::{sleep, timeout};

    async fn database(name: &str) -> Result<PgPool> {
        Ok(PgPool::connect(&var(name)?).await?)
    }

    fn event(starts_at: i64) -> Published {
        Published {
            version: "WorkshopPublished.v1".into(),
            title: "Sculpture".into(),
            organizer: "editor".into(),
            workshop_id: Uuid::new_v4().to_string(),
            event_id: Uuid::new_v4().to_string(),
            capacity: 2,
            starts_at,
        }
    }

    #[tokio::test]
    #[ignore = "requires both migrated databases"]
    async fn separate_table_permissions() -> Result<()> {
        for (name, table) in [
            ("SCHEDULING_DATABASE", "enrollment.bookings"),
            ("ENROLLMENT_DATABASE", "scheduling.outbox"),
        ] {
            let pool = database(name).await?;
            let err = sqlx::query(&format!("SELECT * FROM {table} LIMIT 0"))
                .execute(&pool)
                .await
                .unwrap_err();
            assert_eq!(
                err.as_database_error().unwrap().code().as_deref(),
                Some("42501")
            );
        }
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires PostgreSQL"]
    /// Covers ENR-CUTOFF#boundary
    async fn cutoff_after_blocking_and_duplicate_submissions() -> Result<()> {
        let pool = database("ENROLLMENT_DATABASE").await?;
        let now: i64 =
            sqlx::query_scalar("SELECT floor(extract(epoch FROM clock_timestamp()))::bigint")
                .fetch_one(&pool)
                .await?;
        let event = event(now + 4);
        pool.receive(event.clone()).await?;
        let request = |key: &str| {
            Request::Enroll(Enroll {
                workshop_id: event.workshop_id.clone(),
                intent: key.into(),
                allow_waitlist: true,
            })
        };
        let first = request("first");
        let actor = Uuid::new_v4().to_string();
        let (a, b) = tokio::try_join!(pool.execute(&actor, &first), pool.execute(&actor, &first))?;
        assert_eq!(a["status"], "confirmed");
        assert_eq!(a, b);
        let mut tx = pool.begin().await?;
        let pid: i32 =
            sqlx::query_scalar("SELECT pg_backend_pid() FROM workshops WHERE id=$1 FOR UPDATE")
                .bind(&event.workshop_id)
                .fetch_one(&mut *tx)
                .await?;
        let worker = pool.clone();
        let second = request("second");
        let waiter =
            tokio::spawn(async move { worker.execute(&Uuid::new_v4().to_string(), &second).await });
        timeout(Duration::from_secs(2),async{
 loop{
 let blocked:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE $1=ANY(pg_blocking_pids(pid)))").bind(pid).fetch_one(&pool).await?;
 if blocked{break Ok::<_,sqlx::Error>(())}
 sleep(Duration::from_millis(20)).await;
 }
 }).await??;
        sqlx::query(
            "SELECT pg_sleep(GREATEST(0, $1::bigint - extract(epoch FROM clock_timestamp())))",
        )
        .bind(event.starts_at)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        assert_eq!(waiter.await??["error"], "closed");
        assert_eq!(pool.execute(&actor, &first).await?, a);
        let cancel = Request::Cancel(Cancel {
            enrollment_id: a["enrollment_id"].as_str().unwrap().into(),
            intent: "after".into(),
        });
        assert_eq!(pool.execute(&actor, &cancel).await?["error"], "closed");
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires PostgreSQL and JetStream"]
    /// Covers ENR-AVAILABILITY#projection
    async fn recover_after_commit_before_ack() -> Result<()> {
        let pool = database("ENROLLMENT_DATABASE").await?;
        let event = event(1);
        let stream = format!("RECOVERY{}", Uuid::new_v4().simple());
        let topic = format!("{stream}.sample");
        let bus =
            jetstream_kit::Bus::connect(&var("BUS_URL")?, &stream, vec![topic.clone()]).await?;
        let payload = serde_json::to_vec(&event)?;
        bus.publish(&topic, &event.event_id, &payload).await?;
        {
            let queue = bus.queue("reader", &topic).await?;
            let item = queue.next().await?.unwrap();
            pool.receive(serde_json::from_slice(item.payload())?)
                .await?;
            // Dropping the delivery and consumer here models a crash after commit.
        }
        sleep(Duration::from_secs(6)).await;
        let mut queue = bus.queue("reader", &topic).await?;
        let delivery = queue.next().await?.unwrap();
        assert!(queue.metrics().await?.1 > 0);
        pool.receive(serde_json::from_slice(delivery.payload())?)
            .await?;
        delivery.ack().await?;
        assert!(!bus.publish(&topic, &event.event_id, &payload).await?);
        let republished = queue.next().await?.unwrap();
        pool.receive(serde_json::from_slice(republished.payload())?)
            .await?;
        republished.ack().await?;
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM inbox WHERE id=$1")
            .bind(&event.event_id)
            .fetch_one(&pool)
            .await?;
        assert_eq!(count, 1);
        bus.delete_stream().await?;
        Ok(())
    }
}

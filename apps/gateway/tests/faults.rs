//! These tests deliberately stop services in the private local Compose project.
#[allow(dead_code)]
mod support;
use support::*;
#[path = "support/web.rs"]
mod web;
use playwright_rs::Playwright;
use reqwest::Client;
use rmcp::ServiceExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::{env::var, process::Command, time::Duration};
use tokio::time::{sleep, timeout};
use web::{launch, login};

struct Stopped(&'static str);
fn compose(action: &str, service: &str) -> anyhow::Result<()> {
    let status = Command::new("docker")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args([
            "compose",
            "-f",
            "compose.yaml",
            "--project-name",
            "ronda-workshops",
            action,
            service,
        ])
        .status()?;
    anyhow::ensure!(status.success(), "Could not {action} {service}");
    Ok(())
}
impl Stopped {
    fn stop(service: &'static str) -> anyhow::Result<Self> {
        anyhow::ensure!(
            var("RONDA_FAULT_TESTS").as_deref() == Ok("1"),
            "Enable local fault tests explicitly"
        );
        let guard = Self(service);
        compose("stop", service)?;
        Ok(guard)
    }
}
impl Drop for Stopped {
    fn drop(&mut self) {
        if compose("start", self.0).is_err() {
            eprintln!("Could not restart {}", self.0);
        }
    }
}
#[tokio::test]
#[ignore = "stops and restarts local Redis"]
async fn redis_failure_prevents_writes_and_the_browser_retries_the_same_intent()
-> anyhow::Result<()> {
    let pw = Playwright::launch().await?;
    let browser = pw.chromium().launch_with_options(launch()).await?;
    let page = browser.new_page().await?;
    login(&page, "clara").await?;
    page.locator("button:text-is('Manage workshops')")
        .click(None)
        .await?;
    page.locator("summary:has-text('New workshop')")
        .click(None)
        .await?;
    let title = format!("Drawing {}", key());
    page.locator("#title").fill(&title, None).await?;
    page.locator("#start")
        .fill("2040-07-10T13:00", None)
        .await?;
    page.locator("button:text-is('Save draft'):enabled")
        .wait_for(None)
        .await?;
    let (send, mut receive) = tokio::sync::mpsc::channel(4);
    page.on_request(move |request| {
        let send = send.clone();
        async move {
            if request.url().ends_with("/api/create_draft") {
                let body: Value = serde_json::from_str(&request.post_data().unwrap()).unwrap();
                send.try_send(body["intent"].as_str().unwrap().to_owned())
                    .unwrap();
            }
            Ok(())
        }
    })
    .await?;
    let db = PgPool::connect(&var("SCHEDULING_DATABASE")?).await?;
    let intent = key();
    let auth = token("clara", "web", "read").await;
    let peer = ().serve(transport(token("ana", "agent", "read enroll").await)).await?;
    let stopped = Stopped::stop("redis")?;
    let r = Client::new()
        .post(format!("{}/api/create_draft", var("GATEWAY")?))
        .bearer_auth(&auth)
        .json(&json!({"title":title,"starts_at":identity::now()+7200,"capacity":1,"intent":intent}))
        .send()
        .await?;
    assert_eq!(r.status(), 503);
    let blocked = peer
        .call_tool(call(
            "enroll",
            json!({"workshop_id":key(),"allow_waitlist":false,"intent":intent}),
        ))
        .await?;
    assert_eq!(blocked.structured_content.unwrap()["error"], "unavailable");
    page.locator("button:text-is('Save draft')")
        .click(None)
        .await?;
    page.locator("button:text-is('Retry')")
        .wait_for(None)
        .await?;
    let original = timeout(Duration::from_secs(5), receive.recv())
        .await?
        .unwrap();
    for (pool, keys) in [
        (&db, vec![&intent, &original]),
        (
            &PgPool::connect(&var("ENROLLMENT_DATABASE")?).await?,
            vec![&intent],
        ),
    ] {
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM receipts WHERE intent=ANY($1)")
            .bind(keys)
            .fetch_one(pool)
            .await?;
        assert_eq!(count, 0);
    }
    drop(stopped);
    let store = redis_kit::Store::new(&var("SESSION_URL")?, "session", Duration::from_secs(1))?;
    timeout(Duration::from_secs(10), async {
        while store.get("ready").await.is_err() {
            sleep(Duration::from_millis(100)).await
        }
    })
    .await?;
    page.locator("button:text-is('Retry')").click(None).await?;
    let retry = timeout(Duration::from_secs(5), receive.recv())
        .await?
        .unwrap();
    assert_eq!(original, retry);
    page.locator(&format!("article:has-text('{title}')"))
        .wait_for(None)
        .await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM receipts WHERE intent=$1")
        .bind(original)
        .fetch_one(&db)
        .await?;
    assert_eq!(count, 1);
    browser.close().await?;
    peer.cancel().await?;
    Ok(())
}

#[tokio::test]
#[ignore = "stops and restarts local JetStream"]
async fn publication_survives_a_broker_outage() -> anyhow::Result<()> {
    let http = Client::new();
    let auth = token("clara", "web", "read").await;
    let gateway = var("GATEWAY")?;
    let db = PgPool::connect(&var("SCHEDULING_DATABASE")?).await?;
    let reader = PgPool::connect(&var("ENROLLMENT_DATABASE")?).await?;
    let title = format!("Woodcuts {}", key());
    let draft: Value = http
        .post(format!("{gateway}/api/create_draft"))
        .bearer_auth(&auth)
        .json(&json!({"title":title,"starts_at":identity::now()+7200,"capacity":1,"intent":key()}))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let id = draft["workshop_id"].as_str().unwrap();
    let stopped = Stopped::stop("nats")?;
    let published: Value = http
        .post(format!("{gateway}/api/publish"))
        .bearer_auth(&auth)
        .json(&json!({"workshop_id":id,"intent":key()}))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    assert_eq!(published["published"], true);
    let event: String = sqlx::query_scalar(
        "SELECT id FROM outbox WHERE sent IS NULL AND payload->>'workshop_id'=$1",
    )
    .bind(id)
    .fetch_one(&db)
    .await?;
    let get = || {
        http.get(format!("{gateway}/api/get_workshop"))
            .bearer_auth(&auth)
            .query(&[("workshop_id", id)])
    };
    assert_eq!(get().send().await?.status(), 404);
    drop(stopped);
    timeout(Duration::from_secs(60), async {
        loop {
            let sent: bool = sqlx::query_scalar("SELECT sent IS NOT NULL FROM outbox WHERE id=$1")
                .bind(&event)
                .fetch_one(&db)
                .await?;
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM inbox WHERE id=$1")
                .bind(&event)
                .fetch_one(&reader)
                .await?;
            if sent && count == 1 {
                return Ok::<_, sqlx::Error>(());
            }
            sleep(Duration::from_millis(250)).await;
        }
    })
    .await??;
    let detail: Value = get().send().await?.error_for_status()?.json().await?;
    assert_eq!(detail["available"], 1);
    assert_eq!(detail["title"], title);
    Ok(())
}

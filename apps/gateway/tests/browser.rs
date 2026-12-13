mod support;
use participant_client::{Confirmed, Proposal};
use playwright_rs::{Page, Playwright};
use reqwest::Client;
use rmcp::ServiceExt;
use serde_json::{Value, json};
use std::env::var;
use support::*;
#[path = "support/web.rs"]
mod web;
use web::{enter_credentials, launch, login};
#[tokio::test]
#[ignore = "requires a browser and running services"]
async fn oidc_session() -> anyhow::Result<()> {
    let pw = Playwright::launch().await?;
    let browser = pw.chromium().launch_with_options(launch()).await?;
    let page = browser.new_page().await?;
    login(&page, "clara").await?;
    let cookies = page.context()?.cookies(None).await?;
    let sid = cookies
        .iter()
        .find(|c| c.name == "__Host-ronda")
        .ok_or_else(|| anyhow::anyhow!("Session cookie missing"))?;
    assert!(sid.http_only && sid.secure);
    assert!(cookies.iter().all(|c| c.name != "__Host-login"));
    let auth = format!("__Host-ronda={}", sid.value);
    let host = var("ORIGIN")?;
    let client = Client::new();
    let root = client.get(&host).send().await?;
    assert_eq!(root.headers()["x-frame-options"], "DENY");
    let policy = root.headers()["content-security-policy"].to_str()?;
    assert!(policy.contains("frame-ancestors 'none'") && policy.contains("sha256-"));
    let session = || {
        client
            .get(format!("{host}/session"))
            .header("cookie", &auth)
    };
    let me: Value = session().send().await?.json().await?;
    assert!(me.get("access").is_none() && me["manage"] == true);
    let csrf = me["csrf"].as_str().unwrap();
    let write = |path: &str| {
        client
            .post(format!("{host}/{path}"))
            .header("cookie", &auth)
            .json(&json!({}))
    };
    assert_eq!(
        write("api/create_draft")
            .header("origin", &host)
            .send()
            .await?
            .status(),
        403
    );
    assert_eq!(
        write("api/create_draft")
            .header("origin", "https://invalid.invalid")
            .header("x-csrf", csrf)
            .send()
            .await?
            .status(),
        403
    );
    assert_eq!(
        write("api/unknown")
            .header("origin", &host)
            .header("x-csrf", csrf)
            .send()
            .await?
            .status(),
        404
    );
    assert_eq!(
        write("logout")
            .header("origin", &host)
            .header("x-csrf", csrf)
            .send()
            .await?
            .status(),
        204
    );
    assert_eq!(session().send().await?.status(), 401);
    browser.close().await?;
    Ok(())
}
#[tokio::test]
#[ignore = "requires a browser and running services"]
/// Covers ENR-QUEUE#promotion REQUEST-RECEIPTS#consent
async fn workshop_journey() -> anyhow::Result<()> {
    let pw = Playwright::launch().await?;
    let browser = pw.chromium().launch_with_options(launch()).await?;
    let editor = browser.new_page().await?;
    login(&editor, "clara").await?;
    editor.locator("text=Manage workshops").click(None).await?;
    editor
        .locator("summary:has-text('New workshop')")
        .click(None)
        .await?;
    let title = format!("Screen printing {}", key());
    let item = format!("article:has-text('{title}')");
    editor.locator("#title").fill(&title, None).await?;
    editor
        .locator("#start")
        .fill("2040-06-10T14:15", None)
        .await?;
    editor.locator("#capacity").fill("0", None).await?;
    editor
        .locator("#capacity[aria-invalid=true]")
        .wait_for(None)
        .await?;
    assert_eq!(editor.locator("#capacity").input_value(None).await?, "0");
    editor.locator("#capacity").fill("1", None).await?;
    editor.locator("text=Save draft").click(None).await?;
    editor
        .locator(&format!("{item} button:has-text('Publish')"))
        .click(None)
        .await?;
    editor
        .locator("text=Workshop published.")
        .wait_for(None)
        .await?;
    let read = ()
        .serve(transport(
            agent_grant(browser.new_page().await?, "read").await?,
        ))
        .await?;
    let mut workshop = Value::Null;
    for _ in 0..30 {
        let found = read
            .call_tool(call("search_workshops", json!({"q":title})))
            .await?
            .structured_content
            .unwrap();
        if !found["items"][0].is_null() {
            workshop = found["items"][0].clone();
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    assert_eq!(workshop["title"], title);
    assert_eq!(workshop["available"], 1);
    read.cancel().await?;
    let anna = browser.new_page().await?;
    login(&anna, "ana").await?;
    anna.locator("#query").fill(&title, None).await?;
    anna.locator("button:text-is('Search')").click(None).await?;
    anna.locator(&format!("{item} button:text-is('Enroll')"))
        .click(None)
        .await?;
    anna.locator("text=Enrollment confirmed.")
        .wait_for(None)
        .await?;
    let card: contracts::Card = serde_json::from_value(workshop)?;
    let confirmation = browser.new_page().await?;
    let first = confirm(
        &confirmation,
        Proposal::seat(card),
        &title,
        "Take a free seat only",
    )
    .await?;
    let agent = ()
        .serve(transport(
            agent_grant(browser.new_page().await?, "read enroll").await?,
        ))
        .await?;
    let full = agent.call_tool(first.request()).await?;
    assert_eq!(
        full.structured_content.as_ref().unwrap()["error"],
        "workshop_full"
    );
    let offer = first.waitlist_offer(&full).expect("waitlist offer");
    let second = confirm(&confirmation, offer, &title, "Otherwise join the waitlist").await?;
    let waiting = agent.call_tool(second.request()).await?;
    assert_eq!(waiting.structured_content.unwrap()["status"], "waiting");
    agent.cancel().await?;
    anna.locator("button:text-is('My enrollments')")
        .click(None)
        .await?;
    anna.locator(&format!("{item} button:text-is('Cancel')"))
        .click(None)
        .await?;
    anna.locator("dialog[open] button:text-is('Confirm cancellation')")
        .click(None)
        .await?;
    anna.locator("text=Enrollment cancelled.")
        .wait_for(None)
        .await?;
    let bruno = browser.new_page().await?;
    login(&bruno, "bruno").await?;
    bruno
        .locator("button:text-is('My enrollments')")
        .click(None)
        .await?;
    bruno
        .locator(&format!("{item} p:text-is('Confirmed')"))
        .wait_for(None)
        .await?;
    browser.close().await?;
    Ok(())
}

#[tokio::test]
#[ignore = "requires a browser and running services"]
async fn lost_session_requires_sign_in() -> anyhow::Result<()> {
    let pw = Playwright::launch().await?;
    let browser = pw.chromium().launch_with_options(launch()).await?;
    let page = browser.new_page().await?;
    login(&page, "ana").await?;
    page.locator("button:text-is('Refresh'):enabled")
        .wait_for(None)
        .await?;
    let cookies = page.context()?.cookies(None).await?;
    let sid = &cookies
        .iter()
        .find(|c| c.name == "__Host-ronda")
        .unwrap()
        .value;
    let store = redis_kit::Store::new(
        &var("SESSION_URL")?,
        "session",
        std::time::Duration::from_secs(2),
    )?;
    let raw = store.get(sid).await?.expect("session");
    let session: Value = serde_json::from_str(&raw)?;
    let until = session["until"].as_u64().unwrap();
    assert!(until > identity::now() && until <= identity::now() + 1800);
    store.delete(sid).await?;
    let response = Client::new()
        .get(format!("{}/session", var("ORIGIN")?))
        .header("cookie", format!("__Host-ronda={sid}"))
        .send()
        .await?;
    assert_eq!(response.status(), 401);
    page.locator("button:text-is('Refresh')")
        .click(None)
        .await?;
    page.locator("a[href='/login']").wait_for(None).await?;
    assert_eq!(page.locator("article").count().await?, 0);
    browser.close().await?;
    Ok(())
}

#[tokio::test]
#[ignore = "requires a browser and running services"]
async fn delayed_response_cannot_cross_accounts() -> anyhow::Result<()> {
    use std::sync::Arc;
    use tokio::sync::Notify;
    let pw = Playwright::launch().await?;
    let browser = pw.chromium().launch_with_options(launch()).await?;
    let context = browser.new_context().await?;
    let private_title = format!("Private draft {}", key());
    let saved=Client::new().post(format!("{}/api/create_draft",var("GATEWAY")?))
        .bearer_auth(token("clara","web","read").await)
        .json(&json!({"intent":key(),"title":private_title,"starts_at":identity::now()+7200,"capacity":1}))
        .send().await?;
    assert!(saved.status().is_success());
    let first = context.new_page().await?;
    login(&first, "clara").await?;
    let ready = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let (arrived, resume) = (ready.clone(), release.clone());
    // Pause the genuine response in transit. Both tabs use the same cookie jar.
    first
        .route("**/api/list_managed*", move |route| {
            let (arrived, resume) = (arrived.clone(), resume.clone());
            let private_title = private_title.clone();
            async move {
                let reply = route.fetch(None).await?;
                assert!(reply.ok() && reply.text()?.contains(&private_title));
                arrived.notify_one();
                resume.notified().await;
                route
                    .fulfill(
                        playwright_rs::FulfillOptions::builder()
                            .status(reply.status())
                            .content_type("application/json")
                            .body(reply.body().to_vec())
                            .build(),
                    )
                    .await
            }
        })
        .await?;
    first
        .locator("button:text-is('Manage workshops')")
        .click(None)
        .await?;
    tokio::time::timeout(std::time::Duration::from_secs(10), ready.notified()).await?;
    // Clear the identity provider login before choosing a different account.
    context.clear_cookies(None).await?;
    let second = context.new_page().await?;
    login(&second, "ana").await?;
    second
        .locator("button:text-is('Refresh'):enabled")
        .wait_for(None)
        .await?;
    release.notify_one();
    first.locator("a[href='/login']").wait_for(None).await?;
    assert_eq!(first.locator("article").count().await?, 0);
    assert_eq!(
        second
            .locator("button:text-is('Manage workshops')")
            .count()
            .await?,
        0
    );
    second
        .locator("button:text-is('My enrollments')")
        .click(None)
        .await?;
    second
        .locator("h1:text-is('My enrollments')")
        .wait_for(None)
        .await?;
    browser.close().await?;
    Ok(())
}

// A loopback OAuth client for the local realm. Each authorization starts in a
// fresh browser context. No user password or bearer token enters the callback.
async fn agent_grant(page: Page, scope: &str) -> anyhow::Result<String> {
    use axum::{Router, extract::Query, routing::get};
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};
    use std::{collections::HashMap, time::Duration};
    use tokio::sync::mpsc;
    let client = Client::new();
    let resource = format!("{}/mcp", var("GATEWAY")?);
    let discovery = client.post(&resource).send().await?;
    let challenge = discovery.headers()["www-authenticate"].to_str()?;
    let metadata = challenge
        .split('"')
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("Missing metadata"))?;
    let protected: Value = client.get(metadata).send().await?.json().await?;
    assert_eq!(protected["resource"], resource);
    let issuer = protected["authorization_servers"][0].as_str().unwrap();
    assert_eq!(issuer, var("ISSUER")?);
    let provider: Value = client
        .get(format!("{issuer}/.well-known/openid-configuration"))
        .send()
        .await?
        .json()
        .await?;
    assert_eq!(provider["issuer"], issuer);
    let verifier = format!("{}{}", key(), key());
    let state = key();
    let expected = state.clone();
    let (send, mut receive) = mpsc::channel(1);
    let app = Router::new().route(
        "/callback",
        get(move |Query(q): Query<HashMap<String, String>>| {
            let expected = expected.clone();
            let send = send.clone();
            async move {
                if q.get("state") == Some(&expected)
                    && let Some(code) = q.get("code")
                {
                    let _ = send.try_send(code.clone());
                    return "Authorization received.";
                }
                "Authorization failed."
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:18085").await?;
    let callback = "http://127.0.0.1:18085/callback";
    let mut url = reqwest::Url::parse(provider["authorization_endpoint"].as_str().unwrap())?;
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    url.query_pairs_mut().extend_pairs([
        ("client_id", "agent"),
        ("scope", scope),
        ("response_type", "code"),
        ("state", &state),
        ("redirect_uri", callback),
        ("code_challenge", &challenge),
        ("code_challenge_method", "S256"),
        ("resource", resource.as_str()),
    ]);
    let server = tokio::spawn(async move { axum::serve(listener, app).await });
    page.goto(url.as_str(), None)
        .await
        .map_err(|_| anyhow::anyhow!("Authorization unavailable"))?;
    enter_credentials(&page, "bruno").await?;
    let code = tokio::time::timeout(Duration::from_secs(10), receive.recv())
        .await?
        .ok_or_else(|| anyhow::anyhow!("Authorization code missing"))?;
    server.abort();
    let _ = server.await;
    let grant: Value = client
        .post(provider["token_endpoint"].as_str().unwrap())
        .form(&[
            ("client_id", "agent"),
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", callback),
            ("code_verifier", &verifier),
            ("resource", &resource),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let granted = grant["scope"].as_str().unwrap_or_default();
    assert_eq!(
        granted.split_whitespace().any(|s| s == "enroll"),
        scope.contains("enroll")
    );
    Ok(grant["access_token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Missing grant"))?
        .to_owned())
}

// The test host presents the participant client's plain-text question and
// exercises a separate accessible choice for each proposed action.
async fn confirm(
    page: &Page,
    proposal: Proposal,
    title: &str,
    effect: &str,
) -> anyhow::Result<Confirmed> {
    let prompt = proposal.prompt().expect("valid workshop time");
    let text = prompt
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let html = format!(
        r#"<!doctype html><html lang="en"><title>Review request</title>
    <main><h1>Review request</h1><label><input type="checkbox"> {text}</label></main></html>"#
    );
    page.set_content(&html, None).await?;
    let decision = page.locator("input");
    let accessible = decision.aria_snapshot(None).await?;
    for value in [title, "2040-06-10", effect] {
        assert!(accessible.contains(value));
    }
    assert!(!decision.is_checked().await?);
    decision.check(None).await?;
    proposal
        .decide(decision.is_checked().await?)
        .ok_or_else(|| anyhow::anyhow!("Request declined"))
}

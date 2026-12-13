mod support;
use playwright_rs::{LaunchOptions, Page, Playwright};
use reqwest::Client;
use rmcp::ServiceExt;
use serde_json::{Value, json};
use std::env::var;
use support::*;
fn launch() -> LaunchOptions {
    let opts = LaunchOptions::new().headless(true);
    if let Ok(path) = var("PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH") {
        opts.executable_path(path)
    } else {
        opts
    }
}
async fn login(page: &Page, name: &str) -> anyhow::Result<()> {
    page.set_default_timeout(8000.).await;
    page.goto(&format!("{}/login", var("ORIGIN")?), None)
        .await?;
    page.locator("#username").fill(name, None).await?;
    page.locator("#password")
        .fill(&var("TEST_PASSWORD")?, None)
        .await
        .map_err(|_| anyhow::anyhow!("password input"))?;
    page.locator("#kc-login").click(None).await?;
    Ok(())
}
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
    let read = ().serve(transport(token("bruno", "agent", "read").await)).await?;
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
    let agent = ().serve(transport(token("bruno", "agent", "read enroll").await)).await?;
    for (consent, field, result) in [
        (false, "error", "workshop_full"),
        (true, "status", "waiting"),
    ] {
        let args =
            json!({"workshop_id":workshop["workshop_id"],"allow_waitlist":consent,"intent":key()});
        let receipt = agent
            .call_tool(call("enroll", args))
            .await?
            .structured_content
            .unwrap();
        assert_eq!(receipt[field], result);
    }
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

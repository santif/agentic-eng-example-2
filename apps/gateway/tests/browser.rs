use playwright_rs::{LaunchOptions, Page, Playwright};
use reqwest::Client;
use serde_json::{Value, json};
use std::env::var;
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

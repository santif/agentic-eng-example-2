use playwright_rs::{LaunchOptions, Page};
use std::env::var;
pub fn launch() -> LaunchOptions {
    let opts = LaunchOptions::new().headless(true);
    if let Ok(path) = var("PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH") {
        opts.executable_path(path)
    } else {
        opts
    }
}
pub async fn login(page: &Page, name: &str) -> anyhow::Result<()> {
    page.set_default_timeout(8000.).await;
    page.goto(&format!("{}/login", var("ORIGIN")?), None)
        .await?;
    enter_credentials(page, name).await
}
pub async fn enter_credentials(page: &Page, name: &str) -> anyhow::Result<()> {
    page.locator("#username").fill(name, None).await?;
    page.locator("#password")
        .fill(&var("TEST_PASSWORD")?, None)
        .await
        .map_err(|_| anyhow::anyhow!("password input"))?;
    page.locator("#kc-login").click(None).await?;
    Ok(())
}

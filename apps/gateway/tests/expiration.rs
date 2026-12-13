#[allow(dead_code)]
mod support;
use rmcp::ServiceExt;
use std::{env::var, time::Duration};

#[tokio::test]
#[ignore = "waits for an actual Keycloak token to expire"]
async fn expired_client_receives_a_discovery_challenge() -> anyhow::Result<()> {
    let access = support::token("bruno", "agent", "read").await;
    let issuer = identity::Issuer::load(var("ISSUER")?).await?;
    let expires = issuer
        .verify(&access, "ronda-mcp", "agent")
        .await
        .ok_or_else(|| anyhow::anyhow!("Missing initial grant"))?
        .exp;
    let peer = ().serve(support::transport(access.clone())).await?;
    assert_eq!(peer.list_all_tools().await?.len(), 5);
    let seconds = expires.saturating_sub(identity::now()) + 1;
    anyhow::ensure!(seconds <= 305, "Unexpected token lifetime");
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    assert!(peer.list_all_tools().await.is_err());
    let base = var("GATEWAY")?;
    let response = reqwest::Client::new()
        .post(format!("{base}/mcp"))
        .bearer_auth(access)
        .send()
        .await?;
    assert_eq!(response.status(), 401);
    let challenge = response.headers()["www-authenticate"].to_str()?;
    assert_eq!(
        challenge,
        format!("Bearer resource_metadata=\"{base}/.well-known/oauth-protected-resource/mcp\"")
    );
    Ok(())
}

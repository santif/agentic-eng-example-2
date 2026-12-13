use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use serde::Deserialize;
use std::{
    collections::HashSet,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: u64,
    pub azp: String,
    pub nonce: Option<String>,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub realm_access: Roles,
}
#[derive(Clone, Default, Deserialize)]
pub struct Roles {
    pub roles: HashSet<String>,
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
pub struct Issuer {
    pub url: String,
    keys: tokio::sync::RwLock<JwkSet>,
    last_refresh: tokio::sync::Mutex<Option<Instant>>,
}
impl Issuer {
    pub async fn load(url: String) -> anyhow::Result<Self> {
        let keys = Self::fetch(&url).await?;
        Ok(Self {
            url,
            keys: tokio::sync::RwLock::new(keys),
            last_refresh: Default::default(),
        })
    }
    async fn fetch(url: &str) -> anyhow::Result<JwkSet> {
        Ok(reqwest::Client::new()
            .get(format!("{url}/protocol/openid-connect/certs"))
            .timeout(Duration::from_secs(5))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }
    async fn key(&self, kid: &str) -> Option<DecodingKey> {
        if let Some(key) = self.keys.read().await.find(kid) {
            return DecodingKey::from_jwk(key).ok();
        }
        // Coalesce concurrent misses and bound requests caused by unknown key IDs.
        let mut last = self.last_refresh.lock().await;
        if last.is_none_or(|t| t.elapsed() >= Duration::from_secs(10)) {
            *last = Some(Instant::now());
            let refreshed = Self::fetch(&self.url).await.ok()?;
            *self.keys.write().await = refreshed;
        }
        DecodingKey::from_jwk(self.keys.read().await.find(kid)?).ok()
    }
    pub async fn verify(&self, token: &str, audience: &str, client: &str) -> Option<Claims> {
        let header = decode_header(token).ok()?;
        if header.alg != Algorithm::RS256 {
            return None;
        }
        let key = self.key(&header.kid?).await?;
        let mut v = Validation::new(Algorithm::RS256);
        v.leeway = 0;
        v.validate_nbf = true;
        v.set_audience(&[audience]);
        v.set_issuer(&[&self.url]);
        v.set_required_spec_claims(&["iss", "aud", "sub", "exp"]);
        let mut claims = decode::<Claims>(token, &key, &v).ok()?.claims;
        claims
            .realm_access
            .roles
            .retain(|r| matches!(r.as_str(), "participant" | "coordinator"));
        (claims.exp > now() && claims.azp == client && !claims.sub.is_empty()).then_some(claims)
    }
}

#[tokio::test]
#[ignore = "requires the local Keycloak realm"]
async fn an_unknown_key_triggers_one_refresh() -> anyhow::Result<()> {
    let issuer = Issuer::load(std::env::var("ISSUER")?).await?;
    let kid = issuer
        .keys
        .read()
        .await
        .keys
        .iter()
        .find_map(|key| key.common.key_id.clone())
        .unwrap();
    issuer.keys.write().await.keys.clear();
    assert!(issuer.key(&kid).await.is_some());
    let time = *issuer.last_refresh.lock().await;
    assert!(time.is_some());
    assert!(issuer.key("unknown").await.is_none());
    assert_eq!(*issuer.last_refresh.lock().await, time);
    Ok(())
}

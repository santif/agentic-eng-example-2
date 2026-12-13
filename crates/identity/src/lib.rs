use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use serde::Deserialize;
use std::{
    collections::HashSet,
    time::{Duration, SystemTime, UNIX_EPOCH},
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
    keys: JwkSet,
}
impl Issuer {
    pub async fn load(url: String) -> anyhow::Result<Self> {
        let keys = reqwest::Client::new()
            .get(format!("{url}/protocol/openid-connect/certs"))
            .timeout(Duration::from_secs(5))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(Self { url, keys })
    }
    pub fn verify(&self, token: &str, audience: &str, client: &str) -> Option<Claims> {
        let kid = decode_header(token).ok()?.kid?;
        let key = DecodingKey::from_jwk(self.keys.find(&kid)?).ok()?;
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

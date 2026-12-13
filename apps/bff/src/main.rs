//! Browser sessions keep Keycloak credentials on the server.
use axum::{
    Json, Router,
    extract::{Path, Query, RawQuery, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use contracts::find;
use identity::{Issuer, now};
use redis_kit::Store;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{env::var, sync::Arc, time::Duration};
use tower_http::services::ServeDir;

struct App {
    store: Store,
    issuer: Issuer,
    origin: String,
    gateway: String,
    http: reqwest::Client,
    zone: String,
}
type Shared = State<Arc<App>>;
type Result<T> = std::result::Result<T, Failure>;
struct Failure(u16, &'static str);
impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (
            StatusCode::from_u16(self.0).unwrap(),
            Json(json!({"error":self.1})),
        )
            .into_response()
    }
}
const AUTH: Failure = Failure(401, "unauthorized");
const BUSY: Failure = Failure(503, "unavailable");
fn random() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}
fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Result<&'a str> {
    headers
        .get(header::COOKIE)
        .and_then(|s| s.to_str().ok())
        .and_then(|s| {
            s.split(';')
                .filter_map(|s| s.trim().split_once('='))
                .find(|(k, _)| *k == name)
                .map(|(_, v)| v)
        })
        .filter(|v| v.len() == 64 && v.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or(AUTH)
}
fn set_cookie(mut r: Response, key: &str, value: &str, seconds: u64) -> Response {
    r.headers_mut().append(
        header::SET_COOKIE,
        format!("{key}={value}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={seconds}")
            .parse()
            .unwrap(),
    );
    r
}
#[derive(Serialize, Deserialize)]
struct Login {
    nonce: String,
    verifier: String,
    browser: String,
}
#[derive(Serialize, Deserialize)]
struct Session {
    actor: String,
    csrf: String,
    access: String,
    manage: bool,
    until: u64,
}
#[derive(Deserialize)]
struct Callback {
    state: String,
    code: String,
}
async fn login(State(a): Shared) -> Result<Response> {
    let state = random();
    let login = Login {
        nonce: random(),
        verifier: random(),
        browser: random(),
    };
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(login.verifier.as_bytes()));
    let mut url = reqwest::Url::parse(&format!("{}/protocol/openid-connect/auth", a.issuer.url))
        .map_err(|_| BUSY)?;
    url.query_pairs_mut().extend_pairs([
        ("client_id", "web"),
        ("response_type", "code"),
        ("scope", "openid"),
        ("state", &state),
        ("nonce", &login.nonce),
        ("redirect_uri", &format!("{}/callback", a.origin)),
        ("code_challenge", &challenge),
        ("code_challenge_method", "S256"),
        ("prompt", "login"),
    ]);
    a.store
        .put(&format!("login:{state}"), &json!(login).to_string(), 180)
        .await
        .map_err(|_| BUSY)?;
    Ok(set_cookie(
        Redirect::to(url.as_str()).into_response(),
        "__Host-login",
        &login.browser,
        180,
    ))
}
async fn callback(State(a): Shared, h: HeaderMap, Query(q): Query<Callback>) -> Result<Response> {
    let browser = cookie(&h, "__Host-login")?;
    let data = a
        .store
        .take(&format!("login:{}", q.state))
        .await
        .map_err(|_| BUSY)?
        .ok_or(AUTH)?;
    let login: Login = serde_json::from_str(&data).map_err(|_| AUTH)?;
    if browser != login.browser {
        return Err(AUTH);
    }
    let tokens: Value = a
        .http
        .post(format!("{}/protocol/openid-connect/token", a.issuer.url))
        .form(&[
            ("client_id", "web"),
            ("grant_type", "authorization_code"),
            ("code", &q.code),
            ("code_verifier", &login.verifier),
            ("redirect_uri", &format!("{}/callback", a.origin)),
        ])
        .send()
        .await
        .map_err(|_| BUSY)?
        .error_for_status()
        .map_err(|_| AUTH)?
        .json()
        .await
        .map_err(|_| BUSY)?;
    let access = tokens["access_token"].as_str().ok_or(AUTH)?;
    let claims = a
        .issuer
        .verify(access, "ronda-rest", "web")
        .await
        .ok_or(AUTH)?;
    let id = a
        .issuer
        .verify(tokens["id_token"].as_str().ok_or(AUTH)?, "web", "web")
        .await
        .ok_or(AUTH)?;
    if id.sub != claims.sub || id.nonce.as_deref() != Some(&login.nonce) {
        return Err(AUTH);
    }
    let sid = random();
    let until = id.exp.min(claims.exp).min(now() + 1800);
    let ttl = until.checked_sub(now()).filter(|t| *t > 0).ok_or(AUTH)?;
    let session = Session {
        access: access.into(),
        csrf: random(),
        actor: claims.sub,
        manage: claims.realm_access.roles.contains("coordinator"),
        until,
    };
    if let Ok(old) = cookie(&h, "__Host-ronda") {
        a.store.delete(old).await.map_err(|_| BUSY)?;
    }
    a.store
        .put(&sid, &json!(session).to_string(), ttl)
        .await
        .map_err(|_| BUSY)?;
    let response = set_cookie(Redirect::to("/").into_response(), "__Host-login", "", 0);
    Ok(set_cookie(response, "__Host-ronda", &sid, ttl))
}
async fn session(a: &App, h: &HeaderMap, write: bool) -> Result<Session> {
    let sid = cookie(h, "__Host-ronda")?;
    let data = a.store.get(sid).await.map_err(|_| BUSY)?.ok_or(AUTH)?;
    let s: Session = serde_json::from_str(&data).map_err(|_| AUTH)?;
    if s.until <= now() {
        return Err(AUTH);
    }
    if write
        && (h.get(header::ORIGIN).and_then(|v| v.to_str().ok()) != Some(&a.origin)
            || h.get("x-csrf").and_then(|v| v.to_str().ok()) != Some(&s.csrf))
    {
        return Err(Failure(403, "forbidden"));
    }
    Ok(s)
}
async fn me(State(a): Shared, h: HeaderMap) -> Result<Json<Value>> {
    let s = session(&a, &h, false).await?;
    Ok(Json(
        json!({"csrf":s.csrf,"actor":s.actor,"manage":s.manage,"zone":a.zone}),
    ))
}
async fn logout(State(a): Shared, h: HeaderMap) -> Result<Response> {
    session(&a, &h, true).await?;
    a.store
        .delete(cookie(&h, "__Host-ronda")?)
        .await
        .map_err(|_| BUSY)?;
    Ok(set_cookie(
        StatusCode::NO_CONTENT.into_response(),
        "__Host-ronda",
        "",
        0,
    ))
}
async fn read(
    State(a): Shared,
    h: HeaderMap,
    Path(id): Path<String>,
    RawQuery(q): RawQuery,
) -> Result<Response> {
    proxy(a, h, id, None, q).await
}
async fn write(
    State(a): Shared,
    h: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Response> {
    proxy(a, h, id, Some(body), None).await
}
async fn proxy(
    a: Arc<App>,
    h: HeaderMap,
    id: String,
    body: Option<Value>,
    query: Option<String>,
) -> Result<Response> {
    let op = find(&id)
        .filter(|o| o.write == body.is_some())
        .ok_or(Failure(404, "not_found"))?;
    let s = session(&a, &h, op.write).await?;
    if !op.write
        && h.get("x-csrf")
            .is_some_and(|v| v.as_bytes() != s.csrf.as_bytes())
    {
        return Err(AUTH);
    }
    let mut url = reqwest::Url::parse(&format!("{}{}", a.gateway, op.path())).map_err(|_| BUSY)?;
    url.set_query(query.as_deref());
    let req = if let Some(v) = body {
        a.http.post(url).json(&v)
    } else {
        a.http.get(url)
    };
    let r = req.bearer_auth(&s.access).send().await.map_err(|_| BUSY)?;
    let status = r.status();
    let retry = r.headers().get(header::RETRY_AFTER).cloned();
    let v: Value = r.json().await.map_err(|_| BUSY)?;
    if session(&a, &h, false).await?.csrf != s.csrf {
        return Err(AUTH);
    }
    let mut response = (status, Json(v)).into_response();
    if let Some(t) = retry {
        response.headers_mut().insert(header::RETRY_AFTER, t);
    }
    Ok(response)
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Arc::new(App {
        store: Store::new(&var("SESSION_URL")?, "session", Duration::from_secs(2))?,
        issuer: Issuer::load(var("ISSUER")?).await?,
        origin: var("ORIGIN")?,
        gateway: var("GATEWAY")?,
        zone: var("TIME_ZONE").unwrap_or_else(|_| "America/Argentina/Buenos_Aires".into()),
        http: reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()?,
    });
    let entry = include_str!("../../spa/index.html")
        .split_once("<script type=\"module\">")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    let digest = base64::engine::general_purpose::STANDARD.encode(Sha256::digest(entry.as_bytes()));
    let policy = axum::http::HeaderValue::from_str(&format!(
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval' 'sha256-{digest}'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; img-src 'self' data:; form-action 'self'"
    ))?;
    let routes = Router::new()
        .route("/login", get(login))
        .route("/callback", get(callback))
        .route("/session", get(me))
        .route("/logout", post(logout))
        .route("/api/{operation}", get(read).post(write))
        .fallback_service(ServeDir::new("apps/spa/dist"))
        .layer(axum::middleware::map_response(move |mut r: Response| {
            r.headers_mut()
                .insert(header::CONTENT_SECURITY_POLICY, policy.clone());
            r.headers_mut()
                .insert(header::X_FRAME_OPTIONS, "DENY".parse().unwrap());
            async move {
                r.headers_mut()
                    .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
                r
            }
        }))
        .with_state(app);
    axum::serve(
        tokio::net::TcpListener::bind("127.0.0.1:18080").await?,
        routes,
    )
    .await?;
    Ok(())
}

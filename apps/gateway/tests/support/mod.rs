use reqwest::Client;
use rmcp::{
    model::CallToolRequestParams,
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use serde_json::Value;
use std::env::var;
pub async fn token(name: &str, client: &str, scope: &str) -> String {
    let url = format!("{}/protocol/openid-connect/token", var("ISSUER").unwrap());
    let value: Value = Client::new()
        .post(url)
        .form(&[
            ("username", name),
            ("client_id", client),
            ("grant_type", "password"),
            ("password", &var("TEST_PASSWORD").unwrap()),
            ("scope", scope),
        ])
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    value["access_token"].as_str().unwrap().into()
}
pub fn transport(token: String) -> StreamableHttpClientTransport<reqwest::Client> {
    transport_at(&var("GATEWAY").unwrap(), token)
}
pub fn transport_at(base: &str, token: String) -> StreamableHttpClientTransport<reqwest::Client> {
    StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(format!("{base}/mcp")).auth_header(token),
    )
}
pub fn key() -> String {
    uuid::Uuid::new_v4().to_string()
}
pub fn call(id: &'static str, args: Value) -> CallToolRequestParams {
    CallToolRequestParams::new(id).with_arguments(args.as_object().unwrap().clone())
}

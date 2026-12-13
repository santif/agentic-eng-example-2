use reqwest::Client;
use rmcp::{
    ServiceExt,
    model::CallToolRequestParams,
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use serde_json::{Value, json};
use std::env::var;
async fn token(name: &str, client: &str, scope: &str) -> String {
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
fn transport(token: String) -> StreamableHttpClientTransport<reqwest::Client> {
    StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(format!("{}/mcp", var("GATEWAY").unwrap()))
            .auth_header(token),
    )
}
#[tokio::test]
#[ignore = "requires the local environment"]
async fn discovery_and_query() -> anyhow::Result<()> {
    let client = Client::new();
    let base = var("GATEWAY")?;
    let url = format!("{base}/mcp");
    let r = client.post(&url).send().await?;
    assert_eq!(r.status(), 401);
    let meta = r.headers()["www-authenticate"]
        .to_str()?
        .split('"')
        .nth(1)
        .unwrap();
    let doc: Value = client.get(meta).send().await?.json().await?;
    assert_eq!(doc["resource"], url);
    assert_eq!(doc["authorization_servers"][0], var("ISSUER")?);
    let web = token("ana", "web", "read").await;
    assert_eq!(
        client.post(&url).bearer_auth(&web).send().await?.status(),
        401
    );
    assert!(().serve(transport(web)).await.is_err());
    let read = token("bruno", "agent", "read").await;
    assert_eq!(
        client
            .get(format!("{base}/api/search_workshops"))
            .bearer_auth(&read)
            .json(&json!({}))
            .send()
            .await?
            .status(),
        401
    );
    let peer = ().serve(transport(read)).await?;
    let tools = peer.list_all_tools().await?;
    assert_eq!(tools.len(), 5);
    assert!(
        tools
            .iter()
            .all(|t| t.output_schema.is_some() && t.input_schema["additionalProperties"] == false)
    );
    let result = peer
        .call_tool(CallToolRequestParams::new("search_workshops"))
        .await?;
    let value = result.structured_content.unwrap();
    assert!(value["items"].is_array(), "{:?}", value.get("error"));
    let denied = peer.call_tool(CallToolRequestParams::new("enroll")).await?;
    assert_eq!(denied.structured_content.unwrap()["error"], "forbidden");
    peer.cancel().await?;
    Ok(())
}

fn key() -> String {
    uuid::Uuid::new_v4().to_string()
}
async fn rest(auth: &str, id: &str, args: Value) -> Value {
    let op = contracts::find(id).unwrap();
    let url = format!("{}{}", var("GATEWAY").unwrap(), op.path());
    let c = Client::new();
    let request = if op.write {
        c.post(url).json(&args)
    } else {
        c.get(url).query(&args)
    };
    request
        .header("x-actor", "forged")
        .bearer_auth(auth)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}
async fn workshop(coordinator: &str) -> String {
    let draft=rest(coordinator,"create_draft",json!({"intent":key(),"title":format!("Printmaking {}",key()),"starts_at":identity::now()+86400,"capacity":1})).await;
    assert_eq!(draft["published"], false, "{:?}", draft.get("error"));
    let w = draft["workshop_id"].as_str().unwrap();
    let args = json!({"intent":key(),"workshop_id":w});
    let published = rest(coordinator, "publish", args.clone()).await;
    assert_eq!(published["published"], true);
    assert_eq!(rest(coordinator, "publish", args).await, published);
    for _ in 0..80 {
        let card = rest(coordinator, "get_workshop", json!({"workshop_id":w})).await;
        if card["available"] == 1 {
            return w.to_owned();
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    panic!("Workshop projection missing");
}
fn call(id: &'static str, args: Value) -> CallToolRequestParams {
    CallToolRequestParams::new(id).with_arguments(args.as_object().unwrap().clone())
}
#[tokio::test]
#[ignore = "requires the local environment"]
async fn promotion_and_race() -> anyhow::Result<()> {
    let c = token("clara", "web", "read").await;
    let a = token("ana", "web", "read").await;
    let b = token("bruno", "agent", "read enroll cancel").await;
    let peer = ().serve(transport(b)).await?;
    let w = workshop(&c).await;
    let first = json!({"workshop_id":w,"allow_waitlist":false,"intent":key()});
    let receipt = rest(&a, "enroll", first.clone()).await;
    assert_eq!(receipt["status"], "confirmed");
    assert!(receipt.get("actor").is_none());
    let mut second = first.clone();
    let full = peer
        .call_tool(call("enroll", second.clone()))
        .await?
        .structured_content
        .unwrap();
    assert_eq!(full["error"], "workshop_full");
    second["allow_waitlist"] = json!(true);
    let conflict = peer
        .call_tool(call("enroll", second.clone()))
        .await?
        .structured_content
        .unwrap();
    assert_eq!(conflict["error"], "intent_conflict");
    second["intent"] = json!(key());
    let waiting = peer
        .call_tool(call("enroll", second.clone()))
        .await?
        .structured_content
        .unwrap();
    assert_eq!(waiting["position"], 1);
    let extra = rest(
        &c,
        "enroll",
        json!({"intent":key(),"workshop_id":w,"allow_waitlist":true}),
    )
    .await;
    assert_eq!(extra["position"], 2);
    let cancel = json!({"intent":key(),"enrollment_id":receipt["enrollment_id"]});
    assert_eq!(
        peer.call_tool(call("cancel_enrollment", cancel.clone()))
            .await?
            .structured_content
            .unwrap()["error"],
        "not_found"
    );
    assert_eq!(
        rest(&a, "roster", json!({"workshop_id":w})).await["error"],
        "forbidden"
    );
    let cancelled = rest(&a, "cancel_enrollment", cancel.clone()).await;
    assert_eq!(cancelled["status"], "cancelled");
    assert_eq!(rest(&a, "cancel_enrollment", cancel).await, cancelled);
    assert_eq!(rest(&a, "enroll", first).await, receipt);
    assert_eq!(
        peer.call_tool(call("enroll", second))
            .await?
            .structured_content
            .unwrap(),
        waiting
    );
    let mine = peer
        .call_tool(call("list_my_enrollments", json!({})))
        .await?
        .structured_content
        .unwrap();
    assert!(
        mine["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["enrollment_id"] == waiting["enrollment_id"]
                && r["status"] == "confirmed"
                && r.get("actor").is_none())
    );
    let roster = rest(&c, "roster", json!({"workshop_id":w})).await;
    assert_eq!(roster["items"][1]["booking"]["position"], 1);
    let w = workshop(&c).await;
    let args = json!({"workshop_id":w,"intent":key(),"allow_waitlist":false});
    let (web, mcp) = tokio::join!(
        rest(&a, "enroll", args.clone()),
        peer.call_tool(call("enroll", args))
    );
    let results = [web, mcp?.structured_content.unwrap()];
    assert_eq!(
        results
            .iter()
            .filter(|r| r["status"] == "confirmed")
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|r| r["error"] == "workshop_full")
            .count(),
        1
    );
    peer.cancel().await?;
    Ok(())
}

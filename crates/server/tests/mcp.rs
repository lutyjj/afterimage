//! The MCP endpoint at `/mcp` in front of the real management API: eyelet tests
//! the endpoint itself.

mod common;

use common::{Server, mac, start};
use reqwest::StatusCode;
use serde_json::{Value, json};

/// Calls a tool as a 2026-07-28 client does: no handshake, the protocol version
/// and the client named on the request itself.
async fn call(
    server: &Server,
    secret: Option<&str>,
    tool: &str,
    arguments: Value,
) -> (StatusCode, Value) {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
        "name": tool,
        "arguments": arguments,
        "_meta": {
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
            "io.modelcontextprotocol/clientCapabilities": {}
        }
    } });
    // The signed-in browser's client, whose cookie the endpoint must not take.
    let mut request = server
        .http
        .post(format!("{}/mcp", server.url))
        .header("Accept", "application/json, text/event-stream")
        .header("MCP-Protocol-Version", "2026-07-28")
        .header("Mcp-Method", "tools/call")
        .header("Mcp-Name", tool)
        .json(&body);
    if let Some(secret) = secret {
        request = request.bearer_auth(secret);
    }
    let response = request.send().await.unwrap();
    let status = response.status();
    let mut answer: Value = response.json().await.unwrap_or(Value::Null);
    (status, answer["result"].take())
}

async fn read_only_token(server: &Server) -> String {
    let token = json!({ "name": "Agent", "readOnly": true });
    let (status, created) = server
        .call("POST", "/manage/auth/tokens", Some(token))
        .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    created["secret"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn an_agent_reaches_the_api_as_its_token_and_not_as_the_browser() {
    let server = start().await;
    server.sign_up().await;
    let (device, _) = server.claim(&mac(1)).await;
    let secret = read_only_token(&server).await;

    let reading = json!({ "deviceId": device["id"] });
    let (status, _) = call(&server, None, "GetDevice", reading.clone()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "a session opens nothing");
    let (_, read) = call(&server, Some(&secret), "GetDevice", reading).await;
    let text = read["content"][0]["text"].as_str().unwrap();
    assert!(text.contains(&mac(1)), "{read}");

    let writing = json!({ "name": "Mornings", "screens": [] });
    let (_, refused) = call(&server, Some(&secret), "CreatePlaylist", writing).await;
    let text = refused["content"][0]["text"].as_str().unwrap();
    assert!(text.starts_with("HTTP 403"), "{refused}");
}

/// An agent sees the screen it wrote, instead of base64 text.
#[tokio::test]
async fn a_preview_reaches_an_agent_as_a_picture() {
    let server = start().await;
    server.sign_up().await;
    let screen = json!({
        "display": { "model": "og_png", "palette": "bw" },
        "document": { "content": { "title": { "text": "Hello" } } },
    });
    let token = json!({ "name": "Agent" });
    let (_, created) = server
        .call("POST", "/manage/auth/tokens", Some(token))
        .await;
    let secret = created["secret"].as_str().unwrap();
    let (_, preview) = call(&server, Some(secret), "PreviewScreen", screen).await;
    assert_eq!(preview["content"][1]["mimeType"], "image/png", "{preview}");
}

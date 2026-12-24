//! Signing in through a provider, with the server's settings: eyelet tests the
//! sign-in itself.

mod common;

use std::sync::Arc;

use afterimage_server::keys::OsEntropy;
use axum::routing::get;
use common::start_with;
use reqwest::StatusCode;
use serde_json::json;
use tokio::net::TcpListener;

/// A provider refuses any redirect URL but the one a deployment registered,
/// which the README names.
#[tokio::test]
async fn an_oidc_sign_in_returns_to_the_url_the_readme_names() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let issuer = format!("http://{}", listener.local_addr().unwrap());
    let discovery = json!({
        "issuer": issuer,
        "authorization_endpoint": format!("{issuer}/authorize"),
        "token_endpoint": format!("{issuer}/token"),
        "jwks_uri": format!("{issuer}/keys"),
        "response_types_supported": ["code"],
        "subject_types_supported": ["public"],
        "id_token_signing_alg_values_supported": ["RS256"],
    });
    let provider = axum::Router::new()
        .route(
            "/.well-known/openid-configuration",
            get(move || async move { axum::Json(discovery) }),
        )
        .route("/keys", get(|| async { axum::Json(json!({ "keys": [] })) }));
    tokio::spawn(async move { axum::serve(listener, provider).await });
    let settings = [
        "--public-url",
        "https://afterimage.example",
        "--oidc-issuer",
        &issuer,
        "--oidc-client-id",
        "afterimage",
        "--oidc-client-secret",
        "secret",
    ];
    let server = start_with(Arc::new(OsEntropy), &settings).await;

    let browser = reqwest::Client::builder()
        .tls_certs_only([])
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let response = browser
        .get(format!("{}/manage/auth/oidc", server.url))
        .send()
        .await
        .unwrap();
    let location = response.headers()["location"].to_str().unwrap();
    let provider = reqwest::Url::parse(location).unwrap();
    let redirect = provider
        .query_pairs()
        .find(|(name, _)| name == "redirect_uri")
        .map(|(_, url)| url.into_owned());
    assert_eq!(
        redirect.as_deref(),
        Some("https://afterimage.example/manage/auth/oidc/callback"),
        "{location}"
    );
}

/// A deployment that leaves sign-in to its provider must not keep passwords open.
#[tokio::test]
async fn password_sign_in_is_off_when_the_settings_say_so() {
    let settings = [
        "--password-sign-in",
        "false",
        "--public-url",
        "https://afterimage.example",
        "--oidc-issuer",
        "https://id.example.test",
        "--oidc-client-id",
        "afterimage",
        "--oidc-client-secret",
        "secret",
    ];
    let server = start_with(Arc::new(OsEntropy), &settings).await;
    let first = json!({ "name": "Ada", "username": "ada", "password": "correct horse battery" });
    let (status, body) = server
        .call("POST", "/manage/auth/first-account", Some(first))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
}

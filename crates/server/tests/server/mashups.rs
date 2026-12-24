//! Mashups: screens that draw other screens side by side, each view from its
//! screen's own data sources and with the content written for its size.

use crate::common::{READINGS, mac, start};
use axum::Json;
use axum::extract::Path;
use axum::routing::get;
use reqwest::StatusCode;
use serde_json::{Value, json};

/// Serves `{"name": <name>}` at `/<name>`, and nothing at `/down`.
async fn names() -> String {
    async fn answer(Path(name): Path<String>) -> axum::response::Response {
        use axum::response::IntoResponse;
        if name == "down" {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
        Json(json!({ "name": name })).into_response()
    }
    let app = axum::Router::new().route("/{name}", get(answer));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    url
}

/// A screen whose one source, `quote`, answers `{"name": name}`, and whose
/// content is a problem unless it reads that answer.
fn quoting(url: &str, name: &str) -> Value {
    json!({
        "sources": { "quote": { "url": format!("{url}/{name}") } },
        "titleBar": { "title": name },
        "content": { "value": { "text": format!("{{{{ (1 if quote.name == '{name}' else none) + 1 }}}}") } }
    })
}

fn mashup(layout: &str, screens: &[Option<i64>]) -> Value {
    let views: Vec<Value> = screens
        .iter()
        .map(|screen| screen.map_or_else(|| json!({}), |id| json!({ "screen": id })))
        .collect();
    json!({ "mashup": { "layout": layout, "views": views } })
}

async fn create(
    server: &crate::common::Server,
    name: &str,
    document: Value,
) -> (StatusCode, Value) {
    server
        .call(
            "POST",
            "/manage/screens",
            Some(json!({ "name": name, "document": document })),
        )
        .await
}

async fn screen(server: &crate::common::Server, name: &str, document: Value) -> i64 {
    let (status, body) = create(server, name, document).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    body["screen"]["id"].as_i64().unwrap()
}

async fn preview(server: &crate::common::Server, request: Value) -> (StatusCode, Value) {
    let mut request = request;
    request["display"] = json!({ "model": "og_plus", "palette": "gray-4" });
    server.call("POST", "/manage/preview", Some(request)).await
}

fn paths(body: &Value) -> Vec<String> {
    body["problems"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|problem| problem["path"].as_str().map(str::to_owned))
        .collect()
}

#[tokio::test]
async fn each_view_draws_its_screen_from_that_screens_own_sources() {
    let url = names().await;
    let server = start().await;
    server.sign_up().await;
    // Both screens name their source `quote`, each for its own answer.
    let left = screen(&server, "Left", quoting(&url, "left")).await;
    let right = screen(&server, "Right", quoting(&url, "right")).await;
    let both = screen(&server, "Both", mashup("1Lx1R", &[Some(left), Some(right)])).await;

    let (status, body) = preview(
        &server,
        json!({ "document": mashup("1Lx1R", &[Some(left), Some(right)]) }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["problems"], json!([]));
    assert!(body["image"].is_string(), "{body}");

    let (_, list) = server.call("GET", "/manage/screens", None).await;
    let shows = |id: i64| {
        list["screens"]
            .as_array()
            .unwrap()
            .iter()
            .find(|screen| screen["id"] == id)
            .unwrap()
            .get("shows")
            .cloned()
    };
    assert_eq!(shows(both), Some(json!([left, right])));
    assert_eq!(shows(left), None);

    // A device shows it as any screen.
    let (device, key) = server.claim(&mac(1)).await;
    let id = device["id"].as_i64().unwrap();
    let (status, body) = server
        .call(
            "PATCH",
            &format!("/manage/devices/{id}"),
            Some(json!({ "shows": { "screenId": both } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    server.display(&key, &READINGS).await;
    let (_, device) = server
        .call("GET", &format!("/manage/devices/{id}"), None)
        .await;
    assert_eq!(device["device"]["showing"]["screenId"], both, "{device}");
}

#[tokio::test]
async fn a_problem_in_a_view_names_its_screen_and_points_at_the_view() {
    let url = names().await;
    let server = start().await;
    server.sign_up().await;
    let fine = screen(&server, "Fine", quoting(&url, "fine")).await;
    let down = screen(&server, "Down", quoting(&url, "down")).await;
    let (status, body) = preview(
        &server,
        json!({ "document": mashup("1Tx1B", &[Some(fine), Some(down)]) }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        paths(&body).iter().all(|path| path == "/mashup/views/1"),
        "{body}"
    );
    let messages: Vec<&str> = body["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| problem["message"].as_str().unwrap())
        .collect();
    assert!(
        messages
            .iter()
            .any(|message| message.starts_with("Down: Data source `quote`")),
        "{messages:?}"
    );
    assert_eq!(
        body["sources"],
        json!({}),
        "a mashup reports no sources of its own"
    );
    assert!(body["image"].is_string(), "the rest is still drawn");
}

#[tokio::test]
async fn a_screen_draws_in_a_view_what_it_has_for_that_size() {
    let server = start().await;
    server.sign_up().await;
    // A problem marks which member was drawn.
    let document = json!({
        "content": { "label": { "text": "{{ 1 + }}" } },
        "halfVertical": { "label": { "text": "{{ 2 + }}" } }
    });
    let drawn = |size: &str| json!({ "document": document, "size": size });
    let (status, body) = preview(&server, drawn("halfVertical")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(paths(&body), ["/halfVertical/label/text"]);
    // Without content for a quadrant, a quadrant draws the content.
    let (_, body) = preview(&server, drawn("quadrant")).await;
    assert_eq!(paths(&body), ["/content/label/text"]);
    let (_, body) = preview(&server, drawn("full")).await;
    assert_eq!(paths(&body), ["/content/label/text"]);
    assert!(body["image"].is_string(), "{body}");

    let (status, _) = preview(
        &server,
        json!({ "document": mashup("2x2", &[None, None, None, None]), "size": "quadrant" }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_mashup_shows_only_the_accounts_screens_that_are_not_mashups() {
    let url = names().await;
    let server = start().await;
    server.sign_up().await;
    let left = screen(&server, "Left", quoting(&url, "left")).await;
    let both = screen(&server, "Both", mashup("1Lx1R", &[Some(left), None])).await;
    let eve = server.second_account().await;
    let hers = screen(&eve, "Hers", quoting(&url, "hers")).await;

    let refused = [
        (
            "a view of a mashup",
            mashup("1Lx1R", &[Some(left), Some(both)]),
        ),
        (
            "another account's screen",
            mashup("1Lx1R", &[Some(left), Some(hers)]),
        ),
        (
            "more views than the layout",
            mashup("1Lx1R", &[Some(left), None, None]),
        ),
        ("a mashup with content", {
            let mut document = mashup("1Lx1R", &[Some(left), None]);
            document["content"] = json!({ "title": { "text": "Mine" } });
            document
        }),
        (
            "a screen without content",
            json!({ "titleBar": { "title": "Empty" } }),
        ),
    ];
    for (case, document) in refused {
        let (status, body) = create(&server, "Refused", document).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{case}: {body}");
    }
    // A screen made a mashup cannot show itself, and the preview refuses what
    // saving would. No mashup shows this one, so only that rule refuses it.
    let alone = screen(&server, "Alone", quoting(&url, "alone")).await;
    let itself = mashup("1Lx1R", &[Some(alone), None]);
    let (status, body) = server
        .call(
            "PUT",
            &format!("/manage/screens/{alone}"),
            Some(json!({ "name": "Alone", "document": itself })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "itself: {body}");
    let (status, body) = preview(&server, json!({ "document": itself, "screenId": alone })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "itself, previewed: {body}");
    // A screen that does not exist is not found, whatever its document says.
    let (status, body) = server
        .call(
            "PUT",
            "/manage/screens/999",
            Some(json!({ "name": "Gone", "document": mashup("1Lx1R", &[Some(999), None]) })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}

#[tokio::test]
async fn a_screen_a_mashup_shows_cannot_become_a_mashup() {
    let url = names().await;
    let server = start().await;
    server.sign_up().await;
    let left = screen(&server, "Left", quoting(&url, "left")).await;
    let right = screen(&server, "Right", quoting(&url, "right")).await;
    screen(&server, "Both", mashup("1Lx1R", &[Some(left), None])).await;
    let (status, body) = server
        .call(
            "PUT",
            &format!("/manage/screens/{left}"),
            Some(json!({ "name": "Left", "document": mashup("1Lx1R", &[Some(right), None]) })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .starts_with("Both shows this screen"),
        "{body}"
    );
}

#[tokio::test]
async fn an_image_that_fails_in_a_view_names_its_screen_and_points_at_the_view() {
    let url = names().await;
    let server = start().await;
    server.sign_up().await;
    let picture = json!({ "content": { "image": { "url": format!("{url}/down") } } });
    let picture = screen(&server, "Picture", picture).await;
    let (status, body) = preview(
        &server,
        json!({ "document": mashup("1Lx1R", &[Some(picture), None]) }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(paths(&body), ["/mashup/views/0"], "{body}");
    assert!(
        body["problems"][0]["message"]
            .as_str()
            .unwrap()
            .starts_with("Picture: Image "),
        "{body}"
    );
}

#[tokio::test]
async fn deleting_a_screen_empties_the_views_that_showed_it() {
    let url = names().await;
    let server = start().await;
    server.sign_up().await;
    let left = screen(&server, "Left", quoting(&url, "left")).await;
    let right = screen(&server, "Right", quoting(&url, "right")).await;
    let all = screen(
        &server,
        "All",
        mashup("2x2", &[Some(left), Some(right), Some(left), None]),
    )
    .await;
    let (status, _) = server
        .call("DELETE", &format!("/manage/screens/{left}"), None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, body) = server
        .call("GET", &format!("/manage/screens/{all}"), None)
        .await;
    assert_eq!(
        body["screen"]["document"]["mashup"]["views"],
        json!([{}, { "screen": right }, {}, {}])
    );
    let (status, body) = preview(&server, json!({ "document": body["screen"]["document"] })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["problems"], json!([]));
}

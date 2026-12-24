//! Device state over MQTT as Home Assistant reads it: discovery payloads, the
//! readings each check-in brings, availability, the firmware update entity and
//! its install command, against a Mosquitto broker of the test's own.

use std::sync::Arc;

use crate::common::{
    Broker, Observer, READINGS, Readings, Server, app_image, flash_image, mac, start_with,
};
use afterimage_server::keys::OsEntropy;
use reqwest::StatusCode;
use serde_json::{Value, json};

const CONFIG: &str = "homeassistant/device/afterimage_41b41039a101/config";
const STATE: &str = "afterimage/41b41039a101/state";
const FIRMWARE: &str = "afterimage/41b41039a101/firmware";
const IMAGE: &str = "afterimage/41b41039a101/image";
const BUTTON: &str = "afterimage/41b41039a101/button";
const DEVICE: &str = "afterimage/41b41039a101";

async fn start(broker: &Broker) -> Server {
    let url = broker.url();
    start_with(
        Arc::new(OsEntropy),
        &[
            "--mqtt-url",
            &url,
            "--public-url",
            "https://afterimage.example",
        ],
    )
    .await
}

/// Skips the five seconds the server waits before it connects to a lost broker
/// again.
async fn skip_the_reconnect_wait() {
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(5)).await;
    tokio::time::resume();
}

#[tokio::test]
async fn a_claimed_device_is_a_home_assistant_device() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    let (device, key) = server.claim(&mac(1)).await;
    let id = device["id"].as_i64().unwrap();

    assert_eq!(observer.wait("afterimage/status", |_| true).await, "online");
    let config = observer.wait(CONFIG, |_| true).await;
    assert_eq!(
        config["device"],
        json!({
            "identifiers": ["afterimage_41b41039a101"],
            "connections": [["mac", "41:b4:10:39:a1:01"]],
            "name": device["name"],
            "model": "og",
            "sw_version": "1.8.18",
            "configuration_url": format!("https://afterimage.example/devices/{id}"),
        })
    );
    assert_eq!(config["availability_topic"], "afterimage/status");
    let components = config["components"].as_object().unwrap();
    assert_eq!(
        components.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "asleep", "battery", "button", "firmware", "held", "image", "overdue", "refresh",
            "screen", "seen_at", "showing", "signal", "voltage", "wakes_at"
        ]
    );
    assert_eq!(components["battery"]["state_topic"], STATE);
    assert_eq!(components["battery"]["device_class"], "battery");
    assert_eq!(
        components["battery"]["unique_id"],
        "afterimage_41b41039a101_battery"
    );
    assert_eq!(components["firmware"]["platform"], "update");
    assert_eq!(components["firmware"]["state_topic"], FIRMWARE);
    assert_eq!(
        components["firmware"]["command_topic"],
        "afterimage/41b41039a101/firmware/install"
    );

    // The claim's check-in reported 69.4% at 4.12 V and -61 dBm.
    let state = observer.wait(STATE, |_| true).await;
    assert_eq!(state["battery"], 69.0);
    assert_eq!(state["voltage"], 4.12);
    assert_eq!(state["signal"], -61);
    assert_eq!(state["seen_at"], "2027-01-15T08:00:00Z");
    assert_eq!(state["screen"], "Nothing yet");
    // TRMNL names no board og, so there is no newest release, and Home
    // Assistant's update entity refuses a null version.
    let firmware = observer.wait(FIRMWARE, |_| true).await;
    assert_eq!(
        firmware,
        json!({ "installed_version": "1.8.18", "in_progress": false, "title": "TRMNL firmware" })
    );

    server.clock.advance(900);
    let weaker = Readings {
        voltage: "3.9",
        percent: "",
        rssi: "-75",
    };
    server.display(&key, &weaker).await;
    let state = observer.wait(STATE, |state| state["signal"] == -75).await;
    assert_eq!(state["battery"], 75.0, "estimated from 3.9 V");
    assert_eq!(state["seen_at"], "2027-01-15T08:15:00Z");
    assert_eq!(state["screen"], "Afterimage's own screen");

    let (status, _) = server
        .call(
            "PUT",
            &format!("/manage/devices/{id}/sleep"),
            Some(json!({ "sleep": { "windows": [{ "from": "08:00", "until": "09:00" }] } })),
        )
        .await;
    assert_eq!(status, reqwest::StatusCode::OK);
    server.display(&key, &weaker).await;
    let state = observer
        .wait(STATE, |state| state["screen"] == "Asleep")
        .await;
    assert_eq!(state["screen"], "Asleep");
}

#[tokio::test]
async fn home_assistant_starting_again_gets_every_device_again() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    server.claim(&mac(1)).await;
    observer.wait(CONFIG, |_| true).await;
    observer.publish(CONFIG, "", true).await;
    observer.wait_gone(CONFIG).await;
    observer
        .publish("homeassistant/status", "online", false)
        .await;
    observer.wait(CONFIG, |_| true).await;
}

#[tokio::test]
async fn a_removed_device_leaves_home_assistant() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    let (device, _) = server.claim(&mac(1)).await;
    observer.wait(CONFIG, |_| true).await;
    observer.wait(STATE, |_| true).await;
    let (status, _) = server
        .call("DELETE", &format!("/manage/devices/{}", device["id"]), None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    observer.wait_gone(CONFIG).await;
    observer.wait_gone(STATE).await;
    observer.wait_gone(FIRMWARE).await;
}

/// Home Assistant's update entity installs by publishing `install`, which asks
/// the device for its board's newest release as the web UI does.
#[tokio::test]
async fn home_assistant_installs_firmware_through_the_update_entity() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    let app = app_image(b"firmware 1.8.18");
    let url = server.trmnl.publish("og-1.8.18.bin", flash_image(&app));
    server.trmnl.set_list(Some(json!({ "data": { "models": [
        { "keyname": "trmnl", "chipFamily": "ESP32-C3", "label": "TRMNL OG (native)",
          "versions": [{ "version": "FW1.8.18", "url": url }] }
    ] } })));
    server.sign_up().await;
    let (device, key) = server.claim(&mac(1)).await;
    let id = device["id"].as_i64().unwrap();
    let (status, body) = server
        .call(
            "PATCH",
            &format!("/manage/devices/{id}"),
            Some(json!({ "firmwareBoard": "trmnl" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    server.display_as(&key, &READINGS, "1.8.17", "og").await;
    let firmware = observer
        .wait(FIRMWARE, |firmware| {
            firmware["installed_version"] == "1.8.17"
        })
        .await;
    assert_eq!(firmware["latest_version"], "1.8.18");

    observer
        .publish("afterimage/41b41039a101/firmware/install", "install", false)
        .await;
    let firmware = observer
        .wait(FIRMWARE, |firmware| firmware["in_progress"] == true)
        .await;
    assert_eq!(firmware["installed_version"], "1.8.17");
    let (_, body) = server
        .call("GET", &format!("/manage/devices/{id}"), None)
        .await;
    assert_eq!(body["device"]["firmware"]["update"]["state"], "requested");
    let answer = server.display_as(&key, &READINGS, "1.8.17", "og").await;
    assert_eq!(answer["update_firmware"], true);

    server.display_as(&key, &READINGS, "1.8.18", "og").await;
    let firmware: Value = observer
        .wait(FIRMWARE, |firmware| firmware["in_progress"] == false)
        .await;
    assert_eq!(firmware["installed_version"], "1.8.18");
}

/// Home Assistant drops a discovery payload with a null where it reads a string,
/// and an update state with a null version.
fn assert_no_nulls(value: &Value, at: &str) {
    match value {
        Value::Null => panic!("null at {at}"),
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                assert_no_nulls(item, &format!("{at}/{index}"));
            }
        }
        Value::Object(fields) => {
            for (name, field) in fields {
                assert_no_nulls(field, &format!("{at}/{name}"));
            }
        }
        _ => {}
    }
}

/// A device whose firmware has not reported its version or model yet.
#[tokio::test]
async fn unknown_facts_are_left_out_rather_than_null() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    let setup = server.setup_as(&mac(1), "").await;
    let key = setup["api_key"].as_str().unwrap();
    let code = setup["friendly_id"].as_str().unwrap();
    server
        .http
        .get(format!("{}/api/display", server.url))
        .header("Access-Token", key)
        .send()
        .await
        .unwrap();
    let (status, _) = server
        .call("POST", "/manage/devices", Some(json!({ "code": code })))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let config = observer.wait(CONFIG, |_| true).await;
    assert_no_nulls(&config, "config");
    assert!(config["device"].get("sw_version").is_none());
    assert!(config["device"].get("model").is_none());
    let firmware = observer.wait(FIRMWARE, |_| true).await;
    assert_no_nulls(&firmware, "firmware");
}

/// What a device removed while the server was away left on the broker goes once
/// the server connects.
#[tokio::test]
async fn retained_topics_of_a_gone_device_are_cleared_on_connecting() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let ghost_config = "homeassistant/device/afterimage_aabbccddeeff/config";
    let ghost_state = "afterimage/aabbccddeeff/state";
    observer
        .publish(ghost_config, r#"{"device":{}}"#, true)
        .await;
    observer
        .publish(ghost_state, r#"{"battery":50}"#, true)
        .await;
    observer.wait(ghost_state, |_| true).await;
    let server = start(&broker).await;
    server.sign_up().await;
    server.claim(&mac(1)).await;
    observer.wait_gone(ghost_config).await;
    observer.wait_gone(ghost_state).await;
    observer.wait(CONFIG, |_| true).await;
}

/// Publishes a board named like the harness's model, `og`, with one release.
fn publish_og(server: &Server) {
    let url = server
        .trmnl
        .publish("og.bin", flash_image(&app_image(b"firmware")));
    server.trmnl.set_list(Some(json!({ "data": { "models": [
        { "keyname": "og", "chipFamily": "ESP32-C3", "label": "OG",
          "versions": [{ "version": "FW1.8.18", "url": url }] }
    ] } })));
}

/// A retained install would replay at every connection, so it is ignored. It
/// reaches the server from the broker's store when the server subscribes, here to
/// a broker set once the devices are claimed.
#[tokio::test]
async fn a_retained_install_command_is_ignored() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start_with(Arc::new(OsEntropy), &[]).await;
    publish_og(&server);
    server.sign_up().await;
    let (device, _) = server.claim(&mac(1)).await;
    let (other, _) = server.claim(&mac(2)).await;

    let retained = "afterimage/41b41039a101/firmware/install";
    observer.publish(retained, "install", true).await;
    observer.wait(retained, |_| true).await;
    let (status, _) = server
        .call(
            "PUT",
            "/manage/server/mqtt",
            Some(json!({ "url": broker.url() })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    // What the server publishes shows it subscribed, so the retained command has
    // reached it. A live command for the other device follows it through the
    // same subscription: once that one is handled, so is the retained one.
    observer.wait(CONFIG, |_| true).await;
    observer
        .publish("afterimage/41b41039a102/firmware/install", "install", false)
        .await;
    let update = |device: &Value| {
        let path = format!("/manage/devices/{}", device["id"]);
        let server = &server;
        async move {
            let (_, body) = server.call("GET", &path, None).await;
            body["device"]["firmware"]["update"].clone()
        }
    };
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
    while update(&other).await.is_null() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the live command was not handled"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(update(&device).await.is_null());
}

#[tokio::test]
async fn a_restarted_broker_gets_every_device_again() {
    let broker = Broker::start().await;
    let port = broker.port;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    server.claim(&mac(1)).await;
    observer.wait(CONFIG, |_| true).await;
    drop(broker);
    let _restarted = Broker::start_on(port).await;
    // The new broker keeps nothing, so a discovery payload the observer reads
    // after it reconnected is one the server published again.
    observer.connected(2).await;
    skip_the_reconnect_wait().await;
    observer.wait(CONFIG, |_| true).await;
    assert_eq!(observer.wait("afterimage/status", |_| true).await, "online");
}

/// A device set up again and claimed by another account leaves a device of the
/// first account on its old registration. The topics and Home Assistant's
/// install follow the device that checked in last; a change to the stale one
/// publishes nothing, and removing it leaves the live one published.
#[tokio::test]
async fn one_mac_in_two_accounts_publishes_the_device_that_checks_in() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    publish_og(&server);
    server.sign_up().await;
    let (stale, _) = server.claim(&mac(1)).await;

    let eve = server.second_account().await;

    server.clock.advance(60);
    let (key, code) = server.register(&mac(1)).await;
    server.display(&key, &READINGS).await;
    let (_, claimed) = eve
        .call(
            "POST",
            "/manage/devices",
            Some(json!({ "code": code, "name": "Eve's display" })),
        )
        .await;
    let live = claimed["device"]["id"].as_i64().unwrap();
    observer
        .wait(CONFIG, |config| config["device"]["name"] == "Eve's display")
        .await;

    let (status, _) = server
        .call(
            "PATCH",
            &format!("/manage/devices/{}", stale["id"]),
            Some(json!({ "name": "Ada's old display" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    observer
        .publish("afterimage/41b41039a101/firmware/install", "install", false)
        .await;
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let (_, eves) = eve
            .call("GET", &format!("/manage/devices/{live}"), None)
            .await;
        if eves["device"]["firmware"]["update"]["state"] == "requested" {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the install never reached Eve's display"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let (_, adas) = server
        .call("GET", &format!("/manage/devices/{}", stale["id"]), None)
        .await;
    assert!(adas["device"]["firmware"]["update"].is_null(), "{adas}");

    let (status, _) = server
        .call("DELETE", &format!("/manage/devices/{}", stale["id"]), None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    observer.settle(CONFIG).await;
    let names: Vec<Value> = observer
        .seen(CONFIG)
        .iter()
        .map(|config| config["device"]["name"].clone())
        .collect();
    assert!(
        !names.contains(&json!("Ada's old display")) && !names.contains(&Value::Null),
        "the stale device took the topics or emptied them: {names:?}"
    );
}

/// rumqttc's own TLS setup panics without a process-wide crypto provider; the
/// server sets up TLS itself and serves while the broker is out of reach.
#[tokio::test]
async fn a_tls_broker_url_starts_the_server() {
    let closed = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let url = format!("mqtts://127.0.0.1:{closed}");
    let server = start_with(Arc::new(OsEntropy), &["--mqtt-url", &url]).await;
    let response = server
        .http
        .get(format!("{}/manage/auth/options", server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn home_assistant_holds_sleep_pins_a_playlist_or_screen_and_sets_the_wake() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    let (claimed, _) = server.claim(&mac(1)).await;
    let id = claimed["id"].as_i64().unwrap();
    let (status, body) = server
        .call(
            "POST",
            "/manage/screens",
            Some(json!({ "name": "Night", "document": { "content": { "title": { "text": "Night" } } } })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let night = body["screen"]["id"].clone();
    let (status, body) = server
        .call(
            "POST",
            "/manage/playlists",
            Some(json!({ "name": "Night", "screens": [night] })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let nights = body["playlist"]["id"].clone();
    let config = observer
        .wait(CONFIG, |config| {
            config["components"]["showing"]["options"]
                == json!(["Schedule", "Night playlist", "Night"])
        })
        .await;
    assert_eq!(
        config["components"]["showing"]["command_topic"],
        format!("{DEVICE}/showing/set")
    );

    observer
        .publish(&format!("{DEVICE}/held/set"), "ON", false)
        .await;
    observer.wait(STATE, |state| state["held"] == true).await;
    assert_eq!(device(&server, id).await["sleepHeld"], true);

    observer
        .publish(&format!("{DEVICE}/showing/set"), "Night", false)
        .await;
    observer
        .wait(STATE, |state| state["showing"] == "Night")
        .await;
    assert_eq!(
        device(&server, id).await["shows"],
        json!({ "screenId": night })
    );
    // An option nothing has changes nothing, and the state goes out again so
    // Home Assistant's select shows what the device does.
    let sent = observer.seen(STATE).len();
    observer
        .publish(&format!("{DEVICE}/showing/set"), "Nowhere", false)
        .await;
    crate::common::until(
        || observer.seen(STATE).len() > sent,
        "the state never went out again",
    )
    .await;
    assert_eq!(observer.seen(STATE).last().unwrap()["showing"], "Night");
    assert_eq!(
        device(&server, id).await["shows"],
        json!({ "screenId": night })
    );
    observer
        .publish(&format!("{DEVICE}/showing/set"), "Night playlist", false)
        .await;
    observer
        .wait(STATE, |state| state["showing"] == "Night playlist")
        .await;
    assert_eq!(
        device(&server, id).await["shows"],
        json!({ "playlistId": nights })
    );
    observer
        .publish(&format!("{DEVICE}/showing/set"), "Schedule", false)
        .await;
    observer
        .wait(STATE, |state| state["showing"] == "Schedule")
        .await;
    assert_eq!(
        device(&server, id).await["shows"],
        json!({ "schedule": {} })
    );

    observer
        .publish(&format!("{DEVICE}/refresh/set"), "30.0", false)
        .await;
    observer.wait(STATE, |state| state["refresh"] == 30).await;
    assert_eq!(device(&server, id).await["refreshMinutes"], 30);
}

/// Serves a PNG of noise, which no PNG encoder compresses, at `/noise.png`.
async fn noise() -> String {
    let (width, height) = (480, 400);
    let mut state: u32 = 0x9e37_79b9;
    let pixels: Vec<u8> = (0..width * height)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state.to_le_bytes()[0]
        })
        .collect();
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, width, height);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
    }
    let app = axum::Router::new().route(
        "/noise.png",
        axum::routing::get(move || {
            let png = png.clone();
            async move { ([("content-type", "image/png")], png) }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/noise.png", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    url
}

#[tokio::test]
async fn an_image_past_the_mqtt_clients_default_packet_size_is_published() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    let (device, key) = server.claim(&mac(1)).await;
    let url = noise().await;
    let (status, body) = server
        .call(
            "POST",
            "/manage/screens",
            Some(
                json!({ "name": "Noise", "document": { "content": { "image": { "url": url } } } }),
            ),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let screen = body["screen"]["id"].as_i64().unwrap();
    let id = device["id"].as_i64().unwrap();
    let (status, body) = server
        .call(
            "PATCH",
            &format!("/manage/devices/{id}"),
            Some(json!({ "shows": { "screenId": screen } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    server.display(&key, &READINGS).await;
    // rumqttc's default outgoing limit is 10 KiB; the dithered noise is far
    // past it.
    observer
        .wait(IMAGE, |image| {
            image
                .as_str()
                .is_some_and(|png| png.contains("PNG") && png.len() > 20 * 1024)
        })
        .await;
}

#[tokio::test]
async fn a_press_on_the_button_is_an_event_and_the_image_is_published() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    let (_, key) = server.claim(&mac(1)).await;
    server.display(&key, &READINGS).await;
    let image = observer
        .wait(IMAGE, |image| {
            image.as_str().is_some_and(|png| png.contains("PNG"))
        })
        .await;
    assert!(
        image
            .as_str()
            .is_some_and(|png| png.starts_with('\u{fffd}'))
    );
    assert!(
        observer.payloads(BUTTON).is_empty(),
        "a wake by the timer is not a press"
    );

    server.press(&key).await;
    let event = observer.wait(BUTTON, |_| true).await;
    assert_eq!(event, json!({ "event_type": "press" }));
}

#[tokio::test]
async fn a_device_quiet_past_its_wake_is_not_seen_lately() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    server.sign_up().await;
    let (_, key) = server.claim(&mac(1)).await;
    server.display(&key, &READINGS).await;
    let state = observer
        .wait(STATE, |state| state["wakes_at"] == "2027-01-15T08:15:00Z")
        .await;
    assert_eq!(state["overdue"], false);

    // Its wake at 08:15, one fifteen-minute interval and ten minutes more.
    server.clock.advance((15 + 15 + 10) * 60 + 1);
    // Home Assistant announcing itself has every device published again now.
    observer
        .publish("homeassistant/status", "online", false)
        .await;
    observer.wait(STATE, |state| state["overdue"] == true).await;
}

async fn device(server: &Server, id: i64) -> Value {
    server
        .call("GET", &format!("/manage/devices/{id}"), None)
        .await
        .1["device"]
        .clone()
}

/// A command left retained on the broker reaches the server again whenever it
/// subscribes; it changes nothing, as it was not sent now.
#[tokio::test]
async fn a_retained_command_changes_nothing() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let offline = crate::common::start().await;
    offline.sign_up().await;
    let (claimed, _) = offline.claim(&mac(1)).await;
    let id = claimed["id"].as_i64().unwrap();
    observer
        .publish(&format!("{DEVICE}/held/set"), "ON", true)
        .await;

    let url = broker.url();
    let _server = offline
        .again(&[
            "--mqtt-url",
            &url,
            "--public-url",
            "https://afterimage.example",
        ])
        .await;
    observer.wait(STATE, |_| true).await;
    // Commands are taken in the order they arrive, so once a later one is
    // applied, the retained one has been passed over.
    observer
        .publish(&format!("{DEVICE}/refresh/set"), "20", false)
        .await;
    observer.wait(STATE, |state| state["refresh"] == 20).await;
    assert_eq!(device(&offline, id).await["sleepHeld"], false);
}

#[tokio::test]
async fn the_image_topic_follows_the_device_that_holds_the_mac() {
    let broker = Broker::start().await;
    let observer = Observer::start(&broker);
    let server = start(&broker).await;
    publish_og(&server);
    server.sign_up().await;
    let (adas, ada_key) = server.claim(&mac(1)).await;
    server.display(&ada_key, &READINGS).await;
    let ada_image = server
        .http
        .get(format!(
            "{}/manage/devices/{}/image",
            server.url, adas["id"]
        ))
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap();
    let as_published = |bytes: &[u8]| Value::String(String::from_utf8_lossy(bytes).into_owned());
    observer
        .wait(IMAGE, |image| *image == as_published(&ada_image))
        .await;

    let eve = server.second_account().await;
    server.clock.advance(60);
    let (key, code) = server.register(&mac(1)).await;
    server.display(&key, &READINGS).await;
    let (_, claimed) = eve
        .call(
            "POST",
            "/manage/devices",
            Some(json!({ "code": code, "name": "Eve's display" })),
        )
        .await;
    // Claimed, Eve's display has drawn nothing yet, and shows none of Ada's.
    observer.wait_gone(IMAGE).await;
    server.display(&key, &READINGS).await;
    observer
        .wait(IMAGE, |image| {
            image.as_str().is_some_and(|png| png.contains("PNG"))
                && *image != as_published(&ada_image)
        })
        .await;

    let (status, _) = eve
        .call(
            "DELETE",
            &format!("/manage/devices/{}", claimed["device"]["id"]),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    observer
        .wait(IMAGE, |image| *image == as_published(&ada_image))
        .await;
}

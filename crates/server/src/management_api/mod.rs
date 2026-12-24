//! The generated management API, served over the stores.
//!
//! Every operation needs a credential, which eyelet's layer judges before the
//! generated service sees the request: a personal access token from
//! `Authorization: Bearer`, or else the session cookie. It refuses a read-only
//! token any request but a read. Handlers read the account from [`Caller`].

mod deployment;
mod devices;
mod firmware;
mod mqtt;
mod playlists;
mod screens;
mod wire;

use std::convert::Infallible;
use std::sync::Arc;

use afterimage_management_api::server::body::{BoxBody, boxed};
use afterimage_management_api::server::{AddExtensionLayer, Extension};
use afterimage_management_api::{Management, ManagementConfig, error};
use eyelet_auth::Auth;
use http::{HeaderName, HeaderValue, Request, Response, StatusCode};
use http_body_util::Full;
use tower::{Layer, Service, ServiceExt};

use crate::clock::Clock;
use crate::devices::Devices;
use crate::drawing::Drawing;
use crate::firmware::Firmware;
use crate::images::Images;
use crate::playlists::Playlists;
use crate::screens::Screens;
use crate::telemetry::{self, Saved, Telemetry};

/// What the handlers act on.
pub struct State {
    pub devices: Devices,
    pub screens: Screens,
    pub playlists: Playlists,
    /// The IANA name of the time zone of schedules and dates on screens.
    pub time_zone: String,
    /// Names of the secrets data sources may read; the values stay with the renderer.
    pub secret_names: Vec<String>,
    pub drawing: Arc<Drawing>,
    pub images: Arc<Images>,
    pub firmware: Arc<Firmware>,
    /// Told of every change to a device, for MQTT, and of the broker's settings.
    pub telemetry: Telemetry,
    /// The broker the deployment sets, which the web UI cannot change.
    pub deployment_broker: Option<telemetry::Settings>,
    /// The broker the administrator saved, used where the deployment sets none.
    pub saved_broker: Saved,
    /// Held while the broker's settings change, so changes take turns.
    pub broker_change: tokio::sync::Mutex<()>,
    /// The web UI's address, for each MQTT device's link back to its page.
    pub public_url: Option<String>,
    pub clock: Arc<dyn Clock>,
}

/// The management API as a service, for those `auth` lets in. Requests carry the
/// smithy runtime's boxed body.
///
/// # Panics
///
/// When an operation of the generated API has no handler here, which every test
/// that builds the service catches.
#[must_use]
pub fn service(
    auth: &Auth,
    state: Arc<State>,
) -> impl Service<
    Request<BoxBody>,
    Response = Response<BoxBody>,
    Error = Infallible,
    Future: Send + 'static,
> + Clone
+ Send
+ 'static {
    let config = ManagementConfig::builder()
        .layer(AddExtensionLayer::new(state))
        .build();
    let management = Management::builder(config)
        .list_display_models(devices::list_display_models)
        .list_devices(devices::list_devices)
        .claim_device(devices::claim_device)
        .get_device(devices::get_device)
        .update_device(devices::update_device)
        .set_schedule(devices::set_schedule)
        .set_sleep(devices::set_sleep)
        .delete_device(devices::delete_device)
        .get_device_image(devices::get_device_image)
        .list_firmware_boards(firmware::list_firmware_boards)
        .install_firmware(firmware::install_firmware)
        .cancel_firmware_update(firmware::cancel_firmware_update)
        .list_screens(screens::list_screens)
        .create_screen(screens::create_screen)
        .get_screen(screens::get_screen)
        .update_screen(screens::update_screen)
        .delete_screen(screens::delete_screen)
        .preview_screen(screens::preview_screen)
        .list_playlists(playlists::list_playlists)
        .create_playlist(playlists::create_playlist)
        .get_playlist(playlists::get_playlist)
        .update_playlist(playlists::update_playlist)
        .delete_playlist(playlists::delete_playlist)
        .get_server(deployment::get_server)
        .get_mqtt_settings(mqtt::get_mqtt_settings)
        .update_mqtt_settings(mqtt::update_mqtt_settings)
        .build()
        .expect("every management API operation has a handler");
    auth.layer(|refusal| boxed(Full::new(refusal)))
        .layer(management)
        .map_response(named)
}

/// Names the model's error in a refusal that came before the generated service,
/// as restJson1 does, so that the generated clients read it as one.
fn named(mut response: Response<BoxBody>) -> Response<BoxBody> {
    const ERROR_TYPE: HeaderName = HeaderName::from_static("x-amzn-errortype");
    let name = match response.status() {
        StatusCode::UNAUTHORIZED => "Unauthenticated",
        StatusCode::FORBIDDEN => "Forbidden",
        StatusCode::INTERNAL_SERVER_ERROR => "InternalFailure",
        _ => return response,
    };
    response
        .headers_mut()
        .entry(ERROR_TYPE)
        .or_insert(HeaderValue::from_static(name));
    response
}

/// Who sent the request, which the layer in front of the service puts on it.
type Caller = Extension<eyelet_auth::Caller>;

/// The model's validation error, for a request that is well formed but names
/// something the server cannot use.
fn invalid(message: String) -> error::ValidationException {
    error::ValidationException {
        message,
        field_list: None,
    }
}

/// Logs a failure and answers it as the model's `InternalFailure`.
fn internal(error: &dyn std::fmt::Display) -> error::InternalFailure {
    tracing::error!(%error, "management API request failed");
    error::InternalFailure {
        message: "The server could not complete the request.".to_owned(),
    }
}

/// The handlers' shared state.
type Shared = Extension<Arc<State>>;

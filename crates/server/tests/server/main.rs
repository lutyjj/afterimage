//! The assembled server, driven as its clients drive it. The tests are one program,
//! because every program links the renderer again.

mod broker_settings;
mod common;
mod device_api;
mod firmware;
mod management_api;
mod mashups;
mod mcp;
mod showing;
mod sign_in;
mod telemetry;
mod web_ui;

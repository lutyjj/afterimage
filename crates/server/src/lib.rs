//! The Afterimage server: TRMNL's device API and the management API over SQLite.
//!
//! [`app::build`] assembles it. [`registrations`] owns setups, keys and check-ins;
//! [`devices`], [`screens`] and [`playlists`] own what accounts hold;
//! [`schedule`] says which playlist a device's schedule calls for and when it
//! wakes, [`showing`] decides what a claimed device shows, [`drawing`] draws it
//! and [`images`] keeps it; [`device_api`] and [`management_api`] adapt the
//! generated services to them. Accounts, sessions and access tokens are eyelet's,
//! in the same database.

pub mod app;
pub mod clock;
pub mod config;
pub mod content;
pub mod database;
pub mod device_api;
pub mod devices;
pub mod drawing;
pub mod firmware;
pub mod images;
pub mod keys;
pub mod management_api;
pub mod outbound;
pub mod playlists;
pub mod proxy;
pub mod registrations;
pub mod schedule;
pub mod screens;
pub mod secrets;
pub mod showing;
pub mod telemetry;
pub mod time_zone;

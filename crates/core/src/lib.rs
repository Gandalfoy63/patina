//! Types shared by the Patina launcher and Patina Depot.
//!
//! Anything that crosses the launcher and Depot boundary is defined here once,
//! so both sides serialize the same shape. See `docs/provider-api.md`.
//! TypeScript types are generated with `cargo test -p patina-core`.

pub mod acquisition;
pub mod api;
pub mod challenges;
pub mod chat;
pub mod chunks;
pub mod compat;
pub mod controller;
pub mod dates;
pub mod depot_settings;
pub mod discord;
pub mod display;
pub mod emulator_data;
pub mod events;
pub mod feed;
pub mod game;
pub mod lan;
pub mod manifest;
pub mod metadata;
pub mod modpacks;
pub mod multiplayer;
pub mod netplay;
pub mod performance;
pub mod platform;
pub mod ports;
pub mod prices;
pub mod progress;
pub mod progression;
pub mod recap;
pub mod remote;
pub mod requests;
pub mod save_states;
pub mod saves;
pub mod scans;
pub mod screenshots;
pub mod social;
pub mod soundtrack;
pub mod sources;
pub mod system;

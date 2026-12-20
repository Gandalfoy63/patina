//! Types shared by the Patina launcher and Patina Depot.
//!
//! Anything that crosses the launcher and Depot boundary is defined here once,
//! so both sides serialize the same shape. See `docs/provider-api.md`.

pub mod api;

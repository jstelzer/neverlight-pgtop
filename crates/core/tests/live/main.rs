//! The guarantees neverlight-pgtop makes to the server it watches, checked against a
//! real one: `just test-live 17` (or 18) starts a throwaway Postgres with
//! TLS and runs these. Plain `cargo test` skips them.
//!
//! The SQL here is the tests', aimed at the server to set up a condition or
//! see what it allows; neverlight-pgtop's own queries live in queries/*.sql.

mod activity;
mod common;
mod credentials;
mod flaky;
mod health;
mod hunt;
mod hunt_advice;
mod hunt_schema;
mod hunt_security;
mod pooler;
mod queries;
mod reconnect;
mod saturation;
mod scheduler;
mod session;
mod sizes;
mod upkeep;

//! Operations kit for Craft applications: permissions, grants, principals, authorization,
//! revision-carrying handles, jobs, and transactional outbox dispatch.
//!
//! Pure data and policy logic: no file system, no network, no system clock, no threads.
//! Compiles cleanly for `wasm32-unknown-unknown`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod auth;
pub mod descriptor;
pub mod error;
pub mod grant;
pub mod handle;
pub mod id;
pub mod invocation;
pub mod permission;
pub mod principal;

//! Rust Sorting Hat: a pure scoring domain plus a thin web layer.
#![forbid(unsafe_code)]
// NFR-Q2: requests must never panic, so `just lint` and CI refuse these outside tests.
#![cfg_attr(
    not(test),
    warn(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable
    )
)]

pub mod config;
pub mod domain;
pub mod healthcheck;
pub mod web;

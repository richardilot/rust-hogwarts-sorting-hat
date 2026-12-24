//! Static pages: landing, about, health check, 404.

use axum::response::IntoResponse;

use crate::web::{
    error::AppError,
    templates::{AboutPage, IndexPage},
};

/// FR-01
pub async fn index() -> impl IntoResponse {
    IndexPage
}

pub async fn about() -> impl IntoResponse {
    AboutPage
}

/// FR-18
pub async fn healthz() -> &'static str {
    "ok"
}

pub async fn not_found() -> AppError {
    AppError::NotFound
}

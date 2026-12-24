//! Static pages: landing, health check, 404.

use axum::response::IntoResponse;

use crate::web::{error::AppError, templates::IndexPage};

pub async fn index() -> impl IntoResponse {
    IndexPage
}

/// FR-18
pub async fn healthz() -> &'static str {
    "ok"
}

pub async fn not_found() -> AppError {
    AppError::NotFound
}

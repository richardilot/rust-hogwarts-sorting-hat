//! Static pages: landing, about, health check, 404.

use axum::response::IntoResponse;

use crate::web::{
    edition::Edition,
    error::AppError,
    templates::{AboutPage, IndexPage},
};

/// FR-01
pub async fn index(ed: &'static Edition) -> impl IntoResponse {
    IndexPage { ed, here: "/" }
}

/// FR-12
pub async fn about(ed: &'static Edition) -> impl IntoResponse {
    AboutPage::new(ed)
}

/// FR-18
pub async fn healthz() -> &'static str {
    "ok"
}

pub async fn not_found() -> AppError {
    AppError::NotFound
}

pub async fn method_not_allowed() -> AppError {
    AppError::MethodNotAllowed
}

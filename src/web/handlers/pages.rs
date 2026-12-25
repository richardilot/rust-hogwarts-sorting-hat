//! Static pages: landing, about, health check, 404.

use axum::{extract::State, response::IntoResponse};

use crate::{
    domain::Domain,
    web::{
        error::AppError,
        templates::{AboutPage, IndexPage},
    },
};

/// FR-01
pub async fn index() -> impl IntoResponse {
    IndexPage
}

/// FR-12
pub async fn about(State(domain): State<&'static Domain>) -> impl IntoResponse {
    AboutPage::new(domain)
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

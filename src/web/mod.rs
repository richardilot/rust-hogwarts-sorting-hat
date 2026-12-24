//! The web layer: routes, middleware and templates around the pure domain.

pub mod assets;
pub mod error;
pub mod handlers;
pub mod security;
pub mod templates;

use axum::{
    Router,
    extract::{DefaultBodyLimit, MatchedPath, Request},
    routing::get,
};
use tower_http::{
    compression::CompressionLayer,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use handlers::pages;

/// NFR-S3: no form in this app comes close to 4 KB.
const MAX_BODY_BYTES: usize = 4096;

/// The complete application. Layers added last run first (03 §5).
pub fn router() -> Router {
    let router = Router::new()
        .route("/", get(pages::index))
        .route("/healthz", get(pages::healthz))
        .route("/static/{*path}", get(assets::serve))
        .fallback(pages::not_found)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES));

    security::with_headers(router)
        .layer(CompressionLayer::new())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(request_span)
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
}

/// FR-27, NFR-S1: log the route pattern, never the real URI. Query strings could carry a birth
/// date, and `/r/{code}` contains every answer.
fn request_span(request: &Request) -> tracing::Span {
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map_or("(no route)", MatchedPath::as_str);
    tracing::info_span!("request", method = %request.method(), route)
}

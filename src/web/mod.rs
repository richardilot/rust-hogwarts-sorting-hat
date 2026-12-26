//! The web layer: routes, middleware and templates around the pure domain.

pub mod assets;
pub mod error;
pub mod form;
pub mod handlers;
pub mod result_page;
pub mod security;
pub mod share_card;
pub mod svg;
pub mod templates;

use std::time::Duration;

use axum::{
    Router,
    extract::{DefaultBodyLimit, MatchedPath, Request},
    http::StatusCode,
    middleware,
    routing::{get, post},
};
use tower_http::{
    CompressionLevel,
    compression::{
        CompressionLayer, Predicate,
        predicate::{DefaultPredicate, NotForContentType},
    },
    timeout::TimeoutLayer,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::domain::Domain;
use handlers::{pages, quiz, result, start};

/// NFR-S3: no form in this app comes close to 4 KB.
const MAX_BODY_BYTES: usize = 4096;

/// Pages take well under a millisecond, so only a client that stalls while sending gets here.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// The complete application. Layers added last run first (03 §5).
pub fn router(domain: &'static Domain) -> Router {
    assets::prepare();
    let router = Router::new()
        .route("/", get(pages::index))
        .route("/about", get(pages::about))
        .route("/start", get(start::show).post(start::submit))
        .route("/start/version", post(start::choose_version))
        .route("/quiz", get(quiz::enter))
        .route("/quiz/answer", post(quiz::answer))
        .route("/quiz/back", post(quiz::back))
        .route("/r/{code}", get(result::show))
        .route("/healthz", get(pages::healthz))
        .route("/static/{*path}", get(assets::serve))
        .fallback(pages::not_found)
        .method_not_allowed_fallback(pages::method_not_allowed)
        .with_state(domain)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(middleware::map_response(error::theme_bare_errors))
        .layer(middleware::from_fn(security::reject_cross_site_posts))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES));

    // Pictures are left alone by default; fonts are compressed already, too.
    let compressible = DefaultPredicate::new().and(NotForContentType::const_new("font/"));
    security::with_headers(router)
        .layer(
            // The default level needs twice the memory under load and halves the throughput, to save
            // about 7 KB on a first visit. zstd takes as much memory (docs/perf-report.md).
            CompressionLayer::new()
                .no_zstd()
                .quality(CompressionLevel::Fastest)
                .compress_when(compressible),
        )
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

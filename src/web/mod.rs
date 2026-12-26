//! The web layer: routes, middleware and templates around the pure domain.

pub mod assets;
pub mod edition;
pub mod error;
pub mod form;
pub mod handlers;
pub mod result_page;
pub mod security;
pub mod share_card;
pub mod svg;
pub mod templates;
pub mod ui;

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

use crate::domain::Lang;
use edition::{Editions, localised};
use handlers::{pages, quiz, result, start};

/// NFR-S3: no form in this app comes close to 4 KB.
const MAX_BODY_BYTES: usize = 4096;

/// Pages take well under a millisecond, so only a client that stalls while sending gets here.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// The complete application. Layers added last run first (03 §5).
pub fn router(editions: &'static Editions) -> Router {
    assets::prepare();
    let router = Lang::ALL
        .into_iter()
        .fold(Router::new(), |router, lang| router.merge(pages(lang)))
        .route("/healthz", get(pages::healthz))
        .route("/static/{*path}", get(assets::serve))
        .fallback(pages::not_found)
        .method_not_allowed_fallback(pages::method_not_allowed)
        .with_state(editions)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(middleware::from_fn(security::reject_cross_site_posts))
        .layer(middleware::from_fn_with_state(editions, error::render))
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

/// The pages of one language. The address tells the handlers which one (CR-006).
fn pages(lang: Lang) -> Router<&'static Editions> {
    let at = |path| localised(lang, path);
    let router = Router::new()
        .route(&at("/"), get(pages::index))
        .route(&at("/about"), get(pages::about))
        .route(&at("/start"), get(start::show).post(start::submit))
        .route(&at("/start/version"), post(start::choose_version))
        .route(&at("/quiz"), get(quiz::enter))
        .route(&at("/quiz/answer"), post(quiz::answer))
        .route(&at("/quiz/back"), post(quiz::back))
        .route(&at("/quiz/language"), post(quiz::change_language))
        .route(&at("/r/{code}"), get(result::show));
    match edition::prefix(lang) {
        "" => router,
        prefix => router.route(&format!("{prefix}/"), get(pages::index)),
    }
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

//! End-to-end HTTP tests against the real router, without opening a port.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
    response::Response,
};
use http_body_util::BodyExt;
use rust_sorting_hat::web;
use tower::ServiceExt;

async fn send(request: Request<Body>) -> Response {
    web::router().oneshot(request).await.unwrap()
}

async fn get(path: &str) -> Response {
    send(Request::get(path).body(Body::empty()).unwrap()).await
}

async fn text(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn header_of(response: &Response, name: impl header::AsHeaderName) -> &str {
    response.headers().get(name).unwrap().to_str().unwrap()
}

// FR-18
#[tokio::test]
async fn healthz_is_ok() {
    let response = get("/healthz").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(text(response).await, "ok");
}

// NFR-S2
#[tokio::test]
async fn pages_carry_the_security_headers() {
    for path in ["/", "/no-such-page"] {
        let response = get(path).await;
        let csp = header_of(&response, header::CONTENT_SECURITY_POLICY);
        assert!(csp.contains("default-src 'self'"));
        assert!(csp.contains("frame-ancestors 'none'"));
        assert!(!csp.contains("unsafe"));
        assert_eq!(header_of(&response, "x-content-type-options"), "nosniff");
        assert_eq!(header_of(&response, "referrer-policy"), "no-referrer");
        assert!(response.headers().contains_key("permissions-policy"));
        assert_eq!(
            header_of(&response, "cross-origin-opener-policy"),
            "same-origin"
        );
    }
}

#[tokio::test]
async fn unknown_paths_get_a_friendly_404() {
    let response = get("/no-such-page").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(text(response).await.contains("corridor"));
}

#[tokio::test]
async fn hashed_assets_are_immutable_and_revalidate_with_an_etag() {
    let html = text(get("/").await).await;
    let start = html.find("/static/css/app.css?v=").unwrap();
    let url = html[start..].split('"').next().unwrap();

    let response = get(url).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(header_of(&response, header::CONTENT_TYPE).starts_with("text/css"));
    assert!(header_of(&response, header::CACHE_CONTROL).contains("immutable"));
    let etag = header_of(&response, header::ETAG).to_owned();

    let again = Request::get(url)
        .header(header::IF_NONE_MATCH, etag)
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(again).await.status(), StatusCode::NOT_MODIFIED);
}

#[tokio::test]
async fn an_asset_url_without_the_current_hash_is_not_immutable() {
    for path in ["/static/css/app.css", "/static/css/app.css?v=old"] {
        let response = get(path).await;
        assert_eq!(
            header_of(&response, header::CACHE_CONTROL),
            "public, no-cache"
        );
    }
    let missing = get("/static/css/nope.css").await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

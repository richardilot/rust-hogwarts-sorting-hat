//! Security headers (NFR-S2) and the same-origin guard for POST requests (NFR-S4).

use axum::{
    Router,
    extract::Request,
    http::{
        HeaderMap, HeaderName, HeaderValue, Method, Uri,
        header::{CONTENT_SECURITY_POLICY, HOST, ORIGIN, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS},
    },
    middleware::Next,
    response::Response,
};
use tower_http::set_header::SetResponseHeaderLayer;

use super::error::AppError;

const HEADERS: [(HeaderName, &str); 5] = [
    (
        CONTENT_SECURITY_POLICY,
        "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; \
         frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
    ),
    (X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (REFERRER_POLICY, "same-origin"),
    (
        HeaderName::from_static("permissions-policy"),
        "camera=(), microphone=(), geolocation=()",
    ),
    (
        HeaderName::from_static("cross-origin-opener-policy"),
        "same-origin",
    ),
];

/// Adds every security header to every response, including errors and static files.
pub fn with_headers(router: Router) -> Router {
    HEADERS.into_iter().fold(router, |router, (name, value)| {
        router.layer(SetResponseHeaderLayer::overriding(
            name,
            HeaderValue::from_static(value),
        ))
    })
}

/// Middleware: refuses POST requests that another site's page caused.
pub async fn reject_cross_site_posts(request: Request, next: Next) -> Result<Response, AppError> {
    if request.method() == Method::POST && !is_same_origin(request.headers(), request.uri()) {
        return Err(AppError::Forbidden);
    }
    Ok(next.run(request).await)
}

/// Clients that send neither header are not browsers, so there is nothing to protect.
fn is_same_origin(headers: &HeaderMap, uri: &Uri) -> bool {
    let vouched_for = match headers.get("sec-fetch-site").map(HeaderValue::as_bytes) {
        Some(b"same-origin" | b"none") => true,
        Some(_) => return false,
        None => false,
    };

    let Some(origin) = headers.get(ORIGIN) else {
        return true;
    };
    // Some privacy settings make browsers hide the origin. "null" says nothing about where the form
    // came from, so then `Sec-Fetch-Site` has to vouch for it. Our own `Referrer-Policy` must not
    // cause this: over plain http, browsers do not send `Sec-Fetch-Site` (D-03).
    if origin == "null" {
        return vouched_for;
    }
    let host = headers
        .get(HOST)
        .and_then(|host| host.to_str().ok())
        .or_else(|| uri.authority().map(|authority| authority.as_str()));
    let origin_host = origin
        .to_str()
        .ok()
        .and_then(|origin| origin.split_once("://"))
        .map(|(_scheme, host)| host);
    origin_host.is_some() && origin_host == host
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn check(fetch_site: Option<&'static str>, origin: Option<&'static str>, expected: bool) {
        let mut headers = HeaderMap::new();
        headers.insert(HOST, HeaderValue::from_static("hat.example:3000"));
        if let Some(value) = fetch_site {
            headers.insert("sec-fetch-site", HeaderValue::from_static(value));
        }
        if let Some(value) = origin {
            headers.insert(ORIGIN, HeaderValue::from_static(value));
        }
        let actual = is_same_origin(&headers, &Uri::from_static("/quiz/answer"));
        assert_eq!(actual, expected, "{fetch_site:?} {origin:?}");
    }

    #[test]
    fn accepts_our_own_pages() {
        check(Some("same-origin"), Some("http://hat.example:3000"), true);
        check(Some("same-origin"), Some("null"), true);
        check(Some("none"), None, true);
        check(None, Some("https://hat.example:3000"), true);
        check(None, None, true);
    }

    #[test]
    fn rejects_other_sites() {
        check(Some("cross-site"), None, false);
        check(Some("same-site"), Some("http://hat.example:3000"), false);
        check(Some("same-origin"), Some("http://other.example"), false);
        check(None, Some("http://hat.example"), false);
        check(None, Some("http://hat.example:3000.other.example"), false);
        check(None, Some("null"), false);
        check(None, Some("hat.example:3000"), false);
    }
}

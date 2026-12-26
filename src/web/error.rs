//! Every failure on a request path becomes a small, friendly page. Never a panic (FR-17).

use axum::{
    Extension,
    extract::{Request, State},
    http::{
        StatusCode,
        header::{CONTENT_LENGTH, CONTENT_TYPE},
    },
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::{
    edition::{Edition, Editions},
    templates::ErrorPage,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppError {
    /// Malformed quiz state or form.
    BadRequest,
    /// A result code that `code::encode` could not have made.
    BadCode,
    /// A cross-site POST (NFR-S4).
    Forbidden,
    NotFound,
    /// Mostly someone who opens the address of a quiz step again.
    MethodNotAllowed,
    /// The body is over the 4 KB limit (NFR-S3).
    TooLarge,
    /// The body did not arrive in time (03 §5).
    Timeout,
    /// Our own fault.
    Internal,
}

impl AppError {
    fn status(self) -> StatusCode {
        match self {
            Self::BadRequest | Self::BadCode => StatusCode::BAD_REQUEST,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Timeout => StatusCode::REQUEST_TIMEOUT,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn page(self, edition: &Edition) -> ErrorPage<'_> {
        let errors = &edition.ui.errors;
        let [title, message] = match self {
            Self::BadRequest => &errors.bad_request,
            Self::BadCode => &errors.bad_code,
            Self::Forbidden => &errors.forbidden,
            Self::NotFound => &errors.not_found,
            Self::MethodNotAllowed => &errors.method,
            Self::TooLarge => &errors.too_large,
            Self::Timeout => &errors.timeout,
            Self::Internal => &errors.internal,
        };
        ErrorPage {
            ed: edition,
            here: "/",
            title,
            message,
        }
    }
}

/// Only the status and the reason. `render` adds the page, because it knows the language.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status(), Extension(self)).into_response()
    }
}

/// Middleware: gives every failure a themed page in the language of the address (CR-006). That
/// includes failures without an `AppError`: a template that could not be rendered, or the timeout.
pub async fn render(
    State(editions): State<&'static Editions>,
    request: Request,
    next: Next,
) -> Response {
    let edition = editions.for_path(request.uri().path());
    let response = next.run(request).await;
    let error = match response.extensions().get::<AppError>() {
        Some(error) => *error,
        None if response.headers().contains_key(CONTENT_TYPE) => return response,
        None => match response.status() {
            StatusCode::INTERNAL_SERVER_ERROR => AppError::Internal,
            StatusCode::REQUEST_TIMEOUT => AppError::Timeout,
            _ => return response,
        },
    };

    // Keep the headers: a 405 says which methods are allowed.
    let (mut parts, _) = response.into_parts();
    let (page, body) = error.page(edition).into_response().into_parts();
    parts.headers.remove(CONTENT_LENGTH);
    parts.headers.extend(page.headers);
    Response::from_parts(parts, body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, body, middleware, routing::get};
    use tower::ServiceExt;

    // FR-17
    #[tokio::test]
    async fn a_bare_server_error_becomes_a_themed_page() {
        let editions: &Editions = Box::leak(Box::new(Editions::load().unwrap()));
        let router = Router::new()
            .route("/", get(async || StatusCode::INTERNAL_SERVER_ERROR))
            .layer(middleware::from_fn_with_state(editions, render));
        let request = Request::get("/").body(body::Body::empty()).unwrap();
        let themed = router.oneshot(request).await.unwrap();
        assert_eq!(themed.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let html = body::to_bytes(themed.into_body(), 100_000).await.unwrap();
        assert!(String::from_utf8_lossy(&html).contains("The Hat has lost its thread"));
    }
}

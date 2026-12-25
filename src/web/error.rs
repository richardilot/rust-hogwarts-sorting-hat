//! Every failure on a request path becomes a small, friendly page. Never a panic (FR-17).

use axum::{
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::templates::ErrorPage;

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
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn page(self) -> ErrorPage {
        let (title, message) = match self {
            Self::BadRequest => (
                "The Hat can't read that",
                "Something in that request got scrambled on the way here.",
            ),
            Self::BadCode => (
                "That result code has been Confunded",
                "A letter or two went missing on the way. Ask for the link again, or let the Hat sort you afresh.",
            ),
            Self::MethodNotAllowed => (
                "You can't start in the middle",
                "The Hat keeps no notes, so this page only works inside a Sorting. Start again from the entrance.",
            ),
            Self::Internal => (
                "The Hat has lost its thread",
                "Something went wrong on our side. Please try again in a moment.",
            ),
            Self::Forbidden => (
                "That owl came from somewhere else",
                "The Hat only accepts answers sent from its own pages.",
            ),
            Self::NotFound => (
                "This corridor doesn't exist…",
                "The staircases must have moved. Let's get you back to the entrance.",
            ),
            Self::TooLarge => (
                "That's a very long scroll",
                "The Hat only needs short answers.",
            ),
        };
        ErrorPage { title, message }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status(), self.page()).into_response()
    }
}

/// Middleware: a failure that did not come from `AppError`, such as a template that could not be
/// rendered, still gets a themed page.
pub async fn theme_server_errors(response: Response) -> Response {
    let has_page = response.headers().contains_key(CONTENT_TYPE);
    if response.status() == StatusCode::INTERNAL_SERVER_ERROR && !has_page {
        return AppError::Internal.into_response();
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body;

    // FR-17
    #[tokio::test]
    async fn a_bare_server_error_becomes_a_themed_page() {
        let bare = StatusCode::INTERNAL_SERVER_ERROR.into_response();
        let themed = theme_server_errors(bare).await;
        assert_eq!(themed.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let html = body::to_bytes(themed.into_body(), 100_000).await.unwrap();
        assert!(String::from_utf8_lossy(&html).contains("The Hat has lost its thread"));
    }
}

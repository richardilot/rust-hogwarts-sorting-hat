//! Every failure on a request path becomes a small, friendly page. Never a panic (FR-17).

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

use super::templates::ErrorPage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppError {
    /// Malformed quiz state, form or result code.
    BadRequest,
    /// A cross-site POST (NFR-S4).
    Forbidden,
    NotFound,
    /// The body is over the 4 KB limit (NFR-S3).
    TooLarge,
}

impl AppError {
    fn status(self) -> StatusCode {
        match self {
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        }
    }

    fn page(self) -> ErrorPage {
        let (title, message) = match self {
            Self::BadRequest => (
                "The Hat can't read that",
                "Something in that request got scrambled on the way here.",
            ),
            Self::Forbidden => (
                "That owl came from somewhere else",
                "The Hat only accepts answers sent from its own pages.",
            ),
            Self::NotFound => (
                "This corridor doesn't exist",
                "Perhaps the staircases moved. Let's get you back to the entrance.",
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

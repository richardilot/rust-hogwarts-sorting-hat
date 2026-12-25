//! Static files, embedded in the binary by `rust-embed`.

use axum::{
    extract::{Path, RawQuery, rejection::PathRejection},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH},
    },
    response::{IntoResponse, Response},
};
use rust_embed::{EmbeddedFile, RustEmbed};

use super::error::AppError;

#[derive(RustEmbed)]
#[folder = "static/"]
#[exclude = ".DS_Store"]
struct Assets;

const IMMUTABLE: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");
const REVALIDATE: HeaderValue = HeaderValue::from_static("public, no-cache");

/// The first 8 bytes of the content hash, as 16 hex digits.
fn short_hash(file: &EmbeddedFile) -> String {
    let hash = file.metadata.sha256_hash();
    hash[..8].iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `css/app.css` → `/static/css/app.css?v=<hash>`. A changed file gets a new URL.
pub fn asset_url(path: &str) -> String {
    match Assets::get(path) {
        Some(file) => format!("/static/{path}?v={}", short_hash(&file)),
        None => format!("/static/{path}"),
    }
}

/// `GET /static/{*path}`. Only a URL that carries the current hash may be cached for ever.
pub async fn serve(
    path: Result<Path<String>, PathRejection>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let Path(path) = path.map_err(|_| AppError::NotFound)?;
    let file = Assets::get(&path).ok_or(AppError::NotFound)?;
    let hash = short_hash(&file);

    // Weak, because the compression layer may re-encode the body.
    let etag = format!("W/\"{hash}\"");
    let cache_control = if query.as_deref() == Some(&format!("v={hash}")) {
        IMMUTABLE
    } else {
        REVALIDATE
    };

    let unchanged = headers
        .get(IF_NONE_MATCH)
        .is_some_and(|sent| sent.as_bytes() == etag.as_bytes());
    let caching = [
        (CACHE_CONTROL, cache_control),
        (
            ETAG,
            HeaderValue::try_from(etag).map_err(|_| AppError::Internal)?,
        ),
    ];
    if unchanged {
        return Ok((StatusCode::NOT_MODIFIED, caching).into_response());
    }

    let mime = mime_guess::from_path(&path).first_or_octet_stream();
    let content_type = match mime.type_() {
        mime_guess::mime::TEXT => format!("{mime}; charset=utf-8"),
        _ => mime.to_string(),
    };
    Ok((caching, [(CONTENT_TYPE, content_type)], file.data).into_response())
}

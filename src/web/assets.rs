//! Static files, embedded in the binary by `rust-embed`.
//!
//! Every file is prepared once at startup. Its URL carries a hash of its content, so browsers may
//! keep it for ever. References inside the stylesheet, such as `url("../img/hat.webp")`, are
//! rewritten to hashed URLs as well.

use std::{
    borrow::Cow,
    collections::HashMap,
    hash::{DefaultHasher, Hasher},
    sync::LazyLock,
};

use axum::{
    body::Bytes,
    extract::{Path, RawQuery, rejection::PathRejection},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH},
    },
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

use super::error::AppError;
use crate::domain::model::House;

#[derive(RustEmbed)]
#[folder = "static/"]
#[exclude = ".DS_Store"]
struct Files;

const IMMUTABLE: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");
const REVALIDATE: HeaderValue = HeaderValue::from_static("public, no-cache");

struct Asset {
    body: Bytes,
    content_type: String,
    /// 16 hex digits.
    hash: String,
    /// `/static/css/app.css?v=<hash>`
    url: String,
}

impl Asset {
    fn new(path: &str, body: Cow<'static, [u8]>) -> Self {
        // Not a security feature: it only has to change when the content does.
        let mut hasher = DefaultHasher::new();
        hasher.write(&body);
        let hash = format!("{:016x}", hasher.finish());

        let mime = mime_guess::from_path(path).first_or_octet_stream();
        Self {
            content_type: match mime.type_() {
                mime_guess::mime::TEXT => format!("{mime}; charset=utf-8"),
                _ => mime.to_string(),
            },
            url: format!("/static/{path}?v={hash}"),
            body: match body {
                Cow::Borrowed(bytes) => Bytes::from_static(bytes),
                Cow::Owned(bytes) => Bytes::from(bytes),
            },
            hash,
        }
    }
}

static ASSETS: LazyLock<HashMap<String, Asset>> = LazyLock::new(|| {
    let (styles, others): (Vec<_>, Vec<_>) = Files::iter().partition(|path| path.ends_with(".css"));
    let load = |path: &Cow<'static, str>| Some((path.to_string(), Files::get(path)?.data));

    let mut assets: HashMap<String, Asset> = others
        .iter()
        .filter_map(load)
        .map(|(path, body)| (path.clone(), Asset::new(&path, body)))
        .collect();
    // Stylesheets come last, because they contain the URLs of the other files.
    for (path, body) in styles.iter().filter_map(load) {
        let css = hash_css_urls(&String::from_utf8_lossy(&body), &assets);
        let asset = Asset::new(&path, Cow::Owned(css.into_bytes()));
        assets.insert(path, asset);
    }
    assets
});

/// Turns `url("../img/hat.webp")` into `url("/static/img/hat.webp?v=<hash>")`.
fn hash_css_urls(css: &str, assets: &HashMap<String, Asset>) -> String {
    const START: &str = "url(\"../";
    let mut pieces = css.split(START);
    let mut result = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        let (path, rest) = piece.split_once('"').unwrap_or((piece, ""));
        match assets.get(path) {
            Some(asset) => result.extend(["url(\"", &asset.url, "\"", rest]),
            None => result.extend([START, piece]),
        }
    }
    result
}

/// Prepares every file now, instead of during the first request.
pub fn prepare() {
    LazyLock::force(&ASSETS);
}

/// `css/app.css` → `/static/css/app.css?v=<hash>`. An unknown path gives an empty URL.
pub fn asset_url(path: &str) -> &'static str {
    ASSETS.get(path).map_or("", |asset| &asset.url)
}

/// The URL of a picture that exists once per house, such as `img/crest-ravenclaw.webp`.
pub fn house_asset_url(kind: &str, house: &House, suffix: &str) -> &'static str {
    asset_url(&format!("img/{kind}-{}{suffix}.webp", house.slug()))
}

/// `GET /static/{*path}`. Only a URL that carries the current hash may be cached for ever.
pub async fn serve(
    path: Result<Path<String>, PathRejection>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let Path(path) = path.map_err(|_| AppError::NotFound)?;
    let asset = ASSETS.get(&path).ok_or(AppError::NotFound)?;

    // Weak, because the compression layer may re-encode the body.
    let etag = format!("W/\"{}\"", asset.hash);
    let version = query.as_deref().and_then(|query| query.strip_prefix("v="));
    let cache_control = if version == Some(&asset.hash) {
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
    let content_type = [(CONTENT_TYPE, asset.content_type.as_str())];
    Ok((caching, content_type, asset.body.clone()).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reference_in_the_stylesheet_is_a_hashed_file() {
        let css = String::from_utf8_lossy(&ASSETS["css/app.css"].body);
        assert!(!css.contains("url(\"../"), "a file is missing");
        let mut count = 0;
        for reference in css.split("url(\"/static/").skip(1) {
            let (url, _) = reference.split_once('"').unwrap();
            let (path, hash) = url.split_once("?v=").unwrap();
            assert_eq!(ASSETS[path].hash, hash);
            count += 1;
        }
        assert!(count > 10);
    }

    #[test]
    fn every_house_has_its_pictures() {
        for house in House::ALL {
            for (kind, suffix) in [("crest", ""), ("scarf", "-0"), ("scarf", "-1")] {
                assert!(house_asset_url(kind, &house, suffix).starts_with("/static/img/"));
            }
        }
    }
}

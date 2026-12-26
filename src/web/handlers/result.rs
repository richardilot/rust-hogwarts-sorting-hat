//! `GET /r/{code}`: the result is computed from the code alone (FR-09).

use axum::{
    extract::{Path, rejection::PathRejection},
    http::header::CACHE_CONTROL,
    response::IntoResponse,
};

use crate::{
    domain::{code, scoring::score},
    web::{edition::Edition, error::AppError, result_page::ResultPage},
};

pub async fn show(
    ed: &'static Edition,
    code: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, AppError> {
    // The path is rejected when it is not UTF-8.
    let Path(code) = code.map_err(|_| AppError::BadCode)?;
    let answers = code::decode(&code).map_err(|_| AppError::BadCode)?;
    let page = ResultPage::new(ed, &answers, &score(&ed.domain, &answers));
    Ok(([(CACHE_CONTROL, "public, max-age=86400")], page))
}

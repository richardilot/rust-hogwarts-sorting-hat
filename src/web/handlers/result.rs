//! `GET /r/{code}`: the result is computed from the code alone (FR-09).

use axum::{
    extract::{Path, State},
    http::header::CACHE_CONTROL,
    response::IntoResponse,
};

use crate::{
    domain::{Domain, code, scoring::score},
    web::{error::AppError, result_page::ResultPage},
};

pub async fn show(
    State(domain): State<&'static Domain>,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let answers = code::decode(&code).map_err(|_| AppError::BadRequest)?;
    let page = ResultPage::new(domain, &answers, &score(domain, &answers));
    Ok(([(CACHE_CONTROL, "public, max-age=86400")], page))
}

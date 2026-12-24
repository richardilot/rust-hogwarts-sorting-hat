//! The neutral age gate and the version choice for adults (FR-21, FR-22, 02 §11.1).
//!
//! FR-27: the birth month and year exist only inside `submit`. They are never stored, logged,
//! echoed back or passed on. Only the resulting mode travels further.

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use time::OffsetDateTime;

use crate::{
    domain::{Domain, age, code::QuizState, mode::Mode},
    web::{
        error::AppError,
        form::StrictForm,
        templates::{Card, QuizPage, StartPage, VersionPage},
    },
};

/// Deliberately not `Debug`, so it cannot end up in a log by accident.
#[derive(Deserialize)]
pub struct BirthForm {
    bm: Option<String>,
    by: Option<String>,
}

#[derive(Deserialize)]
pub struct VersionForm {
    v: String,
}

pub async fn show() -> impl IntoResponse {
    StartPage { invalid: false }
}

pub async fn submit(
    State(domain): State<&'static Domain>,
    StrictForm(form): StrictForm<BirthForm>,
) -> Response {
    let today = OffsetDateTime::now_utc();
    match is_adult(&form, u8::from(today.month()), today.year()) {
        Some(true) => VersionPage.into_response(),
        // No message: nothing should hint that another answer leads elsewhere.
        Some(false) => first_question(domain, Mode::Standard).into_response(),
        None => (StatusCode::BAD_REQUEST, StartPage { invalid: true }).into_response(),
    }
}

/// `None` if the form does not hold a plausible birth month.
fn is_adult(form: &BirthForm, this_month: u8, this_year: i32) -> Option<bool> {
    let month = u8::try_from(number(form.bm.as_deref()?, 1..=2)?).ok()?;
    let year = number(form.by.as_deref()?, 4..=4)?;
    age::is_plausible(month, year, this_month, this_year)
        .then(|| age::is_adult(month, year, this_month, this_year))
}

/// Parses plain digits only, so `+1` and `1e3` are not numbers here.
fn number(text: &str, digits: std::ops::RangeInclusive<usize>) -> Option<i32> {
    let text = text.trim();
    let well_formed = digits.contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    if well_formed { text.parse().ok() } else { None }
}

pub async fn choose_version(
    State(domain): State<&'static Domain>,
    StrictForm(form): StrictForm<VersionForm>,
) -> Result<QuizPage<'static>, AppError> {
    let mode = Mode::from_code(&form.v).ok_or(AppError::BadRequest)?;
    Ok(first_question(domain, mode))
}

fn first_question(domain: &'static Domain, mode: Mode) -> QuizPage<'static> {
    QuizPage {
        card: Card::next(domain, &QuizState::new(mode), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(bm: &str, by: &str) -> Option<bool> {
        let form = BirthForm {
            bm: Some(bm.to_owned()),
            by: Some(by.to_owned()),
        };
        is_adult(&form, 6, 2026)
    }

    #[test]
    fn reads_well_formed_birth_months() {
        assert_eq!(check("5", "2008"), Some(true));
        assert_eq!(check("06", "2008"), Some(false));
        assert_eq!(check("1", " 1990 "), Some(true));
    }

    #[test]
    fn rejects_everything_else() {
        for (bm, by) in [
            ("", "1990"),
            ("1", ""),
            ("0", "1990"),
            ("13", "1990"),
            ("+1", "1990"),
            ("1", "90"),
            ("1", "19900"),
            ("1", "-199"),
            ("1", "1905"),
            ("7", "2026"),
            ("1", "2027"),
            ("owl", "1990"),
        ] {
            assert_eq!(check(bm, by), None, "{bm:?} {by:?}");
        }
    }
}

//! The quiz itself. Stateless: every request carries all answers so far (02 §6, NFR-S1).

use axum::{
    http::{HeaderMap, HeaderName},
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;

use crate::{
    domain::{
        code::{self, QuizState},
        mode::Mode,
        model::Choice,
    },
    web::{
        edition::Edition,
        error::AppError,
        form::StrictForm,
        templates::{Card, QuizPage},
    },
};

const HX_REQUEST: HeaderName = HeaderName::from_static("hx-request");
const HX_REDIRECT: HeaderName = HeaderName::from_static("hx-redirect");

#[derive(Deserialize)]
pub struct AnswerForm {
    /// Mode: `s` or `x`.
    m: String,
    /// The answers so far, one digit each.
    a: String,
    /// The new answer, 1–5.
    v: Option<u8>,
    /// The answer to the Hat's Question, 0–4.
    c: Option<u8>,
}

#[derive(Deserialize)]
pub struct StateForm {
    m: String,
    a: String,
}

/// Every quiz starts at the age gate.
pub async fn enter(ed: &'static Edition) -> Redirect {
    Redirect::to(&ed.path("/start"))
}

pub async fn answer(
    ed: &'static Edition,
    headers: HeaderMap,
    StrictForm(form): StrictForm<AnswerForm>,
) -> Result<Response, AppError> {
    let mut state = parse_state(&form.m, &form.a)?;

    match (form.v, form.c) {
        (Some(response), None) => {
            state.push(response).map_err(|_| AppError::BadRequest)?;
            let card = if state.is_at_interlude() {
                Card::interlude(ed, &state)
            } else {
                Card::next(ed, &state, None)
            };
            Ok(show(&headers, card, state.mode()))
        }
        (None, Some(choice)) => {
            let answers = Choice::from_byte(choice)
                .and_then(|choice| state.finish(choice))
                .ok_or(AppError::BadRequest)?;
            Ok(redirect(
                &headers,
                &ed.path(&format!("/r/{}", code::encode(&answers))),
            ))
        }
        // "Continue" on the interlude sends no answer.
        (None, None) if state.is_at_interlude() => {
            Ok(show(&headers, Card::next(ed, &state, None), state.mode()))
        }
        _ => Err(AppError::BadRequest),
    }
}

/// FR-05: drops the latest answer and shows its question again, with that answer marked.
pub async fn back(
    ed: &'static Edition,
    headers: HeaderMap,
    StrictForm(form): StrictForm<StateForm>,
) -> Result<Response, AppError> {
    let mut state = parse_state(&form.m, &form.a)?;
    let previous = state.pop().ok_or(AppError::BadRequest)?;
    Ok(show(
        &headers,
        Card::next(ed, &state, Some(previous)),
        state.mode(),
    ))
}

/// CR-006: the same question in another language. Always a whole page, because the switcher is
/// outside the card.
pub async fn change_language(
    ed: &'static Edition,
    StrictForm(form): StrictForm<StateForm>,
) -> Result<QuizPage<'static>, AppError> {
    let state = parse_state(&form.m, &form.a)?;
    let card = if state.is_at_interlude() {
        Card::interlude(ed, &state)
    } else {
        Card::next(ed, &state, None)
    };
    Ok(QuizPage::new(card, state.mode()))
}

fn parse_state(mode: &str, digits: &str) -> Result<QuizState, AppError> {
    let mode = Mode::from_code(mode).ok_or(AppError::BadRequest)?;
    QuizState::parse(mode, digits).map_err(|_| AppError::BadRequest)
}

fn is_htmx(headers: &HeaderMap) -> bool {
    headers.get(HX_REQUEST).is_some_and(|value| value == "true")
}

/// FR-14: HTMX swaps only the card. A plain form post gets the whole page.
fn show(headers: &HeaderMap, card: Card<'static>, mode: Mode) -> Response {
    if is_htmx(headers) {
        card.into_response()
    } else {
        QuizPage::new(card, mode).into_response()
    }
}

/// HTMX would follow a 303 itself and swap the result into the card, so it gets its own header.
fn redirect(headers: &HeaderMap, to: &str) -> Response {
    if is_htmx(headers) {
        [(HX_REDIRECT, to)].into_response()
    } else {
        Redirect::to(to).into_response()
    }
}

//! Helpers shared by the HTTP tests. They talk to the real router without opening a port.
#![allow(dead_code)] // Each test file uses a different subset.

use std::sync::LazyLock;

use axum::{
    body::Body,
    http::{Request, header},
    response::Response,
};
use http_body_util::BodyExt;
use rust_sorting_hat::{
    domain::{Domain, code, model::Answers},
    web::{self, edition::Editions},
};
use time::OffsetDateTime;
use tower::ServiceExt;

pub static DOMAIN: LazyLock<Domain> = LazyLock::new(|| Domain::load().unwrap());

pub static EDITIONS: LazyLock<Editions> = LazyLock::new(|| Editions::load().unwrap());

pub async fn send(request: Request<Body>) -> Response {
    web::router(&EDITIONS).oneshot(request).await.unwrap()
}

pub async fn get(path: &str) -> Response {
    send(Request::get(path).body(Body::empty()).unwrap()).await
}

pub fn form_request(path: &str, body: &str) -> Request<Body> {
    Request::post(path)
        .header(header::HOST, "hat.example")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body.to_owned()))
        .unwrap()
}

pub async fn post(path: &str, body: &str) -> Response {
    send(form_request(path, body)).await
}

pub async fn post_htmx(path: &str, body: &str) -> Response {
    let mut request = form_request(path, body);
    request
        .headers_mut()
        .insert("hx-request", "true".parse().unwrap());
    send(request).await
}

/// The body as text, with the apostrophes that askama escapes put back.
pub async fn text(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .replace("&#39;", "'")
}

pub fn header_of(response: &Response, name: impl header::AsHeaderName) -> &str {
    response.headers().get(name).unwrap().to_str().unwrap()
}

/// The value of a hidden field, as a browser would send it back.
pub fn hidden<'a>(html: &'a str, name: &str) -> &'a str {
    let marker = format!("name=\"{name}\" value=\"");
    let start = html.find(&marker).expect("the hidden field exists") + marker.len();
    html[start..].split('"').next().unwrap()
}

/// All responses as digits, plus the choice.
pub fn digits(answers: &Answers) -> (String, u8) {
    let responses = answers
        .standard()
        .iter()
        .chain(answers.dark().into_iter().flatten());
    (
        responses.map(ToString::to_string).collect(),
        answers.choice().to_byte(),
    )
}

pub fn result_path(answers: &Answers) -> String {
    format!("/r/{}", code::encode(answers))
}

/// A birth form for someone who turns `age` this calendar year, born in January.
pub fn born_in_january(age: i32) -> String {
    let year = OffsetDateTime::now_utc().year() - age;
    format!("bm=1&by={year}")
}

//! FR-27, NFR-S1: nothing a visitor enters may reach the logs, even at the most verbose level.
//!
//! This is a separate file because the log capture is global to the test process.

mod common;

use std::{
    io,
    sync::{Arc, Mutex},
};

use common::*;
use rust_sorting_hat::domain::testdata;
use tracing_subscriber::fmt::MakeWriter;

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl io::Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Capture {
    type Writer = Self;

    fn make_writer(&'a self) -> Self {
        self.clone()
    }
}

#[tokio::test]
async fn logs_never_contain_a_birth_month_or_answers() {
    let capture = Capture::default();
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .without_time()
        .with_writer(capture.clone())
        .init();

    // Every way in: valid, invalid, malformed, oversized, and as a query string.
    for body in [
        "bm=11&by=1987",
        "bm=13&by=1987",
        "bm=11&by=1987x",
        "bm=11&by=1987&by=1987",
        "bm=%FF&by=1987",
        &format!("bm=11&by=1987{}", "0".repeat(5000)),
    ] {
        post("/start", body).await;
        post_htmx("/start", body).await;
    }
    // The other languages have their own routes (CR-006).
    post("/nl/start", "bm=11&by=1987").await;
    post("/id/start", "bm=13&by=1987").await;
    post("/nl/quiz/language", "m=s&a=5432154321").await;
    get("/start?bm=11&by=1987").await;
    get("/nowhere?bm=11&by=1987").await;

    post("/quiz/answer", "m=s&a=5432154321&v=1").await;
    post("/quiz/answer", "m=s&a=5432154321&v=owl").await;
    let result = result_path(&testdata::lion(&DOMAIN));
    get(&result).await;

    let log = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    // The capture works, and logs the route.
    assert!(log.contains("route=\"/start\"") && log.contains("route=\"/r/{code}\""));
    assert!(log.contains("status=400"));
    for secret in ["1987", "bm", "by=", "`by`", "54321", "owl", &result[3..]] {
        assert!(!log.contains(secret), "{secret:?} is in the log:\n{log}");
    }
}

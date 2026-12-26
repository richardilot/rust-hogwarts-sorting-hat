//! End-to-end HTTP tests: pages, headers, assets, the quiz flow and results.

mod common;

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use common::*;
use futures_util::StreamExt;
use rust_sorting_hat::domain::{
    model::{Answers, STANDARD_ITEMS, Trait},
    testdata,
};

// ── Pages, headers and assets ───────────────────────────────────────────────────────────────────

// FR-18
#[tokio::test]
async fn healthz_is_ok() {
    let response = get("/healthz").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(text(response).await, "ok");
}

// NFR-S2, NFR-S1
#[tokio::test]
async fn pages_carry_the_security_headers_and_no_cookies() {
    let result = result_path(&testdata::neutral());
    for path in [
        "/",
        "/start",
        "/quiz",
        &result,
        "/r/broken",
        "/no-such-page",
    ] {
        let response = get(path).await;
        let csp = header_of(&response, header::CONTENT_SECURITY_POLICY);
        assert!(csp.contains("default-src 'self'"));
        assert!(csp.contains("frame-ancestors 'none'"));
        assert!(!csp.contains("unsafe"));
        assert_eq!(header_of(&response, "x-content-type-options"), "nosniff");
        // CR-004: with "no-referrer", a phone on the home network could not pass the age gate.
        assert_eq!(header_of(&response, "referrer-policy"), "same-origin");
        assert!(response.headers().contains_key("permissions-policy"));
        assert_eq!(
            header_of(&response, "cross-origin-opener-policy"),
            "same-origin"
        );
        assert!(!response.headers().contains_key(header::SET_COOKIE));
    }
}

/// The CSP would block these, so they must not be in the HTML in the first place.
#[tokio::test]
async fn pages_have_no_inline_scripts_or_styles() {
    let result = result_path(&testdata::neutral());
    for path in ["/", "/about", "/start", &result, "/no-such-page"] {
        let html = text(get(path).await).await;
        assert!(!html.contains("<script>") && !html.contains("<style"));
        assert!(!html.contains("style=\"") && !html.contains("onclick"));
    }
}

#[tokio::test]
async fn unknown_paths_get_a_friendly_404() {
    let response = get("/no-such-page").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(text(response).await.contains("corridor"));
}

#[tokio::test]
async fn hashed_assets_are_immutable_and_revalidate_with_an_etag() {
    let html = text(get("/").await).await;
    for (file, content_type) in [
        ("css/app.css", "text/css"),
        ("js/app.js", "text/javascript"),
        ("js/htmx.min.js", "text/javascript"),
    ] {
        let start = html.find(&format!("/static/{file}?v=")).unwrap();
        let url = html[start..].split('"').next().unwrap();

        let response = get(url).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert!(header_of(&response, header::CONTENT_TYPE).starts_with(content_type));
        assert!(header_of(&response, header::CACHE_CONTROL).contains("immutable"));
        let etag = header_of(&response, header::ETAG).to_owned();

        let again = Request::get(url)
            .header(header::IF_NONE_MATCH, etag)
            .body(Body::empty())
            .unwrap();
        assert_eq!(send(again).await.status(), StatusCode::NOT_MODIFIED);
    }
}

#[tokio::test]
async fn an_asset_url_without_the_current_hash_is_not_immutable() {
    for path in ["/static/css/app.css", "/static/css/app.css?v=old"] {
        let response = get(path).await;
        assert_eq!(
            header_of(&response, header::CACHE_CONTROL),
            "public, no-cache"
        );
    }
    let missing = get("/static/css/nope.css").await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}

// FR-01, NFR-E1
#[tokio::test]
async fn the_landing_page_leads_to_the_age_gate() {
    let html = text(get("/").await).await;
    assert!(html.contains("href=\"/start\"") && html.contains("href=\"/about\""));
    assert!(html.contains("6–8 minutes"));
    assert!(html.contains("This sorting is for fun."));
    assert!(!html.contains("Extended"));
    assert_eq!(get("/about").await.status(), StatusCode::OK);
}

// FR-12, NFR-E1
#[tokio::test]
async fn the_about_page_explains_the_science_and_its_limits() {
    let html = text(get("/about").await).await;
    for expected in [
        "10.1371/journal.pone.0336123",
        "10.1525/collabra.240",
        "Extraverted Gryffindors, agreeable Hufflepuffs",
        "Latham, L., &amp; Stephenson, Z. (2025)",
        "Why not the DSM-5?",
        "Big Five",
        "HEXACO",
        "VIA",
        "International Personality Item Pool",
        "Limitations",
        "not proof of age",
        "not affiliated with or endorsed by",
        "This sorting is for fun.",
    ] {
        assert!(html.contains(expected), "{expected}");
    }
    // Anyone may read this page, so only the published titles may use the constructs' names.
    let prose = html.split("<h2>References</h2>").next().unwrap();
    for word in [
        "machiavel",
        "narcissis",
        "psychopath",
        "dark triad",
        "manipulat",
        "evil",
    ] {
        assert!(!prose.to_lowercase().contains(word), "{word}");
    }
}

// ── Age gate and version choice ─────────────────────────────────────────────────────────────────

// FR-21
#[tokio::test]
async fn the_age_gate_starts_empty_and_does_not_mention_a_threshold() {
    let html = text(get("/start").await).await;
    assert!(html.contains("<option value=\"\">Month</option>"));
    assert!(!html.contains("selected"));
    assert_no_adult_wording(&html);
}

/// Asset hashes may contain any digits, so only the text around them is checked for "18".
#[track_caller]
fn assert_no_adult_wording(html: &str) {
    let lower = html.to_lowercase();
    for word in ["adult", "extended", "dark", "unlock", "under 18", "18+"] {
        assert!(!lower.contains(word), "found {word:?}");
    }
}

// FR-21
#[tokio::test]
async fn a_minor_goes_straight_to_the_first_question() {
    let response = post("/start", &born_in_january(17)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let html = text(response).await;
    assert!(html.contains("am the life of the party."));
    assert_eq!(hidden(&html, "m"), "s");
    assert_eq!(hidden(&html, "a"), "");
    assert_no_adult_wording(&html);
}

// FR-22
#[tokio::test]
async fn an_adult_chooses_a_version() {
    let html = text(post("/start", &born_in_january(19)).await).await;
    assert!(html.contains("The Standard Sorting") && html.contains("The Extended Sorting"));
    assert!(html.contains("casual sex") && html.contains("Your answers aren't stored"));

    for (version, total) in [("s", "1 of 41"), ("x", "1 of 68")] {
        let html = text(post("/start/version", &format!("v={version}")).await).await;
        assert_eq!(hidden(&html, "m"), version);
        assert!(html.contains(total));
    }
}

// FR-27
#[tokio::test]
async fn an_implausible_birth_month_is_refused_without_an_echo() {
    for body in [
        "",
        "bm=&by=",
        "bm=13&by=1987",
        "bm=5&by=1787",
        "bm=5&by=2987",
        "bm=5&by=87",
        "bm=5&by=1987&by=1987",
    ] {
        let response = post("/start", body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
        let html = text(response).await;
        assert!(!html.contains("987\"") && !html.contains("787\""));
        assert_no_adult_wording(&html);
    }
}

// ── The quiz ────────────────────────────────────────────────────────────────────────────────────

/// Plays a whole quiz like a browser would, using only what each page contains.
/// Returns the path of the result.
async fn play(answers: &Answers, htmx: bool) -> String {
    let (responses, choice) = digits(answers);
    let extended = answers.dark().is_some();
    let mut html = text(post("/start/version", if extended { "v=x" } else { "v=s" }).await).await;
    assert_disclaimer(&html, extended);
    let total = responses.len() + 1;

    for (i, response) in responses.chars().enumerate() {
        let item = DOMAIN
            .items
            .iter()
            .chain(&DOMAIN.dark_items)
            .nth(i)
            .unwrap();
        // The first letter follows the stem in lower case.
        assert!(html.contains(&item.text[1..]), "item {}", item.id);
        assert!(html.contains(&format!("{} of {total}", i + 1)));
        let source = item.source_label.replace('&', "&#38;");
        assert!(html.contains(&format!("Source: {source}")));

        html = step(&html, &format!("v={response}"), htmx).await;
        if extended && i + 1 == STANDARD_ITEMS {
            assert!(html.contains("The Hat lowers its voice"));
            html = step(&html, "", htmx).await;
            assert!(html.contains("Disagree strongly"));
        }
    }

    assert!(html.contains(&format!("{total} of {total}")));
    assert!(html.contains("Let the Hat decide"));
    let body = format!("{}&c={choice}", state(&html));
    if htmx {
        let response = post_htmx("/quiz/answer", &body).await;
        assert_eq!(response.status(), StatusCode::OK);
        header_of(&response, "hx-redirect").to_owned()
    } else {
        let response = post("/quiz/answer", &body).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        header_of(&response, header::LOCATION).to_owned()
    }
}

fn state(html: &str) -> String {
    format!("m={}&a={}", hidden(html, "m"), hidden(html, "a"))
}

/// 02 §8.3: the SD3 is published but not public domain, so Extended pages must not claim that.
fn assert_disclaimer(html: &str, extended: bool) {
    let word = if extended {
        "published"
    } else {
        "public-domain"
    };
    assert!(html.contains(&format!("It uses real {word} personality items")));
}

async fn step(html: &str, field: &str, htmx: bool) -> String {
    let body = format!("{}&{field}", state(html));
    let response = if htmx {
        post_htmx("/quiz/answer", &body).await
    } else {
        post("/quiz/answer", &body).await
    };
    assert_eq!(response.status(), StatusCode::OK);
    let html = text(response).await;
    // FR-14: HTMX gets only the card, a plain post gets the whole page.
    assert_eq!(html.contains("<!DOCTYPE html>"), !htmx);
    if !htmx {
        assert_disclaimer(&html, hidden(&html, "m") == "x");
    }
    html
}

// FR-02, FR-04, FR-13, FR-14
#[tokio::test]
async fn a_standard_walk_ends_at_the_expected_result() {
    let answers = testdata::lion(&DOMAIN);
    for htmx in [false, true] {
        assert_eq!(play(&answers, htmx).await, result_path(&answers));
    }
}

// FR-23, FR-24
#[tokio::test]
async fn an_extended_walk_ends_at_a_35_character_code() {
    let answers = testdata::x_serpent(&DOMAIN);
    for htmx in [false, true] {
        let path = play(&answers, htmx).await;
        assert_eq!(path, result_path(&answers));
        assert_eq!(path.len(), "/r/".len() + 35);
    }
}

// FR-02, FR-13
#[tokio::test]
async fn a_question_shows_its_scale_and_source_but_not_its_trait() {
    let html = text(post("/start/version", "v=s").await).await;
    assert!(html.contains("Generally or typically, I…"));
    for label in &DOMAIN.standard_scale.labels {
        assert!(html.contains(label.as_str()));
    }
    for name in &DOMAIN.trait_names {
        assert!(!html.contains(name.as_str()), "{name}");
    }
}

/// Defect D-01: neither the full trait names nor the words in them may appear on any question,
/// apart from the published wording of the item itself.
#[tokio::test]
async fn no_question_page_names_a_trait() {
    let copy = |t| &DOMAIN.content.trait_copy(t).short;
    let names = Trait::ALL
        .into_iter()
        .flat_map(|t| [&DOMAIN.trait_names[t.index()], copy(t)]);
    let mut hints: Vec<String> = names
        .flat_map(|name| name.split([' ', '-']))
        .filter(|word| word.len() > 1)
        .map(str::to_lowercase)
        .collect();
    hints.push("valor".to_owned());

    for mode in ["s", "x"] {
        let items = if mode == "s" { 40 } else { 67 };
        for (answered, item) in DOMAIN.items.iter().chain(&DOMAIN.dark_items).enumerate() {
            if answered >= items {
                break;
            }
            // Go back from the next question, which shows this item again.
            let digits = "3".repeat(answered + 1);
            let html = text(post("/quiz/back", &format!("m={mode}&a={digits}")).await).await;
            assert!(html.contains(&item.text[1..]), "item {}", item.id);
            let rest = html.replace(&item.text[1..], "").to_lowercase();
            for hint in &hints {
                assert!(!rest.contains(hint.as_str()), "{hint:?} beside {}", item.id);
            }
        }
    }
}

// FR-28, 02 §5b: whatever was answered, the next card is the same.
#[tokio::test]
async fn the_next_card_does_not_depend_on_the_answer() {
    for (mode, items) in [("s", 40), ("x", 67)] {
        for answered in 0..items {
            let before = "3".repeat(answered);
            let mut cards = Vec::new();
            for v in 1..=5 {
                let body = format!("m={mode}&a={before}&v={v}");
                let html = text(post_htmx("/quiz/answer", &body).await).await;
                // Only the hidden state may differ.
                cards.push(html.replace(&format!("name=\"a\" value=\"{before}{v}\""), ""));
            }
            assert!(
                cards.iter().all(|card| card == &cards[0]),
                "{mode} {answered}"
            );
        }
    }
}

// FR-29, NFR-A4, 03 §4
#[tokio::test]
async fn the_hall_and_its_pause_control_are_outside_the_card() {
    let result = result_path(&testdata::lion(&DOMAIN));
    let quiz = text(post("/start/version", "v=s").await).await;
    let mut pages = vec![quiz];
    for path in ["/", "/start", "/about", &result, "/no-such-page"] {
        pages.push(text(get(path).await).await);
    }
    for html in &pages {
        assert_eq!(
            html.matches("<div class=\"hall\" aria-hidden=\"true\">")
                .count(),
            1
        );
        assert!(html.contains("type=\"checkbox\" id=\"still\""));
    }
    let card = between(&pages[0], "id=\"card\"", "</section>");
    assert!(!card.contains("class=\"hall\"") && !card.contains("class=\"hat\""));
    // The fragment brings the Hat's line, never the Hat or the hall.
    let fragment = text(post_htmx("/quiz/answer", "m=s&a=333333333&v=3").await).await;
    assert!(!fragment.contains("class=\"spr\"") && !fragment.contains("class=\"hall\""));
    assert!(fragment.contains("A quarter of the way."));
}

// FR-05
#[tokio::test]
async fn going_back_marks_the_earlier_answer() {
    let html = text(post_htmx("/quiz/back", "m=s&a=134").await).await;
    assert!(html.contains("3 of 41"));
    assert_eq!(hidden(&html, "a"), "13");
    assert_eq!(html.matches("class=\"selected\"").count(), 1);
    assert!(html.contains("value=\"4\" data-key=\"4\" class=\"selected\""));

    // From the Hat's Question back to the last item, and from the SD3 block to item 40.
    let forty = "2".repeat(40);
    let html = text(post("/quiz/back", &format!("m=s&a={forty}")).await).await;
    assert!(html.contains("40 of 41") && html.contains("class=\"selected\""));
    let html = text(post("/quiz/back", &format!("m=x&a={forty}")).await).await;
    assert!(html.contains("40 of 68"));

    // The first question has nothing to go back to.
    let html = text(post("/quiz/back", "m=s&a=1").await).await;
    assert!(html.contains("1 of 41") && !html.contains("/quiz/back"));
}

// FR-17, NFR-S3
#[tokio::test]
async fn invalid_quiz_state_is_a_bad_request() {
    let forty = "3".repeat(40);
    let sixty_seven = "3".repeat(67);
    let cases = [
        String::new(),
        "m=s".to_owned(),
        "a=1&v=1".to_owned(),
        "m=q&a=1&v=1".to_owned(),
        "m=s&a=&v=0".to_owned(),
        "m=s&a=&v=6".to_owned(),
        "m=s&a=&v=owl".to_owned(),
        "m=s&a=&v=-1".to_owned(),
        "m=s&a=".to_owned(),
        "m=s&a=60&v=1".to_owned(),
        "m=s&a=1&c=1".to_owned(),
        "m=s&a=1&v=1&c=1".to_owned(),
        "m=s&a=1&a=1&v=1".to_owned(),
        format!("m=s&a={forty}&v=1"),
        format!("m=s&a={forty}"),
        format!("m=s&a={forty}&c=5"),
        format!("m=s&a={forty}3&c=1"),
        format!("m=x&a={forty}&c=1"),
        format!("m=x&a={sixty_seven}&v=1"),
    ];
    for body in cases {
        let response = post("/quiz/answer", &body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
        assert!(text(response).await.contains("The Hat can't read that"));
    }
    for body in ["m=s&a=", "m=s&a=9", "a=1"] {
        let response = post("/quiz/back", body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
    }
}

// NFR-P5: browsers offer zstd too, but its encoders need twice the memory of brotli's.
#[tokio::test]
async fn browsers_get_brotli() {
    let request = Request::get("/about")
        .header(header::ACCEPT_ENCODING, "gzip, deflate, br, zstd")
        .body(Body::empty())
        .unwrap();
    let response = send(request).await;
    assert_eq!(header_of(&response, header::CONTENT_ENCODING), "br");
}

// NFR-S3
#[tokio::test]
async fn a_body_over_4_kb_is_refused() {
    let body = format!("m=s&a={}", "1".repeat(5000));
    for path in ["/quiz/answer", "/quiz/back", "/start", "/start/version"] {
        let response = post(path, &body).await;
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }
}

// 03 §5: a client that stops halfway through its form does not hold the request open for ever.
#[tokio::test(start_paused = true)]
async fn a_stalled_body_times_out_after_ten_seconds() {
    let mut request = form_request("/quiz/answer", "");
    let start = futures_util::stream::iter([Ok::<_, std::io::Error>("m=s&a=")]);
    let never = futures_util::stream::pending();
    *request.body_mut() = Body::from_stream(start.chain(never));

    let started = tokio::time::Instant::now();
    let response = send(request).await;
    assert_eq!(started.elapsed().as_secs(), 10);
    assert_eq!(response.status(), StatusCode::REQUEST_TIMEOUT);
    assert!(text(response).await.contains("The Hat dozed off waiting"));
}

// NFR-S4
#[tokio::test]
async fn cross_site_posts_are_refused() {
    let status = async |name: &'static str, value: &'static str| {
        let mut request = form_request("/quiz/answer", "m=s&a=&v=3");
        request.headers_mut().insert(name, value.parse().unwrap());
        send(request).await.status()
    };
    assert_eq!(
        status("sec-fetch-site", "cross-site").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status("sec-fetch-site", "same-site").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status("origin", "https://other.example").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status("sec-fetch-site", "same-origin").await,
        StatusCode::OK
    );
    assert_eq!(
        status("origin", "https://hat.example").await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn the_quiz_has_no_url_of_its_own() {
    let response = get("/quiz").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(header_of(&response, header::LOCATION), "/start");
    let response = get("/quiz/answer").await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert!(
        text(response)
            .await
            .contains("You can't start in the middle")
    );
}

// ── Results ─────────────────────────────────────────────────────────────────────────────────────

// FR-09
#[tokio::test]
async fn golden_codes_show_the_expected_house() {
    let d = &*DOMAIN;
    for (answers, house) in [
        (testdata::neutral(), "Slytherin"),
        (testdata::lion(d), "Gryffindor"),
        (testdata::badger(d), "Hufflepuff"),
        (testdata::eagle(d), "Ravenclaw"),
        (testdata::serpent(d), "Slytherin"),
        (testdata::x_serpent(d), "Slytherin"),
        (testdata::x_badger(d), "Hufflepuff"),
        (testdata::x_lion_borrowed(d), "Gryffindor"),
    ] {
        let path = result_path(&answers);
        let response = get(&path).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            header_of(&response, header::CACHE_CONTROL),
            "public, max-age=86400"
        );
        let html = text(response).await;
        assert!(html.contains(&format!(">{house}</h1>")));
        // FR-08: four match bars, seven chart points, three reasons, the second house.
        let bars = between(&html, "<ul class=\"bars\">", "</ul>");
        assert_eq!(bars.matches("<li data-house=").count(), 4);
        assert_eq!(bars.matches(" %</span>").count(), 4);
        assert_eq!(html.matches("<circle cx=").count(), 7);
        let reasons = between(&html, "<ul class=\"reasons\">", "</ul>");
        assert_eq!(reasons.matches("<li>").count(), 3);
        assert!(html.contains("Your second house: "));
        assert!(!html.contains(&format!("Your second house: {house}")));
        // FR-11: one row per item.
        let items = if answers.dark().is_some() { 67 } else { 40 };
        let rows = between(&html, "<details", "</details>");
        assert_eq!(rows.matches("<tr><th scope=\"row\">").count(), items);
        // FR-16
        assert!(html.contains("data-print hidden") && html.contains("data-copy hidden"));
        assert!(html.contains("id=\"with-answers\""));
        assert!(html.contains("href=\"/start\""));
        assert!(html.contains("This sorting is for fun."));
        assert_disclaimer(&html, answers.dark().is_some());
        assert_eq!(text(get(&path).await).await, html, "a reload is identical");
    }
}

#[track_caller]
fn between<'a>(html: &'a str, from: &str, to: &str) -> &'a str {
    let start = html.find(from).expect(from);
    html[start..].split(to).next().unwrap()
}

async fn result_html(answers: &Answers) -> String {
    text(get(&result_path(answers)).await).await
}

// FR-10
#[tokio::test]
async fn a_hatstall_is_explained() {
    let granted = result_html(&testdata::tie_wish(&DOMAIN)).await;
    assert!(granted.contains("A Hatstall!") && granted.contains("took your wish into account"));
    let not_granted = result_html(&testdata::tie_nowish(&DOMAIN)).await;
    assert!(not_granted.contains("A Hatstall!"));
    assert!(!not_granted.contains("took your wish into account"));
    let clear = result_html(&testdata::lion(&DOMAIN)).await;
    assert!(!clear.contains("Hatstall"));
}

// FR-20
#[tokio::test]
async fn uniform_answers_get_a_low_confidence_notice() {
    let html = result_html(&testdata::neutral()).await;
    assert!(html.contains("The Hat squints.") && html.contains("Low confidence"));
    let html = result_html(&testdata::eagle(&DOMAIN)).await;
    assert!(!html.contains("The Hat squints.") && !html.contains("Low confidence"));
}

// FR-25, FR-26, NFR-E1
#[tokio::test]
async fn extended_results_add_both_panels() {
    let d = &*DOMAIN;
    for (answers, shadow, kind, summary) in [
        (testdata::x_serpent(d), "Dominion", "Dark", "careful eye"),
        (
            testdata::x_badger(d),
            "Blind Loyalty",
            "Obsession",
            "is faint",
        ),
        (
            testdata::x_lion_borrowed(d),
            "The Borrowed Courage",
            "Dark",
            "is faint",
        ),
    ] {
        let html = result_html(&answers).await;
        let triad = between(&html, "id=\"dark-traits\"", "</section>");
        assert_eq!(triad.matches("<li>").count(), 3);
        assert!(triad.contains("everyday (subclinical) traits, not a diagnosis"));
        for name in ["Machiavellianism", "Narcissism", "Psychopathy"] {
            assert!(triad.contains(name));
        }
        let panel = between(&html, "id=\"shadow\"", "</section>");
        assert!(panel.contains("Lore, not science") && panel.contains(summary));
        assert!(panel.contains(&format!("{kind}</span> {shadow}</p>")));
    }
}

// FR-25, FR-26, NFR-U1: Standard result pages show neither panel, nor any of the words.
#[tokio::test]
async fn standard_results_stay_free_of_the_dark_traits() {
    let d = &*DOMAIN;
    for answers in [
        testdata::neutral(),
        testdata::lion(d),
        testdata::badger(d),
        testdata::eagle(d),
        testdata::serpent(d),
    ] {
        let html = result_html(&answers).await.to_lowercase();
        for word in [
            "id=\"shadow\"",
            "lore, not science",
            "dark triad",
            "machiavel",
            "narcissis",
            "psychopath",
            "manipulat",
            "evil",
            "neurotic",
        ] {
            assert!(!html.contains(word), "{word}");
        }
    }
}

// FR-17
#[tokio::test]
async fn a_broken_code_is_a_bad_request() {
    for code in [
        "x",
        "AQAAAAAAAAAAAAAAAAAAAAA!",
        "%FF",
        "BQAAAAAAAAAAAAAAAAAAAAAA",
    ] {
        let response = get(&format!("/r/{code}")).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{code}");
        assert!(text(response).await.contains("has been Confunded"));
    }
}

//! CR-006: every page works in every language, and nothing but the words changes.

mod common;

use axum::http::{StatusCode, header};
use common::*;
use rust_sorting_hat::{
    domain::{
        Lang,
        model::{Answers, Trait},
        testdata,
    },
    web::edition::{Edition, localised},
};

fn editions() -> impl Iterator<Item = &'static Edition> {
    Lang::ALL.into_iter().map(|lang| EDITIONS.get(lang))
}

/// Askama escapes these in text; `common::text` puts only the apostrophe back.
fn plain(html: &str) -> String {
    html.replace("&#38;", "&").replace("&#34;", "\"")
}

async fn page(path: &str) -> String {
    let response = get(path).await;
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    plain(&text(response).await)
}

#[tokio::test]
async fn every_page_declares_its_language_and_links_to_the_others() {
    let result = result_path(&testdata::lion(&DOMAIN));
    for path in ["/", "/start", "/about", &result] {
        for edition in editions() {
            let html = page(&edition.path(path)).await;
            assert!(html.contains(&format!("<html lang=\"{}\">", edition.lang.code())));
            for lang in Lang::ALL {
                let link = format!(
                    "href=\"{}\" lang=\"{}\"",
                    localised(lang, path),
                    lang.code()
                );
                assert!(html.contains(&link), "{link} on {path}");
                assert!(html.contains(lang.name()));
            }
            assert_eq!(html.matches("aria-current=\"true\"><abbr>").count(), 1);
            assert!(html.contains(&edition.ui.common.disclaimer), "{path}");
            assert!(html.contains(&edition.ui.common.unofficial));
        }
    }
}

/// A link that forgets the language would drop the visitor back into English.
#[tokio::test]
async fn links_and_forms_stay_in_the_language() {
    let result = result_path(&testdata::x_serpent(&DOMAIN));
    for edition in editions().skip(1) {
        let prefix = edition.path("/");
        let mut pages = Vec::new();
        for path in ["/", "/start", "/about", &result] {
            pages.push(page(&edition.path(path)).await);
        }
        pages.push(text(get(&edition.path("/no-such-page")).await).await);
        pages.push(text(post(&edition.path("/start"), &born_in_january(19)).await).await);
        pages.push(text(post(&edition.path("/start/version"), "v=x").await).await);
        pages.push(text(post(&edition.path("/quiz/back"), "m=s&a=123").await).await);
        for html in pages {
            let switcher = html.find("<nav class=\"languages\"").unwrap();
            let after = html[switcher..].find("</nav>").unwrap() + switcher;
            let rest = [&html[..switcher], &html[after..]].concat();
            for attribute in ["href=\"/", "action=\"/", "hx-post=\"/"] {
                for found in rest.split(attribute).skip(1) {
                    let address = found.split('"').next().unwrap();
                    let own = format!("/{address}");
                    let inside = own == prefix || own.starts_with(&format!("{prefix}/"));
                    assert!(
                        inside || address.starts_with("static/"),
                        "{attribute}{address}"
                    );
                }
            }
        }
    }
}

/// Plays a quiz in one language, without JavaScript, and returns the path of the result.
async fn play(edition: &Edition, answers: &Answers) -> String {
    let (responses, choice) = digits(answers);
    let version = if answers.dark().is_some() {
        "v=x"
    } else {
        "v=s"
    };
    let mut html = text(post(&edition.path("/start/version"), version).await).await;
    let items = edition
        .domain
        .items
        .iter()
        .chain(&edition.domain.dark_items);
    for (item, response) in items.zip(responses.chars()) {
        let html_now = plain(&html);
        assert!(html_now.contains(&item.text[1..]), "{}", item.id);
        if let Some(translator) = &item.translator {
            let label = format!("{} {translator}", edition.ui.quiz.translation);
            assert!(html_now.contains(&label), "{label}");
        }
        html = step(edition, &html, &format!("v={response}")).await;
        if html.contains("interlude") {
            assert!(plain(&html).contains(&edition.domain.interlude.title));
            html = step(edition, &html, "").await;
        }
    }
    let state = format!("m={}&a={}", hidden(&html, "m"), hidden(&html, "a"));
    let last = post(
        &edition.path("/quiz/answer"),
        &format!("{state}&c={choice}"),
    )
    .await;
    assert_eq!(last.status(), StatusCode::SEE_OTHER);
    header_of(&last, header::LOCATION).to_owned()
}

async fn step(edition: &Edition, html: &str, field: &str) -> String {
    let body = format!("m={}&a={}&{field}", hidden(html, "m"), hidden(html, "a"));
    let response = post(&edition.path("/quiz/answer"), &body).await;
    assert_eq!(response.status(), StatusCode::OK);
    text(response).await
}

#[tokio::test]
async fn the_quiz_can_be_played_in_every_language() {
    for edition in editions() {
        for answers in [testdata::lion(&DOMAIN), testdata::x_badger(&DOMAIN)] {
            let expected = edition.path(&result_path(&answers));
            assert_eq!(play(edition, &answers).await, expected);
        }
    }
}

// The switcher during the quiz: the same place and the same answers, in other words.
#[tokio::test]
async fn changing_the_language_keeps_the_answers() {
    for (mode, answered) in [
        ("s", 0),
        ("s", 7),
        ("s", 40),
        ("x", 40),
        ("x", 41),
        ("x", 67),
    ] {
        let body = format!("m={mode}&a={}", "4".repeat(answered));
        for edition in editions() {
            let response = post(&edition.path("/quiz/language"), &body).await;
            assert_eq!(response.status(), StatusCode::OK);
            let html = text(response).await;
            assert_eq!(hidden(&html, "m"), mode);
            assert_eq!(hidden(&html, "a").len(), answered);
            let total = if mode == "s" { 41 } else { 68 };
            assert!(html.contains(&edition.ui.quiz.position(&(answered + 1), &total)));
            assert_eq!(html.contains("interlude"), (mode, answered) == ("x", 40));
        }
    }
    for body in ["", "m=s", "m=q&a=1", "m=s&a=9"] {
        let response = post("/nl/quiz/language", body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
    }
}

#[tokio::test]
async fn a_result_has_the_same_numbers_in_every_language() {
    let d = &*DOMAIN;
    for answers in [
        testdata::neutral(),
        testdata::tie_wish(d),
        testdata::x_serpent(d),
        testdata::x_lion_borrowed(d),
    ] {
        let path = result_path(&answers);
        let mut seen = Vec::new();
        for edition in editions() {
            let html = page(&edition.path(&path)).await;
            let shapes = html.split("<rect width=\"").skip(1);
            let numbers: Vec<_> = shapes
                .map(|rest| rest.split('"').next().unwrap().to_owned())
                .collect();
            let houses: Vec<_> = html
                .split("data-house=\"")
                .skip(1)
                .map(|rest| rest.split('"').next().unwrap().to_owned())
                .collect();
            seen.push((numbers, houses));
        }
        // Four houses and seven traits, plus the reasons and the dark traits.
        assert!(seen[0].0.len() >= 11);
        assert!(seen.iter().all(|page| *page == seen[0]));
    }
}

// D-01, for the translations.
#[tokio::test]
async fn no_translated_question_names_a_trait() {
    for edition in editions().skip(1) {
        let domain = &edition.domain;
        let names = Trait::ALL.into_iter().flat_map(|t| {
            [
                &domain.trait_names[t.index()],
                &domain.content.trait_copy(t).short,
            ]
        });
        let hints: Vec<String> = names
            .flat_map(|name| name.split([' ', '-']))
            .filter(|word| word.len() > 1)
            .map(str::to_lowercase)
            .collect();
        for (answered, item) in domain.items.iter().chain(&domain.dark_items).enumerate() {
            let body = format!("m=x&a={}", "3".repeat(answered + 1));
            let html = plain(&text(post(&edition.path("/quiz/back"), &body).await).await);
            assert!(html.contains(&item.text[1..]), "item {}", item.id);
            let rest = html.replace(&item.text[1..], "").to_lowercase();
            for hint in &hints {
                assert!(!rest.contains(hint.as_str()), "{hint:?} beside {}", item.id);
            }
        }
    }
}

// FR-21, FR-22: minors never learn that there is another version.
#[tokio::test]
async fn the_translated_age_gate_is_neutral_too() {
    for (lang, words) in [
        (Lang::Indonesian, ["dewasa", "diperluas", "gelap", "18+"]),
        (Lang::Dutch, ["volwassen", "uitgebreid", "duister", "18+"]),
    ] {
        let edition = EDITIONS.get(lang);
        let start = edition.path("/start");
        for html in [
            text(get(&start).await).await,
            text(get(&edition.path("/")).await).await,
            text(post(&start, &born_in_january(17)).await).await,
            text(post(&start, "bm=13&by=1987").await).await,
        ] {
            for word in words {
                assert!(!html.to_lowercase().contains(word), "{word}");
            }
        }
        let choice = text(post(&start, &born_in_january(19)).await).await;
        assert!(choice.contains(&edition.ui.version.notice));
    }
}

// 02 §8.2, NFR-E1: the rules for Standard results and /about hold in translation.
#[tokio::test]
async fn translated_standard_pages_avoid_the_banned_words() {
    let d = &*DOMAIN;
    for (lang, references, words) in [
        (
            Lang::Indonesian,
            "Daftar pustaka",
            [
                "psikopat",
                "narsis",
                "machiavel",
                "dark triad",
                "manipul",
                "jahat",
            ],
        ),
        (
            Lang::Dutch,
            "Bronnen",
            [
                "psychopa",
                "narcis",
                "machiavel",
                "dark triad",
                "manipul",
                "kwaadaardig",
            ],
        ),
    ] {
        let edition = EDITIONS.get(lang);
        let about = page(&edition.path("/about")).await;
        let (prose, _) = about.split_once(&format!("<h2>{references}</h2>")).unwrap();
        assert!(prose.contains("DSM-5") && prose.contains("id=\"translation\""));
        let mut pages = vec![prose.to_owned()];
        for answers in [
            testdata::neutral(),
            testdata::lion(d),
            testdata::badger(d),
            testdata::eagle(d),
            testdata::serpent(d),
        ] {
            pages.push(page(&edition.path(&result_path(&answers))).await);
        }
        for html in pages {
            for word in words {
                assert!(!html.to_lowercase().contains(word), "{lang:?} {word}");
            }
        }
        // The Extended panels keep their labels.
        let extended = page(&edition.path(&result_path(&testdata::x_serpent(d)))).await;
        let ui = &edition.ui.extended;
        for label in [&ui.intro_strong, &ui.badge, &ui.measured, &ui.never_changes] {
            assert!(extended.contains(label.as_str()), "{label}");
        }
        assert!(extended.contains(&edition.ui.common.disclaimer_extended));
    }
}

// FR-17
#[tokio::test]
async fn errors_are_in_the_language_of_the_address() {
    for edition in editions() {
        let errors = &edition.ui.errors;
        let long = format!("m=s&a={}", "1".repeat(5000));
        for (response, expected) in [
            (get(&edition.path("/no-such-page")).await, &errors.not_found),
            (get(&edition.path("/r/broken")).await, &errors.bad_code),
            (get(&edition.path("/quiz/answer")).await, &errors.method),
            (
                post(&edition.path("/quiz/answer"), "a=9").await,
                &errors.bad_request,
            ),
            (
                post(&edition.path("/quiz/answer"), &long).await,
                &errors.too_large,
            ),
        ] {
            assert!(response.status().is_client_error());
            let html = text(response).await;
            assert!(html.contains(&expected[0]) && html.contains(&expected[1]));
            assert!(html.contains(&format!("href=\"{}\"", edition.path("/"))));
        }
        let start = get(&edition.path("/quiz")).await;
        assert_eq!(header_of(&start, header::LOCATION), edition.path("/start"));
    }
    // An unknown language is not a language.
    assert_eq!(get("/fr").await.status(), StatusCode::NOT_FOUND);
    assert_eq!(get("/nl/healthz").await.status(), StatusCode::NOT_FOUND);
    assert_eq!(get("/nl/").await.status(), StatusCode::OK);
}

// FR-32: the short explanations exist in every language, where people need them.
#[tokio::test]
async fn every_page_explains_the_test_in_plain_words() {
    let d = &*DOMAIN;
    for edition in editions() {
        let ui = &edition.ui;
        let landing = page(&edition.path("/")).await;
        assert!(landing.contains(&format!("<summary>{}</summary>", ui.landing.kind)));
        for point in &ui.landing.kind_points {
            assert!(landing.contains(point), "{point}");
        }

        for (answers, traits) in [(testdata::lion(d), 7), (testdata::x_serpent(d), 10)] {
            let html = page(&edition.path(&result_path(&answers))).await;
            let explain = html.find("id=\"explain\"").unwrap();
            // After the match with each house, before the long texts.
            assert!(html.find("class=\"bars\"").unwrap() < explain);
            assert!(explain < html.find("class=\"traits\"").unwrap());
            assert!(html.contains(&ui.explain.scores_text(&traits)));
            assert!(html.contains(&ui.explain.house[1]));
            let link = format!("href=\"{}#minute\"", edition.path("/about"));
            assert!(html.contains(&link));
        }

        let about = page(&edition.path("/about")).await;
        let (_, rest) = about.split_once("<section id=\"minute\">").unwrap();
        let (summary, folded) = rest.split_once("</section>").unwrap();
        for word in ["Big Five", "MBTI", "DSM-5"] {
            assert!(summary.contains(word), "{word}");
        }
        assert!(!summary.contains("<details"), "the summary is always open");
        assert!(folded.matches("<details class=\"fold\"").count() >= 10);
    }
}

// FR-13, FR-30: the inventory is one tap away, the translator is always in view.
#[tokio::test]
async fn the_note_under_a_question_is_plain() {
    for edition in editions() {
        let html = page_of_first_question(edition).await;
        let (_, note) = html.split_once("<div class=\"source\">").unwrap();
        let (folded, open) = note.split_once("</details>").unwrap();
        let quiz = &edition.ui.quiz;
        assert!(folded.contains(&format!("<summary>{}</summary>", quiz.origin)));
        assert!(folded.contains(&edition.domain.items[0].source_label));
        let open = open.split("</div>").next().unwrap();
        let translated = edition.lang != Lang::English;
        assert_eq!(open.contains(&quiz.translation), translated);
    }
}

async fn page_of_first_question(edition: &Edition) -> String {
    plain(&text(post(&edition.path("/start/version"), "v=s").await).await)
}

// The owner's choice of 2026-12-27: Dutch pages use the names of the Dutch books, everywhere.
#[tokio::test]
async fn houses_have_their_own_names_in_dutch() {
    let d = &*DOMAIN;
    let dutch = EDITIONS.get(Lang::Dutch);
    let english = ["Gryffindor", "Hufflepuff", "Ravenclaw", "Slytherin"];
    let names = ["Griffoendor", "Huffelpuf", "Ravenklauw", "Zwadderich"];

    let question =
        text(post("/nl/quiz/language", &format!("m=s&a={}", "3".repeat(40))).await).await;
    for name in names {
        assert!(question.contains(name), "{name}");
    }

    let about = page("/nl/about").await;
    // The titles of the studies are English.
    let (prose, _) = about.split_once("<h2>Bronnen</h2>").unwrap();
    let mut pages = vec![question, prose.to_owned()];
    for (answers, name) in [
        (testdata::lion(d), names[0]),
        (testdata::badger(d), names[1]),
        (testdata::eagle(d), names[2]),
        (testdata::serpent(d), names[3]),
        (testdata::tie_wish(d), ""),
        (testdata::x_serpent(d), names[3]),
        (testdata::x_lion_borrowed(d), names[0]),
        (testdata::x_badger(d), names[1]),
    ] {
        let html = page(&dutch.path(&result_path(&answers))).await;
        assert!(html.contains(&format!("tabindex=\"-1\">{name}")), "{name}");
        pages.push(html);
    }
    for html in pages {
        for name in english {
            assert!(!html.contains(name), "{name}");
        }
    }
}

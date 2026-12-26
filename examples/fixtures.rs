//! Writes the conformance fixtures (NFR-Q4): what the app must compute, as plain JSON that a port in
//! any language can read. See `conformance/README.md`.
//!
//! Run it with `just fixtures` after changing the data, the scoring or the codes.

use std::{error::Error, fs, path::PathBuf};

use rust_sorting_hat::domain::{
    Domain, Lang, age, code,
    explain::ShadowIntensity,
    mode::Mode,
    model::{Answers, Choice, House, Item, Trait},
    scoring::{Profile, TraitScore, score},
    testdata,
};
use serde_json::{Map, Value, json};

/// Pseudo-random answer sets per mode, on top of the golden vectors of 06 §2.
const RANDOM_CASES: usize = 20;

fn main() -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder())?;
    for (name, content) in fixtures(&Domain::load()?) {
        fs::write(folder().join(name), content)?;
        println!("wrote conformance/fixtures/{name}");
    }
    Ok(())
}

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("conformance/fixtures")
}

fn fixtures(domain: &Domain) -> [(&'static str, String); 5] {
    [
        ("results.json", results(domain)),
        ("invalid-codes.json", invalid_codes()),
        ("quiz.json", quiz(domain)),
        ("age.json", ages()),
        ("languages.json", languages()),
    ]
    .map(|(name, value)| (name, format!("{value:#}\n")))
}

// ── Answers → result ────────────────────────────────────────────────────────────────────────────

fn results(domain: &Domain) -> Value {
    let golden = [
        ("NEUTRAL", testdata::neutral()),
        ("LION", testdata::lion(domain)),
        ("BADGER", testdata::badger(domain)),
        ("EAGLE", testdata::eagle(domain)),
        ("SERPENT", testdata::serpent(domain)),
        ("TIE_WISH", testdata::tie_wish(domain)),
        ("TIE_NOWISH", testdata::tie_nowish(domain)),
        ("X_SERPENT", testdata::x_serpent(domain)),
        ("X_BADGER", testdata::x_badger(domain)),
        ("X_LION_BORROWED", testdata::x_lion_borrowed(domain)),
    ];
    let mut cases: Vec<Value> = golden
        .iter()
        .map(|(name, answers)| result(domain, name, answers))
        .collect();

    let mut dice = Dice(7);
    for number in 1..=RANDOM_CASES {
        for (prefix, extended) in [("RANDOM", false), ("X_RANDOM", true)] {
            let answers = dice.answers(domain, extended);
            cases.push(result(domain, &format!("{prefix}_{number:02}"), &answers));
        }
    }
    Value::Array(cases)
}

fn result(domain: &Domain, name: &str, answers: &Answers) -> Value {
    let profile = score(domain, answers);
    let dark = answers.dark().into_iter().flatten();
    let digits: String = answers
        .standard()
        .iter()
        .chain(dark)
        .map(ToString::to_string)
        .collect();
    json!({
        "name": name,
        "mode": answers.mode().code(),
        "answers": digits,
        "choice": answers.choice().to_byte(),
        "code": code::encode(answers),
        "expected": expected(domain, &profile),
    })
}

fn expected(domain: &Domain, profile: &Profile) -> Value {
    let by_house = |values: &[f32; 4]| -> Map<String, Value> {
        let pairs = House::ALL.iter().zip(values);
        pairs
            .map(|(house, &value)| (house.slug().to_owned(), number(value)))
            .collect()
    };
    let scores = profile.traits.iter().chain(profile.dark.iter().flatten());
    let traits: Vec<Value> = Trait::ALL
        .iter()
        .zip(scores)
        .map(|(t, score)| trait_score(domain, *t, score))
        .collect();
    let reasons = profile.top_reasons.iter().flatten();
    let shadow = profile.shadow.map(|shadow| {
        json!({
            "name": domain.content.shadow(&shadow).name,
            "house": shadow.house.slug(),
            "borrowed_courage": shadow.borrowed_courage,
            "intensity": match shadow.intensity {
                ShadowIntensity::Faint => "faint",
                ShadowIntensity::Stirring => "stirring",
                ShadowIntensity::Strong => "strong",
            },
            "z_dt": number(shadow.z_dt),
        })
    });
    json!({
        "sorted": profile.sorted.slug(),
        "ranked": profile.ranked.map(House::slug),
        "affinity": by_house(&profile.affinity),
        "match_pct": by_house(&profile.match_pct),
        "hatstall": profile.hatstall,
        "choice_used": profile.choice_used,
        "low_effort": profile.low_effort,
        "top_reasons": reasons.map(|(t, _)| t.key()).collect::<Vec<_>>(),
        "traits": traits,
        "shadow": shadow,
    })
}

fn trait_score(domain: &Domain, t: Trait, score: &TraitScore) -> Value {
    json!({
        "key": t.key(),
        "name": domain.trait_names[t.index()],
        "mean": number(score.mean),
        "pomp": number(score.pomp),
        "z": number(score.z),
        "pct": number(score.pct),
    })
}

/// Four decimals: more than any page shows, and the same whether a port uses 32 or 64 bits.
fn number(value: f32) -> Value {
    json!((f64::from(value) * 10_000.0).round() / 10_000.0)
}

/// The same small generator as in `testdata`: the fixtures must not change from run to run.
struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u8 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 16) % sides) as u8
    }

    /// A made-up person with a level per trait, who answers within one step of it. Answers without
    /// any pattern would nearly all lead to the same house.
    fn answers(&mut self, domain: &Domain, extended: bool) -> Answers {
        let levels = Trait::ALL.map(|_| self.roll(5) + 1);
        let mut answer = |item: &Item| {
            let level = levels[item.measures.index()] + self.roll(3);
            item.key.score(level.saturating_sub(1).clamp(1, 5))
        };
        let standard = std::array::from_fn(|i| answer(&domain.items[i]));
        let dark = extended.then(|| std::array::from_fn(|i| answer(&domain.dark_items[i])));
        let choice = Choice::from_byte(self.roll(5)).expect("0–4 are choices");
        Answers::new(standard, dark, choice).expect("clamped to 1–5")
    }
}

// ── Codes that must be refused ──────────────────────────────────────────────────────────────────

fn invalid_codes() -> Value {
    let code = |version: u8, choice: u8, standard: u128, dark: Option<u64>| {
        let mut bytes = vec![version, choice];
        bytes.extend(standard.to_le_bytes());
        bytes.extend(dark.into_iter().flat_map(u64::to_le_bytes));
        base64url(&bytes)
    };
    let cases = [
        ("one character", "A".to_owned()),
        ("one character short", "AQAAAAAAAAAAAAAAAAAAAAA".to_owned()),
        ("one character long", "AQAAAAAAAAAAAAAAAAAAAAAAA".to_owned()),
        ("not base64url", "AQAAAAAAAAAAAAAAAAAAAAA!".to_owned()),
        (
            "padding instead of a character",
            "AQAAAAAAAAAAAAAAAAAAAAA=".to_owned(),
        ),
        ("version 0", code(0, 0, 0, None)),
        ("version 3", code(3, 0, 0, None)),
        ("version 2 in a short code", code(2, 0, 0, None)),
        ("version 1 in a long code", code(1, 0, 0, Some(0))),
        ("choice 5", code(1, 5, 0, None)),
        ("choice 5, Extended", code(2, 5, 0, Some(0))),
        ("answers = 5^40", code(1, 0, 5_u128.pow(40), None)),
        ("answers = 2^128 - 1", code(1, 0, u128::MAX, None)),
        ("dark answers = 5^27", code(2, 0, 0, Some(5_u64.pow(27)))),
        ("dark answers = 2^64 - 1", code(2, 0, 0, Some(u64::MAX))),
    ];
    cases
        .iter()
        .map(|(why, code)| json!({ "why": why, "code": code }))
        .collect()
}

fn base64url(bytes: &[u8]) -> String {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    URL_SAFE_NO_PAD.encode(bytes)
}

// ── What the quiz shows ─────────────────────────────────────────────────────────────────────────

fn quiz(domain: &Domain) -> Value {
    let list = |items: &[Item]| -> Value {
        items
            .iter()
            .map(|item| json!({ "text": item.text, "source": item.source_label }))
            .collect()
    };
    json!({
        "questions": { "s": Mode::Standard.question_count(), "x": Mode::Extended.question_count() },
        "standard": { "labels": domain.standard_scale.labels, "items": list(&domain.items) },
        "dark": { "labels": domain.dark_scale.labels, "items": list(&domain.dark_items) },
    })
}

/// The same as `quiz.json` in the other languages, plus the names that a result page shows (CR-006).
fn languages() -> Value {
    let others = Lang::ALL.into_iter().filter(|&lang| lang != Lang::English);
    let entries = others.map(|lang| {
        let domain = Domain::load_in(lang).expect("the translations are valid");
        let list = |items: &[Item]| -> Value {
            items
                .iter()
                .map(|item| json!({ "text": item.text, "translator": item.translator }))
                .collect()
        };
        let entry = json!({
            "stem": domain.stem,
            "houses": House::ALL.map(|house| domain.house_name(&house)),
            "traits": domain.trait_names,
            "standard": { "labels": domain.standard_scale.labels, "items": list(&domain.items) },
            "dark": { "labels": domain.dark_scale.labels, "items": list(&domain.dark_items) },
        });
        (lang.code().to_owned(), entry)
    });
    Value::Object(entries.collect())
}

// ── The age rule ────────────────────────────────────────────────────────────────────────────────

/// Every case is judged in June 2026, so the expected outcome never changes.
fn ages() -> Value {
    let (this_month, this_year) = (6, 2026);
    let births = [
        (5, 2008),
        (6, 2008),
        (7, 2008),
        (12, 2007),
        (1, 2009),
        (6, 2026),
        (7, 2026),
        (1, 2027),
        (1, 1906),
        (12, 1905),
        (0, 1990),
        (13, 1990),
    ];
    let cases: Vec<Value> = births
        .into_iter()
        .map(|(month, year)| {
            let outcome = if !age::is_plausible(month, year, this_month, this_year) {
                "refused"
            } else if age::is_adult(month, year, this_month, this_year) {
                "adult"
            } else {
                "minor"
            };
            json!({ "birth_month": month, "birth_year": year, "outcome": outcome })
        })
        .collect();
    json!({ "today": { "month": this_month, "year": this_year }, "cases": cases })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_fixtures_are_current() {
        for (name, content) in fixtures(&Domain::load().unwrap()) {
            let committed = fs::read_to_string(folder().join(name)).unwrap_or_default();
            assert!(committed == content, "{name} is stale: run `just fixtures`");
        }
    }
}

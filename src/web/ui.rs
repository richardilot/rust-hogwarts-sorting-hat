//! The fixed texts of the pages, from `data/ui.toml` and its translations (CR-006).

use std::fmt::Display;

use serde::Deserialize;

use crate::domain::{DataError, Lang};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ui {
    pub common: Common,
    pub landing: Landing,
    pub gate: Gate,
    pub version: Version,
    pub quiz: Quiz,
    pub result: ResultText,
    pub explain: Explain,
    pub extended: Extended,
    pub share: Share,
    pub card: Card,
    pub errors: Errors,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Common {
    pub app: String,
    pub languages: String,
    pub still: String,
    pub begin: String,
    #[serde(rename = "continue")]
    pub go_on: String,
    pub how: String,
    /// In the reference list of /about.
    pub not_used: String,
    pub disclaimer: String,
    /// The SD3 is not public domain, so Extended pages say "published" (02 §8.3).
    pub disclaimer_extended: String,
    pub unofficial: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Landing {
    pub title: String,
    pub title_end: String,
    pub sub: String,
    pub sub_small: String,
    pub chips: [String; 3],
    /// FR-32: opens on a tap, so the page itself stays short.
    pub kind: String,
    pub kind_points: [String; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    pub page_title: String,
    pub title: String,
    pub question: String,
    pub invalid: String,
    pub month: String,
    pub months: [String; 12],
    pub year: String,
    pub four_digits: String,
    pub privacy: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    pub title: String,
    pub standard: String,
    pub standard_length: String,
    pub standard_text: String,
    pub begin: String,
    pub begin_standard: String,
    pub extended: String,
    pub extended_length: String,
    pub extended_text: String,
    pub choose_extended: String,
    pub notice: String,
    pub accept: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quiz {
    pub page_title: String,
    position: String,
    question: String,
    pub back: String,
    pub earlier: [String; 2],
    /// FR-13: the plain note. A tap shows the name of the inventory.
    pub origin: String,
    pub source: String,
    pub translation: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultText {
    pub skip: String,
    pub lead: String,
    pub squint: String,
    pub matches: String,
    pub low_confidence: String,
    pub hatstall: String,
    hatstall_wish: String,
    hatstall_no_wish: String,
    pub your_house: String,
    pub strengths: String,
    pub watch_out: String,
    why: String,
    higher: String,
    lower: String,
    pub everyday: String,
    pub research: String,
    pub hypothesis: String,
    pub also: String,
    welcome: String,
    pub profile: String,
    pub chart_title: String,
    pub chart_text: String,
    pub caption: String,
    out_of_100: String,
    second: String,
    breakdown: String,
    pub breakdown_text: String,
    pub columns: [String; 5],
    pub reversed: String,
    pub direct: String,
}

/// FR-32: "How did the Hat know?" on the result page. Each card has a heading and a text.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Explain {
    pub title: String,
    pub statements: [String; 2],
    scores: [String; 2],
    pub house: [String; 2],
    pub more: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extended {
    pub title: String,
    pub intro: String,
    pub intro_strong: String,
    pub intro_end: String,
    pub measured: String,
    pub badge: String,
    pub shadow: String,
    pub kind_dark: String,
    pub kind_obsession: String,
    pub strength: String,
    pub intensities: [String; 3],
    pub basis: String,
    pub never_changes: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Share {
    pub title: String,
    pub text: String,
    pub with_answers: String,
    pub pdf: String,
    pub copy: String,
    pub copied: String,
    pub again: String,
}

/// The wizard card: its section on the result page, and the last line of the picture (CR-007).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub title: String,
    pub text: String,
    pub make: String,
    pub shape: String,
    pub story: String,
    pub post: String,
    pub preview: String,
    pub share: String,
    pub save: String,
    pub ready: String,
    pub saved: String,
    pub failed: String,
    pub notice: String,
}

/// Title and message of each error page.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Errors {
    pub home: String,
    pub bad_request: [String; 2],
    pub bad_code: [String; 2],
    pub method: [String; 2],
    pub internal: [String; 2],
    pub forbidden: [String; 2],
    pub not_found: [String; 2],
    pub too_large: [String; 2],
    pub timeout: [String; 2],
}

impl Ui {
    pub fn load(lang: Lang) -> Result<Self, DataError> {
        let file = match lang {
            Lang::English => include_str!("../../data/ui.toml"),
            Lang::Indonesian => include_str!("../../data/id/ui.toml"),
            Lang::Dutch => include_str!("../../data/nl/ui.toml"),
        };
        let ui: Self = toml::from_str(file)
            .map_err(|e| DataError::Parse(format!("{lang:?} ui.toml: {}", e.message())))?;
        ui.check_placeholders(lang)?;
        Ok(ui)
    }

    /// A forgotten `{n}` would silently drop a number from a page.
    fn check_placeholders(&self, lang: Lang) -> Result<(), DataError> {
        let (quiz, result) = (&self.quiz, &self.result);
        let phrases: [(&str, &[&str]); 12] = [
            (&quiz.position, &["{n}", "{total}"]),
            (&quiz.question, &["{n}", "{total}"]),
            (&result.hatstall_wish, &["{first}", "{second}"]),
            (&result.hatstall_no_wish, &["{first}", "{second}"]),
            (&result.why, &["{house}"]),
            (&result.higher, &["{n}"]),
            (&result.lower, &["{n}"]),
            (&result.welcome, &["{house}"]),
            (&result.out_of_100, &["{n}"]),
            (&result.second, &["{house}"]),
            (&result.breakdown, &["{n}"]),
            (&self.explain.scores[1], &["{n}"]),
        ];
        for (phrase, names) in phrases {
            if let Some(name) = names.iter().find(|name| !phrase.contains(**name)) {
                return Err(DataError::Invalid(format!(
                    "{lang:?} ui.toml: {name} is missing in {phrase:?}"
                )));
            }
        }
        Ok(())
    }
}

/// Puts a value in the place of each `{name}`.
fn fill(phrase: &str, values: &[(&str, &dyn Display)]) -> String {
    values
        .iter()
        .fold(phrase.to_owned(), |text, (name, value)| {
            text.replace(name, &value.to_string())
        })
}

// Askama passes values from a template by reference.
impl Quiz {
    pub fn position(&self, n: &usize, total: &usize) -> String {
        fill(&self.position, &[("{n}", n), ("{total}", total)])
    }

    pub fn question(&self, n: &usize, total: &usize) -> String {
        fill(&self.question, &[("{n}", n), ("{total}", total)])
    }
}

impl Explain {
    pub fn scores_title(&self) -> &str {
        &self.scores[0]
    }

    /// `n` is the number of traits: 7, or 10 in Extended mode.
    pub fn scores_text(&self, n: &usize) -> String {
        fill(&self.scores[1], &[("{n}", n)])
    }
}

impl ResultText {
    pub fn hatstall_text(&self, first: &str, second: &str, wish_granted: &bool) -> String {
        let phrase = if *wish_granted {
            &self.hatstall_wish
        } else {
            &self.hatstall_no_wish
        };
        fill(phrase, &[("{first}", &first), ("{second}", &second)])
    }

    /// "Higher than about 78 out of 100 people", without the full stop.
    pub fn share(&self, percentile: &u8) -> String {
        if *percentile >= 50 {
            fill(&self.higher, &[("{n}", percentile)])
        } else {
            fill(&self.lower, &[("{n}", &(100 - percentile))])
        }
    }

    pub fn why(&self, house: &str) -> String {
        fill(&self.why, &[("{house}", &house)])
    }

    pub fn welcome(&self, house: &str) -> String {
        fill(&self.welcome, &[("{house}", &house)])
    }

    pub fn second(&self, house: &str) -> String {
        fill(&self.second, &[("{house}", &house)])
    }

    pub fn out_of_100(&self, percentile: &u8) -> String {
        fill(&self.out_of_100, &[("{n}", percentile)])
    }

    pub fn breakdown(&self, statements: &usize) -> String {
        fill(&self.breakdown, &[("{n}", statements)])
    }
}

//! Askama template structs. Templates are compiled into the binary.

use askama::Template;
use askama_web::WebTemplate;

use crate::domain::{
    Domain,
    code::QuizState,
    mode::Mode,
    model::{Item, STANDARD_ITEMS, STANDARD_TRAITS, Trait},
};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[derive(Template, WebTemplate)]
#[template(path = "index.html")]
pub struct IndexPage;

#[derive(Template, WebTemplate)]
#[template(path = "about.html")]
pub struct AboutPage<'a> {
    /// Name and plain meaning of the seven Standard traits.
    traits: Vec<(&'a str, &'a str)>,
}

impl<'a> AboutPage<'a> {
    pub fn new(domain: &'a Domain) -> Self {
        let row = |t: Trait| {
            let name = &*domain.trait_names[t.index()];
            (name, &*domain.content.trait_copy(t).meaning)
        };
        let standard = Trait::ALL.into_iter().take(STANDARD_TRAITS);
        Self {
            traits: standard.map(row).collect(),
        }
    }
}

#[derive(Template, WebTemplate)]
#[template(path = "error.html")]
pub struct ErrorPage {
    pub title: &'static str,
    pub message: &'static str,
}

/// The age gate. It has no fields for the submitted values, so it cannot echo them (FR-27).
#[derive(Template, WebTemplate)]
#[template(path = "start.html")]
pub struct StartPage {
    pub invalid: bool,
}

#[derive(Template, WebTemplate)]
#[template(path = "version.html")]
pub struct VersionPage;

/// A whole page around one card.
#[derive(Template, WebTemplate)]
#[template(path = "quiz.html")]
pub struct QuizPage<'a> {
    card: Card<'a>,
    /// The SD3 is not public domain, so the disclaimer changes (02 §8.3).
    extended: bool,
}

impl<'a> QuizPage<'a> {
    pub fn new(card: Card<'a>, mode: Mode) -> Self {
        Self {
            card,
            extended: mode == Mode::Extended,
        }
    }
}

/// What every card carries: the quiz state and the position (FR-04).
pub struct Progress {
    pub mode: &'static str,
    pub answers: String,
    pub number: usize,
    pub total: usize,
}

impl Progress {
    fn new(state: &QuizState) -> Self {
        Self {
            mode: state.mode().code(),
            answers: state.to_string(),
            number: state.answered() + 1,
            total: state.mode().question_count(),
        }
    }
}

pub struct AnswerOption<'a> {
    pub value: u8,
    pub label: &'a str,
    /// The answer given earlier, after going back (FR-05).
    pub selected: bool,
}

/// The part of the quiz page that HTMX swaps.
#[derive(Template, WebTemplate)]
#[template(ext = "html")]
pub enum Card<'a> {
    #[template(path = "_question.html")]
    Question {
        progress: Progress,
        /// Shown on the first item of each block only.
        instruction: Option<&'a str>,
        /// SD3 items are whole sentences and have no stem.
        stem: Option<&'a str>,
        text: String,
        options: Vec<AnswerOption<'a>>,
        source: &'a str,
    },
    #[template(path = "_interlude.html")]
    Interlude {
        progress: Progress,
        title: &'a str,
        text: &'a str,
    },
    #[template(path = "_hat_question.html")]
    HatQuestion {
        progress: Progress,
        title: &'a str,
        prompt: &'a str,
        note: &'a str,
        options: Vec<AnswerOption<'a>>,
    },
}

impl<'a> Card<'a> {
    /// The next unanswered question. `selected` marks an earlier answer to it.
    pub fn next(domain: &'a Domain, state: &QuizState, selected: Option<u8>) -> Self {
        let position = state.answered();
        if let Some(item) = domain.items.get(position) {
            let instruction = (position == 0).then_some(&*domain.standard_scale.instruction);
            return Self::Question {
                progress: Progress::new(state),
                instruction,
                stem: Some(&domain.stem),
                text: lower_first(&item.text),
                options: scale_options(&domain.standard_scale.labels, selected),
                source: &item.source_label,
            };
        }

        let dark_position = position - STANDARD_ITEMS;
        let dark_item: Option<&Item> = domain
            .dark_items
            .get(dark_position)
            .filter(|_| !state.is_complete());
        if let Some(item) = dark_item {
            let instruction = (dark_position == 0).then_some(&*domain.dark_scale.instruction);
            return Self::Question {
                progress: Progress::new(state),
                instruction,
                stem: None,
                text: item.text.clone(),
                options: scale_options(&domain.dark_scale.labels, selected),
                source: &item.source_label,
            };
        }

        let question = &domain.hat_question;
        let options = question.options.iter().map(|(choice, label)| AnswerOption {
            value: choice.to_byte(),
            label,
            selected: false,
        });
        Self::HatQuestion {
            progress: Progress::new(state),
            title: &question.title,
            prompt: &question.prompt,
            note: &question.note,
            options: options.collect(),
        }
    }

    /// FR-23: the pause between the 40 Standard items and the SD3 block.
    pub fn interlude(domain: &'a Domain, state: &QuizState) -> Self {
        Self::Interlude {
            progress: Progress::new(state),
            title: &domain.interlude.title,
            text: &domain.interlude.text,
        }
    }
}

fn scale_options(labels: &[String; 5], selected: Option<u8>) -> Vec<AnswerOption<'_>> {
    (1..=5)
        .zip(labels)
        .map(|(value, label)| AnswerOption {
            value,
            label,
            selected: selected == Some(value),
        })
        .collect()
}

/// `Am the life of the party.` → `am the life of the party.`, to follow the stem. The data file
/// keeps the published wording.
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

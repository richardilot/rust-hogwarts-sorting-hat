//! Askama template structs. Templates are compiled into the binary.

use askama::Template;
use askama_web::WebTemplate;

use super::edition::Edition;
use crate::domain::{
    Lang,
    code::QuizState,
    mode::Mode,
    model::{Choice, House, Item, STANDARD_ITEMS, STANDARD_TRAITS, Trait},
};

// Every page has `ed`, the texts of its language, and `here`, its own address in English. The
// language switcher in `base.html` links to `here` in the other languages.

#[derive(Template, WebTemplate)]
#[template(path = "index.html")]
pub struct IndexPage<'a> {
    pub ed: &'a Edition,
    pub here: &'a str,
}

#[derive(Template, WebTemplate)]
#[template(path = "about.html")]
pub struct AboutPage<'a> {
    ed: &'a Edition,
    here: &'a str,
    /// Name and plain meaning of the seven Standard traits.
    traits: Vec<(&'a str, &'a str)>,
}

impl<'a> AboutPage<'a> {
    pub fn new(ed: &'a Edition) -> Self {
        let row = |t: Trait| {
            let name = &*ed.domain.trait_names[t.index()];
            (name, &*ed.domain.content.trait_copy(t).meaning)
        };
        let standard = Trait::ALL.into_iter().take(STANDARD_TRAITS);
        Self {
            ed,
            here: "/about",
            traits: standard.map(row).collect(),
        }
    }
}

#[derive(Template, WebTemplate)]
#[template(path = "error.html")]
pub struct ErrorPage<'a> {
    pub ed: &'a Edition,
    pub here: &'a str,
    pub title: &'a str,
    pub message: &'a str,
}

/// The age gate. It has no fields for the submitted values, so it cannot echo them (FR-27).
#[derive(Template, WebTemplate)]
#[template(path = "start.html")]
pub struct StartPage<'a> {
    ed: &'a Edition,
    here: &'a str,
    invalid: bool,
}

impl<'a> StartPage<'a> {
    pub const fn new(ed: &'a Edition, invalid: bool) -> Self {
        Self {
            ed,
            here: "/start",
            invalid,
        }
    }
}

/// This page answers a form, so it has no address to link to. Its switcher leads to the age gate.
#[derive(Template, WebTemplate)]
#[template(path = "version.html")]
pub struct VersionPage<'a> {
    pub ed: &'a Edition,
    pub here: &'a str,
}

/// A whole page around one card.
#[derive(Template, WebTemplate)]
#[template(path = "quiz.html")]
pub struct QuizPage<'a> {
    ed: &'a Edition,
    card: Card<'a>,
    /// The SD3 is not public domain, so the disclaimer changes (02 §8.3).
    extended: bool,
}

impl<'a> QuizPage<'a> {
    pub fn new(card: Card<'a>, mode: Mode) -> Self {
        let (Card::Question { progress, .. }
        | Card::Interlude { progress, .. }
        | Card::HatQuestion { progress, .. }) = &card;
        Self {
            ed: progress.ed,
            card,
            extended: mode == Mode::Extended,
        }
    }
}

/// What every card carries: the language, the quiz state and the position (FR-04).
pub struct Progress<'a> {
    pub ed: &'a Edition,
    pub mode: &'static str,
    pub answers: String,
    pub number: usize,
    pub total: usize,
    /// Where the gold part of the ribbon ends, in its own units.
    pub filled: usize,
    /// FR-28: chosen from the mode and the position, never from an answer (02 §5b).
    pub hat_line: Option<&'a str>,
}

impl<'a> Progress<'a> {
    fn new(ed: &'a Edition, state: &QuizState) -> Self {
        let mode = state.mode();
        let number = state.answered() + 1;
        let total = mode.question_count();
        Self {
            ed,
            mode: mode.code(),
            answers: state.to_string(),
            number,
            total,
            filled: 4 + 664 * (number - 1) / (total - 1),
            hat_line: ed.domain.content.quiz_line(mode, number),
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
        progress: Progress<'a>,
        /// Shown on the first item of each block only.
        instruction: Option<&'a str>,
        /// SD3 items are whole sentences and have no stem.
        stem: Option<&'a str>,
        text: String,
        options: Vec<AnswerOption<'a>>,
        source: &'a str,
        /// Who translated the statement. `None` in English.
        translator: Option<&'a str>,
    },
    #[template(path = "_interlude.html")]
    Interlude {
        progress: Progress<'a>,
        title: &'a str,
        text: &'a str,
    },
    #[template(path = "_hat_question.html")]
    HatQuestion {
        progress: Progress<'a>,
        title: &'a str,
        prompt: &'a str,
        note: &'a str,
        /// `None` is "Let the Hat decide".
        options: Vec<(AnswerOption<'a>, Option<House>)>,
    },
}

impl<'a> Card<'a> {
    /// The next unanswered question. `selected` marks an earlier answer to it.
    pub fn next(ed: &'a Edition, state: &QuizState, selected: Option<u8>) -> Self {
        let domain = &ed.domain;
        let position = state.answered();
        if let Some(item) = domain.items.get(position) {
            let instruction = (position == 0).then_some(&*domain.standard_scale.instruction);
            return Self::Question {
                progress: Progress::new(ed, state),
                instruction,
                stem: Some(&domain.stem),
                text: lower_first(&item.text),
                options: scale_options(&domain.standard_scale.labels, selected),
                source: &item.source_label,
                translator: item.translator.as_deref(),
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
                progress: Progress::new(ed, state),
                instruction,
                stem: None,
                text: item.text.clone(),
                options: scale_options(&domain.dark_scale.labels, selected),
                source: &item.source_label,
                translator: item.translator.as_deref(),
            };
        }

        let question = &domain.hat_question;
        let options = question.options.iter().map(|(choice, label)| {
            let option = AnswerOption {
                value: choice.to_byte(),
                label,
                selected: false,
            };
            let house = match choice {
                Choice::Prefer(house) => Some(*house),
                Choice::HatDecides => None,
            };
            (option, house)
        });
        Self::HatQuestion {
            progress: Progress::new(ed, state),
            title: &question.title,
            prompt: &question.prompt,
            note: &question.note,
            options: options.collect(),
        }
    }

    /// FR-23: the pause between the 40 Standard items and the SD3 block.
    pub fn interlude(ed: &'a Edition, state: &QuizState) -> Self {
        let interlude = &ed.domain.interlude;
        Self::Interlude {
            progress: Progress::new(ed, state),
            title: &interlude.title,
            text: &interlude.text,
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

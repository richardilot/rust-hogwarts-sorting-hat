//! Translated wording of the items, scales and names, from `data/<lang>/items.toml` (CR-006).
//!
//! A translation only replaces text. Order, keying, sources and scoring always come from the
//! English files, so an answer means the same in every language.

use std::collections::HashMap;

use serde::Deserialize;

use super::{
    data::{DataError, Domain, ensure, invalid},
    model::{Choice, Item, Trait},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Translation {
    stem: String,
    instruction: String,
    scale: [String; 5],
    /// Who translated an item, by key. The text is shown under the question.
    translators: HashMap<String, String>,
    traits: HashMap<String, String>,
    facets: HashMap<String, String>,
    hat_question: HatQuestionText,
    dark: DarkText,
    items: HashMap<String, ItemText>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HatQuestionText {
    title: String,
    prompt: String,
    note: String,
    hat_decides: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DarkText {
    instruction: String,
    interlude_title: String,
    interlude_text: String,
    scale: [String; 5],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemText {
    text: String,
    by: String,
}

impl Translation {
    /// Replaces the English wording in `domain`. Everything must have a translation.
    pub(super) fn apply(mut self, domain: &mut Domain) -> Result<(), DataError> {
        for item in domain.items.iter_mut().chain(&mut domain.dark_items) {
            self.translate_item(item)?;
        }
        ensure(
            self.items.is_empty(),
            "translation: text for an unknown item",
        )?;

        for t in Trait::ALL {
            domain.trait_names[t.index()] = match self.traits.remove(t.key()) {
                Some(name) => name,
                None => return invalid(format!("translation: trait {} has no name", t.key())),
            };
        }

        domain.stem = self.stem;
        domain.standard_scale.instruction = self.instruction;
        domain.standard_scale.labels = self.scale;
        domain.dark_scale.instruction = self.dark.instruction;
        domain.dark_scale.labels = self.dark.scale;
        domain.interlude.title = self.dark.interlude_title;
        domain.interlude.text = self.dark.interlude_text;

        let question = &mut domain.hat_question;
        question.title = self.hat_question.title;
        question.prompt = self.hat_question.prompt;
        question.note = self.hat_question.note;
        for (choice, label) in &mut question.options {
            // The houses keep their names in every language.
            if *choice == Choice::HatDecides {
                label.clone_from(&self.hat_question.hat_decides);
            }
        }
        Ok(())
    }

    fn translate_item(&mut self, item: &mut Item) -> Result<(), DataError> {
        let id = &item.id;
        let Some(ItemText { text, by }) = self.items.remove(id) else {
            return invalid(format!("translation: item {id} is missing"));
        };
        ensure(
            !text.is_empty(),
            format!("translation: item {id} has no text"),
        )?;
        let Some(translator) = self.translators.get(&by) else {
            return invalid(format!("translation: item {id} has no translator {by:?}"));
        };
        if let Some(facet) = &mut item.facet {
            match self.facets.get(facet.as_str()) {
                Some(translated) => facet.clone_from(translated),
                None => return invalid(format!("translation: facet {facet} is missing")),
            }
        }
        item.text = text;
        item.translator = Some(translator.clone());
        Ok(())
    }
}

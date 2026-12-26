//! Translated wording of the items, scales and names, from `data/<lang>/items.toml` (CR-006).
//!
//! A translation only replaces text. Order, keying, sources and scoring always come from the
//! English files, so an answer means the same in every language.

use std::collections::HashMap;

use serde::Deserialize;

use super::{
    data::{DataError, Domain, ensure, invalid},
    model::{Choice, House, Item, Trait},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Translation {
    stem: String,
    instruction: String,
    scale: [String; 5],
    /// Who translated an item, by key. The text is shown under the question.
    translators: HashMap<String, String>,
    /// By slug, such as `gryffindor`.
    houses: HashMap<String, String>,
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

        for house in House::ALL {
            domain.house_names[house.index()] = match self.houses.remove(house.slug()) {
                Some(name) => name,
                None => return invalid(format!("translation: {} has no name", house.slug())),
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
            label.clone_from(match choice {
                Choice::HatDecides => &self.hat_question.hat_decides,
                Choice::Prefer(house) => &domain.house_names[house.index()],
            });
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Lang;

    const DUTCH: &str = include_str!("../../data/nl/items.toml");

    // C-03: our own wording must never pass for a published translation.
    #[test]
    fn every_translated_item_names_its_translator() {
        for (lang, published) in [(Lang::Indonesian, 30), (Lang::Dutch, 20)] {
            let domain = Domain::load_in(lang).unwrap();
            let own = &domain.dark_items[0].translator;
            let by_us = |item: &&Item| item.translator == *own;
            assert!(own.is_some());
            assert_eq!(domain.dark_items.iter().filter(by_us).count(), 27);
            assert_eq!(domain.items.iter().filter(by_us).count(), 40 - published);
        }
        let english = Domain::load().unwrap();
        assert!(english.items.iter().all(|item| item.translator.is_none()));
    }

    #[test]
    fn a_translation_keeps_the_order_the_keys_and_the_scoring() {
        let english = Domain::load().unwrap();
        for lang in Lang::ALL {
            let domain = Domain::load_in(lang).unwrap();
            let shape = |domain: &Domain| -> Vec<_> {
                let items = domain.items.iter().chain(&domain.dark_items);
                items
                    .map(|item| (item.id.clone(), item.measures, item.key))
                    .collect()
            };
            assert_eq!(shape(&domain), shape(&english));
            assert_eq!(domain.standard.weights, english.standard.weights);
            assert_eq!(domain.extended.offsets, english.extended.offsets);
        }
    }

    #[track_caller]
    fn assert_rejected(from: &str, to: &str, expected: &str) {
        assert!(DUTCH.contains(from));
        let translation: Translation = toml::from_str(&DUTCH.replacen(from, to, 1)).unwrap();
        let error = translation.apply(&mut Domain::load().unwrap()).unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }

    #[test]
    fn an_incomplete_translation_is_rejected() {
        assert_rejected("E1 =", "E9 =", "item E1 is missing");
        assert_rejected("by = \"mini\"", "by = \"owl\"", "no translator");
        assert_rejected("B = \"Moed\"", "Z = \"Moed\"", "trait B has no name");
        assert_rejected("ravenclaw =", "owl =", "ravenclaw has no name");
        assert_rejected("Modesty =", "Pride =", "facet Modesty is missing");
        assert_rejected(
            "[items]",
            "[items]\nX1 = { by = \"own\", text = \"?\" }",
            "unknown item",
        );
    }
}

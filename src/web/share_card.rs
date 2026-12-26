//! The wizard card (CR-007): the text of a result picture that is safe to share.
//!
//! The browser draws the picture from this text (`static/js/share-card.js`). [`ShareCard`] renders its
//! own template, so the markup can only show what is in these fields. Keep it that way: never add a
//! trait, a score, a percentile, the mode, a result code or an answer (SC-3).

use askama::Template;

use super::{
    edition::Edition,
    result_page::{Match, matches},
};
use crate::domain::{
    Domain,
    model::{House, STANDARD_TRAITS},
    scoring::Profile,
};

#[derive(Template)]
#[template(path = "_share_card.html")]
pub struct ShareCard<'a> {
    /// The words of the language. They say nothing about the visitor.
    ed: &'a Edition,
    house: House,
    matches: Vec<Match>,
    /// "What you bring": the same three lines for everybody in the house.
    strengths: &'a [String; 3],
    /// Only the Hat's own sentences (SC-4).
    reasons: Vec<&'a str>,
    /// The first paragraph of "Welcome to …", split after its first sentence. A post shows only that.
    welcome: (&'a str, &'a str),
}

impl<'a> ShareCard<'a> {
    pub fn new(ed: &'a Edition, profile: &Profile) -> Self {
        let domain = &ed.domain;
        let copy = domain.content.house(profile.sorted);
        Self {
            ed,
            house: profile.sorted,
            matches: matches(profile),
            strengths: &copy.strengths,
            reasons: reasons(domain, profile),
            welcome: split_first_sentence(&copy.description[0]),
        }
    }
}

/// The reasons of the result page. A missing one, and one that comes from a dark trait, is replaced by
/// the house's next neutral line (SC-4).
fn reasons<'a>(domain: &'a Domain, profile: &Profile) -> Vec<&'a str> {
    let copy = domain.content.house(profile.sorted);
    let mut also = copy.also.iter().map(String::as_str);
    let reasons = profile.top_reasons.iter().filter_map(|reason| {
        reason
            .filter(|(t, _)| t.index() < STANDARD_TRAITS)
            .and_then(|(t, _)| copy.link(t))
            .map(|link| link.text.as_str())
            .or_else(|| also.next())
    });
    reasons.collect()
}

fn split_first_sentence(text: &str) -> (&str, &str) {
    let end = text
        .find(". ")
        .map_or(text.len(), |full_stop| full_stop + 1);
    text.split_at(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        Lang, code,
        model::{Answers, Choice, DARK_ITEMS, STANDARD_ITEMS, Trait},
        scoring::score,
        testdata,
    };
    use crate::web::edition::Editions;

    /// The content rules, the adults-only parts and the mode, in one language (SC-3).
    fn never(lang: Lang) -> &'static [&'static str] {
        match lang {
            Lang::English => &[
                "psychopath",
                "narcissis",
                "manipulat",
                "machiavel",
                "evil",
                "dark",
                "neurotic",
                "anxious",
                "blood",
                "shadow",
                "standard",
                "extended",
                "percentile",
                "subclinical",
            ],
            Lang::Indonesian => &[
                "psikopat",
                "narsis",
                "manipul",
                "machiavel",
                "jahat",
                "gelap",
                "neurotik",
                "cemas",
                "darah",
                "bayangan",
                "standar",
                "diperluas",
                "persentil",
                "subklinis",
            ],
            Lang::Dutch => &[
                "psychopa",
                "narcis",
                "manipul",
                "machiavel",
                "kwaadaardig",
                "boosaardig",
                "slechterik",
                "duister",
                "neurotisch",
                "angstig",
                "bloed",
                "schaduw",
                "standaard",
                "uitgebreid",
                "percentiel",
                "subklinisch",
            ],
        }
    }

    fn editions() -> Editions {
        Editions::load().unwrap()
    }

    fn golden(domain: &Domain) -> Vec<Answers> {
        vec![
            testdata::neutral(),
            testdata::lion(domain),
            testdata::badger(domain),
            testdata::eagle(domain),
            testdata::serpent(domain),
            testdata::tie_wish(domain),
            testdata::tie_nowish(domain),
            testdata::x_serpent(domain),
            testdata::x_badger(domain),
            testdata::x_lion_borrowed(domain),
            all_dark(domain),
        ]
    }

    /// Every ordinary trait is average, so only the three dark ones can be reasons.
    fn all_dark(domain: &Domain) -> Answers {
        let dark = std::array::from_fn(|i| domain.dark_items[i].key.score(5));
        Answers::new([3; STANDARD_ITEMS], Some(dark), Choice::HatDecides).unwrap()
    }

    /// The whole section as the page shows it, without the hashed addresses of static files.
    fn markup(ed: &Edition, profile: &Profile) -> String {
        let html = ShareCard::new(ed, profile).render().unwrap();
        let mut pieces = html.split("/static/");
        let mut text = pieces.next().unwrap().to_owned();
        for piece in pieces {
            text.push_str(piece.split_once('"').unwrap().1);
        }
        text.replace("&#39;", "'").replace("&#38;", "&")
    }

    fn numbers(text: &str) -> Vec<u8> {
        text.replace("h1>", "")
            .replace("h2>", "")
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|digits| digits.parse().ok())
            .collect()
    }

    #[track_caller]
    fn assert_private(ed: &Edition, answers: &Answers) {
        let domain = &ed.domain;
        let profile = score(domain, answers);
        let text = markup(ed, &profile);
        let lower = text.to_lowercase();

        for banned in never(ed.lang) {
            assert!(!lower.contains(banned), "{banned:?} in {text}");
        }
        for t in Trait::ALL {
            for name in [
                &domain.trait_names[t.index()],
                &domain.content.trait_copy(t).short,
            ] {
                assert!(!text.contains(&format!(">{name}<")), "the label {name:?}");
                // Bravery is also the plain word for courage in Indonesian and Dutch, and the Hat
                // uses it in sentences that are the same for everyone who gets them.
                if t != Trait::Bravery || ed.lang == Lang::English {
                    assert!(!lower.contains(&name.to_lowercase()), "{name:?} in {text}");
                }
            }
        }
        for t in &Trait::ALL[STANDARD_TRAITS..] {
            if let Some(link) = domain.content.house(profile.sorted).link(*t) {
                assert!(!text.contains(&link.text), "a dark reason in {text}");
            }
        }
        // What the result page says about scores, doubt, evidence and the mode.
        let page = &ed.ui.result;
        let (above, below) = (page.share(&50), page.share(&49));
        let phrases = above.split("50").chain(below.split("51"));
        for phrase in phrases.map(str::trim).chain([
            &*page.low_confidence,
            &page.squint,
            &page.hatstall,
            &page.everyday,
            &page.research,
            &page.hypothesis,
            &page.also,
            &ed.ui.common.disclaimer_extended,
        ]) {
            assert!(!text.contains(phrase), "{phrase:?} in {text}");
        }
        assert!(!text.contains(&code::encode(answers)) && !text.contains("/r/"));

        // The four matches are the only numbers. No score, percentile, answer or age can hide.
        let percents: Vec<u8> = matches(&profile).iter().map(|row| row.percent).collect();
        assert_eq!(numbers(&text), percents, "{text}");
    }

    // SC-3
    #[test]
    fn golden_cards_contain_nothing_private() {
        let editions = editions();
        for ed in Lang::ALL.map(|lang| editions.get(lang)) {
            for answers in golden(&ed.domain) {
                assert_private(ed, &answers);
            }
        }
    }

    // SC-3, over a fixed pseudo-random walk through both modes.
    #[test]
    fn random_cards_contain_nothing_private() {
        let editions = editions();
        let mut state = 7_u32;
        let mut next = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) as u8 % 5 + 1
        };
        for round in 0..400 {
            let standard: [u8; STANDARD_ITEMS] = std::array::from_fn(|_| next());
            let dark: [u8; DARK_ITEMS] = std::array::from_fn(|_| next());
            let dark = (round % 2 == 0).then_some(dark);
            let answers = Answers::new(standard, dark, Choice::HatDecides).unwrap();
            for lang in Lang::ALL {
                assert_private(editions.get(lang), &answers);
            }
        }
    }

    // SC-4
    #[test]
    fn dark_reasons_become_the_neutral_lines_of_the_house() {
        let editions = editions();
        for domain in Lang::ALL.map(|lang| &editions.get(lang).domain) {
            let profile = score(domain, &all_dark(domain));
            assert_eq!(profile.sorted, House::Slytherin);
            for reason in profile.top_reasons {
                assert!(reason.unwrap().0.index() >= STANDARD_TRAITS);
            }
            let also = &domain.content.house(House::Slytherin).also;
            assert_eq!(reasons(domain, &profile), also.each_ref());
        }
    }

    // SC-2, SC-7
    #[test]
    fn a_card_shows_its_parts_in_order_in_every_language() {
        let editions = editions();
        for ed in Lang::ALL.map(|lang| editions.get(lang)) {
            for answers in golden(&ed.domain) {
                check_parts(ed, &score(&ed.domain, &answers));
            }
        }
    }

    fn check_parts(ed: &Edition, profile: &Profile) {
        let card = ShareCard::new(ed, profile);
        assert_eq!(card.reasons.len(), 3);
        let copy = ed.domain.content.house(profile.sorted);
        assert_eq!(
            [card.welcome.0, card.welcome.1].concat(),
            copy.description[0]
        );
        assert!(card.welcome.0.ends_with('.') && !card.welcome.1.is_empty());

        let text = markup(ed, profile);
        let name = ed.domain.house_name(&profile.sorted);
        let mut from = 0;
        for part in [
            "<template",
            &format!("<h1>{name}</h1>"),
            &ed.ui.result.matches,
            &ed.ui.result.strengths,
            &copy.strengths[0],
            &copy.strengths[2],
            &ed.ui.result.why(name),
            card.reasons[0],
            card.reasons[2],
            &ed.ui.result.welcome(name),
            card.welcome.0,
            &ed.ui.card.notice,
            "</template>",
        ] {
            let found = text[from..].find(part);
            from += found.unwrap_or_else(|| panic!("{part:?} is missing or too early"));
        }
    }

    // SC-6: a script shows the section, so without JavaScript it stays hidden.
    #[test]
    fn the_section_starts_hidden() {
        let editions = editions();
        let ed = editions.get(Lang::English);
        let text = markup(ed, &score(&ed.domain, &testdata::lion(&ed.domain)));
        let (tag, _) = text.split_once('>').unwrap();
        assert!(tag.starts_with("<section") && tag.ends_with(" hidden"));
    }
}

//! The wizard card (CR-007): the text of a result picture that is safe to share.
//!
//! The browser draws the picture from this text (`static/js/share-card.js`). [`ShareCard`] renders its
//! own template, so the markup can only show what is in these fields. Keep it that way: never add a
//! trait, a score, a percentile, the mode, a result code or an answer (SC-3).

use askama::Template;

use super::result_page::{Match, matches};
use crate::domain::{
    Domain,
    model::{House, STANDARD_TRAITS},
    scoring::Profile,
};

#[derive(Template)]
#[template(path = "_share_card.html")]
pub struct ShareCard<'a> {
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
    pub fn new(domain: &'a Domain, profile: &Profile) -> Self {
        let copy = domain.content.house(profile.sorted);
        Self {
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
        code,
        model::{Answers, Choice, DARK_ITEMS, STANDARD_ITEMS, Trait},
        scoring::score,
        testdata,
    };

    /// The content rules, the adults-only parts, and everything else that SC-3 names.
    const NEVER: [&str; 24] = [
        "psychopath",
        "narcissis",
        "manipulat",
        "machiavel",
        "evil",
        "dark",
        "triad",
        "neurotic",
        "anxious",
        "blood",
        "shadow",
        "standard",
        "extended",
        "confidence",
        "squints",
        "percentile",
        "% of people",
        "higher than",
        "lower than",
        "research",
        "subclinical",
        "hatstall",
        "/r/",
        "http",
    ];

    fn domain() -> Domain {
        Domain::load().unwrap()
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
    fn markup(domain: &Domain, profile: &Profile) -> String {
        let html = ShareCard::new(domain, profile).render().unwrap();
        let mut pieces = html.split("/static/");
        let mut text = pieces.next().unwrap().to_owned();
        for piece in pieces {
            text.push_str(piece.split_once('"').unwrap().1);
        }
        text.replace("&#39;", "'")
    }

    fn numbers(text: &str) -> Vec<u8> {
        text.replace("h1>", "")
            .replace("h2>", "")
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|digits| digits.parse().ok())
            .collect()
    }

    #[track_caller]
    fn assert_private(domain: &Domain, answers: &Answers) {
        let profile = score(domain, answers);
        let text = markup(domain, &profile);
        let lower = text.to_lowercase();

        for banned in NEVER {
            assert!(!lower.contains(banned), "{banned:?} in {text}");
        }
        for t in Trait::ALL {
            for name in [
                &domain.trait_names[t.index()],
                &domain.content.trait_copy(t).short,
            ] {
                assert!(!lower.contains(&name.to_lowercase()), "{name:?} in {text}");
            }
        }
        for t in &Trait::ALL[STANDARD_TRAITS..] {
            if let Some(link) = domain.content.house(profile.sorted).link(*t) {
                assert!(!text.contains(&link.text), "a dark reason in {text}");
            }
        }
        assert!(!text.contains(&code::encode(answers)));

        // The four matches are the only numbers. No score, percentile, answer or age can hide.
        let percents: Vec<u8> = matches(&profile).iter().map(|row| row.percent).collect();
        assert_eq!(numbers(&text), percents, "{text}");
    }

    // SC-3
    #[test]
    fn golden_cards_contain_nothing_private() {
        let domain = domain();
        for answers in golden(&domain) {
            assert_private(&domain, &answers);
        }
    }

    // SC-3, over a fixed pseudo-random walk through both modes.
    #[test]
    fn random_cards_contain_nothing_private() {
        let domain = domain();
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
            assert_private(&domain, &answers);
        }
    }

    // SC-4
    #[test]
    fn dark_reasons_become_the_neutral_lines_of_the_house() {
        let domain = domain();
        let profile = score(&domain, &all_dark(&domain));
        assert_eq!(profile.sorted, House::Slytherin);
        for reason in profile.top_reasons {
            assert!(reason.unwrap().0.index() >= STANDARD_TRAITS);
        }
        let also = &domain.content.house(House::Slytherin).also;
        assert_eq!(reasons(&domain, &profile), also.each_ref());
    }

    // SC-2
    #[test]
    fn a_card_shows_its_parts_in_order() {
        let domain = domain();
        for answers in golden(&domain) {
            let profile = score(&domain, &answers);
            let card = ShareCard::new(&domain, &profile);
            assert_eq!(card.reasons.len(), 3);
            let copy = domain.content.house(profile.sorted);
            assert_eq!(
                [card.welcome.0, card.welcome.1].concat(),
                copy.description[0]
            );
            assert!(card.welcome.0.ends_with('.'));

            let text = markup(&domain, &profile);
            let name = profile.sorted.name();
            let mut from = 0;
            for part in [
                "<template",
                &format!("<h1>{name}</h1>"),
                "Your match with each house",
                "What you bring",
                &copy.strengths[0],
                &copy.strengths[2],
                &format!("Why the Hat chose {name}"),
                card.reasons[0],
                card.reasons[2],
                &format!("Welcome to {name}"),
                card.welcome.0,
                "unofficial fan project",
                "not a diagnosis",
                "</template>",
            ] {
                let found = text[from..].find(part);
                from += found.unwrap_or_else(|| panic!("{part:?} is missing or too early"));
            }
        }
    }

    // SC-6: a script shows the section, so without JavaScript it stays hidden.
    #[test]
    fn the_section_starts_hidden() {
        let domain = domain();
        let text = markup(&domain, &score(&domain, &testdata::lion(&domain)));
        let (tag, _) = text.split_once('>').unwrap();
        assert!(tag.starts_with("<section") && tag.ends_with(" hidden"));
    }
}

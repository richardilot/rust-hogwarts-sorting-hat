//! The written copy from `data/content.toml`: houses, traits, the Hat's lines, the Shadow Side.

use std::collections::HashMap;

use serde::Deserialize;

use super::{
    data::{DataError, ModeScoring, ensure, invalid},
    explain::{Shadow, ShadowIntensity},
    mode::Mode,
    model::{HOUSES, House, TRAITS, Trait},
};

// ── The file as written ─────────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawContent {
    houses: HashMap<String, RawHouse>,
    traits: HashMap<String, TraitCopy>,
    hat: HatCopy,
    quiz_lines: RawQuizLines,
    shadow_intensity: IntensityCopy,
    shadow: HashMap<String, ShadowCopy>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHouse {
    tagline: String,
    description: [String; 2],
    strengths: [String; 3],
    watch_out: String,
    closing: String,
    also: [String; 3],
    links: HashMap<String, Link>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawQuizLines {
    standard: Vec<QuizLine>,
    extended: Vec<QuizLine>,
}

// ── The validated copy ──────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct HouseCopy {
    pub tagline: String,
    pub description: [String; 2],
    pub strengths: [String; 3],
    /// One gentle line, always shown after the strengths (02 §8.2).
    pub watch_out: String,
    /// The Hat's last thought before it shouts.
    pub closing: String,
    /// Fill empty places among the top three reasons (02 §8.1).
    pub also: [String; 3],
    /// Present exactly for the traits that have a weight for this house in either mode.
    links: [Option<Link>; TRAITS],
}

impl HouseCopy {
    pub const fn link(&self, measured: Trait) -> Option<&Link> {
        self.links[measured.index()].as_ref()
    }
}

/// Why one trait fits one house.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub text: String,
    /// What the Hat mutters about it at the reveal.
    pub hat: String,
    /// The studies behind the link. `None` marks a design hypothesis.
    pub research: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraitCopy {
    /// Label on the chart.
    pub short: String,
    pub meaning: String,
    high: String,
    middle: String,
    low: String,
}

impl TraitCopy {
    /// The outer thirds of the population count as high and low.
    pub fn describe(&self, percentile: f32) -> &str {
        if percentile >= 200.0 / 3.0 {
            &self.high
        } else if percentile <= 100.0 / 3.0 {
            &self.low
        } else {
            &self.middle
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HatCopy {
    /// For profiles with fewer than two positive reasons.
    pub fallback: [String; 2],
    pub hatstall: String,
    /// For nearly uniform answers (FR-20).
    pub uniform: String,
}

/// FR-28: a line the Hat says when question `at` is on screen, whatever was answered before.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuizLine {
    at: usize,
    line: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntensityCopy {
    faint: String,
    stirring: String,
    strong: String,
}

impl IntensityCopy {
    pub fn for_intensity(&self, intensity: ShadowIntensity) -> &str {
        match intensity {
            ShadowIntensity::Faint => &self.faint,
            ShadowIntensity::Stirring => &self.stirring,
            ShadowIntensity::Strong => &self.strong,
        }
    }
}

/// What drives a house's Shadow Side. The same word in every data file; pages translate it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ShadowKind {
    /// Dominance or harm.
    Dark,
    /// Fixation.
    Obsession,
}

/// One Shadow Side: lore, not measurement (02 §11.7).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowCopy {
    pub kind: ShadowKind,
    pub name: String,
    pub anchor: String,
    pub evidence: String,
    faint: String,
    stirring: String,
    strong: String,
}

impl ShadowCopy {
    pub fn for_intensity(&self, intensity: ShadowIntensity) -> &str {
        match intensity {
            ShadowIntensity::Faint => &self.faint,
            ShadowIntensity::Stirring => &self.stirring,
            ShadowIntensity::Strong => &self.strong,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Content {
    houses: [HouseCopy; HOUSES],
    traits: [TraitCopy; TRAITS],
    pub hat: HatCopy,
    standard_lines: Vec<QuizLine>,
    extended_lines: Vec<QuizLine>,
    pub shadow_intensity: IntensityCopy,
    shadows: [ShadowCopy; HOUSES],
    borrowed_courage: ShadowCopy,
}

impl Content {
    pub(super) fn validate(
        raw: RawContent,
        standard: &ModeScoring,
        extended: &ModeScoring,
    ) -> Result<Self, DataError> {
        let RawContent {
            mut houses,
            mut traits,
            mut shadow,
            ..
        } = raw;
        let borrowed_courage = take(&mut shadow, "gryffindor_borrowed")?;

        let mut house_copy = Vec::with_capacity(HOUSES);
        let mut shadows = Vec::with_capacity(HOUSES);
        for house in House::ALL {
            let has_weight = |t: Trait| {
                [standard, extended]
                    .iter()
                    .any(|scoring| scoring.weights[house.index()][t.index()] != 0.0)
            };
            let RawHouse {
                tagline,
                description,
                strengths,
                watch_out,
                closing,
                also,
                links,
            } = take(&mut houses, house.slug())?;
            house_copy.push(HouseCopy {
                tagline,
                description,
                strengths,
                watch_out,
                closing,
                also,
                links: house_links(house, links, has_weight)?,
            });
            shadows.push(take(&mut shadow, house.slug())?);
        }

        let mut trait_copy = Vec::with_capacity(TRAITS);
        for t in Trait::ALL {
            trait_copy.push(take(&mut traits, t.key())?);
        }
        ensure(
            houses.is_empty() && traits.is_empty() && shadow.is_empty(),
            "content: unknown house, trait or shadow",
        )?;

        validate_lines(Mode::Standard, &raw.quiz_lines.standard)?;
        validate_lines(Mode::Extended, &raw.quiz_lines.extended)?;

        Ok(Self {
            houses: exactly(house_copy)?,
            traits: exactly(trait_copy)?,
            hat: raw.hat,
            standard_lines: raw.quiz_lines.standard,
            extended_lines: raw.quiz_lines.extended,
            shadow_intensity: raw.shadow_intensity,
            shadows: exactly(shadows)?,
            borrowed_courage,
        })
    }

    pub const fn house(&self, house: House) -> &HouseCopy {
        &self.houses[house.index()]
    }

    pub const fn trait_copy(&self, measured: Trait) -> &TraitCopy {
        &self.traits[measured.index()]
    }

    pub const fn shadow(&self, shadow: &Shadow) -> &ShadowCopy {
        if shadow.borrowed_courage {
            &self.borrowed_courage
        } else {
            &self.shadows[shadow.house.index()]
        }
    }

    /// FR-28, 02 §5b: the line depends on the mode and the question number. Answers are not an
    /// input, so the Hat cannot react to them.
    pub fn quiz_line(&self, mode: Mode, question: usize) -> Option<&str> {
        let lines = match mode {
            Mode::Standard => &self.standard_lines,
            Mode::Extended => &self.extended_lines,
        };
        let found = lines.iter().find(|line| line.at == question)?;
        Some(&found.line)
    }
}

fn take<T>(map: &mut HashMap<String, T>, key: &str) -> Result<T, DataError> {
    map.remove(key)
        .ok_or_else(|| DataError::Invalid(format!("content: {key} is missing")))
}

fn exactly<T, const N: usize>(list: Vec<T>) -> Result<[T; N], DataError> {
    list.try_into()
        .map_err(|_| DataError::Invalid(format!("content: expected {N} entries")))
}

/// Every weighted trait needs a link sentence, and no other trait may have one.
fn house_links(
    house: House,
    mut raw: HashMap<String, Link>,
    has_weight: impl Fn(Trait) -> bool,
) -> Result<[Option<Link>; TRAITS], DataError> {
    let mut links = [const { None }; TRAITS];
    for t in Trait::ALL {
        let link = raw.remove(t.key());
        ensure(
            link.is_some() == has_weight(t),
            format!(
                "content: {} needs a link for {} exactly when it has a weight",
                house.name(),
                t.key()
            ),
        )?;
        links[t.index()] = link;
    }
    if raw.is_empty() {
        Ok(links)
    } else {
        invalid(format!("content: {} links an unknown trait", house.name()))
    }
}

fn validate_lines(mode: Mode, lines: &[QuizLine]) -> Result<(), DataError> {
    ensure(
        lines
            .iter()
            .all(|l| (1..=mode.question_count()).contains(&l.at))
            && lines.windows(2).all(|pair| pair[0].at < pair[1].at),
        "content: quiz lines must be in order and belong to a question",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Domain, Lang};

    /// Banned words, in the same meaning as the English lists below (CR-006). Parts of words count,
    /// so "narcis" also finds "narcistisch". In Dutch, "kwaadaardig", "boosaardig" and "slechterik"
    /// stand for "evil"; in Indonesian "jahat".
    struct Banned {
        standard: &'static [&'static str],
        extended: &'static [&'static str],
        /// How every Shadow Side story starts: hypothetical, never "you are" (02 §11.7).
        story_start: &'static str,
    }

    fn banned(lang: Lang) -> Banned {
        match lang {
            Lang::English => Banned {
                standard: &NEVER_IN_STANDARD,
                extended: &NEVER_IN_EXTENDED,
                story_start: "If the dark ever came calling",
            },
            Lang::Indonesian => Banned {
                standard: &[
                    "psikopat",
                    "narsis",
                    "manipul",
                    "jahat",
                    "gelap",
                    "neurotik",
                    "cemas",
                    "machiavel",
                    "darah",
                ],
                extended: &["jahat", "darah", "monster", "sakit jiwa", "pelahap maut"],
                story_start: "Andai kegelapan memanggil",
            },
            Lang::Dutch => Banned {
                standard: &[
                    "psychopa",
                    "narcis",
                    "manipul",
                    "kwaadaardig",
                    "boosaardig",
                    "slechterik",
                    "duister",
                    "neurotisch",
                    "angstig",
                    "machiavel",
                    "bloed",
                ],
                extended: &[
                    "kwaadaardig",
                    "boosaardig",
                    "slechterik",
                    "bloed",
                    "monster",
                    "ziek",
                    "dooddoener",
                ],
                story_start: "Als het duister je ooit riep",
            },
        }
    }

    fn load(lang: Lang) -> Domain {
        Domain::load_in(lang).unwrap()
    }

    const CONTENT_TOML: &str = include_str!("../../data/content.toml");

    /// 02 §8.2. "dark" and "anxious" are banned from Standard pages only.
    const NEVER_IN_STANDARD: [&str; 9] = [
        "psychopath",
        "narcissis",
        "manipulat",
        "evil",
        "dark",
        "neurotic",
        "anxious",
        "machiavel",
        "blood",
    ];
    /// 02 §11.8
    const NEVER_IN_EXTENDED: [&str; 6] = [
        "evil",
        "blood",
        "mudblood",
        "monster",
        "sick",
        "you are a death eater",
    ];
    /// Whole words, in lower case.
    const CHARACTERS: [&str; 43] = [
        "harry",
        "potter",
        "hermione",
        "granger",
        "ron",
        "weasley",
        "ginny",
        "dumbledore",
        "albus",
        "snape",
        "severus",
        "voldemort",
        "riddle",
        "malfoy",
        "draco",
        "lucius",
        "bellatrix",
        "lestrange",
        "sirius",
        "lupin",
        "hagrid",
        "neville",
        "longbottom",
        "luna",
        "lovegood",
        "cedric",
        "diggory",
        "pettigrew",
        "quirrell",
        "mcgonagall",
        "godric",
        "helga",
        "rowena",
        "salazar",
        // Dutch names
        "hermelien",
        "griffel",
        "wemel",
        "perkamentus",
        "sneep",
        "malfidus",
        "lubbermans",
        "leeflang",
        "anderling",
    ];

    fn words(text: &str) -> impl Iterator<Item = String> {
        text.split(|c: char| !c.is_alphabetic())
            .map(str::to_lowercase)
    }

    #[track_caller]
    fn lint(texts: &[&str], banned: &[&str]) {
        for text in texts {
            assert!(!text.trim().is_empty(), "empty copy");
            let lower = text.to_lowercase();
            for word in banned {
                assert!(!lower.contains(word), "{word:?} in {text:?}");
            }
            for word in words(text) {
                assert!(!CHARACTERS.contains(&&*word), "{word:?} in {text:?}");
            }
        }
    }

    fn link_texts(content: &Content, traits: &[Trait]) -> Vec<String> {
        House::ALL
            .iter()
            .flat_map(|&house| {
                traits
                    .iter()
                    .filter_map(move |&t| content.house(house).link(t))
            })
            .flat_map(|link| [link.text.clone(), link.hat.clone()])
            .collect()
    }

    fn trait_texts(content: &Content, traits: &[Trait]) -> Vec<String> {
        traits
            .iter()
            .map(|&t| content.trait_copy(t))
            .flat_map(|copy| {
                [
                    &copy.short,
                    &copy.meaning,
                    &copy.high,
                    &copy.middle,
                    &copy.low,
                ]
            })
            .cloned()
            .collect()
    }

    fn refs(texts: &[String]) -> Vec<&str> {
        texts.iter().map(String::as_str).collect()
    }

    // NFR-U1
    #[test]
    fn standard_copy_follows_the_tone_rules() {
        for lang in Lang::ALL {
            check_standard_copy(&load(lang).content, banned(lang).standard);
        }
    }

    fn check_standard_copy(content: &Content, banned: &[&str]) {
        let (standard, _) = Trait::ALL.split_at(7);
        let mut texts = link_texts(content, standard);
        texts.extend(trait_texts(content, standard));
        for copy in &content.houses {
            texts.extend([&copy.tagline, &copy.watch_out, &copy.closing].map(String::clone));
            texts.extend(copy.description.iter().chain(&copy.strengths).cloned());
            texts.extend(copy.also.iter().cloned());
        }
        texts.extend(content.hat.fallback.iter().cloned());
        texts.extend([&content.hat.hatstall, &content.hat.uniform].map(String::clone));
        lint(&refs(&texts), banned);
    }

    // NFR-U1, 02 §11.8
    #[test]
    fn extended_copy_follows_the_tone_rules() {
        for lang in Lang::ALL {
            check_extended_copy(&load(lang).content, &banned(lang));
        }
    }

    fn check_extended_copy(content: &Content, banned: &Banned) {
        let (_, dark) = Trait::ALL.split_at(7);
        let mut texts = link_texts(content, dark);
        texts.extend(trait_texts(content, dark));
        let mut snippets = 0;
        for shadow in content.shadows.iter().chain([&content.borrowed_courage]) {
            texts.extend([&shadow.name, &shadow.anchor, &shadow.evidence].map(String::clone));
            for snippet in [&shadow.faint, &shadow.stirring, &shadow.strong] {
                // Always hypothetical, never "you are".
                assert!(snippet.starts_with(banned.story_start));
                texts.push(snippet.clone());
                snippets += 1;
            }
        }
        assert_eq!(snippets, 15);
        let intensity = &content.shadow_intensity;
        texts.extend([&intensity.faint, &intensity.stirring, &intensity.strong].map(String::clone));
        lint(&refs(&texts), banned.extended);
    }

    // FR-28, FR-13: nothing the Hat says before the reveal may hint at a house or a trait.
    #[test]
    fn quiz_lines_are_neutral() {
        for lang in Lang::ALL {
            check_quiz_lines(&load(lang), banned(lang).standard);
        }
    }

    fn check_quiz_lines(domain: &Domain, never: &[&str]) {
        let mut hints: Vec<String> = House::ALL
            .iter()
            .flat_map(|h| [h.name(), domain.house_name(h)])
            .map(str::to_lowercase)
            .collect();
        for t in Trait::ALL {
            for name in [
                &domain.trait_names[t.index()],
                &domain.content.trait_copy(t).short,
            ] {
                hints.push(name.to_lowercase());
                hints.extend(words(name).filter(|word| word.len() > 3));
            }
        }
        let banned: Vec<&str> = hints
            .iter()
            .map(String::as_str)
            .chain(never.iter().copied())
            .collect();

        for mode in [Mode::Standard, Mode::Extended] {
            let lines: Vec<&str> = (1..=mode.question_count())
                .filter_map(|question| domain.content.quiz_line(mode, question))
                .collect();
            assert_eq!(lines.len(), 5);
            lint(&lines, &banned);
            assert!(domain.content.quiz_line(mode, 1).is_some());
            assert!(
                domain
                    .content
                    .quiz_line(mode, mode.question_count())
                    .is_some()
            );
        }
    }

    /// The Hat may not give the house away before it shouts.
    #[test]
    fn the_hats_thoughts_do_not_name_a_house() {
        for lang in Lang::ALL {
            check_thoughts(&load(lang));
        }
    }

    fn check_thoughts(domain: &Domain) {
        let content = &domain.content;
        let hat = &content.hat;
        let links = House::ALL.into_iter().flat_map(|house| {
            let copy = content.house(house);
            let thoughts = Trait::ALL.into_iter().filter_map(|t| copy.link(t));
            thoughts.map(|link| &link.hat).chain([&copy.closing])
        });
        for line in links
            .chain(&hat.fallback)
            .chain([&hat.hatstall, &hat.uniform])
        {
            for house in House::ALL {
                assert!(!line.contains(house.name()), "{line}");
                assert!(!line.contains(domain.house_name(&house)), "{line}");
            }
        }
    }

    /// CR-006: a translation changes words, never what they rest on or when they appear.
    #[test]
    fn translations_match_the_original_in_everything_but_words() {
        let english = load(Lang::English);
        for lang in [Lang::Indonesian, Lang::Dutch] {
            let translated = load(lang);
            for house in House::ALL {
                let copies = [&english, &translated].map(|d| d.content.house(house));
                for t in Trait::ALL {
                    let [ours, theirs] = copies.map(|copy| copy.link(t));
                    assert_eq!(ours.is_some(), theirs.is_some());
                    if let (Some(ours), Some(theirs)) = (ours, theirs) {
                        assert_eq!(ours.research, theirs.research, "{lang:?} {house:?} {t:?}");
                        assert_ne!(ours.text, theirs.text, "{lang:?} {house:?} {t:?}");
                    }
                }
                let kinds = [&english, &translated].map(|d| d.content.shadows[house.index()].kind);
                assert_eq!(kinds[0], kinds[1]);
            }
            for mode in [Mode::Standard, Mode::Extended] {
                for question in 1..=mode.question_count() {
                    let [ours, theirs] = [&english, &translated]
                        .map(|d| d.content.quiz_line(mode, question).is_some());
                    assert_eq!(ours, theirs, "{lang:?} {question}");
                }
            }
        }
    }

    #[test]
    fn trait_descriptions_use_the_outer_thirds() {
        let content = Domain::load().unwrap().content;
        let copy = content.trait_copy(Trait::Bravery);
        assert_eq!(copy.describe(90.0), copy.high);
        assert_eq!(copy.describe(50.0), copy.middle);
        assert_eq!(copy.describe(10.0), copy.low);
    }

    #[track_caller]
    fn assert_rejected(from: &str, to: &str, expected: &str) {
        assert!(CONTENT_TOML.contains(from));
        let error = Domain::with_content(&CONTENT_TOML.replacen(from, to, 1)).unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }

    #[test]
    fn broken_content_is_rejected() {
        assert_rejected("links.ES]", "links.O]", "exactly when it has a weight");
        assert_rejected("links.ES]", "links.owl]", "exactly when it has a weight");
        assert_rejected("[houses.ravenclaw]", "[houses.owlery]", "missing field");
        assert_rejected("[traits.B]", "[traits.Z]", "B is missing");
        assert_rejected("at = 11", "at = 42", "quiz lines");
        assert_rejected("at = 11", "at = 1", "quiz lines");
        assert_rejected("kind = \"Dark\"", "kind = \"Grim\"", "unknown variant");
        assert_rejected("hatstall =", "hatstal =", "content.toml");
        assert_rejected("[shadow.slytherin]", "[shadow.owl]", "slytherin is missing");
    }
}

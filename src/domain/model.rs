//! The basic vocabulary: traits, houses, items and answers.

use super::mode::Mode;

/// Scored items in the Standard quiz.
pub const STANDARD_ITEMS: usize = 40;
/// Extra Short Dark Triad items in the Extended quiz.
pub const DARK_ITEMS: usize = 27;
/// Seven Standard traits plus the three of the Dark Triad.
pub const TRAITS: usize = 10;
/// Traits measured by the Standard quiz.
pub const STANDARD_TRAITS: usize = 7;
pub const HOUSES: usize = 4;

/// The discriminant is the trait's index in every array, in `scoring.toml` order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trait {
    Extraversion,
    Agreeableness,
    Conscientiousness,
    EmotionalStability,
    Openness,
    HonestyHumility,
    Bravery,
    Machiavellianism,
    Narcissism,
    Psychopathy,
}

impl Trait {
    pub const ALL: [Self; TRAITS] = [
        Self::Extraversion,
        Self::Agreeableness,
        Self::Conscientiousness,
        Self::EmotionalStability,
        Self::Openness,
        Self::HonestyHumility,
        Self::Bravery,
        Self::Machiavellianism,
        Self::Narcissism,
        Self::Psychopathy,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// The short key used in `data/*.toml`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Extraversion => "E",
            Self::Agreeableness => "A",
            Self::Conscientiousness => "C",
            Self::EmotionalStability => "ES",
            Self::Openness => "O",
            Self::HonestyHumility => "H",
            Self::Bravery => "B",
            Self::Machiavellianism => "M",
            Self::Narcissism => "N",
            Self::Psychopathy => "P",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }
}

/// The discriminant is the house's index in every array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum House {
    Gryffindor,
    Hufflepuff,
    Ravenclaw,
    Slytherin,
}

impl House {
    pub const ALL: [Self; HOUSES] = [
        Self::Gryffindor,
        Self::Hufflepuff,
        Self::Ravenclaw,
        Self::Slytherin,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Gryffindor => "Gryffindor",
            Self::Hufflepuff => "Hufflepuff",
            Self::Ravenclaw => "Ravenclaw",
            Self::Slytherin => "Slytherin",
        }
    }

    /// The name in data keys, CSS hooks and file names.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Gryffindor => "gryffindor",
            Self::Hufflepuff => "hufflepuff",
            Self::Ravenclaw => "ravenclaw",
            Self::Slytherin => "slytherin",
        }
    }
}

/// Whether agreeing with an item raises or lowers its trait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Plus,
    Minus,
}

impl Key {
    /// Turns a response of 1–5 into a score of 1–5 for the trait (02 §3).
    pub const fn score(self, response: u8) -> u8 {
        match self {
            Self::Plus => response,
            Self::Minus => 6 - response,
        }
    }
}

/// One questionnaire item, verbatim from its published source (C-03).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub measures: Trait,
    pub key: Key,
    pub text: String,
    /// Human-readable name of the source inventory (FR-13).
    pub source_label: String,
    /// A narrower label for the answer breakdown (FR-11).
    pub facet: Option<String>,
    /// Who translated the text (CR-006). `None` for the English original.
    pub translator: Option<String>,
    pub verified: bool,
}

/// The answer to the Hat's Question (FR-06). It only ever breaks near-ties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    HatDecides,
    Prefer(House),
}

impl Choice {
    /// 0 = let the Hat decide, 1–4 = the houses in order.
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::HatDecides),
            _ => House::ALL
                .get(usize::from(byte) - 1)
                .map(|&house| Self::Prefer(house)),
        }
    }

    pub const fn to_byte(self) -> u8 {
        match self {
            Self::HatDecides => 0,
            Self::Prefer(house) => house as u8 + 1,
        }
    }
}

/// A complete set of answers. Private fields guarantee that every response is 1–5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answers {
    standard: [u8; STANDARD_ITEMS],
    dark: Option<[u8; DARK_ITEMS]>,
    choice: Choice,
}

impl Answers {
    /// Returns `None` if any response is outside 1–5. `dark` is present only in Extended mode.
    pub fn new(
        standard: [u8; STANDARD_ITEMS],
        dark: Option<[u8; DARK_ITEMS]>,
        choice: Choice,
    ) -> Option<Self> {
        let mut responses = standard.iter().chain(dark.iter().flatten());
        responses
            .all(|response| (1..=5).contains(response))
            .then_some(Self {
                standard,
                dark,
                choice,
            })
    }

    pub const fn standard(&self) -> &[u8; STANDARD_ITEMS] {
        &self.standard
    }

    pub const fn dark(&self) -> Option<&[u8; DARK_ITEMS]> {
        self.dark.as_ref()
    }

    pub const fn choice(&self) -> Choice {
        self.choice
    }

    pub const fn mode(&self) -> Mode {
        match self.dark {
            Some(_) => Mode::Extended,
            None => Mode::Standard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_match_positions() {
        for (i, t) in Trait::ALL.into_iter().enumerate() {
            assert_eq!(t.index(), i);
            assert_eq!(Trait::from_key(t.key()), Some(t));
        }
        for (i, house) in House::ALL.into_iter().enumerate() {
            assert_eq!(house.index(), i);
        }
    }

    #[test]
    fn choice_bytes_round_trip_and_stop_at_four() {
        for byte in 0..=4 {
            assert_eq!(Choice::from_byte(byte).unwrap().to_byte(), byte);
        }
        assert_eq!(Choice::from_byte(5), None);
        assert_eq!(Choice::from_byte(255), None);
    }

    #[test]
    fn answers_reject_responses_outside_the_scale() {
        let mut standard = [3; STANDARD_ITEMS];
        assert!(Answers::new(standard, None, Choice::HatDecides).is_some());
        assert!(Answers::new(standard, Some([6; DARK_ITEMS]), Choice::HatDecides).is_none());
        standard[7] = 0;
        assert!(Answers::new(standard, None, Choice::HatDecides).is_none());
    }
}

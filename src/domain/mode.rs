//! The two quizzes (02 §11).

use super::model::{DARK_ITEMS, STANDARD_ITEMS};

/// Which quiz is being taken. Extended is opt-in and for adults only (ADR-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    Standard,
    Extended,
}

impl Mode {
    /// Scored items.
    pub const fn item_count(self) -> usize {
        match self {
            Self::Standard => STANDARD_ITEMS,
            Self::Extended => STANDARD_ITEMS + DARK_ITEMS,
        }
    }

    /// Everything the visitor answers: the scored items plus the Hat's Question (FR-04).
    pub const fn question_count(self) -> usize {
        self.item_count() + 1
    }

    /// The value of the form field `m`.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Standard => "s",
            Self::Extended => "x",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "s" => Some(Self::Standard),
            "x" => Some(Self::Extended),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_counts_match_the_specification() {
        assert_eq!(Mode::Standard.question_count(), 41);
        assert_eq!(Mode::Extended.question_count(), 68);
    }

    #[test]
    fn form_codes_round_trip() {
        for mode in [Mode::Standard, Mode::Extended] {
            assert_eq!(Mode::from_code(mode.code()), Some(mode));
        }
        assert_eq!(Mode::from_code("S"), None);
        assert_eq!(Mode::from_code(""), None);
    }
}

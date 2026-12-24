//! Result codes and the quiz state (02 §6, §11.5). 🎓 `learn` exercise 3.
//!
//! A result code *is* the result: it holds every answer, so the server stores nothing (FR-09).
//!
//! | Version | Bytes | Characters |
//! |---|---|---|
//! | 1 Standard | version, choice, 40 answers as a little-endian `u128` | 24 |
//! | 2 Extended | the same, then 27 answers as a little-endian `u64` | 35 |
//!
//! Each answer is one base-5 digit, `response − 1`, with the first answer least significant.

use std::fmt;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

use super::{
    mode::Mode,
    model::{Answers, Choice, DARK_ITEMS, STANDARD_ITEMS},
};

const VERSION_STANDARD: u8 = 1;
const VERSION_EXTENDED: u8 = 2;
const STANDARD_CODE_CHARS: usize = 24;
const EXTENDED_CODE_CHARS: usize = 35;
const EXTENDED_CODE_BYTES: usize = 26;

const MAX_ANSWERS: usize = STANDARD_ITEMS + DARK_ITEMS;

/// Why a result code was rejected (FR-17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeError {
    Length,
    /// Not base64url.
    Encoding,
    /// Unknown version, or one that does not fit the length.
    Version,
    Choice,
    /// The packed number is too large to be a set of answers.
    Answers,
}

/// Packs a complete set of answers into a URL-safe code.
pub fn encode(answers: &Answers) -> String {
    let version = match answers.mode() {
        Mode::Standard => VERSION_STANDARD,
        Mode::Extended => VERSION_EXTENDED,
    };

    let mut bytes = Vec::with_capacity(EXTENDED_CODE_BYTES);
    bytes.push(version);
    bytes.push(answers.choice().to_byte());
    bytes.extend(pack(answers.standard()).to_le_bytes());
    if let Some(dark) = answers.dark() {
        // 5^27 < 2^64, so the upper half is always zero.
        bytes.extend((pack(dark) as u64).to_le_bytes());
    }
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Unpacks a code, rejecting anything that `encode` could not have produced.
pub fn decode(code: &str) -> Result<Answers, CodeError> {
    if ![STANDARD_CODE_CHARS, EXTENDED_CODE_CHARS].contains(&code.len()) {
        return Err(CodeError::Length);
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(code)
        .map_err(|_| CodeError::Encoding)?;

    let (&[version, choice], rest) = bytes.split_first_chunk().ok_or(CodeError::Length)?;
    let (&standard, rest) = rest.split_first_chunk().ok_or(CodeError::Length)?;
    let dark = match (version, rest) {
        (VERSION_STANDARD, []) => None,
        (VERSION_EXTENDED, rest) => {
            let packed = rest.try_into().map_err(|_| CodeError::Version)?;
            Some(unpack(u64::from_le_bytes(packed).into())?)
        }
        _ => return Err(CodeError::Version),
    };

    let choice = Choice::from_byte(choice).ok_or(CodeError::Choice)?;
    let standard = unpack(u128::from_le_bytes(standard))?;
    Answers::new(standard, dark, choice).ok_or(CodeError::Answers)
}

/// Responses 1–5 → one base-5 number. The last answer becomes the most significant digit.
fn pack(responses: &[u8]) -> u128 {
    responses
        .iter()
        .rev()
        .fold(0, |value, &response| value * 5 + u128::from(response - 1))
}

/// The inverse of `pack`. Anything left after `N` digits means the number was too large.
fn unpack<const N: usize>(mut value: u128) -> Result<[u8; N], CodeError> {
    let mut responses = [0; N];
    for response in &mut responses {
        *response = (value % 5) as u8 + 1;
        value /= 5;
    }
    if value == 0 {
        Ok(responses)
    } else {
        Err(CodeError::Answers)
    }
}

/// The quiz state carried by the page is not a string of answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidState;

/// The answers given so far. It travels in a hidden form field as digits, such as `"3415"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuizState {
    mode: Mode,
    responses: [u8; MAX_ANSWERS],
    length: usize,
}

impl QuizState {
    pub const fn new(mode: Mode) -> Self {
        Self {
            mode,
            responses: [0; MAX_ANSWERS],
            length: 0,
        }
    }

    /// Accepts only the digits 1–5, and no more of them than the mode has items.
    pub fn parse(mode: Mode, digits: &str) -> Result<Self, InvalidState> {
        let mut state = Self::new(mode);
        for byte in digits.bytes() {
            state.push(byte.wrapping_sub(b'0'))?;
        }
        Ok(state)
    }

    /// Adds the next answer.
    pub fn push(&mut self, response: u8) -> Result<(), InvalidState> {
        if self.is_complete() || !(1..=5).contains(&response) {
            return Err(InvalidState);
        }
        self.responses[self.length] = response;
        self.length += 1;
        Ok(())
    }

    /// Removes and returns the latest answer, if there is one.
    pub fn pop(&mut self) -> Option<u8> {
        self.length = self.length.checked_sub(1)?;
        Some(self.responses[self.length])
    }

    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// How many items have been answered.
    pub const fn answered(&self) -> usize {
        self.length
    }

    /// Every scored item is answered, so only the Hat's Question is left.
    pub const fn is_complete(&self) -> bool {
        self.length == self.mode.item_count()
    }

    /// An Extended quiz with exactly the 40 Standard items answered (FR-23).
    pub const fn is_at_interlude(&self) -> bool {
        matches!(self.mode, Mode::Extended) && self.length == STANDARD_ITEMS
    }

    /// Adds the answer to the Hat's Question. `None` while items are still unanswered.
    pub fn finish(&self, choice: Choice) -> Option<Answers> {
        if !self.is_complete() {
            return None;
        }
        let (&standard, rest) = self.responses.split_first_chunk()?;
        let dark = match self.mode {
            Mode::Standard => None,
            Mode::Extended => Some(rest.try_into().ok()?),
        };
        Answers::new(standard, dark, choice)
    }
}

impl fmt::Display for QuizState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.responses[..self.length]
            .iter()
            .try_for_each(|response| write!(f, "{response}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{collection::vec, prelude::*};

    fn code_from(version: u8, choice: u8, standard: u128, dark: Option<u64>) -> String {
        let mut bytes = vec![version, choice];
        bytes.extend(standard.to_le_bytes());
        bytes.extend(dark.into_iter().flat_map(u64::to_le_bytes));
        URL_SAFE_NO_PAD.encode(bytes)
    }

    fn response() -> impl Strategy<Value = u8> {
        1_u8..=5
    }

    proptest! {
        #[test]
        fn v1_round_trips(
            standard in vec(response(), STANDARD_ITEMS),
            choice in 0_u8..=4,
        ) {
            let choice = Choice::from_byte(choice).unwrap();
            let answers = Answers::new(standard.try_into().unwrap(), None, choice).unwrap();
            let code = encode(&answers);
            prop_assert_eq!(code.len(), STANDARD_CODE_CHARS);
            prop_assert_eq!(decode(&code), Ok(answers));
        }

        #[test]
        fn v2_round_trips(
            standard in vec(response(), STANDARD_ITEMS),
            dark in vec(response(), DARK_ITEMS),
            choice in 0_u8..=4,
        ) {
            let choice = Choice::from_byte(choice).unwrap();
            let dark = Some(dark.try_into().unwrap());
            let answers = Answers::new(standard.try_into().unwrap(), dark, choice).unwrap();
            let code = encode(&answers);
            prop_assert_eq!(code.len(), EXTENDED_CODE_CHARS);
            prop_assert_eq!(decode(&code), Ok(answers));
        }

        #[test]
        fn arbitrary_text_never_panics_and_only_canonical_codes_decode(
            code in "[A-Za-z0-9_-]{24}|[A-Za-z0-9_-]{35}|\\PC{0,40}",
        ) {
            if let Ok(answers) = decode(&code) {
                prop_assert_eq!(encode(&answers), code);
            }
        }

        #[test]
        fn quiz_state_round_trips(digits in "[1-5]{0,67}") {
            let state = QuizState::parse(Mode::Extended, &digits).unwrap();
            prop_assert_eq!(state.answered(), digits.len());
            prop_assert_eq!(state.to_string(), digits);
        }
    }

    /// Pins the byte layout, so an accidental change cannot invalidate shared links.
    #[test]
    fn known_codes_never_change() {
        let ones = Answers::new([1; 40], None, Choice::HatDecides).unwrap();
        assert_eq!(encode(&ones), "AQAAAAAAAAAAAAAAAAAAAAAA");

        let mut first_is_two = [1; 40];
        first_is_two[0] = 2;
        let choice = Choice::from_byte(4).unwrap();
        let answers = Answers::new(first_is_two, Some([1; 27]), choice).unwrap();
        assert_eq!(encode(&answers), "AgQBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA");
    }

    #[test]
    fn v1_codes_decode_as_standard() {
        let answers = decode("AQAAAAAAAAAAAAAAAAAAAAAA").unwrap();
        assert_eq!(answers.mode(), Mode::Standard);
    }

    #[test]
    fn rejects_a_wrong_length() {
        for code in ["", "AQ", "AQAAAAAAAAAAAAAAAAAAAAA", &"A".repeat(36)] {
            assert_eq!(decode(code), Err(CodeError::Length));
        }
    }

    #[test]
    fn rejects_other_alphabets() {
        assert_eq!(decode("AQAAAAAAAAAAAAAAAAAAAA+/"), Err(CodeError::Encoding));
        assert_eq!(decode("AQAAAAAAAAAAAAAAAAAAAAA="), Err(CodeError::Encoding));
    }

    #[test]
    fn rejects_an_unknown_or_mismatched_version() {
        for (version, dark) in [(0, None), (2, None), (3, None), (1, Some(0)), (3, Some(0))] {
            assert_eq!(
                decode(&code_from(version, 0, 0, dark)),
                Err(CodeError::Version)
            );
        }
    }

    #[test]
    fn rejects_an_unknown_choice() {
        assert_eq!(decode(&code_from(1, 5, 0, None)), Err(CodeError::Choice));
        assert_eq!(
            decode(&code_from(2, 255, 0, Some(0))),
            Err(CodeError::Choice)
        );
    }

    #[test]
    fn v1_rejects_overflow() {
        let limit = 5_u128.pow(40);
        assert!(decode(&code_from(1, 0, limit - 1, None)).is_ok());
        for value in [limit, u128::MAX] {
            assert_eq!(
                decode(&code_from(1, 0, value, None)),
                Err(CodeError::Answers)
            );
        }
    }

    #[test]
    fn v2_rejects_overflow() {
        let limit = 5_u64.pow(27);
        assert!(decode(&code_from(2, 0, 0, Some(limit - 1))).is_ok());
        for value in [limit, u64::MAX] {
            assert_eq!(
                decode(&code_from(2, 0, 0, Some(value))),
                Err(CodeError::Answers)
            );
        }
    }

    #[test]
    fn quiz_state_rejects_bad_digits_and_too_many_answers() {
        for digits in ["0", "6", "12a", "1 2", "é", "-1"] {
            assert_eq!(QuizState::parse(Mode::Extended, digits), Err(InvalidState));
        }
        let forty = "3".repeat(40);
        assert!(
            QuizState::parse(Mode::Standard, &forty)
                .unwrap()
                .is_complete()
        );
        assert!(
            !QuizState::parse(Mode::Extended, &forty)
                .unwrap()
                .is_complete()
        );
        assert!(QuizState::parse(Mode::Standard, &"3".repeat(41)).is_err());
        assert!(QuizState::parse(Mode::Extended, &"3".repeat(67)).is_ok());
        assert!(QuizState::parse(Mode::Extended, &"3".repeat(68)).is_err());
    }

    #[test]
    fn pop_undoes_push() {
        let mut state = QuizState::parse(Mode::Standard, "34").unwrap();
        assert_eq!(state.pop(), Some(4));
        assert_eq!(state.to_string(), "3");
        assert_eq!(state.pop(), Some(3));
        assert_eq!(state.pop(), None);
    }

    #[test]
    fn only_a_complete_state_becomes_answers() {
        let choice = Choice::HatDecides;
        let almost = QuizState::parse(Mode::Standard, &"2".repeat(39)).unwrap();
        assert_eq!(almost.finish(choice), None);

        let digits = format!("{}{}", "2".repeat(40), "4".repeat(27));
        let answers = QuizState::parse(Mode::Extended, &digits)
            .unwrap()
            .finish(choice)
            .unwrap();
        assert_eq!(answers.standard(), &[2; 40]);
        assert_eq!(answers.dark(), Some(&[4; 27]));
    }
}

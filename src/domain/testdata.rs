//! Golden answer sets (06 §2), shared by unit tests, HTTP tests and benchmarks.

#![allow(clippy::expect_used)] // Never reached by a request.

use super::{
    Domain,
    model::{Answers, Choice, DARK_ITEMS, House, Item, STANDARD_ITEMS, Trait},
    scoring::score,
};

use Trait::{
    Agreeableness, Bravery, Conscientiousness, EmotionalStability, Extraversion, HonestyHumility,
    Openness,
};

/// Answers a block so that each item *scores* `level(trait)` after reverse-keying.
fn block<const N: usize>(items: &[Item], level: impl Fn(Trait) -> u8) -> [u8; N] {
    // Reversing twice gives the original, so `Key::score` also maps a score to its response.
    std::array::from_fn(|i| items[i].key.score(level(items[i].measures)))
}

fn standard(domain: &Domain, level: impl Fn(Trait) -> u8) -> [u8; STANDARD_ITEMS] {
    block(&domain.items, level)
}

fn build(
    standard: [u8; STANDARD_ITEMS],
    dark: Option<[u8; DARK_ITEMS]>,
    choice: Choice,
) -> Answers {
    Answers::new(standard, dark, choice).expect("golden answers are within 1–5")
}

fn extended(domain: &Domain, standard: [u8; STANDARD_ITEMS], dark_level: u8) -> Answers {
    let dark = block(&domain.dark_items, |_| dark_level);
    build(standard, Some(dark), Choice::HatDecides)
}

/// Every response is a literal 3.
pub fn neutral() -> Answers {
    build([3; STANDARD_ITEMS], None, Choice::HatDecides)
}

fn lion_block(domain: &Domain) -> [u8; STANDARD_ITEMS] {
    standard(domain, |t| match t {
        Extraversion | Bravery => 5,
        _ => 3,
    })
}

fn badger_block(domain: &Domain) -> [u8; STANDARD_ITEMS] {
    standard(domain, |t| match t {
        Agreeableness | HonestyHumility | Conscientiousness => 5,
        _ => 3,
    })
}

fn eagle_block(domain: &Domain) -> [u8; STANDARD_ITEMS] {
    standard(domain, |t| if t == Openness { 5 } else { 3 })
}

fn serpent_block(domain: &Domain) -> [u8; STANDARD_ITEMS] {
    standard(domain, |t| match t {
        HonestyHumility | Agreeableness => 1,
        Bravery | Extraversion => 4,
        _ => 3,
    })
}

pub fn lion(domain: &Domain) -> Answers {
    build(lion_block(domain), None, Choice::HatDecides)
}

pub fn badger(domain: &Domain) -> Answers {
    build(badger_block(domain), None, Choice::HatDecides)
}

pub fn eagle(domain: &Domain) -> Answers {
    build(eagle_block(domain), None, Choice::HatDecides)
}

pub fn serpent(domain: &Domain) -> Answers {
    build(serpent_block(domain), None, Choice::HatDecides)
}

pub fn x_serpent(domain: &Domain) -> Answers {
    extended(domain, serpent_block(domain), 5)
}

pub fn x_badger(domain: &Domain) -> Answers {
    extended(domain, badger_block(domain), 1)
}

pub fn x_lion_borrowed(domain: &Domain) -> Answers {
    let block = standard(domain, |t| match t {
        Extraversion | EmotionalStability => 5,
        _ => 3,
    });
    extended(domain, block, 1)
}

/// Standard answers whose top two houses are within the Hatstall margin, with the given choice.
///
/// They are found by walking a fixed pseudo-random sequence, so recalibrating the offsets cannot
/// silently turn a hand-made tie into a clear win.
fn tie(domain: &Domain, choose: impl Fn([House; 4]) -> Choice) -> Answers {
    let mut state = 42_u32;
    loop {
        let responses = std::array::from_fn(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) as u8 % 5 + 1
        });
        let profile = score(domain, &build(responses, None, Choice::HatDecides));
        if profile.hatstall {
            return build(responses, None, choose(profile.ranked));
        }
    }
}

/// A Hatstall in which the visitor hoped for the house ranked second.
pub fn tie_wish(domain: &Domain) -> Answers {
    tie(domain, |ranked| Choice::Prefer(ranked[1]))
}

/// A Hatstall in which the visitor hoped for a house outside the top two.
pub fn tie_nowish(domain: &Domain) -> Answers {
    tie(domain, |ranked| Choice::Prefer(ranked[3]))
}

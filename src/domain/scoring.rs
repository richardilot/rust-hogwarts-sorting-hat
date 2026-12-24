//! Answers in, profile out. The specification is 02 §§3–5a and §11.4. No heap allocation.

use super::{
    data::{Domain, ModeScoring},
    explain::{self, Shadow},
    model::{
        Answers, Choice, HOUSES, House, Item, Mode, STANDARD_ITEMS, STANDARD_TRAITS, TRAITS, Trait,
    },
    stats,
};

/// Straight-lining guard: this many identical answers out of 40 is suspicious (02 §5a).
const UNIFORM_ANSWERS: usize = 36;
const MIN_ANSWER_SD: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraitScore {
    /// Item mean after reverse-keying, 1–5.
    pub mean: f32,
    /// Percent of the maximum possible score, 0–100.
    pub pomp: f32,
    /// Standardised against the provisional norms, clamped to ±3.
    pub z: f32,
    /// Approximate percentile, 0–100.
    pub pct: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub mode: Mode,
    pub traits: [TraitScore; STANDARD_TRAITS],
    /// Machiavellianism, Narcissism, Psychopathy. Extended only.
    pub dark: Option<[TraitScore; TRAITS - STANDARD_TRAITS]>,
    /// Extended only. It never influences `sorted` (FR-26).
    pub shadow: Option<Shadow>,
    /// The answers were too uniform to mean much (FR-20).
    pub low_effort: bool,
    /// Indexed by `House::index`.
    pub affinity: [f32; HOUSES],
    /// Displayed match, summing to 100. Indexed by `House::index`.
    pub match_pct: [f32; HOUSES],
    /// Best match first.
    pub ranked: [House; HOUSES],
    pub sorted: House,
    pub hatstall: bool,
    /// The visitor's wish settled a Hatstall.
    pub choice_used: bool,
    /// The traits that pulled hardest towards `sorted` (02 §8.1).
    pub top_reasons: [Option<(Trait, f32)>; 3],
}

/// Scores a complete set of answers. FR-07, FR-24.
pub fn score(domain: &Domain, answers: &Answers) -> Profile {
    let mode = answers.mode();
    let scoring = domain.scoring(mode);

    let scores = trait_scores(domain, scoring, answers);
    let z = scores.map(|trait_score| trait_score.z);

    let affinity = affinity(scoring, &z);
    let ranked = rank(&affinity);
    let gap = affinity[ranked[0].index()] - affinity[ranked[1].index()];
    let decision = decide(ranked, gap, domain.tuning.hatstall_margin, answers.choice());

    let [e, a, c, es, o, h, b, m, n, p] = scores;
    let (dark, shadow) = match mode {
        Mode::Standard => (None, None),
        Mode::Extended => (
            Some([m, n, p]),
            Some(explain::shadow(&domain.shadow, decision.sorted, &z)),
        ),
    };

    Profile {
        mode,
        traits: [e, a, c, es, o, h, b],
        dark,
        shadow,
        low_effort: is_low_effort(answers.standard()),
        affinity,
        match_pct: stats::softmax(&affinity, domain.tuning.tau).map(|share| share * 100.0),
        ranked,
        sorted: decision.sorted,
        hatstall: decision.hatstall,
        choice_used: decision.choice_used,
        top_reasons: explain::top_reasons(&scoring.weights[decision.sorted.index()], &z),
    }
}

/// 02 §3. Traits that the mode does not measure stay at a neutral z of 0.
fn trait_scores(domain: &Domain, scoring: &ModeScoring, answers: &Answers) -> [TraitScore; TRAITS] {
    let mut sums = [0.0_f32; TRAITS];
    let mut counts = [0.0_f32; TRAITS];
    let mut add = |items: &[Item], responses: &[u8]| {
        for (item, &response) in items.iter().zip(responses) {
            let index = item.measures.index();
            sums[index] += f32::from(item.key.score(response));
            counts[index] += 1.0;
        }
    };
    add(&domain.items, answers.standard());
    if let Some(dark) = answers.dark() {
        add(&domain.dark_items, dark);
    }

    std::array::from_fn(|t| {
        let norm_mean = scoring.norm_mean[t];
        let mean = if counts[t] > 0.0 {
            sums[t] / counts[t]
        } else {
            norm_mean
        };
        let clamp = domain.tuning.z_clamp;
        let z = ((mean - norm_mean) / scoring.norm_sd[t]).clamp(-clamp, clamp);
        TraitScore {
            mean,
            pomp: (mean - 1.0) / 4.0 * 100.0,
            z,
            pct: stats::normal_cdf(z) * 100.0,
        }
    })
}

/// `S_h` in 02 §4. Public because the calibrator must use exactly the same formula.
pub fn affinity(scoring: &ModeScoring, z: &[f32; TRAITS]) -> [f32; HOUSES] {
    std::array::from_fn(|house| {
        let row = &scoring.weights[house];
        let weighted: f32 = row.iter().zip(z).map(|(weight, z)| weight * z).sum();
        weighted + scoring.offsets[house]
    })
}

/// Houses by descending affinity. An exact tie keeps the order of `House::ALL`.
fn rank(affinity: &[f32; HOUSES]) -> [House; HOUSES] {
    let mut ranked = House::ALL;
    ranked.sort_by(|a, b| affinity[b.index()].total_cmp(&affinity[a.index()]));
    ranked
}

struct Decision {
    sorted: House,
    hatstall: bool,
    choice_used: bool,
}

/// FR-06, FR-10: the visitor's wish counts only when the top two are nearly tied (02 §5).
fn decide(ranked: [House; HOUSES], gap: f32, margin: f32, choice: Choice) -> Decision {
    let hatstall = gap < margin;
    match choice {
        Choice::Prefer(house) if hatstall && ranked[..2].contains(&house) => Decision {
            sorted: house,
            hatstall,
            choice_used: true,
        },
        _ => Decision {
            sorted: ranked[0],
            hatstall,
            choice_used: false,
        },
    }
}

/// FR-20, 02 §5a. Looks at the 40 Standard responses exactly as given, before reverse-keying.
fn is_low_effort(responses: &[u8; STANDARD_ITEMS]) -> bool {
    let most_common = (1..=5)
        .map(|value| responses.iter().filter(|&&r| r == value).count())
        .max()
        .unwrap_or(0);

    let n = STANDARD_ITEMS as f32;
    let mean = responses.iter().map(|&r| f32::from(r)).sum::<f32>() / n;
    let variance = responses
        .iter()
        .map(|&r| (f32::from(r) - mean).powi(2))
        .sum::<f32>()
        / n;

    most_common >= UNIFORM_ANSWERS || variance.sqrt() < MIN_ANSWER_SD
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        model::{DARK_ITEMS, Key},
        testdata,
    };
    use House::{Gryffindor, Hufflepuff, Ravenclaw, Slytherin};

    fn domain() -> Domain {
        Domain::load().unwrap()
    }

    #[track_caller]
    fn assert_golden(answers: &Answers, house: House, expected_pct: f32) -> Profile {
        let profile = score(&domain(), answers);
        let pct = profile.match_pct[house.index()];
        assert_eq!(profile.sorted, house);
        assert!(
            (pct - expected_pct).abs() <= 0.5,
            "{pct} % instead of {expected_pct} %"
        );
        profile
    }

    #[test]
    fn golden_vectors_reach_the_expected_house() {
        let d = domain();
        assert!(assert_golden(&testdata::neutral(), Slytherin, 83.0).low_effort);

        let lion = assert_golden(&testdata::lion(&d), Gryffindor, 94.0);
        assert!(!lion.hatstall && !lion.low_effort);

        assert_golden(&testdata::badger(&d), Hufflepuff, 99.9);
        assert!(!assert_golden(&testdata::eagle(&d), Ravenclaw, 94.0).low_effort);
        assert_golden(&testdata::serpent(&d), Slytherin, 99.5);
    }

    #[test]
    fn match_percentages_sum_to_100() {
        let d = domain();
        for answers in [
            testdata::neutral(),
            testdata::lion(&d),
            testdata::badger(&d),
            testdata::x_serpent(&d),
        ] {
            let sum: f32 = score(&d, &answers).match_pct.iter().sum();
            assert!((sum - 100.0).abs() <= 0.01);
        }
    }

    /// Agreeing more with an item moves its own trait, in the keyed direction, and no other.
    #[test]
    fn every_standard_item_is_keyed_correctly() {
        let d = domain();
        let base = score(&d, &testdata::neutral());
        for (i, item) in d.items.iter().enumerate() {
            let mut responses = [3; STANDARD_ITEMS];
            responses[i] = 5;
            let answers = Answers::new(responses, None, Choice::HatDecides).unwrap();
            let changed = score(&d, &answers);
            for t in 0..STANDARD_TRAITS {
                let difference = changed.traits[t].mean - base.traits[t].mean;
                let moved_as_expected = match (t == item.measures.index(), item.key) {
                    (false, _) => difference == 0.0,
                    (true, Key::Plus) => difference > 0.0,
                    (true, Key::Minus) => difference < 0.0,
                };
                assert!(moved_as_expected, "item {} on trait {t}", item.id);
            }
        }
    }

    #[test]
    fn trait_scores_follow_the_formulas() {
        let d = domain();
        let profile = score(&d, &testdata::lion(&d));
        let extraversion = profile.traits[Trait::Extraversion.index()];
        assert_eq!(extraversion.mean, 5.0);
        assert_eq!(extraversion.pomp, 100.0);
        assert!((extraversion.z - 2.0 / 0.9).abs() < 1e-5);
        assert!((extraversion.pct - 98.68).abs() < 0.01);
    }

    #[test]
    fn z_scores_are_clamped() {
        let d = domain();
        let profile = score(&d, &testdata::serpent(&d));
        // Agreeableness: (1.0 − 3.8) / 0.7 = −4 before clamping.
        assert_eq!(profile.traits[Trait::Agreeableness.index()].z, -3.0);
    }

    // FR-06, FR-10
    #[test]
    fn a_hatstall_listens_to_a_wish_in_the_top_two() {
        let d = domain();
        let profile = score(&d, &testdata::tie_wish(&d));
        assert!(profile.hatstall && profile.choice_used);
        assert_eq!(profile.sorted, profile.ranked[1]);
    }

    #[test]
    fn a_hatstall_ignores_a_wish_outside_the_top_two() {
        let d = domain();
        let profile = score(&d, &testdata::tie_nowish(&d));
        assert!(profile.hatstall && !profile.choice_used);
        assert_eq!(profile.sorted, profile.ranked[0]);
    }

    #[test]
    fn a_wish_never_changes_a_clear_result() {
        let d = domain();
        let lion = testdata::lion(&d);
        let hopeful = Answers::new(*lion.standard(), None, Choice::Prefer(Slytherin)).unwrap();
        assert_eq!(score(&d, &lion), score(&d, &hopeful));
    }

    #[test]
    fn low_effort_needs_36_equal_answers_or_a_tiny_spread() {
        let mut responses = [3; STANDARD_ITEMS];
        responses[..4].copy_from_slice(&[1, 5, 1, 5]);
        assert!(is_low_effort(&responses));
        responses[4] = 1;
        assert!(!is_low_effort(&responses));

        // Half 3s and half 4s: a standard deviation of exactly 0.5 passes, slightly less fails.
        let mut narrow = [3; STANDARD_ITEMS];
        narrow[..20].fill(4);
        assert!(!is_low_effort(&narrow));
        narrow[0] = 3;
        assert!(is_low_effort(&narrow));
    }

    // FR-24
    #[test]
    fn extended_golden_vectors() {
        use crate::domain::explain::ShadowIntensity::{Faint, Strong};
        let d = domain();

        let serpent = assert_golden(&testdata::x_serpent(&d), Slytherin, 100.0);
        let shadow = serpent.shadow.unwrap();
        assert_eq!((shadow.house, shadow.intensity), (Slytherin, Strong));
        assert!((shadow.z_dt - 2.97).abs() < 0.01);

        let badger = assert_golden(&testdata::x_badger(&d), Hufflepuff, 99.9);
        let shadow = badger.shadow.unwrap();
        assert_eq!((shadow.house, shadow.intensity), (Hufflepuff, Faint));
        assert!((shadow.z_dt + 2.67).abs() < 0.01);

        let lion = assert_golden(&testdata::x_lion_borrowed(&d), Gryffindor, 99.0);
        let shadow = lion.shadow.unwrap();
        assert!(shadow.borrowed_courage);
        assert_eq!(shadow.intensity, Faint);
    }

    #[test]
    fn every_dark_item_is_keyed_correctly() {
        let d = domain();
        for (i, item) in d.dark_items.iter().enumerate() {
            let mean_with = |response| {
                let mut dark = [3; DARK_ITEMS];
                dark[i] = response;
                let answers = Answers::new([3; 40], Some(dark), Choice::HatDecides).unwrap();
                score(&d, &answers).dark.unwrap()[item.measures.index() - STANDARD_TRAITS].mean
            };
            let rises = mean_with(5) > mean_with(1);
            assert_eq!(rises, item.key == Key::Plus, "item {}", item.id);
        }
    }

    #[test]
    fn standard_results_have_no_dark_parts() {
        let profile = score(&domain(), &testdata::neutral());
        assert!(profile.dark.is_none() && profile.shadow.is_none());
    }

    proptest::proptest! {
        // FR-26: the house comes from the affinities and the wish alone.
        #[test]
        fn the_shadow_never_changes_the_house(
            standard in proptest::array::uniform32(1_u8..=5),
            rest in proptest::array::uniform8(1_u8..=5),
            dark in proptest::array::uniform27(1_u8..=5),
            choice in 0_u8..=4,
            faint_below in -5.0_f32..5.0,
            strong_from in -5.0_f32..5.0,
        ) {
            let mut responses = [3; STANDARD_ITEMS];
            responses[..32].copy_from_slice(&standard);
            responses[32..].copy_from_slice(&rest);
            let choice = Choice::from_byte(choice).unwrap();
            let answers = Answers::new(responses, Some(dark), choice).unwrap();

            let normal = domain();
            let mut odd = normal.clone();
            odd.shadow.faint_below = faint_below;
            odd.shadow.strong_from = strong_from;
            odd.shadow.gryffindor_borrowed_courage_if_bravery_z_below = faint_below;

            let (a, b) = (score(&normal, &answers), score(&odd, &answers));
            proptest::prop_assert_eq!(a.sorted, b.sorted);
            proptest::prop_assert_eq!(a.match_pct, b.match_pct);
            proptest::prop_assert_eq!(a.shadow.unwrap().house, a.sorted);
        }
    }
}

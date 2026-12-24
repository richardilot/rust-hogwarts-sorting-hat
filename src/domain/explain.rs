//! Why the Hat decided as it did (02 §8.1), and the Shadow Side (02 §11.7).

use super::{
    data::ShadowRules,
    model::{House, STANDARD_TRAITS, TRAITS, Trait},
};

/// The up to three traits with the largest *positive* contribution to the sorted house.
pub fn top_reasons(weights: &[f32; TRAITS], z: &[f32; TRAITS]) -> [Option<(Trait, f32)>; 3] {
    let mut contributions = Trait::ALL.map(|t| (t, weights[t.index()] * z[t.index()]));
    contributions.sort_by(|a, b| b.1.total_cmp(&a.1));
    let [first, second, third, ..] = contributions;
    [first, second, third].map(|reason| (reason.1 > 0.0).then_some(reason))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowIntensity {
    Faint,
    Stirring,
    Strong,
}

/// A narrative layer on Extended results: lore, not measurement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub house: House,
    /// The Gryffindor variant for a visitor with below-average Bravery.
    pub borrowed_courage: bool,
    pub intensity: ShadowIntensity,
    /// Mean z-score of the three dark traits.
    pub z_dt: f32,
}

pub fn shadow(rules: &ShadowRules, house: House, z: &[f32; TRAITS]) -> Shadow {
    let dark = &z[STANDARD_TRAITS..];
    let z_dt = dark.iter().sum::<f32>() / dark.len() as f32;
    let intensity = if z_dt < rules.faint_below {
        ShadowIntensity::Faint
    } else if z_dt < rules.strong_from {
        ShadowIntensity::Stirring
    } else {
        ShadowIntensity::Strong
    };
    Shadow {
        house,
        borrowed_courage: house == House::Gryffindor
            && z[Trait::Bravery.index()] < rules.gryffindor_borrowed_courage_if_bravery_z_below,
        intensity,
        z_dt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: ShadowRules = ShadowRules {
        faint_below: 0.0,
        strong_from: 1.0,
        gryffindor_borrowed_courage_if_bravery_z_below: 0.0,
    };

    #[test]
    fn reasons_are_the_largest_positive_contributions() {
        let mut weights = [0.0; TRAITS];
        weights[..4].copy_from_slice(&[0.5, -0.5, 0.2, 0.1]);
        let mut z = [0.0; TRAITS];
        z[..4].copy_from_slice(&[1.0, -2.0, 1.0, -1.0]);
        let reasons = top_reasons(&weights, &z).map(|r| r.map(|(t, _)| t));
        assert_eq!(
            reasons,
            [
                Some(Trait::Agreeableness),
                Some(Trait::Extraversion),
                Some(Trait::Conscientiousness)
            ]
        );
    }

    #[test]
    fn missing_reasons_stay_empty() {
        let mut weights = [0.0; TRAITS];
        weights[0] = 1.0;
        let reasons = top_reasons(&weights, &[1.0; TRAITS]);
        assert_eq!(reasons, [Some((Trait::Extraversion, 1.0)), None, None]);
    }

    #[test]
    fn intensity_thresholds_belong_to_the_higher_step() {
        for (level, expected) in [
            (-0.01, ShadowIntensity::Faint),
            (0.0, ShadowIntensity::Stirring),
            (0.99, ShadowIntensity::Stirring),
            (1.0, ShadowIntensity::Strong),
        ] {
            let shadow = shadow(&RULES, House::Ravenclaw, &[level; TRAITS]);
            assert_eq!(shadow.intensity, expected, "z_dt = {level}");
        }
    }

    #[test]
    fn only_gryffindor_can_borrow_courage() {
        for house in House::ALL {
            let timid = shadow(&RULES, house, &[-0.1; TRAITS]);
            assert_eq!(timid.borrowed_courage, house == House::Gryffindor);
            assert!(!shadow(&RULES, house, &[0.1; TRAITS]).borrowed_courage);
        }
    }
}

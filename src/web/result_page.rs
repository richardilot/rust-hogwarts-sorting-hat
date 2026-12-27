//! The result page (FR-08, FR-10, FR-11, FR-16, FR-20) and its Extended panels (FR-25, FR-26).
//!
//! Everything here is chosen from the computed profile. The wording lives in `data/content.toml`.

use askama::Template;
use askama_web::WebTemplate;

use super::{edition::Edition, share_card::ShareCard, svg::Radar};
use crate::domain::{
    Domain, Lang, code,
    content::{HouseCopy, ShadowKind},
    explain::{Shadow, ShadowIntensity},
    mode::Mode,
    model::{Answers, HOUSES, House, Item, Key, STANDARD_TRAITS, Trait},
    scoring::{Profile, TraitScore},
};

#[derive(Template, WebTemplate)]
#[template(path = "result.html")]
pub struct ResultPage<'a> {
    ed: &'a Edition,
    here: String,
    house: House,
    copy: &'a HouseCopy,
    /// Changes the disclaimer, as in `QuizPage`.
    extended: bool,
    /// What the Hat mutters before it shouts (04 §4.3).
    thoughts: [&'a str; 3],
    low_effort: bool,
    hatstall: Option<Hatstall<'a>>,
    matches: Vec<Match>,
    reasons: Vec<Reason<'a>>,
    radar: Radar,
    traits: Vec<TraitRow<'a>>,
    /// FR-32: how many trait scores this result has.
    scores: usize,
    second: House,
    second_copy: &'a HouseCopy,
    dark_traits: Option<Vec<TraitRow<'a>>>,
    shadow: Option<ShadowPanel<'a>>,
    /// How many rows `breakdown` has.
    statements: usize,
    breakdown: Vec<BreakdownRow<'a>>,
    /// CR-007: the picture to share.
    card: ShareCard<'a>,
}

/// FR-10: the two houses the Hat could not choose between.
struct Hatstall<'a> {
    first: &'a str,
    second: &'a str,
    wish_granted: bool,
}

pub(super) struct Match {
    pub(super) house: House,
    pub(super) percent: u8,
}

enum Reason<'a> {
    Trait {
        name: &'a str,
        percentile: u8,
        text: &'a str,
        research: Option<&'a str>,
        /// Machiavellianism, Narcissism and Psychopathy always carry their label (02 §11.8).
        everyday_label: bool,
    },
    /// Fills an empty place, instead of a negative statement (02 §8.1).
    Also(&'a str),
}

struct TraitRow<'a> {
    name: &'a str,
    /// The label on the chart.
    short: &'a str,
    meaning: &'a str,
    description: &'a str,
    percentile: u8,
}

struct ShadowPanel<'a> {
    kind: &'a str,
    name: &'a str,
    /// Position of the meter, 0 to 2.
    step: usize,
    summary: &'a str,
    text: &'a str,
    anchor: &'a str,
    evidence: &'a str,
}

struct BreakdownRow<'a> {
    text: &'a str,
    trait_name: &'a str,
    facet: Option<&'a str>,
    reversed: bool,
    answer: &'a str,
    score: u8,
}

impl<'a> ResultPage<'a> {
    pub fn new(ed: &'a Edition, answers: &Answers, profile: &Profile) -> Self {
        let domain = &ed.domain;
        let content = &domain.content;
        let house = profile.sorted;
        let [first, runner_up, ..] = profile.ranked;
        let second = if first == house { runner_up } else { first };

        let percentiles = profile.traits.map(|score| score.pct);
        let (standard, dark) = Trait::ALL.split_at(STANDARD_TRAITS);
        Self {
            ed,
            here: format!("/r/{}", code::encode(answers)),
            house,
            copy: content.house(house),
            extended: profile.mode == Mode::Extended,
            thoughts: thoughts(domain, profile),
            low_effort: profile.low_effort,
            hatstall: profile.hatstall.then(|| Hatstall {
                first: domain.house_name(&first),
                second: domain.house_name(&runner_up),
                wish_granted: profile.choice_used,
            }),
            matches: matches(profile),
            reasons: reasons(domain, profile),
            radar: Radar::new(percentiles),
            traits: trait_rows(domain, standard, &profile.traits),
            scores: standard.len() + profile.dark.map_or(0, |dark| dark.len()),
            second,
            second_copy: content.house(second),
            dark_traits: profile.dark.map(|scores| trait_rows(domain, dark, &scores)),
            shadow: profile.shadow.map(|shadow| shadow_panel(ed, &shadow)),
            statements: profile.mode.item_count(),
            breakdown: breakdown(domain, answers),
            card: ShareCard::new(ed, profile),
        }
    }
}

/// Two thoughts about the strongest reasons, then the closing line. This is the first moment the
/// Hat judges (FR-28).
fn thoughts<'a>(domain: &'a Domain, profile: &Profile) -> [&'a str; 3] {
    let hat = &domain.content.hat;
    let copy = domain.content.house(profile.sorted);
    let about = |place: usize| {
        let (t, _) = profile.top_reasons[place]?;
        Some(&*copy.link(t)?.hat)
    };
    let first = if profile.low_effort {
        &hat.uniform
    } else {
        about(0).unwrap_or(&hat.fallback[0])
    };
    let closing = if profile.hatstall {
        &hat.hatstall
    } else {
        &copy.closing
    };
    [first, about(1).unwrap_or(&hat.fallback[1]), closing]
}

/// The sorted house first, then the others from best to worst.
pub(super) fn matches(profile: &Profile) -> Vec<Match> {
    let percents = whole_percents(&profile.match_pct);
    let others = profile.ranked.into_iter().filter(|&h| h != profile.sorted);
    std::iter::once(profile.sorted)
        .chain(others)
        .map(|house| Match {
            house,
            percent: percents[house.index()],
        })
        .collect()
}

/// Whole numbers that still add up to 100: the largest remainders are rounded up.
fn whole_percents(shares: &[f32; HOUSES]) -> [u8; HOUSES] {
    let mut whole = shares.map(|share| share as u8);
    let missing = 100_u8.saturating_sub(whole.iter().sum());
    let mut by_remainder = House::ALL.map(House::index);
    by_remainder.sort_by(|&a, &b| shares[b].fract().total_cmp(&shares[a].fract()));
    for &index in by_remainder.iter().take(usize::from(missing)) {
        whole[index] += 1;
    }
    whole
}

/// Norms are provisional and nobody is above everyone, so the ends stay at 1 and 99.
fn percentile(score: &TraitScore) -> u8 {
    score.pct.round().clamp(1.0, 99.0) as u8
}

/// 02 §8.1: up to three positive reasons, filled up with neutral lines.
fn reasons<'a>(domain: &'a Domain, profile: &Profile) -> Vec<Reason<'a>> {
    let copy = domain.content.house(profile.sorted);
    let mut also = copy.also.iter();
    let score_of = |t: Trait| match t.index().checked_sub(STANDARD_TRAITS) {
        None => Some(profile.traits[t.index()]),
        Some(index) => profile.dark.map(|dark| dark[index]),
    };

    let mut reasons = Vec::with_capacity(profile.top_reasons.len());
    for reason in profile.top_reasons {
        let found = reason.and_then(|(t, _)| Some((t, score_of(t)?, copy.link(t)?)));
        match found {
            Some((t, score, link)) => reasons.push(Reason::Trait {
                name: &domain.trait_names[t.index()],
                percentile: percentile(&score),
                text: &link.text,
                research: link.research.as_deref(),
                everyday_label: t.index() >= STANDARD_TRAITS,
            }),
            None => reasons.extend(also.next().map(|line| Reason::Also(line))),
        }
    }
    reasons
}

fn trait_rows<'a>(
    domain: &'a Domain,
    traits: &[Trait],
    scores: &[TraitScore],
) -> Vec<TraitRow<'a>> {
    let rows = traits.iter().zip(scores).map(|(&t, score)| {
        let copy = domain.content.trait_copy(t);
        TraitRow {
            name: &domain.trait_names[t.index()],
            short: &copy.short,
            meaning: &copy.meaning,
            description: copy.describe(score.pct),
            percentile: percentile(score),
        }
    });
    rows.collect()
}

fn shadow_panel<'a>(ed: &'a Edition, shadow: &Shadow) -> ShadowPanel<'a> {
    let content = &ed.domain.content;
    let copy = content.shadow(shadow);
    ShadowPanel {
        kind: match copy.kind {
            ShadowKind::Dark => &ed.ui.extended.kind_dark,
            ShadowKind::Obsession => &ed.ui.extended.kind_obsession,
        },
        name: &copy.name,
        step: match shadow.intensity {
            ShadowIntensity::Faint => 0,
            ShadowIntensity::Stirring => 1,
            ShadowIntensity::Strong => 2,
        },
        summary: content.shadow_intensity.for_intensity(shadow.intensity),
        text: copy.for_intensity(shadow.intensity),
        anchor: &copy.anchor,
        evidence: &copy.evidence,
    }
}

/// FR-11: every item with the visitor's answer and what it scored.
fn breakdown<'a>(domain: &'a Domain, answers: &Answers) -> Vec<BreakdownRow<'a>> {
    let row = |item: &'a Item, response: u8, labels: &'a [String; 5]| BreakdownRow {
        text: &item.text,
        trait_name: &domain.trait_names[item.measures.index()],
        facet: item.facet.as_deref(),
        reversed: item.key == Key::Minus,
        answer: labels
            .get(usize::from(response) - 1)
            .map_or("", String::as_str),
        score: item.key.score(response),
    };
    let standard = domain.items.iter().zip(answers.standard());
    let dark = domain
        .dark_items
        .iter()
        .zip(answers.dark().into_iter().flatten());
    standard
        .map(|(item, &response)| row(item, response, &domain.standard_scale.labels))
        .chain(dark.map(|(item, &response)| row(item, response, &domain.dark_scale.labels)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_percents_always_add_up_to_100() {
        assert_eq!(whole_percents(&[25.0; 4]), [25; 4]);
        assert_eq!(whole_percents(&[33.4, 33.3, 33.3, 0.0]), [34, 33, 33, 0]);
        assert_eq!(whole_percents(&[99.96, 0.02, 0.01, 0.01]), [100, 0, 0, 0]);
        assert_eq!(whole_percents(&[24.6, 24.7, 25.2, 25.5]), [25, 25, 25, 25]);
    }
}

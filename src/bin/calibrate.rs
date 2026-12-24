//! Monte-Carlo calibrator for the house offsets (02 §7.1, §11.4). 🎓 `learn` exercise 4.
//!
//! `cargo run --release --bin calibrate -- [--mode standard|extended] [--samples N] [--seed N]`
//!
//! It simulates typical visitors, checks how often each house wins, and searches for offsets
//! that give every house about a quarter of them.
#![forbid(unsafe_code)]

use std::{error::Error, time::Instant};

use rand::{SeedableRng, rngs::SmallRng};
use rand_distr::{Distribution, StandardNormal};
use rust_sorting_hat::domain::{
    Domain,
    data::{ModeScoring, Tuning},
    mode::Mode,
    model::{HOUSES, House, STANDARD_TRAITS, TRAITS},
    scoring::affinity,
    stats,
};

const TARGET_SHARE: f32 = 1.0 / HOUSES as f32;
/// Stricter than the ±1 % that 02 §7.1 asks for, so the result does not sit on the limit.
const TOLERANCE: f32 = 0.001;
const MAX_ITERATIONS: usize = 50;
const LEARNING_RATE: f32 = 0.5;

type Affinities = [f32; HOUSES];
type Zs = [f32; TRAITS];

struct Options {
    mode: Mode,
    samples: usize,
    seed: u64,
}

struct Report {
    shares: Affinities,
    hatstall_rate: f32,
    median_top_match: f32,
}

fn main() -> Result<(), Box<dyn Error>> {
    let options = parse_options(std::env::args().skip(1))?;
    let domain = Domain::load()?;
    let scoring = domain.scoring(options.mode);

    let started = Instant::now();
    let visitors = simulate_visitors(
        scoring,
        domain.tuning.z_clamp,
        options.samples,
        options.seed,
    )
    .ok_or("the correlation matrix is not positive definite")?;
    let raw = raw_affinities(scoring, &visitors);
    let (offsets, iterations) = calibrate(&raw);
    let calibrated = report(&raw, &offsets, &domain.tuning);
    let elapsed = started.elapsed();

    println!(
        "{:?} mode, {} simulated visitors, seed {}: {elapsed:.0?}\n",
        options.mode, options.samples, options.seed
    );
    print_report("no offsets", &report(&raw, &[0.0; HOUSES], &domain.tuning));
    print_report(
        "committed offsets",
        &report(&raw, &scoring.offsets, &domain.tuning),
    );
    print_report(
        &format!("new offsets, {iterations} iterations"),
        &calibrated,
    );
    if options.mode == Mode::Extended {
        let agreement = agreement_with_standard(&domain, &visitors, &raw);
        println!(
            "same house as in Standard mode: {:.1} %\n",
            agreement * 100.0
        );
    }

    let table = match options.mode {
        Mode::Standard => "calibration",
        Mode::Extended => "extended.calibration",
    };
    let [g, h, r, s] = offsets;
    println!("[{table}]");
    println!("offsets = [{g:.4}, {h:.4}, {r:.4}, {s:.4}]");
    println!("generated_by = \"src/bin/calibrate.rs\"");
    println!("samples = {}", options.samples);
    println!("seed = {}", options.seed);
    Ok(())
}

fn parse_options(mut args: impl Iterator<Item = String>) -> Result<Options, Box<dyn Error>> {
    let mut options = Options {
        mode: Mode::Standard,
        samples: 1_000_000,
        seed: 42,
    };
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match (flag.as_str(), value.as_str()) {
            ("--mode", "standard") => options.mode = Mode::Standard,
            ("--mode", "extended") => options.mode = Mode::Extended,
            ("--samples", number) => options.samples = number.parse()?,
            ("--seed", number) => options.seed = number.parse()?,
            _ => return Err(format!("unknown option: {flag} {value}").into()),
        }
    }
    if options.samples == 0 {
        return Err("--samples must be at least 1".into());
    }
    Ok(options)
}

/// Draws trait z-scores with the correlations of `scoring.toml`.
///
/// If `x` holds independent standard normals and `L · Lᵀ = R`, then `L · x` has correlations `R`.
/// Returns `None` if `R` is not a possible correlation matrix.
fn simulate_visitors(
    scoring: &ModeScoring,
    z_clamp: f32,
    samples: usize,
    seed: u64,
) -> Option<Vec<Zs>> {
    let traits = scoring.trait_count;
    // Fixed-size rows let the compiler unroll the inner loop.
    let mut lower = [[0.0_f32; TRAITS]; TRAITS];
    for (target, row) in lower
        .iter_mut()
        .zip(stats::cholesky(&scoring.correlations)?)
    {
        target[..traits].copy_from_slice(&row);
    }

    let mut rng = SmallRng::seed_from_u64(seed);
    let visitors = (0..samples).map(|_| {
        let mut independent = [0.0_f32; TRAITS];
        for x in &mut independent[..traits] {
            *x = StandardNormal.sample(&mut rng);
        }
        lower.map(|row| {
            let z: f32 = row.iter().zip(&independent).map(|(l, x)| l * x).sum();
            z.clamp(-z_clamp, z_clamp)
        })
    });
    Some(visitors.collect())
}

/// House affinities before any offset, using the real scoring formula.
fn raw_affinities(scoring: &ModeScoring, visitors: &[Zs]) -> Vec<Affinities> {
    let without_offsets = ModeScoring {
        offsets: [0.0; HOUSES],
        ..scoring.clone()
    };
    visitors
        .iter()
        .map(|z| affinity(&without_offsets, z))
        .collect()
}

fn with_offsets(raw: &Affinities, offsets: &Affinities) -> Affinities {
    std::array::from_fn(|house| raw[house] + offsets[house])
}

/// The index of the winning house.
fn winner(affinities: &Affinities) -> usize {
    let mut best = 0;
    for house in 1..HOUSES {
        if affinities[house] > affinities[best] {
            best = house;
        }
    }
    best
}

/// How large a part of the visitors each house wins.
fn shares(raw: &[Affinities], offsets: &Affinities) -> Affinities {
    let mut wins = [0_u32; HOUSES];
    for visitor in raw {
        wins[winner(&with_offsets(visitor, offsets))] += 1;
    }
    wins.map(|count| count as f32 / raw.len() as f32)
}

/// Nudges each house towards a quarter of the visitors. Returns the offsets and the number of
/// adjustments that were needed.
fn calibrate(raw: &[Affinities]) -> (Affinities, usize) {
    let mut offsets = [0.0; HOUSES];
    for iteration in 0..MAX_ITERATIONS {
        let shares = shares(raw, &offsets);
        if shares
            .iter()
            .all(|share| (share - TARGET_SHARE).abs() <= TOLERANCE)
        {
            return (offsets, iteration);
        }
        for (offset, share) in offsets.iter_mut().zip(shares) {
            *offset += LEARNING_RATE * (TARGET_SHARE - share);
        }
    }
    (offsets, MAX_ITERATIONS)
}

fn report(raw: &[Affinities], offsets: &Affinities, tuning: &Tuning) -> Report {
    let mut hatstalls = 0_u32;
    let mut top_matches: Vec<f32> = raw
        .iter()
        .map(|visitor| {
            let mut affinities = with_offsets(visitor, offsets);
            affinities.sort_by(|a, b| b.total_cmp(a));
            if affinities[0] - affinities[1] < tuning.hatstall_margin {
                hatstalls += 1;
            }
            stats::softmax(&affinities, tuning.tau)[0]
        })
        .collect();

    let middle = top_matches.len() / 2;
    let (_, median, _) = top_matches.select_nth_unstable_by(middle, f32::total_cmp);
    Report {
        shares: shares(raw, offsets),
        hatstall_rate: hatstalls as f32 / raw.len() as f32,
        median_top_match: *median,
    }
}

/// The share of Extended visitors who would get the same house from their Standard answers.
fn agreement_with_standard(domain: &Domain, visitors: &[Zs], raw: &[Affinities]) -> f32 {
    let same = visitors.iter().zip(raw).filter(|(z, raw)| {
        // Standard scoring must not see the dark traits.
        let mut standard_z = **z;
        standard_z[STANDARD_TRAITS..].fill(0.0);
        let standard = affinity(domain.scoring(Mode::Standard), &standard_z);
        winner(&standard) == winner(&with_offsets(raw, &domain.extended.offsets))
    });
    same.count() as f32 / visitors.len() as f32
}

fn print_report(title: &str, report: &Report) {
    println!("{title}");
    for house in House::ALL {
        let share = report.shares[house.index()] * 100.0;
        println!("  {:<11} {share:5.1} %", house.name());
    }
    println!("  Hatstalls {:.1} %", report.hatstall_rate * 100.0);
    println!(
        "  median top match {:.1} %\n",
        report.median_top_match * 100.0
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLES: usize = 100_000;

    fn simulate(domain: &Domain, mode: Mode) -> (Vec<Zs>, Vec<Affinities>) {
        let scoring = domain.scoring(mode);
        let visitors = simulate_visitors(scoring, 3.0, SAMPLES, 7).unwrap();
        let raw = raw_affinities(scoring, &visitors);
        (visitors, raw)
    }

    #[track_caller]
    fn assert_close(actual: f32, expected: f32, tolerance: f32) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "{actual} is not within {tolerance} of {expected}"
        );
    }

    #[test]
    fn committed_offsets_give_every_house_a_fair_share() {
        let domain = Domain::load().unwrap();
        for mode in [Mode::Standard, Mode::Extended] {
            let (_, raw) = simulate(&domain, mode);
            let report = report(&raw, &domain.scoring(mode).offsets, &domain.tuning);
            for share in report.shares {
                assert!((0.20..=0.30).contains(&share), "{mode:?}: {share}");
            }
            assert!((0.05..=0.15).contains(&report.hatstall_rate));
            assert!((0.60..=0.80).contains(&report.median_top_match));
        }
    }

    /// 02 §7.1 and §11.4: the shares the planning simulation found without offsets.
    #[test]
    fn uncalibrated_shares_match_the_planning_simulation() {
        let domain = Domain::load().unwrap();
        for (mode, expected) in [
            (Mode::Standard, [0.203, 0.313, 0.182, 0.302]),
            (Mode::Extended, [0.178, 0.311, 0.169, 0.342]),
        ] {
            let (_, raw) = simulate(&domain, mode);
            for (actual, expected) in shares(&raw, &[0.0; HOUSES]).into_iter().zip(expected) {
                assert_close(actual, expected, 0.006);
            }
        }
    }

    #[test]
    fn calibration_ends_within_the_tolerance() {
        let domain = Domain::load().unwrap();
        let (_, raw) = simulate(&domain, Mode::Standard);
        let (offsets, iterations) = calibrate(&raw);
        assert!(iterations < MAX_ITERATIONS);
        for share in shares(&raw, &offsets) {
            assert_close(share, TARGET_SHARE, TOLERANCE);
        }
    }

    #[test]
    fn simulated_traits_have_the_requested_correlations() {
        let domain = Domain::load().unwrap();
        let (visitors, _) = simulate(&domain, Mode::Extended);
        for (i, row) in domain.extended.correlations.iter().enumerate() {
            for (j, &expected) in row.iter().enumerate() {
                let products: f64 = visitors.iter().map(|z| f64::from(z[i] * z[j])).sum();
                // Clamping at ±3 trims the variance slightly.
                assert_close((products / SAMPLES as f64) as f32, expected, 0.02);
            }
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_visitors() {
        let domain = Domain::load().unwrap();
        let draw = |seed| simulate_visitors(&domain.standard, 3.0, 10, seed).unwrap();
        assert_eq!(draw(1), draw(1));
        assert_ne!(draw(1), draw(2));
    }

    #[test]
    fn bad_options_are_rejected() {
        let parse = |args: &[&str]| parse_options(args.iter().map(ToString::to_string));
        assert!(parse(&["--mode", "extended", "--samples", "10"]).is_ok());
        for args in [&["--mode", "owl"][..], &["--samples"], &["--samples", "0"]] {
            assert!(parse(args).is_err());
        }
    }
}

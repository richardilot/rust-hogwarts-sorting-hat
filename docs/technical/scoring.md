# Scoring

This is the exact computation from answers to a house, written so that a port or an audit can check it. The
specification and the reasons are in [`docs/plan/02-psychometrics.md`](../plan/02-psychometrics.md). The code is
in `src/domain/scoring.rs`, `explain.rs`, `stats.rs` and `code.rs`. The constants are in `data/scoring.toml`.
The reader-facing version is [`docs/science.md`](../science.md).

The scoring is deterministic: the same answers always give the same house, and no randomness is used at
request time. Randomness appears only in the calibrator, which runs offline.

## 1. Inputs

- **Standard:** 40 items, each answered 1–5 (1 "Very inaccurate", 5 "Very accurate"), then the Hat's Question
  (`c`, 0–4).
- **Extended:** the same 40, then 27 Short Dark Triad items, also 1–5. Extended is for adults who opt in.

Each item has a trait and a key. A `+` item scores its response as given. A `-` item is reverse-keyed:

    score = response        (key "+")
    score = 6 − response    (key "-")

Standard has 19 `+` and 21 `-` items. The SD3 has 22 `+` and 5 `-` items.

## 2. Trait scores

Each trait is the mean of its item scores. The Standard traits are E, A, C, ES, O (6 items each), H and B
(5 items each). Extended adds M, N and P, with 9 items each.

| Quantity | Formula | Notes |
|---|---|---|
| Mean | `mean_t = Σ score_i / n_t` | 1–5 |
| POMP | `pomp_t = (mean_t − 1) / 4 × 100` | Percent of the maximum, 0–100 |
| z-score | `z_t = clamp((mean_t − μ_t) / σ_t, −3, +3)` | μ and σ are the norms in `data/scoring.toml` |
| Percentile | `pct_t = Φ(z_t) × 100` | Φ is the standard normal distribution function |

The norms are provisional (`[norms]` and `[extended.norms]`). The percentiles shown to visitors are therefore
approximate. The clamp at ±3 stops one extreme trait from dominating.

## 3. House affinity

Each house has a row of weights over the traits. The rows are scaled once, at load time, so each has length 1:

    W[h] ← W[h] / ‖W[h]‖₂

The affinity of a house is a weighted sum of the z-scores plus a calibrated offset:

    S_h = Σ_t W[h][t] × z_t + b[h]

The offsets `b[h]` make every house win about a quarter of simulated visitors (section 7). The Standard weights
are in `[weights]`, and the Extended weights, a 4 × 10 matrix, are in `[extended.weights]`.

## 4. Match percentages

The percentages shown are a softmax over the affinities, with temperature τ = 0.5:

    share_h = exp((S_h − max S) / τ) / Σ_k exp((S_k − max S) / τ)
    match_h = share_h × 100

The four matches add up to 100. Subtracting the maximum first keeps the exponentials from overflowing. The
values are kept at full precision, and rounding happens only when they are shown.

## 5. Ranking, Hatstall and the visitor's wish

1. Rank the houses by `S_h`, highest first. An exact tie keeps the order Gryffindor, Hufflepuff, Ravenclaw,
   Slytherin.
2. The gap is `S_first − S_second`.
3. **Hatstall:** if the gap is less than `hatstall_margin` (0.10), the Hat is undecided.
4. The visitor's wish (`c` = 1–4) counts only in a Hatstall, and only if the house they chose is one of the top
   two. Then that house is sorted. Otherwise the top-ranked house is sorted, and the wish is ignored.

So a wish never overrides a clear result (FR-06, FR-10).

## 6. The low-effort guard

Applied to the 40 Standard responses, as given, before reverse-keying (FR-20). A result is flagged low effort if
either:

- 36 or more of the 40 responses are the same value, or
- the standard deviation of the 40 responses is below 0.5.

A flagged result still shows the house, with a notice that the answers were too uniform to mean much. The
all-3 answer set is flagged. The LION example below is not.

## 7. Calibration

The calibrator (`src/bin/calibrate.rs`) simulates visitors and adjusts the four offsets until each house wins
about 25 % of them. It stops when every share is within ±0.1 % of 25 %. The simulated visitors have the
provisional norms and the trait correlations in `[correlations]`, so the result depends on those values.

Run it after any change to the norms, the weights or the correlations:

```bash
just calibrate                          # Standard, 1,000,000 visitors
just calibrate --mode extended          # Extended
cargo run --release --bin calibrate -- --samples 100000 --seed 7   # a quicker trial
```

It prints a TOML block such as:

```toml
[calibration]
offsets = [0.1211, -0.1678, 0.1779, -0.1312]
generated_by = "src/bin/calibrate.rs"
samples = 1000000
seed = 42
```

Paste the offsets into `data/scoring.toml`, in the matching table. The committed values use seed 42 and one
million visitors, and a run takes about a tenth of a second (NFR-P9, measured 104 ms on the owner's Mac). The
calibrator prints the shares before and after calibration, so the change is visible.

Calibration fixes the shares of the houses in the population the simulation describes. It does not show that the
houses predict anything about a real person.

## 8. Explanations

`explain::top_reasons` gives the up-to-three traits that pushed hardest towards the sorted house. For each trait
it takes `w × z`, using the sorted house's weights, and keeps the largest positive values. A trait with a zero or
negative contribution is not a reason, so fewer than three can appear.

The sentences the Hat says are in `data/content.toml`. During the quiz, the Hat's lines name no house and no trait
(FR-28), and a test checks that.

## 9. The Extended mode

Extended uses all ten traits, the Standard ones plus M, N and P, and its own weights, norms and offsets. The
Short Dark Triad traits are scored the same way as the others.

The dark z-scores then feed the Shadow Side (FR-26):

    z_DT = (z_M + z_N + z_P) / 3

| Intensity | Condition |
|---|---|
| Faint | `z_DT < 0` |
| Stirring | `0 ≤ z_DT < 1` |
| Strong | `z_DT ≥ 1` |

The Gryffindor variant "Borrowed Courage" applies when the sorted house is Gryffindor and Bravery's z is below 0.
The Shadow never changes the sorted house. A test checks that (`the_shadow_never_changes_the_house`).

## 10. The result code

A result code is the whole result, so the server stores nothing (FR-09). The codes are URL-safe base64 without
padding.

| Version | Bytes | Layout | Characters |
|---|---|---|---|
| 1, Standard | 18 | version (1), choice (1), 40 answers as one `u128`, little-endian | 24 |
| 2, Extended | 26 | version (1), choice (1), 40 answers as `u128`, then 27 dark answers as `u64` | 35 |

Each answer is one base-5 digit, `response − 1`, with the first answer least significant. The Standard value is

    value = Σ_{i=0}^{39} (r_i − 1) × 5^i

and it must stay below 5^40. The dark value must stay below 5^27. Decoding rejects a wrong length, an unknown
version, a choice above 4, and a value out of range.

**Changing items.** The order of the items, and the items themselves, are part of what a code means. Changing
them, or adding or removing items, needs a new code version: a new constant in `src/domain/code.rs`, a new
decoder branch, and new golden fixtures. Codes that were already issued must keep their meaning. The test plan
(FR-09) lists the test that checks this.

## 11. Worked example: a LION result

The LION golden vector is answer set 1 in `conformance/fixtures/results.json`. Its Standard answers begin
`5333335133…` and the Hat's Question is 0 (let the Hat decide). The values below were recomputed from the raw
answers and match the fixture.

**Traits:**

| Trait | Mean | z | Percentile |
|---|---|---|---|
| E Extraversion | 5.0000 | +2.2222 | 98.69 |
| A Agreeableness | 3.0000 | −1.1429 | 12.65 |
| C Conscientiousness | 3.0000 | −0.5333 | 29.69 |
| ES Emotional Stability | 3.0000 | +0.0588 | 52.35 |
| O Intellect and Imagination | 3.0000 | −1.4167 | 7.83 |
| H Honesty-Humility | 3.0000 | −0.4286 | 33.41 |
| B Bravery | 5.0000 | +2.1429 | 98.39 |

**Gryffindor, step by step.** Its raw weights are E 0.6, ES 0.3 and B 1.0, the rest 0. Their length is
√(0.36 + 0.09 + 1.00) = 1.204159, so the row becomes E 0.4983, ES 0.2491, B 0.8305.

| Term | Weight | z | Product |
|---|---|---|---|
| E | 0.4983 | +2.2222 | 1.1073 |
| ES | 0.2491 | +0.0588 | 0.0147 |
| B | 0.8305 | +2.1429 | 1.7795 |
| **Sum** | | | **2.9015** |
| Offset `b[Gryffindor]` | | | 0.1211 |
| **Affinity** | | | **3.0226** |

**All four houses:**

| House | Affinity | Match |
|---|---|---|
| Gryffindor | 3.0226 | 94.42 % |
| Slytherin | 1.6059 | 5.55 % |
| Ravenclaw | −1.3159 | 0.02 % |
| Hufflepuff | −1.4377 | 0.01 % |

The gap between the first two is 1.4167, which is well above 0.10, so there is no Hatstall. The sorted house is
Gryffindor. The top reasons are B, E and ES, in that order. The answers are not low effort.

## 12. Worked example: an Extended result

The `X_SERPENT` golden vector sets the SD3 items to the trait-maximising pole. The fixture gives Slytherin at
99.99 %, with the Shadow Side "Dominion" at strong intensity (z_DT = 2.9744, not borrowed courage). Its code is 35
characters.

## 13. The golden vectors

The golden answer sets are in `src/domain/testdata.rs`, and they are shared by the unit tests, the HTTP tests and
the benchmarks. Their results are in `conformance/fixtures/results.json`.

| Name | Mode | What it tests |
|---|---|---|
| `NEUTRAL` | Standard | All 3s: Slytherin, flagged low effort |
| `LION`, `BADGER`, `EAGLE`, `SERPENT` | Standard | One clear house each |
| `TIE_WISH`, `TIE_NOWISH` | Standard | A Hatstall, with the wish used and not used |
| `X_SERPENT`, `X_BADGER`, `X_LION_BORROWED` | Extended | The Shadow Side, and the borrowed courage variant |
| 40 generated sets (`RANDOM_nn`, `X_RANDOM_nn`) | both | Round trips and conformance. They are in the fixtures, made by `examples/fixtures.rs` |

## 14. Changing the science

1. Edit the data in `data/` (items, weights, norms, shadow thresholds), with its source in the same change.
2. Run `just calibrate` for both modes, and paste the offsets.
3. Run `just fixtures` and review the diff of `conformance/fixtures`. `cargo test` fails while they are stale.
4. If the items or their order changed, add a new code version (section 10).
5. Update the golden vectors if an expected result changed, and say why in the change.
6. Record the change in `docs/plan/STATUS.md` (a change request, with its ADR if it is a decision), and in
   `CHANGELOG.md`.

Items keep their verbatim IPIP wording. Never reword an item to change what it measures. Changes to the
weights need a source, or a line in the plan that says the weight is a judgement.

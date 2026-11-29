# 02 — Psychometric Design & Scoring Algorithm

This is the scientific core. The **data** lives in `data/items.toml` and `data/scoring.toml`.
This document is the **specification**: if code and this file disagree, this file wins
(or raise a change request).

## 1. Measured traits (7)

| Key | Trait | Source inventory (public domain, IPIP) | Items | Keying |
|---|---|---|---|---|
| `E` | Extraversion | IPIP Big-Five Factor Markers (Goldberg, 1992), 50-item version | 6 | 3+ / 3− |
| `A` | Agreeableness | same | 6 | 3+ / 3− |
| `C` | Conscientiousness | same | 6 | 3+ / 3− |
| `ES` | Emotional Stability | same | 6 | 2+ / 4− |
| `O` | Intellect / Imagination (Openness) | same | 6 | 3+ / 3− |
| `H` | Honesty-Humility | IPIP-HEXACO scales (Sincerity, Modesty, Fairness facets) | 5 | 2+ / 3− |
| `B` | Bravery (Valor) | IPIP-VIA proxy for VIA-IS "Bravery" | 5 | 3+ / 2− |

Total: **40 scored items**, plus 1 preference item (the Hat's Question).

### Why these traits

- **E, A, O(Intellect)** are the traits the three studies found linked to Gryffindor,
  Hufflepuff and Ravenclaw (00 §3).
- **C** was linked to Hufflepuff (Jakob 2019, not replicated by Baran 2025) and is useful
  for profile richness.
- **ES** appeared in Baran 2025 (Hufflepuff lower, d≈−.40). It also matters for Gryffindor
  "steadiness under threat" (hypothesis).
- **H (Honesty-Humility)** replaces the Dark Triad. In HEXACO research, low Honesty-Humility
  is the strongest broad-trait correlate of Machiavellianism, narcissism and psychopathy.
  Baran 2025 found Hufflepuff high on it. So **one trait separates Slytherin (low) from
  Hufflepuff (high)** without labelling a 14-year-old "psychopathic".
- **B (Bravery)** fills the gap Crysel et al. noted: no study had measured bravery, which is
  Gryffindor's defining virtue. The Gryffindor weight on B is therefore a **design
  hypothesis**, and the UI and `/about` must label it as such.

### Why not 120 items or the Dark Triad?

- Length: 40 items take about 6–8 minutes, which suits completion rates for teens.
  Six items per Big Five trait is reliable enough for a for-fun profile (the Mini-IPIP
  gets acceptable reliability with only 4).
- Dark Triad items ("I like to get revenge on authorities") are unsuitable for 13+ and
  invite defensive answering.

### Item text provenance & verification

- H and B items were taken verbatim from the IPIP key pages (fetched 2026-11-30).
- The `ipip.ori.org` 50-item pages were unreachable from the planning session. The
  Big-Five items were taken from a university-hosted copy of the IPIP 50-item
  questionnaire and checked against a second copy. **Stage S2 must re-verify every item
  against ipip.ori.org.** Each item has `verified = false` in `items.toml` until a human or
  agent has checked it; flip it to `true` after checking.

## 2. Response scale

The 5-point scale follows IPIP instructions. Show this instruction once, above the first
question:

> *Describe yourself as you generally are now, not as you wish to be in the future.
> Describe yourself as you honestly see yourself, compared with other people you know of
> the same sex and roughly your same age.*

Simplify for teens: "…compared with other people you know of roughly your age."

| Value | Label |
|---|---|
| 1 | Very inaccurate |
| 2 | Moderately inaccurate |
| 3 | Neither accurate nor inaccurate |
| 4 | Moderately accurate |
| 5 | Very accurate |

## 3. Trait scoring

For each answered item *i* with response `r_i ∈ {1..5}`:

```
s_i = r_i            if key = "+"
s_i = 6 - r_i        if key = "-"
```

For each trait *t* (items *I_t*):

```
mean_t  = average(s_i for i in I_t)          // 1.0 ..= 5.0
pomp_t  = (mean_t - 1) / 4 * 100             // 0 ..= 100, "percent of maximum possible"
z_t     = (mean_t - norm_mean_t) / norm_sd_t // standardised vs reference norms
pct_t   = Φ(z_t) * 100                       // approx. percentile (standard normal CDF)
```

- `norm_mean_t` / `norm_sd_t` come from `scoring.toml [norms]`. They are **provisional**
  (see §7.2). Use `f32` throughout. Φ can be a rational approximation (Abramowitz–Stegun
  26.2.17 is fine, error < 1e-7).
- Clamp z to [−3, 3] before anything else.

## 4. House affinity

`scoring.toml [weights]` holds a 4 × 7 matrix *W*. Rows are houses, columns are traits.
At **load time**:

1. **L2-normalise each row**: `W[h] = W[h] / ‖W[h]‖₂`. If all traits were independent
   standard normals, every house score would then have variance 1, so no house wins more
   often just because it has more or larger weights.
2. Keep the per-house calibration offset `b[h]` (`scoring.toml [calibration]`, §7).

At **request time**:

```
S_h       = Σ_t W[h][t] * z_t + b[h]               // affinity, roughly N(0,1)
match_h   = softmax(S / tau)[h] * 100              // displayed "match %" (sums to 100)
ranked    = houses sorted by S_h, descending
gap       = S_ranked[0] - S_ranked[1]
```

### 4.1 Weight matrix (pre-normalisation) and evidence

| House | E | A | C | ES | O | H | B | Evidence |
|---|---|---|---|---|---|---|---|---|
| Gryffindor | **0.6** | 0 | 0 | 0.3 | 0 | 0 | **1.0** | E: Crysel 2015 (marginal), Jakob 2019, Baran 2025 (marginal, d≈.40 desired). **B: design hypothesis.** ES: hypothesis. |
| Hufflepuff | 0 | **1.0** | 0.5 | −0.2 | 0 | **0.8** | 0 | A: all 3 studies. H: Baran 2025 d≈.51. C: Jakob 2019. ES: Baran 2025 d≈−.40. |
| Ravenclaw | 0 | 0 | 0.2 | 0 | **1.0** | 0 | 0 | O/Intellect: Jakob 2019. Need for cognition: Crysel 2015, Baran 2025 d≈.38. C: hypothesis. |
| Slytherin | 0.2 | **−0.4** | 0 | 0 | 0 | **−1.0** | 0.3 | Low H as a Dark-Triad proxy: Baran 2025 (Mach d≈.86, rivalry d≈.89). Low A: Dark Triad literature. B: TriPM boldness d≈.40 (Baran). E: narcissism–extraversion link. |

These weights are **judgement calls informed by effect sizes**, not regression
coefficients. `/about` must say so.

## 5. The Hat's Question (item 41) and Hatstall

Answers: `0 = Let the Hat decide`, `1 = Gryffindor`, `2 = Hufflepuff`, `3 = Ravenclaw`,
`4 = Slytherin`.

Rationale: in canon the Hat considers the wearer's choice. In the research, *desired* house
tracked traits about as well as the sorted house (Jakob 2019; Baran 2025).

```
if gap < hatstall_margin:                        // scoring.toml, default 0.10 (≈10 % of sortings)
    hatstall = true
    if choice in {ranked[0], ranked[1]}:
        sorted = choice                          // "the Hat took your choice into account"
    else:
        sorted = ranked[0]
else:
    hatstall = false
    sorted = ranked[0]
```

The choice **never** changes trait scores or match %. It only breaks near-ties. The result
page says when this happened.

## 5a. Straight-lining guard (FR-20)

Planning-phase finding: an all-"3" answer set sorts into **Slytherin at ~83 %**. Typical
people score *above* the scale midpoint on Agreeableness (μ 3.8), Honesty-Humility (μ 3.3)
and Intellect (μ 3.85), so a flat "Neither" reads as below average on exactly the
Hufflepuff and Ravenclaw traits and pulls everything towards the low-H side.

Rule: compute `same = max count of any single response value among the 40 answers`. If
`same ≥ 36` (90 %), or the answers' standard deviation is `< 0.5`, set
`profile.low_effort = true`. Still sort and show the result, but add a playful notice at the
top: "The Hat squints. Your answers were remarkably… uniform. The sorting may say more about
your clicking finger than your character. Try again, answering honestly?" Show the match %
with a "low confidence" label. The Hat's Question is not counted.
(Why 36, not 32: the `EAGLE` golden vector has 34 identical answers but a real signal, with SD ≈ 0.78.)

## 6. Result code (stateless sharing, FR-09)

There are 40 answers, each 1–5, so encode them in base 5. `5^40 ≈ 9.09e27 < 2^128`, so the
answers fit in one `u128`.

```
value  = Σ_{i=0}^{39} (r_i - 1) * 5^i            // u128
bytes  = [VERSION=1u8, choice u8 (0..=4)] ++ value.to_le_bytes()   // 18 bytes
code   = base64url_no_pad(bytes)                 // 24 chars, URL-safe
```

Decoding must reject: a wrong length, an unknown version, `choice > 4`, or `value ≥ 5^40`
(→ FR-17).

**During the quiz** (before all answers exist) the state is a plain digit string
`a = "3415…"` of length 0–40 (then `c` for the choice), carried in a hidden form field.
Validate it with `^[1-5]{0,40}$`. Quiz state never touches a cookie or the server's memory
(NFR-S1).

## 7. Calibration

### 7.1 Offsets `b[h]` (Monte-Carlo, NFR-P9)

Goal: with "typical" respondents, each house is sorted **20–30 %** of the time. No house
should be a rarity.

`src/bin/calibrate.rs`:
1. Sample `z ~ N(0, R)`, where `R` is the trait correlation matrix in
   `scoring.toml [correlations]` (provisional values are given; use a Cholesky factor).
2. Compute `S_h` with `b = 0` and count argmax shares over N = 1 000 000 samples (use
   `rand` + `rand_distr`, a seeded RNG for reproducibility, and `rayon` optionally).
3. Fix `b` iteratively: `b[h] += η * (0.25 − share_h)`, for up to 50 iterations or until
   every share is within 25 ± 1 %.
4. Print the share table and the suggested `b` as TOML, and paste them into
   `scoring.toml [calibration]`.
5. A unit test (fewer samples, e.g. 100k) asserts that each share is in [20 %, 30 %] with
   the committed offsets.
6. Also report the Hatstall rate (target 5–15 %) and the median top match % (target 60–80 %).

**Planning-phase check (numpy, 1M samples, seed 42):** uncalibrated shares were
G 20.3 % / H 31.3 % / R 18.2 % / S 30.2 %, so calibration is necessary, not cosmetic. After 13
iterations, the offsets committed in `scoring.toml` give 24.7 / 25.5 / 24.6 / 25.3 %.
Hatstall rate at margin 0.10 is ≈ 9.8 %. Median top match at τ = 0.5 is ≈ 70 %. The Rust
calibrator should reproduce these figures to within sampling error. If it doesn't, the Rust
scoring has a bug.

### 7.2 Norms

The `[norms]` values are **provisional estimates** for typical adult IPIP samples on a 1–5
scale. Optional upgrade in S2: the owner downloads the Open-Source Psychometrics Project
IPIP-FFM public dataset on their Mac and attaches it. The agent then computes mean and SD for
exactly the 30 Big-Five items used here (after reverse-keying) and updates `[norms]`. H and B
keep provisional norms, documented as such.

## 8. Explanations & content rules

### 8.1 "Why the Hat chose you" (top-3)

```
contrib_t = W[sorted][t] * z_t
```

Show the 3 traits with the **largest positive** `contrib_t`. For each, show the trait name,
the approximate percentile ("higher than ~78 % of people"), and a one-sentence house link
from `data/content.toml` (written in S4). If fewer than 3 contributions are positive, fill
the rest with the house's "you might also recognise…" line instead of negative statements.

### 8.2 Tone rules (NFR-U1)

- Every house has **strengths first**, then a gentle "watch-out" line. Example for low H:
  "You know what you want and you go after it — just make sure the people you climb with
  stay on your side." Never use "manipulative", "psychopath", "narcissist", "dark" or
  "evil" in user-facing text.
- Low Emotional Stability is phrased as "you feel things deeply / you notice risks".
  It is never "anxious" or "neurotic".
- No quotations from the books or films (IP). Write the Hat's lines originally.
- Second person, warm and witty, readable by a 13-year-old.

### 8.3 Mandatory disclaimer (short version)

> This sorting is for fun. It uses real public-domain personality items, but it is not a
> validated test and not a psychological or medical assessment. Houses don't make anyone
> good or bad.

## 9. Known limitations (copy to `/about`)

- Effect sizes in the source studies are **small to moderate**, and partly depend on fans
  *wanting* a house.
- Norms are provisional, so percentiles are approximate.
- The Bravery → Gryffindor link is a hypothesis.
- Self-report items are open to social desirability bias, which is why the trait mapping is
  hidden during the quiz.

## 10. References

- Ashton, M. C., Lee, K., & Goldberg, L. R. (2007). The IPIP–HEXACO scales. *Personality and Individual Differences, 42*, 1515–1526.
- Baran, L., Flakus, M., & Stefanek, F. (2025). Harry Potter and personality assessment: The utility of the Sorting Hat Quiz in personality traits' assessment. *PLoS One, 20*(11), e0336123. https://doi.org/10.1371/journal.pone.0336123
- Crysel, L. C., Cook, C. L., Schember, T. O., & Webster, G. D. (2015). Harry Potter and the measures of personality: Extraverted Gryffindors, agreeable Hufflepuffs, clever Ravenclaws, and manipulative Slytherins. *Personality and Individual Differences, 83*, 174–179.
- Donnellan, M. B., Oswald, F. L., Baird, B. M., & Lucas, R. E. (2006). The Mini-IPIP scales. *Psychological Assessment, 18*(2), 192–203.
- Goldberg, L. R. (1992). The development of markers for the Big-Five factor structure. *Psychological Assessment, 4*, 26–42.
- Goldberg, L. R., et al. (2006). The International Personality Item Pool and the future of public-domain personality measures. *Journal of Research in Personality, 40*, 84–96.
- Jakob, L., Garcia-Garzon, E., Jarke, H., & Dablander, F. (2019). The science behind the magic? The relation of the Harry Potter "Sorting Hat Quiz" to personality and human values. *Collabra: Psychology, 5*(1), 31. https://doi.org/10.1525/collabra.240
- Peterson, C., & Seligman, M. E. P. (2004). *Character strengths and virtues*. Oxford University Press. (VIA; IPIP proxy scales at ipip.ori.org)
- International Personality Item Pool: https://ipip.ori.org/ (public domain)

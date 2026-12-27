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

**Extended mode (adults 18+ who opt in) adds the 27-item Short Dark Triad (SD3)**:
Machiavellianism (`M`), Narcissism (`N`), Psychopathy (`P`), for 67 scored items. See §11. The Standard
mode below is unchanged and remains the only mode for anyone under 18.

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
  invite defensive answering. They are therefore **only** offered to adults, as an opt-in (§11).

### Item text provenance & verification

- H and B items were taken verbatim from the IPIP key pages (fetched 2026-11-30).
- The `ipip.ori.org` 50-item pages were unreachable from the planning session. The
  Big-Five items were taken from a university-hosted copy of the IPIP 50-item
  questionnaire and checked against a second copy. **Checkpoint 1.2 must re-verify every
  item against ipip.ori.org.** Each item has `verified = false` in `items.toml` until a human or
  agent has checked it; flip it to `true` after checking.

### Translations (CR-006)

- `data/id/items.toml` and `data/nl/items.toml` name the translator of every item. Published wording was copied by a
  script from ipip.ori.org on 2026-12-27; only the final full stop is ours.
- **Indonesian:** 30 of the 40 Standard items from Akhtar (Akhtar & Azwar, 2019). **Dutch:** 20 of 40 from Blanken, Dekker &
  Van Someren (2018): the Mini-IPIP first, then the IPIP-NEO-120. The HEXACO and VIA items, the other ten Dutch items and all
  27 SD3 items are our own translations and have never been tested. No published SD3 wording was found in either language.
- The response scales and the stems are our own translations too. Norms, weights and offsets stay those of §§4 and 7, which rest
  on English-language data. Pages in other languages say that the figures are rougher.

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

## 5b. Neutral-Hat rule (FR-28)

The Hat watches the whole quiz, so it must not become a source of response bias. **Until the reveal, its
expression, movement, timing and words are a function of `(mode, item position)` only.**

- Every answer gets the same "considering" reaction, whichever option was chosen.
- Its lines are neutral. They never praise, tease, hint at a house or trait, or comment on an answer.
- `POST /quiz/answer` returns the same card for `v` = 1…5, apart from the hidden answer state.
- Judging starts on `/r/{code}`, where lines are chosen from the computed scores.

**Evidence, stated plainly.** This rule is a precaution, not a finding. Research on human-like survey
interfaces suggests that a character on screen does little harm by itself: Tourangeau, Couper & Steiger
(2003) found limited support for the idea that humanising cues change answers, and Conrad et al. (2015,
n = 73) found no reliable effect of an agent's facial animation on response accuracy. Neither study
tested a character that reacts to the *content* of each answer, which is what this rule forbids.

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
scale. Optional upgrade in Stage 1: the owner downloads the Open-Source Psychometrics Project
IPIP-FFM public dataset on their Mac and attaches it. The agent then computes mean and SD for
exactly the 30 Big-Five items used here (after reverse-keying) and updates `[norms]`. H and B
keep provisional norms, documented as such.

## 8. Explanations & content rules

### 8.1 "Why the Hat chose you" (top-3)

```
contrib_t = W[sorted][t] * z_t
```

Show the 3 traits with the **largest positive** `contrib_t`. For each, show the trait name,
the approximate percentile ("higher than about 78 out of 100 people"), and a one-sentence house link
from `data/content.toml` (written in checkpoint 2.1). If fewer than 3 contributions are positive, fill
the rest with the house's "you might also recognise…" line instead of negative statements.

### 8.2 Tone rules (NFR-U1)

- *Standard mode rules below.* Extended mode has its own exceptions (§11.8); they never apply to
  Standard pages.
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

Extended quiz and result pages say "real **published** personality items" instead, because the SD3
is not public domain (CR-002).

## 9. Known limitations (copy to `/about`)

- Effect sizes in the source studies are **small to moderate**, and partly depend on fans
  *wanting* a house.
- Norms are provisional, so percentiles are approximate.
- The Bravery → Gryffindor link is a hypothesis.
- Self-report items are open to social desirability bias, which is why the trait mapping is
  hidden during the quiz.
- An animated Hat is on screen during the quiz. It reacts the same way to every answer (§5b), but its
  effect on answers has not been tested.

## 10. References

- Ashton, M. C., Lee, K., & Goldberg, L. R. (2007). The IPIP–HEXACO scales. *Personality and Individual Differences, 42*, 1515–1526.
- Baran, L., Flakus, M., & Stefanek, F. (2025). Harry Potter and personality assessment: The utility of the Sorting Hat Quiz in personality traits' assessment. *PLoS One, 20*(11), e0336123. https://doi.org/10.1371/journal.pone.0336123
- Conrad, F. G., Schober, M. F., Jans, M., Orlowski, R. A., Nielsen, D., & Levenstein, R. (2015). Comprehension and engagement in survey interviews with virtual agents. *Frontiers in Psychology, 6*, 1578. https://doi.org/10.3389/fpsyg.2015.01578
- Crysel, L. C., Cook, C. L., Schember, T. O., & Webster, G. D. (2015). Harry Potter and the measures of personality: Extraverted Gryffindors, agreeable Hufflepuffs, clever Ravenclaws, and manipulative Slytherins. *Personality and Individual Differences, 83*, 174–179.
- Donnellan, M. B., Oswald, F. L., Baird, B. M., & Lucas, R. E. (2006). The Mini-IPIP scales. *Psychological Assessment, 18*(2), 192–203.
- Goldberg, L. R. (1992). The development of markers for the Big-Five factor structure. *Psychological Assessment, 4*, 26–42.
- Goldberg, L. R., et al. (2006). The International Personality Item Pool and the future of public-domain personality measures. *Journal of Research in Personality, 40*, 84–96.
- Jakob, L., Garcia-Garzon, E., Jarke, H., & Dablander, F. (2019). The science behind the magic? The relation of the Harry Potter "Sorting Hat Quiz" to personality and human values. *Collabra: Psychology, 5*(1), 31. https://doi.org/10.1525/collabra.240
- Peterson, C., & Seligman, M. E. P. (2004). *Character strengths and virtues*. Oxford University Press. (VIA; IPIP proxy scales at ipip.ori.org)
- International Personality Item Pool: https://ipip.ori.org/ (public domain)
- Jonason, P. K., & Webster, G. D. (2010). The dirty dozen: A concise measure of the Dark Triad. *Psychological Assessment, 22*(2), 420–432. (Considered and rejected; see §11.2.)
- Jones, D. N., & Paulhus, D. L. (2014). Introducing the Short Dark Triad (SD3): A brief measure of dark personality traits. *Assessment, 21*(1), 28–41.
- Knitter, L. A., Hoffmann, J., Eid, M., & Koch, T. (2025). Measuring the dark triad: A meta-analytical SEM study of two prominent short scales. *Frontiers in Psychology, 15*, 1469970. https://doi.org/10.3389/fpsyg.2024.1469970
- Latham, L., & Stephenson, Z. (2025). A critical review of the Short Dark Triad (SD3). *Personality Science, 6*, 27000710251388327. https://doi.org/10.1177/27000710251388327 (Recommends caution in interpreting SD3 scores. Citation taken from the DOI record; abstract only checked.)
- Lee, K., & Ashton, M. C. (2005). Psychopathy, Machiavellianism, and narcissism in the Five-Factor Model and the HEXACO model of personality structure. *Personality and Individual Differences, 38*, 1571–1582. (Direction of the provisional H/A–Dark Triad correlations.)
- Tourangeau, R., Couper, M. P., & Steiger, D. M. (2003). Humanizing self-administered surveys: Experiments on social presence in web and IVR surveys. *Computers in Human Behavior, 19*(1), 1–24. https://doi.org/10.1016/S0747-5632(02)00032-8 (Abstract only checked.)


## 11. Extended mode — age gate + Short Dark Triad (adults only, opt-in)

Decision record: `STATUS.md` → Decision log, **ADR-001**. Requirements: FR-21 … FR-27.

### 11.1 Age gate (self-declared, neutral)

This is an **age gate, not age verification.** Self-declared age can be falsified, and the docs and
UI must never claim otherwise. The design follows the FTC's "neutral age screen" guidance:

- The first screen after "Begin" asks **birth month and year only**. Both fields start empty
  (no default year), and there is no hint that 18 is the threshold or that anything is "unlocked".
- `adult = (Y_now − Y) > 18  ||  ((Y_now − Y) == 18 && M_now > M)`. Use the server's UTC date. If the
  user's birth month is the current month, treat them as **not yet 18** (conservative, because the day
  is unknown).
- **Under 18 → straight into the Standard quiz, with no message.** That avoids an "access denied"
  screen that invites a retry with a different year.
- **18+ → version-choice screen** (FR-22): *Standard* (40 items, ≈ 7 min) or *Extended* (67 items,
  ≈ 12 min) with the content notice in §11.8. Standard is the visually primary option.
- Reject implausible input with a 400 re-render: year outside `[Y_now − 120, Y_now]`, or a future
  month.
- **Data handling (FR-27):** month and year are used inside the single `POST /start` request to
  compute `mode ∈ {standard, extended-eligible}` and are then dropped. They are **never** stored,
  logged, placed in a URL, put in a hidden field or encoded in the result code. Only the mode travels
  on (hidden field `m`).
- Legal note (not legal advice): under Indonesian law (UU 35/2014) anyone under 18 is a child, and
  UU PDP Art. 25 requires parental or guardian consent to process a child's personal data. A birth
  month and year that is processed in memory for one request, never stored and never linked to an
  identity is the minimal-risk design. Get this reviewed before a **public** release (release
  blocker RB-2 in `STATUS.md`).

### 11.2 Instrument: Short Dark Triad (SD3), all 27 items verbatim

- Source: Jones & Paulhus (2014), 9 items per subscale, 5 reverse-keyed (N11, N15, N17, P20, P25).
- Why SD3 and not the Dirty Dozen: the DD's 4-items-per-construct design has been repeatedly
  criticised. The SD3 maps better onto the longer standard measures. The SD3 has critics too
  (Knitter et al. 2025; the Birmingham critical review), so `/about` must say that SD3 scores are
  **rough, subclinical indicators** and are not validated for any applied use.
- **All 27 items are kept verbatim**, including P26, which is about casual sex. Dropping items would
  break comparability with the published scale. This content is disclosed on the consent screen
  (§11.8).
- **Licence:** the SD3 is free for research use with attribution, but it is **not** public domain
  the way IPIP is. Private repo: fine with attribution. **Public release: written permission from the
  authors is required** (release blocker RB-1).
- Known overlap: N11 "I hate being the center of attention." (reverse-keyed) nearly duplicates IPIP
  item E5. Both are kept. This mild redundancy is documented as a limitation.
- Item texts in `data/items.toml` → `[[dark_items]]` were taken from the PsyToolkit reproduction
  (2026-11-30). **Checkpoint 1.2 must verify them against the authors' original** (Paulhus lab measures page).

### 11.3 Administration

- The SD3 block comes **after** the 40 Standard items, as one contiguous block of 27 in the
  published order. It is preceded by an interlude card (copy in `items.toml [dark]`, layout in 04 §4.2). Keeping the first 40
  identical across modes means Standard and Extended trait scores for E…B are directly comparable.
- The SD3 uses its own **agreement** scale (not the IPIP accuracy scale): 1 Disagree strongly ·
  2 Disagree · 3 Neither agree nor disagree · 4 Agree · 5 Agree strongly.
- The Hat's Question stays last. Extended progress runs `n / 68`.

### 11.4 Scoring

The same pipeline as §§3–5, with 10 traits instead of 7. The trait order becomes
`E, A, C, ES, O, H, B, M, N, P`.

- `mean`, `pomp`, `z`, `pct` per §3, using `scoring.toml [extended.norms]` (**provisional**).
- Affinity uses the Extended weight matrix `[extended.weights]` (4 × 10, L2-normalised per row) and
  the Extended offsets `[extended.calibration]`.
- Extended weights (pre-normalisation). Only the Slytherin row changes. The others get zeros for
  M/N/P, because no study links them to the other houses:

| House | E | A | C | ES | O | H | B | M | N | P | Evidence |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Gryffindor | .6 | 0 | 0 | .3 | 0 | 0 | 1.0 | 0 | 0 | 0 | as §4.1 |
| Hufflepuff | 0 | 1.0 | .5 | −.2 | 0 | .8 | 0 | 0 | 0 | 0 | as §4.1 |
| Ravenclaw | 0 | 0 | .2 | 0 | 1.0 | 0 | 0 | 0 | 0 | 0 | as §4.1 |
| Slytherin | .1 | −.2 | 0 | 0 | 0 | −.6 | .2 | **.9** | **.5** | **.7** | Baran 2025 (sorted readers): Mach d≈.86, narcissistic rivalry d≈.89 / admiration d≈.44, psychopathy d≈.69. Crysel 2015 (Dirty Dozen). H and A are down-weighted because M/N/P now carry that signal. |

- **Planning-phase simulation** (numpy, 1M samples, seed 42, provisional 10×10 correlations):
  uncalibrated shares were G 17.8 / H 31.1 / R 16.9 / S 34.2 %. After calibration with the offsets
  committed in `scoring.toml` they are 24.8 / 24.9 / 24.8 / 25.5 %. The Hatstall rate at 0.10 is
  ≈ 9.2 %, the median top match ≈ 71.5 %, and **86.8 % of simulated people get the same house in
  Standard and Extended mode**. The Rust calibrator (`--mode extended`) must reproduce these figures.

### 11.5 Result code v2

```
bytes = [VERSION=2u8, choice u8] ++ std_value.to_le_bytes()  (u128, 40 answers, §6)
                                 ++ dark_value.to_le_bytes() (u64, Σ (r_j − 1)·5^j, j = 0..27)
code  = base64url_no_pad(bytes)    // 26 bytes → 35 chars
```

`5^27 ≈ 7.45e18 < 2^64`. Decoding rejects `dark_value ≥ 5^27`. A v1 code (24 chars) still decodes
as Standard. The version byte alone decides the mode. **The code does not contain age data**; an
Extended code only shows that someone *chose* Extended.

Quiz state during Extended: `m=x`, and `a` is a digit string of length 0–67 (`^[1-5]{0,67}$`).
Standard is `m=s` with length ≤ 40.

### 11.6 Dark Triad panel (FR-25)

Extended result pages add a panel after the trait profile. It shows three bars (M, N, P) with
approximate percentiles vs provisional norms, a one-line plain-language meaning each, and the label
**"everyday (subclinical) traits — not a diagnosis"**.
DT composite: `z_DT = mean(z_M, z_N, z_P)`.

### 11.7 The Shadow Side (FR-26) — lore layer, owner-supplied

**What it is:** a narrative panel that tells an Extended user how *their house's* dark path would
look, based on the owner's in-world premise: *if a student already had dark ambitions, the Hat would
sort them by what drives those ambitions.*

**What it is not:** it is **not a measurement and does not affect sorting.** The house is still
decided by §11.4. The panel must carry a visible **"Lore, not science"** badge. Construct anchors
are shown separately from the lore, with their evidence level, as the project's psychometric
standards require.

| Sorted house | Shadow type | Shadow name | Lore driver (owner's notes) | Closest measured anchor | Evidence level |
|---|---|---|---|---|---|
| Slytherin | **Dark** | *Dominion* | ambition, self-preservation, cunning, a hunger for power and superiority; the house most dark followers came from | high M + N, low H | Construct link is research-backed (Baran 2025; Crysel 2015). The lore is narrative. |
| Gryffindor | **Dark** | *Glory & Recklessness* | thrill-seeking, glory through combat, intimidation | high P, high B/E | Design hypothesis. SD3-P includes recklessness items, e.g. reversed P20 "I avoid dangerous situations." |
| Gryffindor (variant) | **Dark** | *The Borrowed Courage* | seeking protection by standing near the strongest | used when sorted Gryffindor **and** `z_B < 0` | Design hypothesis |
| Ravenclaw | **Obsession** | *Forbidden Knowledge* | curiosity about the Dark Arts, obsession with secret knowledge, wanting to outsmart death and lesser minds | high O + M | Design hypothesis |
| Hufflepuff | **Obsession** | *Blind Loyalty* | unwavering loyalty to a charismatic leader, a twisted duty to protect one's circle at any cost | high A + C | Weak support: Jakob 2019 found Hufflepuff linked to conformity/tradition *values*. Otherwise a design hypothesis. |

*Confirmed by owner (2026-11-30):* "Dark side" = shadows driven by dominance or harm (Slytherin,
Gryffindor). "Obsession side" = shadows driven by fixation (Ravenclaw: knowledge; Hufflepuff:
loyalty).

**Intensity**, from `z_DT` (planning sim shares in brackets):
- `faint` (`z_DT < 0`): "Your shadow is faint — the dark would have to work hard for you." (all 43 %; Hufflepuff 90 %)
- `stirring` (`0 ≤ z_DT < 1`): "Something in you would hear the call — and argue with it."
- `strong` (`z_DT ≥ 1`): "The Hat would keep a careful eye on you." (all 9.4 %; Slytherin 31 %, Hufflepuff 0 %)

Copy for each house × intensity (4 × 3 + Gryffindor variant × 3 = 15 snippets) goes in
`data/content.toml [shadow]`, written in checkpoint 2.1.

### 11.8 Extended-mode content rules (exceptions to §8.2)

- On **Extended result pages only**, the construct names *Machiavellianism, Narcissism,
  Psychopathy, Dark Triad* may appear, always with the "everyday, subclinical, not a diagnosis"
  framing. Words like *evil, monster, sick* never appear.
- The Shadow Side is always **hypothetical and in-world** ("*If* the dark ever came calling…").
  It never says "you are a Death Eater". "Death Eater" may be used as an in-world term, as house
  names are.
- **Never reproduce blood-purity or supremacy framing** in user copy, even as lore. It mirrors
  real-world racism. Use "a hunger for superiority" instead.
- No book or film character names in the UI (keeps the IP footprint small). The owner's notes
  mention two characters as inspiration; they stay in this design doc only.
- Consent screen notice (FR-22), shown before Extended starts: *"The Extended Sorting adds 27
  questions from a research scale of 'dark' personality traits. Some are blunt — about revenge,
  manipulation, risk-taking, the law and casual sex. Your answers aren't stored. You can choose the
  Standard Sorting instead."*

### 11.9 Limitations (add to `/about` in Extended context)

- Norms and the 10 × 10 correlation matrix for M/N/P are **provisional estimates**, so percentiles
  are approximate.
- SD3 psychometrics are debated. Its Machiavellianism and Psychopathy scales overlap strongly.
- The Shadow Side is narrative. Its construct anchors, apart from Slytherin's, are hypotheses.
- Self-declared age can be falsified.

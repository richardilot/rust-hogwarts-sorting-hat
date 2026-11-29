# Project Status

Update this file at the end of **every** session. It's the hand-off between models.

## Phase / stage tracker

| Stage | Model | Effort | Status | Sign-off (owner, date) | Notes |
|---|---|---|---|---|---|
| Requirements & Design | Opus 5.5 | High | 🟡 awaiting sign-off | | Plan + item banks + scoring config + numpy calibration checks; ADR-001 Extended mode |
| S1 Scaffold & CI | Sonnet 5.5 | **Medium** | ⏳ not started | | Fully specified boilerplate |
| S2a/b Domain core | Sonnet 5.5 | **High** + 👤 owner | ⏳ not started | | Co-programming: owner implements 👤 modules (see below). Must verify IPIP texts. |
| S2c Extended mode | Sonnet 5.5 | **High** + 👤 owner | ⏳ not started | | `age.rs` is 👤. Must verify SD3 texts. |
| S3 Quiz flow & age gate | Sonnet 5.5 | **High** | ⏳ not started | | CSP + HTMX + no-JS + FR-27 log hygiene |
| S4 Results & content | Sonnet 5.5 | **High** | ⏳ not started | | Tone rules, Shadow Side copy |
| S5 Visual theme & a11y | Sonnet 5.5 | **High** | ⏳ not started | | Biggest quality risk; iterate with screenshots |
| S6 Hardening, perf & conformance | Sonnet 5.5 + owner (Mac benchmarks) | **Medium** | ⏳ not started | | Includes the language-neutral conformance suite (NFR-Q4) |
| S7 Verification | Sonnet 5.5 + owner | **High** | ⏳ not started | | Defects only, no features |
| D1 README | Haiku 5.5 | **Medium** | ⏳ not started | | After S6 (needs perf numbers) |
| D2 Architecture & API docs | Haiku 5.5 | **Medium** | ⏳ not started | | After S7 |
| D3 Scoring & science docs | Haiku 5.5 | **High** | ⏳ not started | | Worked examples must match code output exactly |
| D4 Contributing, changelog, deploy | Haiku 5.5 | **Low–Medium** | ⏳ not started | | After S7 |

**Effort rule:** if a Medium stage fails its exit checks twice, re-run it at High. Higher effort spends more of the
5-hour and weekly limits, so keep one stage per fresh chat.

Status values: ⏳ not started · 🔨 in progress · 🟡 awaiting sign-off · ✅ signed off · ⛔ blocked · 👤 owner-written code

## Co-programming

**Co-programming: ON** (set to OFF to let Sonnet implement everything).

The owner is learning Rust on this project. For 👤 modules, Sonnet **must not write the function bodies**. Instead it:
1. creates the module with the public signatures, doc comments and `todo!()` bodies;
2. writes the full unit tests first (they fail until the owner implements);
3. continues with all other S2 work, which depends only on the signatures;
4. after the owner says "done", **reviews** the code (correctness vs 02, idioms, clippy) with comments and suggestions,
   **without rewriting it**, unless the owner asks.

| Module | Spec | What it teaches | Status |
|---|---|---|---|
| 👤 `src/domain/age.rs` — `is_adult()` | 02 §11.1 | pure functions, integer comparisons, boundary tests | ⏳ |
| 👤 `src/domain/stats.rs` — normal CDF (A&S 26.2.17), softmax, L2-normalise | 02 §§3–4 | arrays, `f32`, iterators, numeric care | ⏳ |
| 👤 `src/domain/code.rs` — result code v1/v2 encode/decode, quiz-state parsing | 02 §6, §11.5 | `u128`/`u64` maths, base64, custom error enums, `Result` + `?` | ⏳ |
| 👤 `src/bin/calibrate.rs` — Monte-Carlo calibrator (both modes) | 02 §7.1, §11.4 | `rand`, Cholesky, loops vs iterators, optional `rayon`, performance | ⏳ |

Expected extra time for S2 at a learning pace: ≈ 1–3 weeks part-time. S3 can start once `code.rs` passes its tests
(Sonnet can stub the rest behind the signatures). The calibrator is the only 👤 item that can run in parallel with S3–S4.

## Open questions for the owner

1. ~~Shadow Side mapping~~ — **confirmed by owner 2026-11-30** (Dark = Slytherin, Gryffindor; Obsession = Ravenclaw,
   Hufflepuff; plus the Gryffindor "Borrowed Courage" variant).
2. **Sign-off on the design** (00–06 + `data/*.toml`)? In particular, the house weight
   matrix (02 §4.1) and the decision to replace Dark Triad items with Honesty-Humility.
3. **License** for the code (suggested: MIT). Data is IPIP public domain; fonts are OFL.
4. Optional: download the Open-Source Psychometrics IPIP-FFM dataset on the Mac to replace
   the provisional norms (02 §7.2).

## Release blockers (must clear before any PUBLIC deployment)

| ID | Blocker | Owner action |
|---|---|---|
| RB-1 | SD3 is research-use-with-attribution, not public domain | Email Prof. D. L. Paulhus (UBC) for permission to use the SD3 in a public, non-commercial web app |
| RB-2 | Age gate processes the birth month/year of possible minors (UU PDP Art. 25; COPPA for US users) | Have someone qualified review FR-21/FR-27 and the privacy notice |
| RB-3 | IP guardrails (00 §6), plus renaming the app | Re-check before going public |

## Decision log (ADR-style)

### ADR-001 — Adults-only, opt-in Dark Triad via a neutral age gate (2026-11-30, accepted by owner)
- **Context:** the owner wants Dark Triad questions in the test, but the audience includes 13–17-year-olds.
- **Decision:** a neutral self-declared age gate (birth **month + year**). Under 18 → Standard only, silently. 18+ → choose
  Standard or **Extended** (opt-in). Extended adds the **SD3, all 27 items verbatim**, after the 40 Standard items. A separate
  Extended weight matrix and calibration. Result code v2. A Dark Triad panel. The owner's "Death Eater by house" notes are
  turned into a **Shadow Side** lore panel that does **not** affect sorting.
- **Alternatives rejected:** full DOB (more data, no benefit); automatic Extended at 18+ (no consent); Dirty Dozen (4 items
  per construct, weaker evidence); letting the Death Eater lore drive sorting (no research basis; violates "no invented
  weights").
- **Consequences:** +27 items for Extended users (≈ 12 min); a new licence dependency (RB-1); legal review before going
  public (RB-2); S2/S3/S4 grow (S2 gets an S2c split).
- **Owner decisions:** (a) edit in place · month + year · opt-in · SD3 × 27 verbatim.

## Change requests (after design sign-off)

| CR | Date | Requested by | Change | Affects | Decision |
|---|---|---|---|---|---|

## Defects

| ID | Severity | Req | Description | Fix commit | Status |
|---|---|---|---|---|---|

## Session log

| Date | Model | Stage | Summary |
|---|---|---|---|
| 2026-11-30 | Opus 5.5 | Design | Wrote SRS, psychometric design, architecture, UI spec, stages, test plan, 40-item bank, scoring config. Ran a compile spike (axum 0.8.9 + askama 0.16.1 + askama_web 0.16 + tower-http 0.7.1: OK, 3.9 MB binary) and a Monte-Carlo calibration sanity-check (shares 25 ± 1 %, hatstall ≈ 10 %). Golden vectors checked in numpy: all 4 houses reachable. Finding: all-neutral answers → Slytherin 83 %, so FR-20 (straight-lining guard) was added. |
| 2026-11-30 | Opus 5.5 | Design amendment | ADR-001: neutral age gate (month + year) + adults-only opt-in Extended mode (SD3 × 27 verbatim) + Shadow Side lore panel. Extended weights simulated in numpy (calibrated shares 25 ± 0.6 %, 86.8 % same house as Standard). Docs 00–06, `data/*.toml` and CLAUDE.md updated in place. |
| 2026-11-30 | Opus 5.5 | Planning update | Shadow mapping confirmed. Added the per-stage effort column, co-programming (4 owner-written modules, test-first), and the conformance suite (NFR-Q4) in S6. |

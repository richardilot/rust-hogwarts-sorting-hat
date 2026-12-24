# Project Status

Stages, decisions, blockers and defects. Update it when a stage opens or closes. For the exact point
where work stopped, see `PROGRESS.md`.

## Phase / stage tracker

| Stage | Model | Effort | Status | Sign-off (owner, date) | Notes |
|---|---|---|---|---|---|
| Requirements & Design | Opus 5.5 | High | ✅ signed off | owner, 2026-12-24 | Signed off by starting Stage 1 |
| 1 · Playable quiz | Opus 5.6 | Low | 🟡 awaiting sign-off | | Finished 2026-12-24, run at Medium effort. Checkpoints 1.1–1.8. Also creates the `learn` branch. |
| 2 · Finished app | Opus 5.6 | Medium | ⏳ not started | | Checkpoints 2.1–2.7. Ends with screenshots for the owner. |
| 3 · Release | Opus 5.6 + owner (Mac measurements) | Medium | ⏳ not started | | Checkpoints 3.1–3.6 |
| 4 · Documentation | Haiku 5.5 | Medium | ⏳ not started | | Checkpoints 4.1–4.4 |

Status values: ⏳ not started · 🔨 in progress · 🟡 awaiting sign-off · ✅ signed off · ⛔ blocked

## Open questions for the owner

1. ~~Shadow Side mapping~~ — **confirmed by owner 2026-11-30** (Dark = Slytherin, Gryffindor; Obsession = Ravenclaw,
   Hufflepuff; plus the Gryffindor "Borrowed Courage" variant).
2. ~~Sign-off on the design~~ — **signed off 2026-12-24** by starting Stage 1 (00–06 + `data/*.toml`). In particular, the house weight
   matrix (02 §4.1) and the use of Honesty-Humility in Standard mode.
3. ~~License~~ — the owner added a `LICENSE` file to the repo.
4. Optional: download the Open-Source Psychometrics IPIP-FFM dataset on the Mac to replace
   the provisional norms (02 §7.2).
5. Optional, before Stage 2: a clickable mock-up of the hall, one question and the reveal, so the look is agreed before
   it is built (ADR-004).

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

### ADR-002 — Four large, resumable stages (2026-12-24, accepted by owner)
- **Context:** the owner found many tiny steps exhausting to run in another project, but a stage must survive
  a 5-hour or weekly limit.
- **Decision:** 11 stages become 4. Each runs without stopping through internal checkpoints, saves at each one
  and ends in one pull request. One prompt starts and resumes. `PROGRESS.md` is the save file.
- **Co-programming change:** Claude writes `age.rs`, `stats.rs`, `code.rs` and `calibrate.rs` in Stage 1. The
  owner rewrites them on a separate `learn` branch. This replaces the earlier rule that Claude never writes them.
- **Alternatives rejected:** stopping when the budget runs low (Claude cannot see the limit); waiting for the
  owner's modules inside Stage 1 (stalls the build).
- **Consequences:** larger pull requests to review; small decisions are made without asking and reviewed at the end
  of the stage. GitHub is not connected yet, so a bundle fallback exists (05 §2.3).

### ADR-003 — Opus 5.6: Low for Stage 1, Medium for Stages 2–3 (2026-12-24, proposed)
- **Context:** the earlier plan used Sonnet at High. The 5.6 models change the comparison.
- **Evidence:** Artificial Analysis figures as republished by RepoSpend (cost per task · FrontierCode-AA · Terminal-Bench):
  Opus Low $1.44 · 54.3 % · 64.6 %; Opus Medium $1.62 · 52.9 % · 66.2 %; Sonnet High $1.42 · 52.4 % · 57.1 %.
- **Decision:** Low where automated tests catch mistakes (Stage 1). Medium where they do not: visual design, writing
  (Stage 2), and the final verification (Stage 3).
- **Uncertainty:** general benchmarks, not Rust web work, and API cost is only a proxy for plan usage. Anthropic's own
  advice is to start at Medium. Revisit after the first few checkpoints.

### ADR-004 — A living Hat in a crowded hall (2026-12-24, requested by owner; details proposed)
- **Context:** the owner found the Stage 1 page dull and wants an animated Hat that judges, in a ceremony hall full
  of students. The signed-off design had a starry sky and a 3-second Hat animation at the reveal only.
- **Decision:** add FR-28, FR-29 and NFR-A4. The Hat and hall are on screen throughout, outside the swapped card. The
  Hat reacts identically to every answer during the quiz and judges at the reveal (02 §5b).
- **Alternatives rejected:** film stills, or a copy of the film's Hat (IP guardrails, 00 §6); a Hat that reacts to
  each answer (it could steer the next answers); video, canvas or an animation library (page weight and CSP);
  sound (out of scope for v1).
- **Consequences:** checkpoints 2.5 and 2.6 grow. SVG budget rises from 40 to 70 KB; the parts of the page budget now add
  up to about 348 of 350 KB, so there is no slack left. The mobile Lighthouse target of 95 (NFR-P8) is at more risk.
  View Transitions are dropped.

## Change requests (after design sign-off)

| CR | Date | Requested by | Change | Affects | Decision |
|---|---|---|---|---|---|
| CR-001 | 2026-12-24 | Owner | Living Hat during the whole quiz, and a hall with a crowd as the background | FR-28, FR-29, NFR-A2, NFR-A4; 02 §5b; 03 §4; 04 §§1–6; checkpoints 2.1, 2.5–2.7 | Added to the plan at the owner's request. Starting Stage 2 signs off the details (ADR-004). |
| CR-002 | 2026-12-24 | Owner | The disclaimer on Extended pages says "published" instead of "public-domain" items, because the SD3 is not public domain | 02 §8.3; `templates/`, `src/web` | Approved by the owner in a comment on PR #1. Done. |

## Measurements (indicative until checkpoint 3.6)

Machine: MacBook Pro, Apple M5 Pro, macOS 27.3, rustc 1.100.1.

| Checkpoint | Measurement | Value | Target |
|---|---|---|---|
| 1.1 | Release binary size (scaffold only) | 3.0 MB | ≤ 15 MB (NFR-P4) |
| 1.8 | Release binary size | 3.4 MB | ≤ 15 MB (NFR-P4) |
| 1.6 | Decode + score + explain, criterion median | 0.29 µs Standard, 0.36 µs Extended | ≤ 5 µs (NFR-P1) |
| 1.6 | Calibrator, 1M samples | 0.1 s in either mode, single thread | < 1 s (NFR-P9) |

## Defects

| ID | Severity | Req | Description | Fix commit | Status |
|---|---|---|---|---|---|

## Session log

| Date | Model | Stage | Summary |
|---|---|---|---|
| 2026-11-30 | Opus 5.5 | Design | Wrote SRS, psychometric design, architecture, UI spec, stages, test plan, 40-item bank, scoring config. Ran a compile spike (axum 0.8.9 + askama 0.16.1 + askama_web 0.16 + tower-http 0.7.1: OK, 3.9 MB binary) and a Monte-Carlo calibration sanity-check (shares 25 ± 1 %, hatstall ≈ 10 %). Golden vectors checked in numpy: all 4 houses reachable. Finding: all-neutral answers → Slytherin 83 %, so FR-20 (straight-lining guard) was added. |
| 2026-11-30 | Opus 5.5 | Design amendment | ADR-001: neutral age gate (month + year) + adults-only opt-in Extended mode (SD3 × 27 verbatim) + Shadow Side lore panel. Extended weights simulated in numpy (calibrated shares 25 ± 0.6 %, 86.8 % same house as Standard). Docs 00–06, `data/*.toml` and CLAUDE.md updated in place. |
| 2026-11-30 | Opus 5.5 | Planning update | Shadow mapping confirmed. Added the per-stage effort column, co-programming (4 owner-written modules, test-first), and the conformance suite (NFR-Q4) in S6. |
| 2026-12-24 | Opus 5.6 | Plan restructure | ADR-002: 4 resumable stages, `PROGRESS.md`, one prompt, `learn` branch. ADR-003: model choice. Old stage names replaced in every document; three wrong section references in 02 §11 corrected; Rust install note updated. |
| 2026-12-24 | Opus 5.6 | Stage 1 | Checkpoints 1.1–1.8. The quiz is playable from age gate to house, with and without JavaScript (checked in headless Edge). All 67 item texts verified; two SD3 items and the SD3 instruction corrected to the published paper. Offsets regenerated in Rust; planning figures reproduced. `learn` branch created. No deviations from the requirements; small decisions are listed in `PROGRESS.md`. |
| 2026-12-24 | Opus 5.6 | Plan change | CR-001 / ADR-004: living Hat and hall added to documents 01–06, `PROGRESS.md` and `CLAUDE.md`. No code changed. |

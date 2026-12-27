# Project Status

Stages, decisions, blockers and defects. Update it when a stage opens or closes. For the exact point
where work stopped, see `PROGRESS.md`.

## Phase / stage tracker

| Stage | Model | Effort | Status | Sign-off (owner, date) | Notes |
|---|---|---|---|---|---|
| Requirements & Design | Opus 5.5 | High | ✅ signed off | owner, 2026-12-24 | Signed off by starting Stage 1 |
| 1 · Playable quiz | Opus 5.6 | Low | ✅ signed off | owner, 2026-12-25 (PR #1 merged, Stage 2 started) | Finished 2026-12-24, run at Medium effort. Checkpoints 1.1–1.8. Also creates the `learn` branch. |
| 2 · Finished app | Opus 5.6 | Medium | ✅ signed off | owner, 2026-12-26 (PR #3 merged, Stage 3 started) | Finished 2026-12-26. Checkpoints 2.1–2.7. Screenshots in `docs/screenshots/stage-2`. |
| 3 · Release | Opus 5.6 + owner (Mac measurements) | Medium | ✅ signed off | owner, 2026-12-27 (PR #4 merged) | Finished 2026-12-27. Checkpoints 3.1–3.6. Tagged `v1.0.0` |
| 4 · Documentation | Haiku 5.5 | Medium | ✅ signed off | owner, 2026-12-27 (PR #7 merged) | Checkpoints 4.1–4.4. Tag `v1.0.0` is unchanged |

Status values: ⏳ not started · 🔨 in progress · 🟡 awaiting sign-off · ✅ signed off · ⛔ blocked

## Open questions for the owner

1. ~~Shadow Side mapping~~ — **confirmed by owner 2026-11-30** (Dark = Slytherin, Gryffindor; Obsession = Ravenclaw,
   Hufflepuff; plus the Gryffindor "Borrowed Courage" variant).
2. ~~Sign-off on the design~~ — **signed off 2026-12-24** by starting Stage 1 (00–06 + `data/*.toml`). In particular, the house weight
   matrix (02 §4.1) and the use of Honesty-Humility in Standard mode.
3. ~~License~~ — the owner added a `LICENSE` file to the repo.
4. Optional: download the Open-Source Psychometrics IPIP-FFM dataset on the Mac to replace
   the provisional norms (02 §7.2).
5. ~~Optional, before Stage 2: a clickable mock-up of the hall, one question and the reveal~~ — **done 2026-12-25**:
   `docs/mockup/hall-mockup.html`. It is the approved look for Stage 2 (CR-003).

## Release blockers (must clear before any PUBLIC deployment)

| ID | Blocker | Owner action |
|---|---|---|
| RB-1 | SD3 is research-use-with-attribution, not public domain | Email Prof. D. L. Paulhus (UBC) for permission to use the SD3 in a public, non-commercial web app |
| RB-2 | Age gate processes the birth month/year of possible minors (UU PDP Art. 25; COPPA for US users) | Have someone qualified review FR-21/FR-27 and the privacy notice |
| RB-3 | IP guardrails (00 §6), plus renaming the app | Re-check before going public. **Replace or clear the Hat and the four crest animals** (CR-003), and delete `docs/mockup/art-source/crest-reference.png` from the repo, including its git history |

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

### ADR-005 — Pre-rendered art from the approved mock-up (2026-12-25, accepted by owner)
- **Context:** the owner reviewed a clickable mock-up over several rounds and wanted a 2.5D look like an early-2000s game,
  a Hat close to the film and game Hat, and house crests with their animals.
- **Decision:** `docs/mockup/hall-mockup.html` is the approved look. The art is pre-rendered WebP instead of flat SVG.
  The Hat and the four crest animals may break the "original art only" rule while the project is private (00 §6).
- **Alternatives rejected:** flat SVG and abstract sigils (the owner wanted something richer and closer to the familiar crests); hand-sculpted original animals
  (tried, not convincing enough); drawing the scene live with WebGL or canvas (battery, CSP, no-JS).
- **Consequences:** the first page load may reach 1000 KB instead of 350 KB, so it is slower on weak mobile connections and
  the Lighthouse target of 95 may be missed. RB-3 is now a real task, not only a check. This replaces ADR-004's rejection
  of a copy of the film's Hat, and its SVG budget.

### ADR-006 — Three languages, chosen in the address (2026-12-27, requested by owner; details proposed)
- **Context:** the owner wants a language switcher for English, Indonesian and Dutch. The app has no cookies and stores nothing.
- **Decision:** English keeps every existing address. Indonesian lives under `/id`, Dutch under `/nl`. A result code is the same in
  every language, so any result opens in all three. Item texts come from published translations where we found the wording;
  every other statement is our own translation, and the note under the question says so.
- **Alternatives rejected:** a cookie (NFR-S1); `?lang=` (easy to lose, and forms drop it); choosing by `Accept-Language` (the same
  link would then show different pages to different people); machine translations.
- **Consequences:** three texts to maintain for every change. Norms and house offsets still come from English-language data, so
  percentiles are rougher in the other two languages; the pages say so. The scoring and the result codes do not change.

## Change requests (after design sign-off)

| CR | Date | Requested by | Change | Affects | Decision |
|---|---|---|---|---|---|
| CR-001 | 2026-12-24 | Owner | Living Hat during the whole quiz, and a hall with a crowd as the background | FR-28, FR-29, NFR-A2, NFR-A4; 02 §5b; 03 §4; 04 §§1–6; checkpoints 2.1, 2.5–2.7 | Added to the plan at the owner's request. Starting Stage 2 signs off the details (ADR-004). |
| CR-002 | 2026-12-24 | Owner | The disclaimer on Extended pages says "published" instead of "public-domain" items, because the SD3 is not public domain | 02 §8.3; `templates/`, `src/web` | Approved by the owner in a comment on PR #1. Done. |
| CR-003 | 2026-12-25 | Owner | Stage 2 builds the look of the mock-up: pre-rendered art, a Hat close to the film and game Hat, shield crests with animals, a 1000 KB page limit, and a private-use exception to "original art only" | 00 §6; FR-28, NFR-P7, NFR-P8; 03 §§2, 4; 04 §§1, 3, 6; checkpoints 2.1, 2.5, 2.6; RB-3; `CLAUDE.md` | Approved by the owner 2026-12-25 (ADR-005) |
| CR-004 | 2026-12-26 | Claude | `Referrer-Policy: same-origin` instead of `no-referrer`. Browsers then name the origin in our own form posts, so the cross-site check works over plain `http://` too. Other sites still receive no referrer | NFR-S2; 03 §5; `src/web/security.rs`, its tests, `conformance/run.py` | Approved by the owner 2026-12-27. Done; fixes D-03 |
| CR-005 | 2026-12-27 | Owner | "Save as PDF" button and a print stylesheet. The PDF leaves out the address, and the answer breakdown too unless the visitor ticks a box (added at the owner's request the same day). A "Share on WhatsApp" link waits until the app has a public address | FR-16; 04 §4.3; `result.html`, `app.css`, `app.js` | PDF approved by the owner 2026-12-27, done. WhatsApp postponed until the app is public |
| CR-006 | 2026-12-27 | Owner | Language switcher. 01 puts i18n out of scope for v1, so this comes after `v1.0.0`. It covers every page, `data/content.toml` and the quiz statements. Statements should come from published translations where they exist; anything we translate ourselves must be labelled as such. The choice needs a place in the URL, because the app has no cookies. The norms and house offsets come from English data | 01 scope and new FR; 02 §§1, 11; 03 routes; 04; `data/*`, all templates, content lint, conformance | Approved by the owner 2026-12-27: English, Indonesian and Dutch, before Stage 4 (ADR-006). Done on `stage/cr-006-languages` |
| CR-007 | 2026-12-27 | Owner | The wizard card: a result picture for a story or a post that contains no private data. It replaces the WhatsApp link that CR-005 postponed. "What you bring" was added the same day. **Private chats only** until RB-3 replaces the crests | FR-31; 03 §4; 04 §4.3; 06; `cr-007-share-card.md`; `share_card.rs`, `_share_card.html`, `share-card*.js`, `share-card.css`, the three `ui.toml` files, one check in `conformance/run.py` | Requested by the owner. Done on `stage/cr-007-share-card`, PR #6 |
| CR-008 | 2026-12-28 | Owner | Teach visitors with low or middling (digital) literacy what kind of test this is and where the statements come from: short explanations on the landing page, the result page and `/about`; a plain source note under each question; "78 out of 100 people" instead of "78 % of people" in the reasons | FR-01, FR-12, FR-13, new FR-32; 04 §§4.1–4.4; `ui.toml` × 3, `about/_*.html`, `_explain.html`, `_question.html`, `index.html`, `icons.svg`, `app.css`; `conformance/run.py` | Requested and approved by the owner 2026-12-28. Done on `stage/cr-008-explain` |

## Measurements (indicative until checkpoint 3.6)

Machine: MacBook Pro, Apple M5 Pro, macOS 27.3, rustc 1.100.1.

| Checkpoint | Measurement | Value | Target |
|---|---|---|---|
| 1.1 | Release binary size (scaffold only) | 3.0 MB | ≤ 15 MB (NFR-P4) |
| 1.8 | Release binary size | 3.4 MB | ≤ 15 MB (NFR-P4) |
| 1.6 | Decode + score + explain, criterion median | 0.29 µs Standard, 0.36 µs Extended | ≤ 5 µs (NFR-P1) |
| 1.6 | Calibrator, 1M samples | 0.1 s in either mode, single thread | < 1 s (NFR-P9) |
| 2.7 | Lighthouse performance, mobile, simulated (pre-check) | `/` 87, `/start` 86, `/about` 94, result 81 | target ≥ 95 (NFR-P8). The art is the cause, which CR-003 accepts. No layout shift, no blocking |
| 2.7 | Frame rate on a phone-size screen with a 4× slower CPU | 60 fps on the landing page and during the reveal | |
| 2.7 | Release binary size with all art and fonts | 4.8 MB | ≤ 15 MB (NFR-P4) |
| 3.2 | Container image (arm64) | 12 MB to download, 44 MB unpacked, of which 5.4 MB is the app | < 30 MB (03 §8, which doesn't say which of the two) |
| 3.2 | Memory of the idle container | 4 MB | |
| 3.4 | Full benchmark, trial run | every limit of NFR-P1 to P6 and P9 is met; see `docs/perf-report.md` | |
| 3.5 | Page weight, heaviest page (Extended result, 1440 px, scrolled to the end) | 919 KB | ≤ 1000 KB (NFR-P7) |
| CR-006 | Quick benchmark with three languages (trial run, not the final method) | `GET /r/{code}` 66,332 req/s, p99 3.37 ms; answer p99 1.57 ms; memory 7.2 MiB idle, 35.5 MiB under load; cold start 12.4 ms; binary 5.7 MB | all within NFR-P2 to P6. The figures in `docs/perf-report.md` are from before CR-006 |

## Defects

| ID | Severity | Req | Description | Fix commit | Status |
|---|---|---|---|---|---|
| D-01 | Medium | FR-13 | The source note under a question can name the trait being measured ("VIA character strengths (Valor/Bravery)", "HEXACO Honesty-Humility scales"), which could influence the answer. Fix the labels in `data/items.toml` in checkpoint 2.1. | the commit titled `2.1:` | fixed 2026-12-25; `no_question_page_names_a_trait` guards it |
| D-02 | Major | FR-18, 3.2 | The container image stopped building after 3.3, because `Cargo.toml` names an example that the build could not see. Found by building it again at the end of 3.5. | the commit titled `3.5: fix the container build` | fixed 2026-12-26; CI now builds the image and tests the container |
| D-03 | Major | NFR-S4, FR-21 | Over plain `http://` on any address but localhost, such as a phone on the home network, the age gate answers 403. `no-referrer` makes browsers send `Origin: null`, and they send `Sec-Fetch-Site` only over HTTPS or to localhost, so nothing vouches for the request. HTTPS and localhost are not affected. | the commit titled `3.6: same-origin referrer policy` | fixed 2026-12-27 |

## Session log

| Date | Model | Stage | Summary |
|---|---|---|---|
| 2026-11-30 | Opus 5.5 | Design | Wrote SRS, psychometric design, architecture, UI spec, stages, test plan, 40-item bank, scoring config. Ran a compile spike (axum 0.8.9 + askama 0.16.1 + askama_web 0.16 + tower-http 0.7.1: OK, 3.9 MB binary) and a Monte-Carlo calibration sanity-check (shares 25 ± 1 %, hatstall ≈ 10 %). Golden vectors checked in numpy: all 4 houses reachable. Finding: all-neutral answers → Slytherin 83 %, so FR-20 (straight-lining guard) was added. |
| 2026-11-30 | Opus 5.5 | Design amendment | ADR-001: neutral age gate (month + year) + adults-only opt-in Extended mode (SD3 × 27 verbatim) + Shadow Side lore panel. Extended weights simulated in numpy (calibrated shares 25 ± 0.6 %, 86.8 % same house as Standard). Docs 00–06, `data/*.toml` and CLAUDE.md updated in place. |
| 2026-11-30 | Opus 5.5 | Planning update | Shadow mapping confirmed. Added the per-stage effort column, co-programming (4 owner-written modules, test-first), and the conformance suite (NFR-Q4) in S6. |
| 2026-12-24 | Opus 5.6 | Plan restructure | ADR-002: 4 resumable stages, `PROGRESS.md`, one prompt, `learn` branch. ADR-003: model choice. Old stage names replaced in every document; three wrong section references in 02 §11 corrected; Rust install note updated. |
| 2026-12-24 | Opus 5.6 | Stage 1 | Checkpoints 1.1–1.8. The quiz is playable from age gate to house, with and without JavaScript (checked in headless Edge). All 67 item texts verified; two SD3 items and the SD3 instruction corrected to the published paper. Offsets regenerated in Rust; planning figures reproduced. `learn` branch created. No deviations from the requirements; small decisions are listed in `PROGRESS.md`. |
| 2026-12-24 | Opus 5.6 | Plan change | CR-001 / ADR-004: living Hat and hall added to documents 01–06, `PROGRESS.md` and `CLAUDE.md`. No code changed. |
| 2026-12-25 | Opus 5.6 | Mock-up and plan change | Clickable mock-up of the hall, one question, the Hat's states and all four reveals, with its art sources. CR-003 / ADR-005 added to documents 00, 01, 03, 04, 05, `PROGRESS.md` and `CLAUDE.md`. Defect D-01 found and logged. No app code changed. |
| 2026-12-26 | Opus 5.6 | Stage 2 | Checkpoints 2.1–2.7. Written content with a lint test, full result pages, about and error pages, and the mock-up's look on every page. D-01 fixed. The missing SD3 review citation is completed. No deviations from the requirements; one content question for the owner is in `PROGRESS.md`. |
| 2026-12-26 | Opus 5.6 | Stage 3 | Checkpoints 3.1–3.5. Request timeout, `--healthcheck`, container image, conformance suite, benchmark script with a trial run, traceability matrix filled in. One defect (D-02) found and fixed; compression was changed because memory under load came too close to its limit. FR-19 (priority C) is deferred. |
| 2026-12-27 | Opus 5.6 + owner | Stage 3 | Checkpoint 3.6. The owner's final benchmark passes every limit; Lighthouse is recorded in `docs/perf-report.md`. The owner reports that the phone test and the VoiceOver pass are good. CR-004 (fixes D-03) and CR-005 (Save as PDF, answers optional) are done. |
| 2026-12-27 | Opus 5.6 | CR-006 | English, Indonesian and Dutch on every page, with a switcher. Published translations for 30 Indonesian and 20 Dutch items; the rest is our own and labelled. Scoring, result codes and English addresses unchanged. Built on `stage/3-release`, because PR #4 was merged only during the session. |
| 2026-12-27 | Opus 5.6 | CR-007 | The wizard card in three languages, checkpoints W.1–W.4. Built beside CR-006 and joined with it after PR #5 was merged. The heaviest page is now 923 KB, or 928 KB with a picture (limit 1000). |
| 2026-12-27 | Haiku 5.5 | Stage 4 | Checkpoint 4.1: README rewritten from the code, with the release blockers, licenses and screenshots. Worked-example numbers recomputed from the LION golden vector and matched. Cargo checks not run here (no Rust toolchain). `Cargo.toml` version still 0.1.0, against tag v1.0.0. |
| 2026-12-27 | Haiku 5.5 | Stage 4 | Checkpoint 4.2: `architecture.md` and `http-api.md`, checked against `src/web` and the templates. Checkpoint 4.3: `scoring.md` and `science.md`. The LION worked example was recomputed in Python from the raw answers and matches `conformance/fixtures/results.json`. Checkpoint 4.4: `CONTRIBUTING.md`, `CHANGELOG.md`, `docs/deploy.md`, README links. Stage 4 closed locally. |
| 2026-12-28 | Opus 5.6 | CR-008 | Short explanations in three languages (FR-32). Scoring, result codes and item texts are unchanged. All tests and the conformance suite pass; checked in Chrome at 360 and 1280 px. Not yet tried with real readers. |

# Project Status

Update this file at the end of **every** session. It's the hand-off between models.

## Phase / stage tracker

| Stage | Model | Status | Sign-off (owner, date) | Notes |
|---|---|---|---|---|
| Requirements & Design | Opus 5.5 (high) | ✅ done — awaiting sign-off | | Plan + item bank + scoring config + calibration sanity-check (numpy) |
| S1 Scaffold & CI | Sonnet 5.5 | ⏳ not started | | |
| S2 Domain core | Sonnet 5.5 | ⏳ not started | | Must verify item texts against ipip.ori.org (unreachable during planning) |
| S3 Quiz flow | Sonnet 5.5 | ⏳ not started | | |
| S4 Results & content | Sonnet 5.5 | ⏳ not started | | |
| S5 Visual theme & a11y | Sonnet 5.5 | ⏳ not started | | |
| S6 Hardening & perf | Sonnet 5.5 + owner (Mac benchmarks) | ⏳ not started | | |
| S7 Verification | Sonnet 5.5 + owner | ⏳ not started | | |
| D1 README | Haiku 5.5 | ⏳ not started | | after S6 (needs perf numbers) |
| D2 Architecture & API docs | Haiku 5.5 | ⏳ not started | | after S7 |
| D3 Scoring & science docs | Haiku 5.5 | ⏳ not started | | after S7 |
| D4 Contributing, changelog, deploy | Haiku 5.5 | ⏳ not started | | after S7 |

Status values: ⏳ not started · 🔨 in progress · 🟡 awaiting sign-off · ✅ signed off · ⛔ blocked

## Open questions for the owner

1. **Sign-off on the design** (00–06 + `data/*.toml`)? In particular, the house weight
   matrix (02 §4.1) and the decision to replace Dark Triad items with Honesty-Humility.
2. **License** for the code (suggested: MIT). Data is IPIP public domain; fonts are OFL.
3. Optional: download the Open-Source Psychometrics IPIP-FFM dataset on the Mac to replace
   the provisional norms (02 §7.2).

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

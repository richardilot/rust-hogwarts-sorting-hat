# Progress — the save file

A session can be cut off at any moment by a usage limit, with no warning. This file, plus the last
saved commit, is all a new session needs to carry on. The rules are in `05-stages.md` §2.

**The live copy is on the current `stage/*` branch, not on `main`,** until that stage is merged.

## Now

| Field | Value |
|---|---|
| Stage | 1 · Playable quiz |
| Branch | `stage/1-playable-quiz` |
| Current checkpoint | 1.2 Data loading, validation, item-text verification |
| State | in progress |
| **Next action** | Write `src/domain/model.rs` and `src/domain/data.rs` with `Domain::validate()` (03 §3) |
| Failing or unfinished | nothing |
| Save target | GitHub (`origin`), pushed at every save; local commits on the Mac |
| After the stage PR is merged | Owner request: delete the merged `stage/*` branch, locally and on GitHub. Never delete `learn`. |

## Checkpoints

Tick a box only in the same commit that makes its "Done when" line true.

**Stage 1 · Playable quiz**
- [x] 1.1 Scaffold & CI
- [ ] 1.2 Data loading, validation, item-text verification
- [ ] 1.3 Standard scoring
- [ ] 1.4 Result codes & quiz state
- [ ] 1.5 Extended scoring & age rule
- [ ] 1.6 Calibrator & scoring benchmark
- [ ] 1.7 Age gate & Standard quiz flow
- [ ] 1.8 Extended flow, plain result page, `learn` branch, stage close

**Stage 2 · Finished app**
- [ ] 2.1 Written content & content lint
- [ ] 2.2 Standard result page
- [ ] 2.3 Extended result panels
- [ ] 2.4 About & error pages
- [ ] 2.5 Theme: foundations, landing, age gate, quiz
- [ ] 2.6 Theme: reveal, hat, sigils, house palettes
- [ ] 2.7 Responsive, accessibility, screenshots, stage close

**Stage 3 · Release**
- [ ] 3.1 Hardening
- [ ] 3.2 Docker
- [ ] 3.3 Conformance suite
- [ ] 3.4 Benchmark script & performance report
- [ ] 3.5 Verification & defect fixing
- [ ] 3.6 Owner measurements, release

**Stage 4 · Documentation**
- [ ] 4.1 README
- [ ] 4.2 Architecture & HTTP API
- [ ] 4.3 Scoring & science
- [ ] 4.4 Contributing, changelog, deploy, stage close

## Decisions made without asking

Small choices the plan did not settle. The owner reviews them at the end of the stage.

| Checkpoint | Decision | Why |
|---|---|---|
| 1.1 | Request logs show the route pattern (`/r/{code}`), never the real URI | A result code contains every answer, and a query string could carry a birth date (NFR-S1, FR-27) |
| 1.1 | Hashed asset URLs, ETag and immutable caching built now instead of in 3.1 | `rust-embed` already supplies the content hash |

## Questions for the owner

Collected here and asked together at the end of the stage. Real blockers are the only exception
(`05-stages.md` §2.4).

| Checkpoint | Question | What was done meanwhile |
|---|---|---|

## Resume log

One line per session, so a gap or a repeated failure is visible.

| Date | Model | From → to | Note |
|---|---|---|---|
| 2026-12-24 | Opus 5.6 | 1.1 → | First session. Owner's uncommitted plan edits committed on this branch at their request. |

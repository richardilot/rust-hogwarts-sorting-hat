# 05 — Stages

Four large stages. Each one starts with a single prompt, runs through its checkpoints without
stopping, and ends in one pull request. A stage may span several sessions and several 5-hour
windows: checkpoints make that safe. Decision record: ADR-002 in `STATUS.md`.

## 1. Overview

| Stage | Result | Model · effort | Checkpoints |
|---|---|---|---|
| **1 · Playable quiz** | The whole quiz works in a browser, age gate to sorted house, with plain styling | Opus 5.6 · Low | 1.1–1.8 |
| **2 · Finished app** | Result pages, Shadow Side, about page, full visual theme | Opus 5.6 · Medium | 2.1–2.7 |
| **3 · Release** | Hardening, Docker, conformance suite, benchmarks, verification, `v1.0.0` | Opus 5.6 · Medium | 3.1–3.6 |
| **4 · Documentation** | README and technical docs | Haiku 5.5 · Medium | 4.1–4.4 |

Stage 1 runs at Low because its tests catch mistakes. If a session reports a checkpoint as stuck, resume
it at Medium. If usage limits get tight, Stages 2 and 3 can drop to Low too (ADR-003). The plan does not
depend on the model: any session can pick up from `PROGRESS.md`.

**The one prompt, used to start and to resume:**

```
Continue the Rust Sorting Hat project.
```

**In Claude Code (default).** Open a terminal on the Mac:

```bash
cd ~/Project/rust-hogwarts-sorting-hat
claude
```

Choose the model and effort from the table with `/model`, then send the prompt. After a limit resets,
run `/clear` before sending it again: `PROGRESS.md` holds the state, and a short session uses fewer
tokens than a long one. Keep the Mac awake while a stage runs.

**In chat (fallback).** Attach the GitHub repo, or the project folder without GitHub, choose the same
model and effort, and send the same prompt.

**Sign-off:** merging a stage's pull request and sending the prompt again is the owner's sign-off on
that stage. For Stage 1, sending the prompt is the sign-off on the design. No box needs ticking by
hand: the next session records the sign-off in `STATUS.md`.

---

## 2. How a stage runs

### 2.1 Pre-flight (start of every session, first or resumed)

1. **Find the work.**
   - *Claude Code:* run `git status` and `git fetch`. If a `stage/*` branch is not yet merged into
     `main`, switch to it. If there is none, update `main` and branch from it as `stage/<n>-<name>`.
     Uncommitted changes on a stage branch are usually the last session's unsaved work: review them,
     run the tests, and commit them as `wip`. Uncommitted changes on `main` or `learn` belong to the
     owner: leave them alone and ask before switching branches. Never discard or stash them.
   - *Chat:* clone the repo and do the same, or use a bundle (§2.3).
2. Read `PROGRESS.md` **on that branch**, then `STATUS.md`, then the current checkpoint below and
   only the plan sections it references.
3. Check the toolchain (03 §7). Once a crate exists, run
   `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.
   Trust the results over the notes: if a ticked checkpoint fails, untick it and repair it first.
4. **Prove that saving works before writing code.** Push the branch.
   - *Claude Code:* if the push fails, tell the owner once and carry on. Local commits on the Mac
     survive a cut-off. Retry the push at every checkpoint.
   - *Chat:* if the push fails, use §2.3. If that fails too, stop and tell the owner.
5. Add a line to the resume log, then continue from "Next action".

### 2.2 Saving

Claude cannot see how much of a usage limit is left, so nothing may depend on stopping neatly.
**Save early, not at the end.**

- **Checkpoint save:** when "Done when" is true, one commit contains the code, the ticked box and the
  updated "Now" table. Message `1.3: <summary>`. Push it at once.
- **Work-in-progress save:** after each finished module or template, and before any long step (a big
  refactor, a long build, a batch of screenshots), commit and push as `wip 1.3: <summary>`. Failing
  tests are allowed in a `wip` commit; list them under "Failing or unfinished".
- **"Next action" is always one concrete instruction,** for example "write `decode_v2` in
  `src/domain/code.rs`; test `v2_rejects_overflow` is failing". Update it in every save.
- A cut-off therefore costs at most the work since the last save.

### 2.3 Chat only: saving without GitHub

Skip this section in Claude Code, where commits are already on the owner's Mac.

In chat without push access, commits exist only in the cloud workspace. That survives a 5-hour limit in
the **same chat**, but a new chat cannot see it. So at every checkpoint save, also put a complete copy
outside the workspace:

1. `git bundle create stage-<n>.bundle --all`
2. If the owner's Mac is connected, write it to `tmp/stage-<n>.bundle` in the project folder (`tmp/` is
   git-ignored), replacing the previous one. If not, send the bundle in the chat.

To resume from a bundle: `git clone stage-<n>.bundle`, then check out the stage branch. To move a bundled
stage into Claude Code, run `git fetch tmp/stage-<n>.bundle 'stage/*:stage/*'` in the project folder.

### 2.4 Deciding without asking

Starting a stage gives permission to create and edit files **on that stage's branch**, so do not ask
file by file. Never push to `main`, and never merge.

- **Small choices** (names, layout details, an equivalent crate feature): choose, log it in
  `PROGRESS.md`, move on.
- **Non-blocking questions:** log the question, take the most conservative option, move on.
- **Stop and ask only when** the plan contradicts itself on scoring, privacy, IP or content rules; a
  stack component would have to be swapped; a requirement cannot be met; or something would cost
  money, delete the owner's work or make anything public.
- **If the same check fails three times,** write down what was tried, continue with any checkpoint
  that does not depend on it, and report it. Never weaken or delete a test to get past it.

### 2.5 Closing a stage

Run all exit checks. Update `STATUS.md` (stage row, session log, deviations). Open one pull request
that lists: what works now, how to try it locally, decisions made without asking, open questions.
Use `gh pr create` if `gh` is installed and signed in. Otherwise push the branch and give the owner the
GitHub link for opening the pull request, plus the text to paste. (In chat without GitHub, send the
summary with the final bundle.) Then stop. Do not start
the next stage.

---

## 3. Stage 1 · Playable quiz

**1.1 Scaffold & CI.** `cargo init --name rust_sorting_hat` (edition 2024); dependencies from 03 §1
with `cargo add`; release profile; `lib.rs`/`main.rs` split; `config.rs`; router with `/healthz` and
a placeholder `/`; minimal `base.html` and `index.html`; rust-embed static serving with cache
headers; security-header layer (03 §5); tracing; graceful shutdown; `.github/workflows/ci.yml` (fmt,
clippy `-D warnings`, test, `build --release`); a `justfile` with `run`, `dev`, `test`, `lint`,
`bench`, `calibrate`, `docker`.
*Done when:* the three quality commands pass; an HTTP test asserts `/healthz` = 200 and the CSP
header on `/`; the release binary size is recorded in `STATUS.md`.
*Covers:* FR-18, NFR-Q1, NFR-Q2, NFR-S2 (partial), C-01, C-02.

**1.2 Data loading, validation, item-text verification.** `domain/model.rs`, `domain/data.rs`,
`Domain::validate()` (03 §3) for both modes; embed `data/*.toml` with `include_str!`. Verify the 40
IPIP texts against ipip.ori.org and the 27 SD3 texts against the authors' original. Correct any
wording, set `verified = true`, note the sources. If a source is unreachable, leave
`verified = false`, log it as a question, and continue.
*Done when:* validation tests pass, including broken-data cases; every item is verified or listed.
*Covers:* FR-03, NFR-Q3, C-03.

**1.3 Standard scoring.** `scoring.rs`, `stats.rs` (🎓), `explain.rs` exactly per 02 §§3–5a and 8.1.
*Done when:* the golden vectors in 06 §2 give the expected house and match % (±0.5 points);
`NEUTRAL` sets `low_effort` and `EAGLE` does not; reverse-keying is tested per item; the Hatstall
rule is tested with the preferred house inside and outside the top 2; softmax sums to 100 ± 0.01.
*Covers:* FR-06, FR-07, FR-10, FR-20.

**1.4 Result codes & quiz state.** `code.rs` (🎓): v1 and v2 encode/decode, quiz-state parsing (02 §6,
§11.5).
*Done when:* proptest round-trips pass for v1 and v2; every malformed class is rejected (length,
version, choice, `≥ 5^40`, `dark_value ≥ 5^27`); v1 codes decode as Standard.
*Covers:* FR-09, FR-24 (codes).

**1.5 Extended scoring & age rule.** `mode.rs`; `age.rs` (🎓); 10-trait scoring; Dark Triad scores;
Shadow intensity and the Borrowed Courage variant (02 §11).
*Done when:* `is_adult` boundaries pass (17y11m, current birth month = not adult, 18y1m, year
bounds); the 5 reverse-keyed SD3 items are tested; `X_SERPENT`, `X_BADGER` and `X_LION_BORROWED`
match 06 §2; a property test shows Shadow never changes the sorted house.
*Covers:* FR-24.

**1.6 Calibrator & scoring benchmark.** `src/bin/calibrate.rs` (🎓) for both modes (02 §7.1, §11.4);
write the generated offsets to `scoring.toml`; `benches/scoring.rs` for both modes.
*Done when:* the output reproduces the planning figures in 02 §7.1 and §11.4 within sampling error;
100k-sample share tests stay in 20–30 %; the bench median and the 1M-sample runtime are recorded with
the machine they ran on (indicative until 3.6).
*Covers:* NFR-P1, NFR-P9.

**1.7 Age gate & Standard quiz flow.** `start.html`, `version.html`, `GET/POST /start`,
`POST /start/version`; same-origin POST guard; `quiz.html`, `_question.html`; `GET /quiz`,
`POST /quiz/answer`, `POST /quiz/back`; vendored HTMX with its license and the CSP-safe config
(03 §5); `HX-Redirect`/303 at the end; strict validation through `AppError`. Semantic HTML with
minimal CSS only.
*Done when:* a 41-answer walk works with plain POSTs and with `HX-Request`; back pre-selects the
previous answer; an under-18 date leads straight to item 1 with no adult wording in the HTML; bad
input gives 400; a body over 4 KB is rejected; a cross-site POST gives 403; **a log-capture test
proves `bm` and `by` never appear in tracing output.**
*Covers:* FR-02, FR-04, FR-05, FR-13, FR-14, FR-17 (quiz), FR-21, FR-22, FR-27, NFR-S1, NFR-S3, NFR-S4.

**1.8 Extended flow, plain result page, `learn` branch, stage close.** `_interlude.html` and the
Extended item flow; `app.js` (keys 1–5, Backspace, focus after swap); the landing copy (FR-01); a
**plain** `/r/{code}` page with the house name, the four match percentages and the disclaimer, so the
quiz is playable end to end. After the exit checks pass, create the `learn` branch (§7).
*Done when:* a 68-answer Extended walk yields a 35-character v2 code; `/r/{code}` shows the expected
house for each golden vector; the no-JS walk passes in a real or headless browser; `learn` is saved.
*Covers:* FR-01, FR-15, FR-23.

---

## 4. Stage 2 · Finished app

**2.1 Written content & content lint.** `data/content.toml`: per house a tagline, a 2-paragraph
description, strengths, a gentle watch-out and "also recognise" lines; per trait a plain meaning,
high/low phrasing, and a link sentence for each house with a non-zero weight; the Hat's thinking
lines and Hatstall lines; the Hat's neutral quiz lines, keyed by mode and position (02 §5b); `[dark]` meanings; `[shadow]` (15 snippets: 4 houses plus the Gryffindor
variant, × 3 intensities). Follow 02 §8.2 and §11.8 strictly. Original text only.
*Done when:* the lint test passes **per mode**. Standard copy contains none of `psychopath`,
`narcissis`, `manipulat`, `evil`, `dark triad`, `neurotic`. Extended copy may name the constructs but
never contains `evil`, `blood`, `pure-blood`, `mudblood` or a character name. The Hat's quiz lines contain no
house name and no trait name. Defect D-01 is fixed: the source labels in `items.toml` name the inventory only, and a
test checks that no question page shows a trait name.
*Covers:* NFR-U1, FR-13, FR-28 (lines).

**2.2 Standard result page.** `result.html`: match bars, radar SVG (`web/svg.rs`), top-3 reasons,
second house, Hatstall callout, low-confidence notice, breakdown `<details>`, share and retake.
*Done when:* golden codes render the expected house, 4 bars and 7 radar points; a Hatstall code shows
the callout; the `NEUTRAL` code shows the notice.
*Covers:* FR-08, FR-10, FR-11, FR-16, FR-20.

**2.3 Extended result panels.** `_dark_triad.html`, `_shadow.html` (02 §11.6–11.7).
*Done when:* Extended codes show both panels with "not a diagnosis" and "Lore, not science", and the
right shadow per golden vector; Standard codes show neither.
*Covers:* FR-25, FR-26, NFR-E1.

**2.4 About & error pages.** `about.html` (04 §4.4; citations from 02 §10, including the full citation
still missing for the SD3 critical review); the Extended section with 02 §11.9; themed 400/404/500.
*Done when:* `/about` contains the 3 house studies, the DSM-5 note, the limitations and the IP
disclaimer; a bad code gives a themed 400.
*Covers:* FR-12, FR-17.

**2.5 Theme: foundations, the hall, landing, age gate, quiz.** Build the look of `docs/mockup/hall-mockup.html`
(CR-003). Make `docs/mockup/art-source/` also export its images as separate WebP files, and put them in
`static/img`. Tokens, self-hosted fonts (`npm pack` of
`@fontsource/cinzel`, `@fontsource/cormorant-garamond`, `@fontsource/cormorant-sc`, with the OFL
license), the hall scene with its crowd, candles and night sky, the "Still the hall" control, parchment card,
rune scale, progress ribbon, wax-seal button (04 §§2–4.2). Replace `transition:true` with a plain CSS card
animation (03 §4).
*Done when:* those screens are screenshotted at 390 px and 1440 px and inspected; CSP is unchanged; the hall
does not restart when a question changes; the page weight is measured against 04 §6; a fast-click test loses no answers; the pause control works without
JavaScript.
*Covers:* FR-29 (scene), NFR-A4.

**2.6 Theme: living Hat, reveal, crests, house palettes.** The mock-up's animated Hat with its four states, first
on the landing and quiz screens, then at the reveal (04 §3); the four house crests, favicon, reveal ceremony with
the Hat's verdict and the cheering crowd, banner, all result sections, midnight parchment for the SD3 block, Shadow
Side card (04 §§3–4.3).
*Done when:* one result per house plus one Extended result is screenshotted and inspected; each Hat state is
captured as a frame sequence and inspected; a test shows that `v` = 1…5 return the same card apart from the
hidden answer state.
*Covers:* 00 §6, FR-28, FR-29 (cheer).

**2.7 Responsive, accessibility, screenshots, stage close.** The 04 §5 checklist with evidence;
reduced motion; contrast per house palette; the 04 §6 page-weight table with measured sizes. Send
the final screenshots to the owner. If no headless browser can run, say so and ask the owner to
check locally before merging.
*Done when:* the checklist is ticked with evidence and all tests still pass.
*Covers:* NFR-A1, NFR-A2, NFR-A3, NFR-A4, NFR-P7, NFR-P8 (pre-check, with the hall and Hat animating).

---

## 5. Stage 3 · Release

**3.1 Hardening.** Audit `unwrap`/`expect` on request paths; `TimeoutLayer`; ETag and immutable
caching with hashed asset URLs; `--healthcheck` flag; optional OG images (FR-19).
*Done when:* the audit is clean and header, cache and timeout tests pass.
*Covers:* NFR-Q2, NFR-S2, NFR-S3, FR-19.

**3.2 Docker.** `Dockerfile` (03 §8) and `.dockerignore`.
*Done when:* the image builds and its healthcheck passes. If Docker is not available
where Claude runs, build it in CI instead.

**3.3 Conformance suite (NFR-Q4).** `conformance/fixtures/*.json` (every golden vector: answers →
traits, affinities, house, hatstall, low_effort, shadow, code), generated by a small Rust binary;
`conformance/http/*.hurl` or an equivalent stack-neutral runner covering every route, header and error
case; `just conformance URL=…`.
*Done when:* the Rust server passes 100 %. Any Node or PHP port must also pass before it is
benchmarked.

**3.4 Benchmark script & performance report.** `scripts/bench.sh` (criterion, `oha`, `hyperfine`,
binary size, RSS) and `docs/perf-report.md` with the methodology: machine, OS, rustc, tool versions,
commit, date, warm-up, concurrency, run count, median, p95, p99, throughput, memory.
*Done when:* the script runs cleanly from start to finish. Its numbers are marked as a trial run.

**3.5 Verification & defect fixing.** Execute `06-test-plan.md` end to end and fill in the traceability
matrix. Fix defects only; new ideas go to change requests.
*Done when:* every **M** requirement has a passing result or a listed owner check.

**3.6 Final measurements, release.** One batch with the owner. In Claude Code, ask the owner to plug in
the Mac and close other apps, then run `scripts/bench.sh`. In chat, the owner runs it and pastes the
results. The owner also runs Lighthouse and plays the quiz on a phone. Then mark every NFR-P pass or fail
and open the pull request. After the owner merges, the next session tags `v1.0.0`.
*Covers:* NFR-P1–P9.

---

## 6. Stage 4 · Documentation

Rules: **read the real code and data before writing**, and never describe a feature that does not
exist. Copy worked-example numbers from test output, never from memory. Keep each file under about
400 lines. Use Mermaid for diagrams. Link to the plan instead of repeating it.

**4.1 README.** What it is, screenshots, features, quickstart (`just run`, Docker), the performance
table from `docs/perf-report.md` with its methodology link, the science in 5 bullets with the
disclaimer, the IP notice, licenses (match the repo's `LICENSE`; IPIP public domain, SD3 research use
with attribution, fonts OFL, htmx 0BSD).

**4.2 Architecture & HTTP API.** `docs/technical/architecture.md` (module diagram, request sequences)
and `docs/technical/http-api.md` (every route, parameters, responses, headers).

**4.3 Scoring & science.** `docs/technical/scoring.md` (formulas, a worked example from a golden test,
calibration how-to, how to change items and bump the code version) and `docs/science.md` for readers.

**4.4 Contributing, changelog, deploy, stage close.** `CONTRIBUTING.md`, `CHANGELOG.md` (v1.0.0),
`docs/deploy.md` (Docker, environment variables, reverse proxy, optional push to a self-hosted Nexus
registry).

---

## 7. The `learn` branch 🎓

The owner is learning Rust with four modules. Claude writes working versions in Stage 1, so the build
never waits. The owner then rewrites them independently, at any pace.

**Creating it (checkpoint 1.8).** Branch `learn` from the finished Stage 1 branch. In the four
modules, replace each public function body with `todo!()`, remove private helpers that give the
answer away, and keep signatures, doc comments and tests. Add `docs/learn/README.md` with the
exercises below, one command per exercise, and hints that do not contain the solution. Confirm that
the branch compiles and that only tests relying on those modules fail.

| Order | Module | Teaches | Spec |
|---|---|---|---|
| 1 | `src/domain/age.rs` | pure functions, comparisons, boundary tests | 02 §11.1 |
| 2 | `src/domain/stats.rs` | arrays, `f32`, iterators, numeric care | 02 §§3–4 |
| 3 | `src/domain/code.rs` | `u128`/`u64` maths, base64, error enums, `Result` and `?` | 02 §6, §11.5 |
| 4 | `src/bin/calibrate.rs` | randomness, Cholesky, performance, optional `rayon` | 02 §7.1, §11.4 |

**Rules.**
- On `main` and `stage/*` these are ordinary modules. Claude writes and maintains them, and keeps
  them especially readable, since they double as the reference solution.
- On `learn`, Claude **never writes the function bodies**. It explains, gives hints and reviews.
- `learn` is never merged automatically. If the owner wants their version in the app, it goes through
  a pull request that passes the same tests and benchmarks.
- `learn` blocks nothing, and no stage waits for it.
- **Keep `learn` in its own folder,** so the owner can practise while Claude works on a stage. The owner
  runs `git worktree add ../rust-hogwarts-learn learn` once, then opens that folder. Switching branches in
  the main project folder during a stage would disturb Claude's work.

---

## 8. Where the old stages went

Older notes and commits may use the previous names.

| Old | New | Old | New |
|---|---|---|---|
| S1 | 1.1 | S5 | 2.5–2.7 |
| S2a, S2b | 1.2–1.4, 1.6 | S6 | 3.1–3.4 |
| S2c | 1.5 (and parts of 1.4, 1.6) | S7 | 3.5–3.6 |
| S3 | 1.7–1.8 | D1–D4 | 4.1–4.4 |
| S4 | 2.1–2.4 | | |

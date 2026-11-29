# 05 — Implementation & Documentation Stages

Each stage is meant to fit **one fresh chat session**, which protects the 5-hour and weekly
limits. Start a **new chat per stage**, attach the repo (or project folder), and paste the
prompt. Size: **S** ≈ small, **M** ≈ medium, **L** ≈ large. L stages have an "a/b" split
point if a session runs long.

Every stage ends the same way:
1. Run the exit checks.
2. Update `docs/plan/STATUS.md`: set the stage to `awaiting sign-off`, list deviations and
   open questions.
3. Commit or PR per the dev loop in `03-architecture.md` §7. Commit message: `S<n>: <summary>`.

---

## Implementation — Claude Sonnet 5.5

### S1 · Scaffold, tooling & CI — size S · effort Medium
**Scope:** `cargo init --name rust_sorting_hat` (edition 2024); `cargo add` the dependencies
from 03 §1; release profile; the `lib.rs`/`main.rs` split; `config.rs`; the router with
`/healthz` and a placeholder `/`; a minimal `base.html` and `index.html`; rust-embed static
serving with cache headers; the security-header layer (03 §5); tracing; graceful shutdown;
`.github/workflows/ci.yml` (fmt, clippy `-D warnings`, test, `build --release`); a `justfile`
with `run`, `dev`, `test`, `lint`, `bench`, `calibrate` and `docker` recipes.
**Exit:** `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` is
green; an HTTP test asserts `/healthz` = 200 and that the CSP header is present on `/`;
the release binary size is recorded in STATUS.
**Covers:** FR-18, NFR-Q1, NFR-Q2, NFR-S2 (partial), C-01, C-02.

### S2 · Domain core: data, scoring, code, calibrator — size L · effort High · 👤 co-programming (split: S2a = data+scoring, S2b = code+calibrator+bench, S2c = Extended mode 02 §11)
**Co-programming (if ON in STATUS.md):** `age.rs`, `stats.rs`, `code.rs` and `bin/calibrate.rs` are 👤 owner-written.
For those, deliver signatures + doc comments + `todo!()` bodies + complete failing tests, and then review the owner's
implementation (see STATUS.md → Co-programming). All other S2 work proceeds normally. The S2 exit checks are met only once
the owner's modules pass.
**Scope:**
- `domain/data.rs` + `Domain::validate()` (03 §3); embed `data/*.toml` with `include_str!`.
- **Verify all 40 item texts** against ipip.ori.org (WebFetch). Fix any wording, set
  `verified = true`, and note sources in STATUS. If the site is unreachable, leave
  `verified = false` and flag it for the owner.
- `scoring.rs`, `stats.rs`, `explain.rs` exactly per 02 §§3–5, 8.1.
- `code.rs`: result code + quiz-state parsing per 02 §6.
- `src/bin/calibrate.rs` per 02 §7.1. Run it, paste the offsets into `scoring.toml`, and
  check it reproduces the planning figures (shares 25 ± 1 %, hatstall ≈ 10 %, median top
  match ≈ 70 %).
- `benches/scoring.rs` (criterion): decode → score → explain.
- **S2c (Extended, 02 §11):** `mode.rs`, `age.rs` (pure `is_adult`); parse `[[dark_items]]` and
  `[extended.*]`; 10-trait scoring; code v2 (`u128` + `u64`); Dark Triad scores and Shadow
  (intensity, Borrowed-Courage variant); `calibrate --mode extended` must reproduce 02 §11.4;
  **verify the 27 SD3 texts against the authors' original**; bench both modes.
**Tests (minimum):** golden vectors — (a) all answers 3, choice 0, where every item mean is
3 and z = (3−μ)/σ, with the expected house hand-computed in the test comment; (b) a
max-Bravery/Extraversion vector → Gryffindor; (c) a max-A/H vector → Hufflepuff; (d) a
max-O vector → Ravenclaw; (e) a min-H/min-A vector → Slytherin. Also: reverse-keying
correctness per item; a proptest code round-trip; decode rejects every malformed class;
the Hatstall rule with a preferred house in and out of the top 2; the straight-lining guard (02 §5a: `NEUTRAL` flags it, `EAGLE` doesn't); a calibration share test
(100k samples, 20–30 %); a softmax sum = 100 ± 0.01.
**Exit:** all tests green; the bench median is recorded (cloud, indicative); the calibrator
runtime for 1M samples is recorded (NFR-P9).
**S2c tests:** `is_adult` boundaries (17y11m, current birth month = not adult, 18y1m, year bounds);
the 5 reverse-keyed SD3 items; v2 round-trip and rejection (`dark_value ≥ 5^27`); v1 codes still
decode as Standard; Extended golden vectors `X_SERPENT` → Slytherin + `strong`, `X_BADGER` →
Hufflepuff + `faint`; Shadow never changes `sorted` (property test: Shadow on/off yields the same
house); the extended calibration share test.
**Covers:** FR-03, FR-06, FR-07, FR-09, FR-10, FR-20, FR-24, NFR-P1, NFR-P9, NFR-Q3, C-03.

### S3 · Quiz flow (HTMX + no-JS) — size M · effort High
**Scope:** `start.html` + `version.html` and `GET/POST /start`, `POST /start/version` (age gate,
FR-21/22/27); the same-origin POST guard (NFR-S4); `_interlude.html` and the Extended item flow
(FR-23); `quiz.html`, `_question.html`; handlers `GET /quiz`, `POST /quiz/answer`,
`POST /quiz/back`; vendor `htmx.min.js` 2.0.11 (via `npm pack htmx.org@2.0.11`) plus its
license; the CSP-safe htmx meta config (03 §5); `app.js` (keys 1–5, Backspace = back, focus
management after swap); `HX-Redirect` / 303 at the end; strict validation → `AppError`
(400). Styling: semantic HTML with **minimal** CSS only. The theme comes in S5.
**Tests (age gate):** under-18 → Standard item 1 with no adult wording in the HTML; 18+ →
version page; invalid month/year → 400; **a log-capture test asserts `bm`/`by` values never appear
in tracing output**; a cross-site POST (`Sec-Fetch-Site: cross-site`) → 403; a full 68-answer
Extended walk → a 35-char v2 code.
**Tests:** a full 41-answer walk with plain POSTs reaches `/r/{code}` and the code decodes
to the same answers; the same walk with `HX-Request: true` gets fragments and
`HX-Redirect`; back navigation pre-selects the previous answer; invalid `a`/`v`/`c` → 400;
bodies over 4 KB rejected.
**Exit:** tests green; a manual no-JS run in a browser is described in STATUS.
**Covers:** FR-02, FR-04, FR-05, FR-06, FR-13, FR-14, FR-15, FR-17 (quiz), FR-21, FR-22, FR-23, FR-27, NFR-S1, NFR-S3, NFR-S4.

### S4 · Results, explanations, about & content — size L · effort High (split: S4a = result page + SVG, S4b = content.toml + about + errors)
**Scope:** `data/content.toml`: per house a tagline, a 2-paragraph description, strengths,
a gentle watch-out, and "also recognise" lines; per trait a plain-language meaning plus
high/low phrasing plus a house-link sentence for each house with non-zero weight; Hat
"thinking" lines keyed by top trait, plus Hatstall lines. Also `result.html` with match bars,
the radar SVG (`web/svg.rs`), the reasons, the second house, the breakdown `<details>`
(FR-11), share and retake; `about.html` (04 §4.4, citations from 02 §10); themed
`error.html` 400/404/500.
**Extended content (S4b):** `content.toml [dark]` (M/N/P meanings) and `[shadow]` (15 snippets:
4 houses + the Gryffindor variant, × 3 intensities) per 02 §11.7–11.8; `_dark_triad.html`,
`_shadow.html`; `/about` adds an "Extended Sorting" section (instrument, licence, 11.9
limitations, "Lore, not science"). The content-lint test runs **per mode**: Standard copy keeps the
full banned list; Extended copy may contain the construct names but never `evil`, `blood`, `pure-blood`,
`mudblood` or a character name.
**Content rules:** follow 02 §8.2 strictly. Add a unit test that fails if `content.toml`
contains any of: `psychopath`, `narcissis`, `manipulat`, `evil`, `dark triad`, `neurotic`.
Original text only, with no book or film quotes.
**Tests:** the golden codes from S2 render the expected house name, 4 bars and 7 radar
points; a Hatstall code shows the callout; the `NEUTRAL` code shows the low-confidence notice (FR-20); a bad code → themed 400; `/about` contains all 3
study citations and the disclaimer.
**Covers:** FR-08, FR-10, FR-11, FR-12, FR-16, FR-17, FR-25, FR-26, NFR-U1, NFR-E1.

### S5 · Visual theme & accessibility — size L · effort High (split: S5a = tokens, fonts, cards, buttons, landing+quiz; S5b = result ceremony, sigils, hat, responsive & a11y pass)
**Scope:** everything in `04-ui-design.md`. Fonts via `npm pack @fontsource/cinzel`,
`@fontsource/cormorant-garamond` and `@fontsource/cormorant-sc`: copy the Latin woff2 files
and the OFL license into `static/fonts/`. Original SVG art (hat, 4 sigils, stars, favicon).
CSS-only candles and ceremony. View-transition card swaps. Reduced-motion. House palettes.
**Visual check:** if headless Chromium can run in the cloud workspace, render screenshots
at 390 px and 1440 px for `/`, `/quiz`, item 41, a result per house, and `/about`, then send
them to the owner. Otherwise ask the owner to run `just run` on the Mac and share
screenshots before closing the stage.
**Exit:** the 04 §5 checklist is ticked with evidence; the 04 §6 page-weight table is filled
with measured sizes; still no inline scripts or styles (CSP unchanged).
**Covers:** NFR-A1, NFR-A2, NFR-A3, NFR-P7, NFR-P8 (pre-check), 00 §6.

### S6 · Hardening, Docker, performance & conformance — size M · effort Medium
**Scope:** an audit pass for `unwrap`/`expect` on request paths; `TimeoutLayer`; ETag and
immutable cache with hashed asset URLs (`build.rs` or startup hash); a `--healthcheck` CLI
flag; `Dockerfile` (03 §8) plus `.dockerignore`; optional OG images (FR-19);
`scripts/bench.sh` that runs criterion, `oha` on `/r/{golden-code}` and
`/quiz/answer`, `hyperfine` cold start, and records binary size and RSS; a
`docs/perf-report.md` template (machine, OS, rustc, commit, date, table vs NFR-P1–P9).
**Conformance suite (NFR-Q4):** `conformance/fixtures/*.json` (every golden vector from 06 §2: answers → expected traits,
affinities, house, hatstall, low_effort, shadow, code) generated by a small Rust bin; `conformance/http/*.hurl` (or an
equivalent stack-neutral runner) covering every route in 03 §4, headers and error cases; `just conformance URL=…` runs it
against any server. The Rust server must pass 100 %. This is the contract any Node/PHP port must also pass before it is
benchmarked.
**Owner step:** run `scripts/bench.sh` on the Mac and paste the numbers into the report.
**Exit:** the Docker image builds and passes its healthcheck; the perf report has real Mac
numbers; every NFR-P is marked pass or fail.
**Covers:** NFR-P1–P9, NFR-S2, NFR-S3, NFR-Q2, NFR-Q4, FR-19.

### S7 · Verification (waterfall test phase) — size M · effort High
**Scope:** execute `06-test-plan.md` end-to-end; fill in the traceability matrix with
test names and results; run Lighthouse (owner, on the Mac) and record it; **fix defects
only**, with no new features (new ideas go to change requests in STATUS); tag `v1.0.0`.
**Exit:** all M requirements pass, the owner signs off, and the tag is pushed.

---

## Documentation — Claude Haiku 5.5

Rules for every D stage: **read the actual code and data before writing**, and never
describe features that don't exist. Keep each file ≤ ~400 lines; split anything longer.
Use Mermaid for diagrams (GitHub renders it). Link rather than duplicate: the plan docs
stay the source of truth for requirements.

| Stage | Size / effort | Output |
|---|---|---|
| **D1** | S / Medium | `README.md`: what it is, a screenshot placeholder grid, a feature list, quickstart (`just run`, Docker), the performance table copied from `docs/perf-report.md`, the science in 5 bullets with the disclaimer, IP notice, license section (owner picks; suggest MIT for code, plus "IPIP items public domain; fonts SIL OFL; htmx 0BSD"). |
| **D2** | M / Medium | `docs/technical/architecture.md` (Mermaid module diagram + request sequence for quiz and result), `docs/technical/http-api.md` (every route, params, responses, headers). |
| **D3** | M / High | `docs/technical/scoring.md` (developer-facing: formulas, worked example with real numbers from a golden test, calibration how-to, how to change items safely and bump the code version) and `docs/science.md` (reader-facing, plain language, can link from `/about`). |
| **D4** | S / Low–Medium | `CONTRIBUTING.md` (dev loop, stages, commit style, the content rules from 02 §8.2), `CHANGELOG.md` (Keep a Changelog, v1.0.0), `docs/deploy.md` (Docker, env vars, reverse proxy, optional push to a self-hosted Nexus registry). |

---

## Copy-paste prompts

> Tip: start each in a **new chat**, choose the model **and effort** shown in the stage heading (also in STATUS.md),
> attach the GitHub repo (or the project folder), then paste.

**Sonnet 5.5 — implementation stage (replace `S2` as needed):**
```
Implement Stage S2 of the Rust Sorting Hat project.
1) Read CLAUDE.md, then docs/plan/STATUS.md, then the S2 section of docs/plan/05-stages.md
   and ONLY the plan sections it references.
2) Follow the development loop in docs/plan/03-architecture.md §7 (build and test in the cloud
   workspace; the Mac shell has no Rust).
3) Do only S2's scope. If the plan is ambiguous or wrong, stop and ask me; do not redesign.
   Respect STATUS.md → Co-programming: never write bodies of 👤 modules; scaffold + tests + review only.
4) Finish with the stage's exit checks, update STATUS.md (awaiting sign-off), commit or open a PR,
   and give me a short summary plus how to verify locally.
If you are close to running out of session budget, stop at the stage's a/b split point,
update STATUS.md with exactly where you stopped, and tell me.
```

**Haiku 5.5 — documentation stage (replace `D1` as needed):**
```
Write documentation stage D1 for the Rust Sorting Hat project.
Read CLAUDE.md, docs/plan/STATUS.md and the D1 row in docs/plan/05-stages.md.
Read the actual source code and data files that the document describes before writing anything;
never document features that do not exist. Keep each file under ~400 lines (split if larger).
Update STATUS.md when done and summarise what you wrote.
```

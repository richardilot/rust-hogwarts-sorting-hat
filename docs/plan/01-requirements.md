# 01 — Software Requirements Specification (SRS)

IDs are stable. Code, tests and `06-test-plan.md` reference them (e.g. `// FR-07`).
Priority: **M** = must, **S** = should, **C** = could.

## 1. Scope

**In scope:** an anonymous, stateless web quiz (40 scored items plus 1 house-preference
question; adults 18+ may opt in to an Extended version with 27 more Short Dark Triad items),
a neutral self-declared age gate, a scoring engine, a themed result page with explanations, a science/about page,
and performance benchmarks.

**Out of scope (v1):** accounts, databases, storing answers server-side, analytics,
an admin panel, multiplayer or house leaderboards, a native mobile app, sound or a spoken Hat voice.

## 2. Users

| Persona | Notes |
|---|---|
| Teen Potterhead (13–17) | Mostly on a phone. Wants fun and something to share. Must be age-appropriate. No personal data collected. **Never offered Extended mode.** |
| Adult fan (18+) | Curious about the science. Reads the details and citations. May opt in to Extended mode (Dark Triad + Shadow Side). |
| Owner/dev (Valentino) | Wants to measure Rust performance. Runs benchmarks. |

## 3. Functional requirements

| ID | Pri | Requirement |
|---|---|---|
| FR-01 | M | Landing page (`/`) explains the quiz in ≤ 3 sentences, shows the time estimate (6–8 min) and has a "Begin" call-to-action that leads to the age gate (`/start`). It also has a link to `/about`. The landing page does **not** mention Extended mode. "What kind of test is this?" opens three more short sentences (FR-32) and does not count towards the limit. |
| FR-02 | M | The quiz shows **one item per screen**: the stem "Generally or typically, I…" plus the IPIP statement, with a 5-point scale: *Very inaccurate · Moderately inaccurate · Neither · Moderately accurate · Very accurate*. |
| FR-03 | M | The 40 scored items are shown in the fixed interleaved order from `data/items.toml` (scales mixed, keying alternated, as in IPIP practice). |
| FR-04 | M | A progress indicator shows `n / 41`. |
| FR-05 | M | The user can go **back** one item and change the answer. |
| FR-06 | M | Item 41, "The Hat's Question", asks which house the user hopes for: the four houses plus "Let the Hat decide". It is used only as a tie-breaker (see 02 §5). |
| FR-07 | M | The scoring engine computes 7 trait scores, 4 house affinities and the sorted house, exactly as specified in `02-psychometrics.md`. |
| FR-08 | M | The result page (`/r/{code}`) shows: the house reveal; a match % for all 4 houses; a 7-trait profile chart (server-rendered SVG); the "Why the Hat chose you" top-3 trait explanations; the second-best house; and the disclaimer. |
| FR-09 | M | The result URL encodes all answers compactly (02 §6), so a result can be **shared or reloaded without server storage**. |
| FR-10 | M | A "Hatstall" message is shown when the top two houses are within the margin from `scoring.toml`. |
| FR-11 | S | The result page has an "Answer breakdown" section (collapsed by default) that lists each item, its trait, keying and the user's scored value. |
| FR-12 | M | `/about` explains the science (Big Five, HEXACO, VIA, IPIP), why DSM-5 is not used, the limitations, and the citations (00 §3), plus the IP disclaimer. It opens with a one-minute summary (FR-32); the longer sections fold. |
| FR-13 | S | Each question shows a small footnote in plain words, "From a real research questionnaire". A tap shows the source inventory (e.g. "IPIP · Big-Five Factor Markers"); the translator stays in view (FR-30). It does **not** show the trait name or keying, to avoid biasing answers. |
| FR-14 | M | Without JavaScript the full quiz still works through plain HTML form posts (progressive enhancement). With JS, HTMX swaps only the question card. |
| FR-15 | S | Keyboard shortcuts: keys `1`–`5` answer, `Backspace` goes back. |
| FR-16 | S | A "Copy share link" button, a "Save as PDF" button and a "Take it again" link on the result page. The PDF never shows the address, which contains the answers. It shows the answer breakdown only if the visitor ticks "Include my answers in the PDF", which is off by default (CR-005). |
| FR-17 | M | Invalid or tampered result codes and quiz state give a themed 400/404 page, never a panic. |
| FR-18 | M | `/healthz` returns `200 ok` (for Docker and uptime checks). |
| FR-19 | C | An Open Graph meta image per house, so shared links preview nicely. |
| FR-20 | M | Straight-lining guard: uniform or very low-variance answers still get a result, but with a playful "low confidence" notice (02 §5a). |
| FR-21 | M | **Neutral age gate** (`/start`): birth month + year, both empty by default, with no mention of the 18 threshold. Under 18 → Standard quiz with no message. 18+ → version choice (FR-22). Conservative rule for the current birth month (02 §11.1). |
| FR-22 | M | **Version choice for adults:** Standard (default/primary) or Extended, with the content notice from 02 §11.8 shown before Extended starts. |
| FR-23 | M | **Extended quiz:** after the 40 Standard items, an interlude card, then the 27 SD3 items in published order on the SD3 agreement scale, then the Hat's Question (item 68). |
| FR-24 | M | **Extended scoring and result code v2** exactly as 02 §11.4–11.5. A v1 code still renders a Standard result. |
| FR-25 | M | **Dark Triad panel** on Extended results: 3 bars + percentiles + "everyday, subclinical, not a diagnosis" label (02 §11.6). |
| FR-26 | S | **Shadow Side panel** on Extended results: the sorted house's dark/obsession path at faint/stirring/strong intensity, with a "Lore, not science" badge and the construct anchors with evidence level (02 §11.7). It never changes the sorted house. |
| FR-27 | M | **Age data handling:** birth month and year are used only inside `POST /start` and never stored, logged, echoed into URLs, hidden fields or result codes (02 §11.1). |
| FR-28 | M | **Living Hat:** an animated Hat (the one in the mock-up, CR-003) is present on the landing page, on every quiz screen and at the reveal. It idles (breathes, blinks, shifts its folds) and gives a short "considering" reaction each time an answer is submitted. Before the reveal, everything it does or says depends **only on the item position and mode, never on the answer** (02 §5b). It gives its verdict at the reveal, from the real scores. |
| FR-29 | M | **The hall:** every page is set in an original candlelit hall with tall windows, long tables and rows of robed students seen from behind. At the reveal the crowd rises and cheers in the sorted house's colours. The celebration is the same size for every house. |
| FR-30 | M | **Languages (CR-006):** every page exists in English, Indonesian and Dutch, with a switcher on each page. English addresses have no prefix; the others start with `/id` and `/nl`. A result code gives the same result in every language. Switching during the quiz keeps all answers. The note under a question names the translator, and says so when the translation is our own. No cookie, and no automatic choice by browser language. Dutch pages use the house names of the Dutch books. |
| FR-31 | S | **The wizard card (CR-007):** the result page makes a picture to share, as a story (1080 × 1920) or a post (1080 × 1350). It shows the crest and house, the four matches, "What you bring", "Why the Hat chose …", "Welcome to …" and a short disclaimer, in the language of the page. It never shows answers, the result code, the address, trait names, scores, dark traits, the Shadow Side, the mode or the age. The browser draws it; nothing is sent. The full rules are SC-1 to SC-8 in `cr-007-share-card.md`. |
| FR-32 | S | **Short explanations (CR-008)** for visitors who don't read long texts, in every language, without JavaScript: (a) "What kind of test is this?" on the landing page; (b) "How did the Hat know?" on the result page, three cards with an icon each, right after the house matches; (c) "In one minute" at the top of `/about`, with four types of test (trait test, type test, manual for diagnosis, made-up quiz) and which of them this app uses. One idea per card and plain words. They never appear during the quiz, because knowing what is measured can change the answers. They say that the quiz as a whole is untested and is not a diagnosis. |

## 4. Non-functional requirements

### 4.1 Performance (this is a showcase, so it is measured, not assumed)

Reference machine: the owner's Apple Silicon MacBook Pro, **release build**, localhost.

| ID | Requirement | How measured |
|---|---|---|
| NFR-P1 | Scoring a full answer set (decode code + score + explanations) **≤ 5 µs** median | `criterion` bench `benches/scoring.rs` |
| NFR-P2 | `GET /r/{code}` **≥ 20 000 req/s**, **p99 ≤ 5 ms** at 100 concurrent connections for 30 s | `oha -c 100 -z 30s` |
| NFR-P3 | `POST /quiz/answer` (HTMX fragment) **p99 ≤ 3 ms** at 100 concurrent connections | `oha` with a form body |
| NFR-P4 | Release binary with **all assets embedded ≤ 15 MB** | `ls -lh target/release/` |
| NFR-P5 | Idle memory (RSS) **≤ 25 MB**, and ≤ 60 MB under the NFR-P2 load | `ps`/Activity Monitor during the load test |
| NFR-P6 | Cold start to first response **≤ 50 ms** | timestamped log |
| NFR-P7 | First page load **≤ 1000 KB** transferred on any page with an empty cache, fonts included (gzip/brotli). Raised from 350 KB by CR-003. | browser DevTools |
| NFR-P8 | Lighthouse (mobile) Performance: target **≥ 95**. Since CR-003 a lower score caused by the art is reported to the owner, not treated as a defect. | Lighthouse |
| NFR-P9 | Monte-Carlo calibration (02 §7): **1 000 000 simulated sortings in < 1 s** | `cargo run --release --bin calibrate` |

### 4.2 Quality, security, accessibility

| ID | Requirement |
|---|---|
| NFR-Q1 | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass in CI (GitHub Actions). |
| NFR-Q2 | No `unsafe` in project code (`#![forbid(unsafe_code)]`). No `unwrap()`/`expect()` on request paths. |
| NFR-Q3 | Domain logic (`src/domain`) has no dependency on axum/askama, so it can be unit-tested and benchmarked on its own. |
| NFR-Q4 | **Portability contract:** a language-neutral conformance suite (JSON golden fixtures + HTTP contract tests) defines the app's behaviour. Any re-implementation, such as a Node/PHP port for the benchmark, must pass it 100 % before its numbers are compared. Architecture: a modular monolith (pure domain + web layer), deliberately **not** microservices, since a network hop would cost more than scoring itself. |
| NFR-S1 | Stateless: **no cookies, no database, no server-side answer storage, no third-party requests** (fonts and JS are self-hosted). Age inputs follow FR-27. |
| NFR-S4 | All POST routes reject cross-site requests: `Sec-Fetch-Site` must be `same-origin`/`none` (or absent), and `Origin`, if present, must match the host. This is CSRF defence-in-depth for a cookie-less app. |
| NFR-S2 | Security headers: CSP `default-src 'self'` (no inline scripts), `X-Content-Type-Options: nosniff`, `Referrer-Policy: same-origin` (CR-004), `Permissions-Policy` locked down, `frame-ancestors 'none'`. |
| NFR-S3 | All inputs are strictly validated (answer digits 1–5, length bounds, code version and range). Request body limit is 4 KB. |
| NFR-A1 | WCAG 2.2 AA: contrast ≥ 4.5:1 for text, visible focus, radio-group semantics, `aria-live` on HTMX swaps, and nothing conveyed by colour alone. |
| NFR-A2 | `prefers-reduced-motion` disables the candle flicker, the Hat animation, the crowd and parallax. The Hat and hall stay visible as a still picture. |
| NFR-A4 | A visible **"Still the hall"** control pauses all ambient motion on any page that has it, with or without JavaScript (WCAG 2.2 SC 2.2.2: motion that starts by itself and lasts over 5 seconds needs a way to pause it). |
| NFR-A3 | Mobile-first layout that works from 360 px wide. Touch targets ≥ 44 px. |
| NFR-U1 | Tone fits ages 13+: encouraging, never pathologising. No house is "the bad one" (02 §8 content rules). |
| NFR-E1 | A clear "for fun, not a diagnosis" disclaimer on the landing, result and about pages. Extended results add the subclinical/not-a-diagnosis label and the "Lore, not science" badge. |

## 5. Constraints

| ID | Constraint |
|---|---|
| C-01 | Language: **Rust (edition 2024)**, stable toolchain ≥ 1.88 (needed by askama 0.16). |
| C-02 | Stack is fixed: **axum 0.8 + askama 0.16 (+ askama_web) + HTMX 2.0.x + tower-http**. A design spike on 2026-11-30 proved these compile together (3.9 MB release binary). |
| C-03 | Item texts are used **verbatim** from published instruments: IPIP (public domain) for Standard, SD3 (research use with attribution) for Extended. No invented "personality" items in scored scales. Translations (CR-006) use published wording verbatim where we found it; every other translated statement is labelled as our own. |
| C-06 | **Release blockers before any public deployment:** RB-1 SD3 authors' permission; RB-2 review of the age gate against UU PDP / COPPA by someone qualified (see `STATUS.md`). |
| C-04 | IP guardrails in `00-overview.md` §6. |
| C-05 | Development happens in Claude sessions in staged chunks (`05-stages.md`). A stage may span several sessions, so work must be saved at every checkpoint and be resumable from the repo alone (05 §2). |

## 6. Acceptance (definition of done for the whole project)

All **M** requirements pass their test cases in `06-test-plan.md`, NFR-P1–P5 are measured and
recorded in `docs/perf-report.md`, and the owner signs off in `STATUS.md`.

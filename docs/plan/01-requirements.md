# 01 — Software Requirements Specification (SRS)

IDs are stable. Code, tests and `06-test-plan.md` reference them (e.g. `// FR-07`).
Priority: **M** = must, **S** = should, **C** = could.

## 1. Scope

**In scope:** an anonymous, stateless web quiz (40 scored items plus 1 house-preference
question), a scoring engine, a themed result page with explanations, a science/about page,
and performance benchmarks.

**Out of scope (v1):** accounts, databases, storing answers server-side, analytics, i18n,
an admin panel, multiplayer or house leaderboards, a native mobile app.

## 2. Users

| Persona | Notes |
|---|---|
| Teen Potterhead (13–17) | Mostly on a phone. Wants fun and something to share. Must be age-appropriate. No personal data collected. |
| Adult fan (18+) | Curious about the science. Reads the details and citations. |
| Owner/dev (Valentino) | Wants to measure Rust performance. Runs benchmarks. |

## 3. Functional requirements

| ID | Pri | Requirement |
|---|---|---|
| FR-01 | M | Landing page (`/`) explains the quiz in ≤ 3 sentences, shows the time estimate (6–8 min) and has a "Begin" call-to-action. It also has a link to `/about`. |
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
| FR-12 | M | `/about` explains the science (Big Five, HEXACO, VIA, IPIP), why DSM-5 is not used, the limitations, and the citations (00 §3), plus the IP disclaimer. |
| FR-13 | S | Each question shows a small footnote with the source inventory (e.g. "IPIP · Big-Five Factor Markers"). It does **not** show the trait name or keying, to avoid biasing answers. |
| FR-14 | M | Without JavaScript the full quiz still works through plain HTML form posts (progressive enhancement). With JS, HTMX swaps only the question card. |
| FR-15 | S | Keyboard shortcuts: keys `1`–`5` answer, `Backspace` goes back. |
| FR-16 | S | A "Copy share link" button and a "Take it again" link on the result page. |
| FR-17 | M | Invalid or tampered result codes and quiz state give a themed 400/404 page, never a panic. |
| FR-18 | M | `/healthz` returns `200 ok` (for Docker and uptime checks). |
| FR-19 | C | An Open Graph meta image per house, so shared links preview nicely. |
| FR-20 | M | Straight-lining guard: uniform or very low-variance answers still get a result, but with a playful "low confidence" notice (02 §5a). |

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
| NFR-P7 | First page load **≤ 350 KB** transferred, fonts included (gzip/brotli) | browser DevTools |
| NFR-P8 | Lighthouse (mobile) Performance **≥ 95** | Lighthouse |
| NFR-P9 | Monte-Carlo calibration (02 §7): **1 000 000 simulated sortings in < 1 s** | `cargo run --release --bin calibrate` |

### 4.2 Quality, security, accessibility

| ID | Requirement |
|---|---|
| NFR-Q1 | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass in CI (GitHub Actions). |
| NFR-Q2 | No `unsafe` in project code (`#![forbid(unsafe_code)]`). No `unwrap()`/`expect()` on request paths. |
| NFR-Q3 | Domain logic (`src/domain`) has no dependency on axum/askama, so it can be unit-tested and benchmarked on its own. |
| NFR-S1 | Stateless: **no cookies, no database, no server-side answer storage, no third-party requests** (fonts and JS are self-hosted). |
| NFR-S2 | Security headers: CSP `default-src 'self'` (no inline scripts), `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Permissions-Policy` locked down, `frame-ancestors 'none'`. |
| NFR-S3 | All inputs are strictly validated (answer digits 1–5, length bounds, code version and range). Request body limit is 4 KB. |
| NFR-A1 | WCAG 2.2 AA: contrast ≥ 4.5:1 for text, visible focus, radio-group semantics, `aria-live` on HTMX swaps, and nothing conveyed by colour alone. |
| NFR-A2 | `prefers-reduced-motion` disables the candle flicker, the Hat animation and parallax. |
| NFR-A3 | Mobile-first layout that works from 360 px wide. Touch targets ≥ 44 px. |
| NFR-U1 | Tone fits ages 13+: encouraging, never pathologising. No house is "the bad one" (02 §8 content rules). |
| NFR-E1 | A clear "for fun, not a diagnosis" disclaimer on the landing, result and about pages. |

## 5. Constraints

| ID | Constraint |
|---|---|
| C-01 | Language: **Rust (edition 2024)**, stable toolchain ≥ 1.88 (needed by askama 0.16). |
| C-02 | Stack is fixed: **axum 0.8 + askama 0.16 (+ askama_web) + HTMX 2.0.x + tower-http**. A design spike on 2026-11-30 proved these compile together (3.9 MB release binary). |
| C-03 | Item texts are IPIP public-domain items, used **verbatim**. No invented "personality" items in scored scales. |
| C-04 | IP guardrails in `00-overview.md` §6. |
| C-05 | Development happens in Claude sessions in staged chunks (`05-stages.md`). Each stage must fit one working session. |

## 6. Acceptance (definition of done for the whole project)

All **M** requirements pass their test cases in `06-test-plan.md`, NFR-P1–P5 are measured and
recorded in `docs/perf-report.md`, and the owner signs off in `STATUS.md`.

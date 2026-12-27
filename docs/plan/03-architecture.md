# 03 — Architecture & Technical Design

## 1. Stack (verified by a compile spike, 2026-11-30, Rust 1.97 stable)

| Concern | Choice | Version (at spike) | Why |
|---|---|---|---|
| HTTP server | `axum` + `tokio` (full) | 0.8.9 / 1.54 | Fast, ergonomic, tower ecosystem |
| Templates | `askama` + `askama_web` (feature `axum-0.8`) | 0.16.1 / 0.16.0 | Templates compiled to Rust, so rendering is very fast and typos are caught at compile time |
| Middleware | `tower-http` (compression-full, trace, set-header, fs) | 0.7.1 | gzip/brotli, security headers, tracing |
| Frontend interactivity | **HTMX** vendored (`static/js/htmx.min.js`) | 2.0.11 | Swap only the question card. No SPA build step. |
| Static assets | `rust-embed` + `mime_guess` | 8.14 / 2.0 | Single self-contained binary (NFR-P4) |
| Config/data | `serde` + `toml` | 1.0 / 1.2 | `data/*.toml` embedded via `include_str!` |
| Result code | `base64` (URL_SAFE_NO_PAD) | 0.23 | 02 §6 |
| Logging | `tracing` + `tracing-subscriber` (env-filter) | 0.1 / 0.3 | `RUST_LOG=info` |
| Calibrator | `rand` + `rand_distr` (+ optional `rayon`) | latest | NFR-P9 |
| Current date (age gate) | `time` (UTC `OffsetDateTime::now_utc()`), used **only in the web layer** | latest | FR-21; the domain `is_adult()` takes the date as a parameter so it stays pure and testable |
| Tests/bench | `criterion`, `proptest`, `tower` (util, for `oneshot`) | 0.8 / 1.12 / 0.5 | NFR-P1, property tests, HTTP tests |

Add dependencies with `cargo add` at checkpoint 1.1, so the newest compatible versions are resolved.
Commit `Cargo.lock`, since this is a binary crate. The spike's 3.9 MB "hello" release binary
confirms NFR-P4 is realistic.

**Release profile** (`Cargo.toml`):
```toml
[profile.release]
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
```

## 2. Crate layout

Single package, `lib` + `bin`s. The domain layer is pure (NFR-Q3).

```
Cargo.toml
build.rs                      (optional) compute asset content hashes for cache-busting
data/items.toml               ← embedded with include_str!
data/scoring.toml
data/content.toml             ← house & trait copy (written in 2.1)
src/
  main.rs                     bootstrap: tracing, config, bind, serve, graceful shutdown
  lib.rs                      #![forbid(unsafe_code)]; pub mod domain; pub mod web;
  config.rs                   PORT/HOST/RUST_LOG from env (defaults 127.0.0.1:3000)
  domain/
    mod.rs                    Domain { items, scoring, content } loaded once (LazyLock) + validate()
    model.rs                  Trait (enum, 7), House (enum, 4), Key, Item, Choice
    data.rs                   serde structs mirroring the TOML files + validation errors
    scoring.rs                score(&Answers) -> Profile  (pure, alloc-light, #[inline] hot paths)
    stats.rs                  normal CDF (A&S 26.2.17), softmax, L2-normalise, Cholesky (calibrator)
    code.rs                   encode/decode result code (u128 base-5 packing), QuizState parsing
    explain.rs                top-3 contributions, hatstall text selection, shadow intensity/variant (02 §11.7)
    age.rs                    is_adult(birth_month, birth_year, today_month, today_year) -> bool  (pure, FR-21)
    mode.rs                   Mode { Standard, Extended }; per-mode item count, trait count, weights, offsets
  web/
    mod.rs                    router(), AppState (Arc<Domain> is just &'static via LazyLock)
    handlers/
      pages.rs                GET /, GET /about, GET /healthz
      start.rs                GET /start, POST /start (age gate), POST /start/version (adult choice)
      quiz.rs                 GET /quiz, POST /quiz/answer, POST /quiz/back
      result.rs               GET /r/{code}
      error.rs                AppError -> themed 400/404/500 (FR-17)
    templates.rs              #[derive(Template, WebTemplate)] structs
    assets.rs                 GET /static/{*path} from rust-embed, ETag + Cache-Control immutable
    security.rs               security-header layer (NFR-S2)
    svg.rs                    radar-chart geometry (points computed in Rust, rendered by template)
  bin/
    calibrate.rs              Monte-Carlo calibrator (02 §7.1)
templates/
  base.html                   <head>, fonts preload, hall scene, "Still the hall" control, footer disclaimer
  index.html  about.html  start.html (age gate)  version.html (adult choice + consent)
  quiz.html  _question.html (HTMX fragment)  _interlude.html (SD3 intro)  result.html  error.html
  partials/   _dark_triad.html  _shadow.html   (Extended-only result panels)
  partials/   _house_bars.html  _radar.svg.html  _trait_row.html  _hat.html  _hall.html
static/
  css/app.css                 one hand-written stylesheet with custom properties (04-ui-design.md)
  js/htmx.min.js              vendored 2.0.11 (+ LICENSE: 0BSD)
  js/app.js                   ≤ 2 KB: key shortcuts, copy-link, focus management. No inline JS (CSP).
  fonts/*.woff2               self-hosted OFL fonts (+ OFL.txt)
  img/                        pre-rendered WebP: hall layers, Hat sprite sheet, crests, props; favicon, og images (CR-003)
benches/scoring.rs            criterion: decode+score+explain
tests/http.rs                 tower::ServiceExt::oneshot end-to-end tests
.github/workflows/ci.yml      fmt, clippy -D warnings, test, build --release
Dockerfile                    multi-stage → distroless/static (musl) or debian-slim
```

## 3. Domain model (sketch)

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Trait { E, A, C, ES, O, H, B }          // index 0..7, matches scoring.toml order
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum House { Gryffindor, Hufflepuff, Ravenclaw, Slytherin }

pub enum Mode { Standard, Extended }
pub struct Answers { pub r: [u8; 40], pub dark: Option<[u8; 27]>, pub choice: Choice }
// r[i], dark[j] in 1..=5; dark is Some iff Mode::Extended
pub enum Choice { HatDecides, Prefer(House) }

pub struct TraitScore { pub mean: f32, pub pomp: f32, pub z: f32, pub pct: f32 }
pub enum ShadowIntensity { Faint, Stirring, Strong }
pub struct Shadow { pub house: House, pub borrowed_courage: bool, pub intensity: ShadowIntensity, pub z_dt: f32 }
pub struct Profile {
    pub mode: Mode,
    pub traits: [TraitScore; 7],
    pub dark: Option<[TraitScore; 3]>,   // M, N, P (Extended only)
    pub shadow: Option<Shadow>,          // Extended only; never influences `sorted`
    pub low_effort: bool,
    pub affinity: [f32; 4],          // S_h
    pub match_pct: [f32; 4],         // softmax %
    pub ranked: [House; 4],
    pub sorted: House,
    pub hatstall: bool,
    pub choice_used: bool,
    pub top_reasons: [Option<(Trait, f32)>; 3],
}
```

Precompute at load time: the item → (trait index, key) table as `[(u8, bool); 40]`, the
normalised weight matrix `[[f32; 7]; 4]`, and the offsets. `score()` then does no heap
allocation, which is what makes NFR-P1 (≤ 5 µs) easy.

`Domain::validate()` (run at startup **and** in a unit test) checks: 40 items with orders
1..=40 unique; trait counts 6/6/6/6/6/5/5; every source key exists; norms have sd > 0;
weights are 4 rows × 7 columns; the correlation matrix is symmetric with a unit diagonal and
Cholesky succeeds. If validation fails, the process exits with a clear message before binding
the port.

## 4. HTTP interface

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/` | — | `index.html` |
| GET | `/start` | — | `start.html`: neutral age gate (month select with an empty placeholder, year input empty) |
| POST | `/start` | form `bm` (1–12), `by` (4 digits) | Under 18 → `quiz.html` item 1 with `m=s` (no message). 18+ → `version.html`. Invalid → 400 re-render. **`bm`/`by` are never logged, echoed or forwarded (FR-27).** |
| POST | `/start/version` | form `v` = `s` or `x` | `quiz.html` item 1 with `m=s` or `m=x` |
| GET | `/quiz` | — | `303` → `/start` (every quiz starts at the age gate) |
| POST | `/quiz/answer` | form `m` (`s`/`x`), `a` (digits, 0–40 for `s`, 0–67 for `x`), `v` (1–5) **or** `c` (0–4) when `a` is complete. In Extended mode, after answer 40 the response is `_interlude.html`, then item 41. | HX request (`HX-Request: true`): `_question.html` fragment for the next item. Plain POST: full `quiz.html`. After item 41: `303 See Other` → `/r/{code}` (HTMX: `HX-Redirect` header). |
| POST | `/quiz/back` | form `a` | Previous item with the old answer pre-selected (`a` with its last char removed; selected = that char) |
| GET | `/r/{code}` | 24-char (v1, Standard) or 35-char (v2, Extended) code | `result.html`, `Cache-Control: public, max-age=86400` (deterministic) |
| GET | `/about` | — | `about.html`. `#minute` is the summary (FR-32) |
| GET | `/healthz` | — | `200 ok` text |
| GET | `/static/{*path}` | — | embedded asset, `ETag`, `Cache-Control: public, max-age=31536000, immutable` (URLs carry `?v=<hash>`) |
| * | fallback | — | themed 404 |

**Languages (CR-006, FR-30).** Every page above except `/healthz` and `/static` also exists under `/id` and `/nl`; the landing pages
are `/id` and `/nl`. Links, forms, redirects and error pages stay in the language of the address. One more route per language:
`POST /quiz/language` with `m` and `a` shows the current question again, always as a whole page. The switcher's buttons sit
outside `#card` and belong to a small form inside it, so they always send the current answers.

- `domain/lang.rs` lists the languages. `domain/translation.rs` puts `data/<lang>/items.toml` over the English items: it can only
  replace text. `data/<lang>/content.toml` has the full written copy.
- `web/ui.rs` holds the fixed page texts (`data/ui.toml`, `data/<lang>/ui.toml`); `/about` has one template per language.
  `web/edition.rs` bundles all of it per language and picks the edition from the path.
- A missing text, item or placeholder stops the app at startup, and `cargo test` before that.
- **To add a language:** add it to `Lang`, `translated_files`, `Ui::load`, `prefix` and `about.html`, write the three data files and the
  about page, and add its banned words to the tests in `content.rs`.

Why POST for answers: no answer history (or age input) lands in browser history or server logs
as a query string. It is still stateless, since all state is in the form.

HTMX wiring: the question card is a `<form hx-post="/quiz/answer" hx-target="#card"
hx-swap="outerHTML">`. Each option is a `<button name="v" value="N">`, so a
single click submits. Without JS the same form posts normally (FR-14). `#card` has
`aria-live="polite"`, and after a swap `app.js` moves focus to the new question heading.

**Living scene (FR-28, FR-29).** The hall and the Hat sit **outside `#card`**, so a swap neither reloads nor
restarts them, and answer fragments stay small (NFR-P3).
- Do not use `transition:true`: a view transition replaces the page with a still snapshot, which would freeze
  the Hat on every answer and lose fast clicks (`PROGRESS.md`, 1.8). Checkpoint 2.5 removes it from the four
  templates that still have it and animates `#card` with plain CSS.
- `app.js` adds one class to the Hat on `htmx:beforeRequest` and removes it when the animation ends. It never
  reads the chosen value.
- The Hat's lines are rendered by the server from `(mode, item position)`. The function that picks them does
  not receive the answers, so 02 §5b holds by construction.
- Animate only `transform` and `opacity`, plus `background-position` in steps for the Hat's sprite sheet
  (CR-003). No animated filters or blurs, and no canvas or animation library.
- The art is served as ordinary hashed files from `/static/img`, never as data URIs as in the mock-up. A page loads only
  the hall version for its screen width and the crest it shows first; the second house's crest loads lazily.
- "Still the hall" is a checkbox read by a CSS `:has()` rule that sets `animation-play-state: paused`. It needs
  no JavaScript and stores nothing, so a full page load resets it.

**The wizard card (CR-007, FR-31).** `src/web/share_card.rs` renders its own template, which holds only what may be on the
picture, in an inert `<template>` element. `share-card-button.js` (0.4 KB) loads `share-card.js` (≤ 4 KB) on request, which
draws that text on a canvas. There is no route for it and the CSP is unchanged. This canvas is not part of the living scene.

## 5. Middleware stack (outer → inner)

1. `TraceLayer` (tracing, method/path/status/latency; **never log form bodies**)
2. `CompressionLayer` (br, gzip)
3. Security headers (`SetResponseHeaderLayer` ×N): CSP
   `default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'`,
   `X-Content-Type-Options`, `Referrer-Policy: same-origin` (CR-004), `Permissions-Policy: camera=(), microphone=(), geolocation=()`,
   `Cross-Origin-Opener-Policy: same-origin`
4. `DefaultBodyLimit::max(4096)`
4a. Same-origin guard for POSTs (NFR-S4): reject with 403 if `Sec-Fetch-Site` is `cross-site`/`same-site`, or if `Origin` is present and doesn't match `Host`.
4b. TraceLayer must **not** record request bodies, and must not record query strings on `/start` (FR-27).
5. `TimeoutLayer` 10 s
6. Router

HTMX's `htmx.config.includeIndicatorStyles` injects inline styles, which the CSP blocks. Set
`<meta name="htmx-config" content='{"includeIndicatorStyles":false,"allowEval":false}'>` and
style the indicators in `app.css`.

## 6. Performance design notes

- Everything that can be precomputed is precomputed at startup (`LazyLock<Domain>`).
- Askama renders into a pre-sized `String`. Template structs borrow `&'static str` text from
  the `Domain` instead of cloning it.
- No allocation in `score()`. `[f32; N]` arrays only.
- Assets are embedded and served from memory, and compressed on the fly by tower-http.
  Optional: pre-compress at build time.
- Result pages are deterministic per code, so `Cache-Control` lets browsers and CDNs cache
  them.
- Benchmark tooling: `criterion` (micro), `oha` (HTTP load, `brew install oha`), and
  `hyperfine` for cold start. Results go to `docs/perf-report.md` with machine, commit and
  date.

## 7. Development loop (important for Claude sessions)

**Default: Claude Code on the owner's Mac**, started inside the project folder.

- Edit, build, test and commit directly in this folder. Never copy the project elsewhere.
- Push with the Mac's own git setup (`origin` is the private GitHub repo over SSH). Claude's GitHub
  connector is not needed.
- **Toolchain:** Rust stable ≥ 1.88 from https://rustup.rs (the Homebrew formula no longer provides
  `rustup-init`). Extra tools: `brew install just oha hyperfine`, and optionally `gh` for pull requests.
- **If a tool is missing,** do not install it unasked. Give the owner the install command, run the
  underlying `cargo` command meanwhile, and stop only if `cargo` itself is missing.
- **Performance numbers** come from this Mac. Record the machine and conditions with every figure. Only
  the checkpoint 3.6 run, on an otherwise idle Mac on mains power, counts for NFR-P1–P9.

**Fallback: Claude chat.** Use the cloud workspace, which has Rust and reaches crates.io and npm. The
Mac-linked shell that chat uses is a separate Linux environment without Rust: read files through it, but
never build or commit there. Saving works as in `05-stages.md` §2.3. Never put `target/` from the cloud
in the project folder. Cloud performance numbers are only indicative.

**Both:** save and resume exactly as described in `05-stages.md` §2. One branch and one pull request per
stage: `stage/1-playable-quiz`, `stage/2-finished-app`, `stage/3-release`, `stage/4-docs`. Do not run
Claude Code and chat on the same stage at the same time.

## 8. Deployment (checkpoint 3.2)

- `Dockerfile`: `rust:1-bookworm` builder → `gcr.io/distroless/cc-debian12` runtime. Final
  image under 30 MB, runs as a non-root user, `EXPOSE 3000`, `HEALTHCHECK` via
  `/healthz` (distroless has no curl, so use a tiny `--healthcheck` flag on the binary
  itself).
- The image can be pushed to the owner's self-hosted Nexus Docker registry if they want.

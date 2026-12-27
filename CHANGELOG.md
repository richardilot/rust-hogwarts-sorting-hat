# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Requirement IDs (FR, NFR) are in
[`docs/plan/01-requirements.md`](docs/plan/01-requirements.md). Change requests (CR) are in
[`docs/plan/STATUS.md`](docs/plan/STATUS.md).

## [Unreleased]

### Added
- English, Bahasa Indonesia and Dutch on every page, with a switcher. The language is part of the address: `/`,
  `/id`, `/nl` (CR-006, FR-30). The items and the content are translated from published sources where those
  exist, and the rest is our own translation, labelled as such. Scoring, result codes and the English addresses
  are unchanged.
- The wizard card (CR-007): a result picture as a story and as a post, drawn in the browser from text that
  shares nothing private. It is shown in all three languages, with share and save buttons. It is for private use
  until RB-3 replaces the crest art.
- Short explanations in plain words (CR-008, FR-32): "What kind of test is this?" on the landing page, "How did the
  Hat know?" on the result page, and a one-minute summary with four types of test at the top of `/about`.

### Changed
- The app is named **The Witch and Wizard Sorting Hat**. The repository and the program keep the working title
  **Rust Sorting Hat** (`fbe1516`).
- The note under a question says "From a real research questionnaire"; a tap shows the name of the inventory. The
  sections of `/about` fold. The reasons say "78 out of 100 people" instead of "78 % of people" (CR-008).

## [1.0.0] - 2026-12-27

The first complete release, tagged `v1.0.0` after the owner's final benchmark and phone test (Stage 3).

### Added
- The age gate, which asks for a birth month and year only. Under 18, and anyone who chooses it, get the Standard
  quiz: 40 IPIP items and the Hat's Question (FR-21, FR-22).
- The Extended mode for adults who opt in: 27 Short Dark Triad items, a Dark Triad panel and the Shadow Side
  lore panel. The Shadow Side never changes the house (FR-23 to FR-26, ADR-001).
- Result pages with match percentages, a radar chart, the three top reasons, a Hatstall notice, a notice for
  uniform answers, and an answer breakdown (FR-08 to FR-11, FR-16, FR-20).
- A result code that holds every answer: 24 characters for Standard, 35 for Extended (FR-09, FR-24).
- The living Hat and the hall with its crowd, on every quiz page. The Hat reacts the same way to every answer and
  judges only at the reveal (FR-28, FR-29, CR-001, CR-003).
- Mock-up art: the Hat, the four house crests and the hall, as pre-rendered WebP images (CR-003, ADR-005).
- "Save as PDF" on the result page, with the answers optional (CR-005).
- An About page with the science, the limitations, the references and the disclaimer (FR-12).
- A health check (`--healthcheck`, `/healthz`), a container image, a conformance suite for any port (NFR-Q4),
  and a benchmark script with the results in `docs/perf-report.md` (NFR-P1 to P9).

### Security and privacy
- No cookies, no database and no server-side storage of answers. No third-party requests (NFR-S1).
- The birth month and year are never stored, logged or put in an address (FR-27). A test checks the log output.
- Same-origin checks on every POST, and security headers on every response (NFR-S2, NFR-S4).
- The request body is limited to 4 KB, and requests time out after 10 seconds (NFR-S3).

### Changed
- Compression uses brotli at its fastest level, so memory under load stays within its limit. zstd is not offered
  (`docs/perf-report.md`).

### Fixed
- D-01: the source labels under a question no longer name the trait being measured (FR-13).
- D-02: the container image did not build, because `Cargo.toml` named an example that the Docker build could not
  see. Fixed, and CI now builds the image and tests the container (FR-18).
- D-03: over plain `http://`, on any address but localhost, such as a phone on the home network, the age gate
  answered 403. The referrer policy is now `same-origin`, so the browser names the origin in the app's own form
  posts (CR-004, NFR-S4).

## Release notes

Not yet cleared for public deployment. See the release blockers RB-1 to RB-3 in the [README](README.md#release-blockers).

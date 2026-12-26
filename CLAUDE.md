# CLAUDE.md — Rust Sorting Hat

Guidance for every Claude session working in this repo. Read this file first.

## What this is
A Rust web app (axum + askama + HTMX) that sorts visitors into a Hogwarts house using
public-domain IPIP personality items (plus an adults-only, opt-in Short Dark Triad block), then explains the match with published research.
It is an unofficial fan project, kept in a private repo.

## Source of truth
- Plan: `docs/plan/00-overview.md` → `06-test-plan.md`. **Requirements and design are signed
  off in waterfall style.** Don't change them silently; propose a change request in
  `docs/plan/STATUS.md`.
- Science data: `data/items.toml`, `data/scoring.toml`. Item texts are verbatim IPIP. Never
  reword them. Changing item `order` or count requires bumping the result-code VERSION.
- Translations: `data/id/`, `data/nl/` and `templates/about/` (CR-006, 03 §4). A change to any English text needs the same
  change in both. Items marked `akhtar`, `mini` or `neo` are published wording: never reword them.
- Progress: `docs/plan/PROGRESS.md` is the save file (exact next action). `docs/plan/STATUS.md` holds
  stages, decisions, blockers and defects.

## When the owner says "Continue the Rust Sorting Hat project"
This one prompt both starts and resumes work. Follow `docs/plan/05-stages.md` §2:
1. Pre-flight: find the unmerged `stage/*` branch (the live `PROGRESS.md` is there, not on `main`),
   read it, run the tests, prove that saving works.
2. Carry on from "Next action" through **all** remaining checkpoints of the stage. Do not stop between
   checkpoints for approval or to report.
3. Save at every checkpoint and before every long step. A usage limit can cut the session off without
   warning, and Claude cannot see it coming.
4. Starting a stage is the owner's permission to edit files on that stage's branch, so do not ask file
   by file. Log small decisions in `PROGRESS.md`. Stop only for the blockers listed in 05 §2.4.
5. Finish with one pull request, then stop. Never push to `main`, and never merge.

Outside a stage (planning, reviews, one-off questions), ask before changing files, as usual.

## The `learn` branch
Four modules are Rust exercises for the owner (05 §7). On `main` and `stage/*`, write them normally and
keep them very readable. On `learn`, **never write their function bodies**: explain, hint and review.

## Code rules
- Before every checkpoint save:
  `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.
- `#![forbid(unsafe_code)]`. No `unwrap()`/`expect()` on request paths. Use `AppError`.
- `src/domain` must not import axum or askama (pure, testable, benchmarkable).
- No inline `<script>`/`style=""` (strict CSP). No third-party network requests from pages.
- No cookies, no database, no server-side storage of answers.
- Tag code with requirement IDs where useful: `// FR-07`.

## Content rules (user-facing text)
- Audience 13+. Warm, witty, second person. Strengths first, gentle watch-outs.
- Never use: psychopath, narcissist, manipulative, evil, dark triad, neurotic.
  **Only exception:** Extended-mode (18+) result pages may name the constructs Machiavellianism,
  Narcissism, Psychopathy and Dark Triad, always framed as "everyday, subclinical, not a
  diagnosis" (02 §11.8). "Evil" is never allowed.
- These rules hold in every language. The banned words per language are in the tests of `src/domain/content.rs`.
- Never reproduce blood-purity or supremacy framing, even as lore.
- Age gate: birth month and year are never stored, logged or put in URLs, hidden fields or
  result codes (FR-27).
- No quotations from the Harry Potter books or films. No official crests, logos or
  franchise fonts. Original art only.
  **Only exception, while the project is private (CR-003):** the Hat and the four crest animals from
  `docs/mockup/`. Replace or clear them before going public (RB-3).
- During the quiz the Hat reacts the same way to every answer. It judges only at the reveal (FR-28, 02 §5b).
- Always keep the "for fun, not a diagnosis" disclaimer.

## Commands (after checkpoint 1.1)
`just run` · `just test` · `just lint` · `just bench` · `just calibrate` · `just docker`

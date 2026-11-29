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
- Progress and hand-off: `docs/plan/STATUS.md`. Update it at the end of every session.

## How to work a stage
1. Read `STATUS.md`, then your stage in `05-stages.md`, then only the docs it references.
2. Do only that stage's scope. Stop and ask if the plan is ambiguous; don't redesign.
3. Follow the owner's standing instructions about asking before changing files.
4. Dev loop: build and test in the **cloud workspace** (the Mac-linked shell has no Rust).
   See `03-architecture.md` §7.
5. Before finishing: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.

## Co-programming (check STATUS.md → Co-programming)
When it is ON, modules marked 👤 are written by the owner, who is learning Rust. Never write their function bodies.
Scaffold signatures, doc comments, `todo!()` bodies and failing tests, then review the owner's code (explain, suggest)
without rewriting it unless asked. Keep explanations beginner-friendly but precise.

## Code rules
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
- Never reproduce blood-purity or supremacy framing, even as lore.
- Age gate: birth month and year are never stored, logged or put in URLs, hidden fields or
  result codes (FR-27).
- No quotations from the Harry Potter books or films. No official crests, logos or
  franchise fonts. Original art only.
- Always keep the "for fun, not a diagnosis" disclaimer.

## Commands (after S1)
`just run` · `just test` · `just lint` · `just bench` · `just calibrate` · `just docker`

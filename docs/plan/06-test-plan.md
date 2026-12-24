# 06 — Verification Plan & Traceability

## 1. Test levels

| Level | Tooling | Location | When |
|---|---|---|---|
| Unit | `cargo test` | `src/domain/**` (`#[cfg(test)]`) | 1.2 onward |
| Property | `proptest` | `src/domain/code.rs` tests | 1.4 |
| HTTP integration | `tower::ServiceExt::oneshot` on `web::router()` | `tests/http.rs` | 1.1 onward |
| Content lint | unit test over `content.toml` | `src/domain` tests | 2.1 |
| Micro-benchmark | `criterion` | `benches/scoring.rs` | 1.6, 3.4 |
| Load | `oha`, `hyperfine` | `scripts/bench.sh` (owner's Mac) | 3.4, 3.6 |
| Accessibility & UX | manual checklist 04 §5, Lighthouse, keyboard-only and screen-reader pass (VoiceOver) | owner + agent | 2.7, 3.5 |
| Conformance (NFR-Q4) | JSON fixtures + `hurl` (or equivalent) HTTP contract tests, run with `just conformance URL=…` | `conformance/` | 3.3, 3.5, any port |
| Exploratory | owner plays the quiz on phone + desktop as 4 "personas" aiming for each house | owner | 3.6 |

## 2. Golden test vectors (define in 1.3 and 1.5, reuse everywhere)

Build these as answer arrays in `src/domain/testdata.rs` (`#[cfg(test)]`, and also exposed for
benches and HTTP tests via a `test-support` feature or a duplicated const):

| Name | Construction | Expected |
|---|---|---|
| `NEUTRAL` | all 40 answers = 3, choice = 0 | Slytherin (≈ 83 % match), **`low_effort = true`** (02 §5a) |
| `LION` | E, B items answered at the trait-maximising pole (5 for "+", 1 for "−"); others 3 | Gryffindor ≈ 94 %, no Hatstall |
| `BADGER` | A, H, C maximised; others 3 | Hufflepuff ≈ 99.9 % |
| `EAGLE` | O maximised; others 3 | Ravenclaw ≈ 94 % |
| `SERPENT` | H, A minimised; B, E slightly high (4/2); others 3 | Slytherin ≈ 99.5 % |

Extended-mode vectors (Standard part as named; SD3 part as stated):

| Name | Construction | Expected |
|---|---|---|
| `X_SERPENT` | `SERPENT` (H, A min; B, E slight) + all M/N/P items at the trait-maximising pole | Slytherin, Shadow *Dominion* · `strong` |
| `X_BADGER` | `BADGER` + all M/N/P items at the trait-minimising pole | Hufflepuff, Shadow *Blind Loyalty* · `faint` |
| `X_LION_BORROWED` | E and ES items maximised, B items all 3 (z_B ≈ −0.71), M/N/P minimised, others 3 | Gryffindor ≈ 99 %, `borrowed_courage = true`, `faint` |

Planning-sim results for these: `X_SERPENT` Slytherin 100 %, z_DT +2.97; `X_BADGER` Hufflepuff 99.9 %, z_DT −2.67.

The expected percentages come from a planning-phase numpy re-implementation of 02 §§3–4 using
the committed `data/*.toml`. The Rust implementation should match them to ±0.5 points. A
bigger difference means a bug in one of the two.
| `TIE_WISH` | constructed so the top-2 gap < margin, choice = 2nd-ranked house | sorted = choice, `hatstall && choice_used` |
| `TIE_NOWISH` | same, choice = a house outside the top 2 | sorted = ranked[0], `hatstall && !choice_used` |

## 3. Traceability matrix (checkpoint 3.5 fills the "Test(s)" and "Result" columns)

| Req | Verified by (planned) | Test(s) | Result |
|---|---|---|---|
| FR-01 | HTTP: `/` 200, contains CTA link to `/quiz` and `/about` | | |
| FR-02 | HTTP: `/quiz` contains stem, item 1 text, 5 labelled options | | |
| FR-03 | Unit: item order equals `items.toml` order; trait counts | | |
| FR-04 | HTTP: fragment shows "n of 41" for n = 1, 20, 41 | | |
| FR-05 | HTTP: back pre-selects the previous answer | | |
| FR-06 | HTTP + unit: item 41 options; choice only affects ties | | |
| FR-07 | Unit: golden vectors; reverse-keying; softmax sum | | |
| FR-08 | HTTP: golden codes render house, 4 bars, 7 radar points, 3 reasons, 2nd house, disclaimer | | |
| FR-09 | Property: encode/decode round-trip; HTTP reload of `/r/{code}` is identical | | |
| FR-10 | Unit + HTTP: `TIE_*` vectors | | |
| FR-11 | HTTP: `<details>` with 40 rows | | |
| FR-12 | HTTP: `/about` has 3 study citations, DSM-5 note, IP disclaimer | | |
| FR-13 | HTTP: source footnote present, trait name absent on question pages | | |
| FR-14 | HTTP: full walk without `HX-Request` header | | |
| FR-15 | Manual: keys 1–5 and Backspace | | |
| FR-16 | Manual: copy link works; retake link | | |
| FR-17 | HTTP: malformed codes/states → 400/404 themed, no panic | | |
| FR-18 | HTTP: `/healthz` 200 | | |
| FR-19 | Manual: OG preview (if implemented) | | |
| FR-20 | Unit: `NEUTRAL` sets `low_effort`; `LION` does not. HTTP: notice rendered | | |
| FR-21 | Unit: `is_adult` boundaries. HTTP: under-18 path has no adult wording; empty defaults | | |
| FR-22 | HTTP: version page only reachable after an adult `POST /start`; consent text present | | |
| FR-23 | HTTP: interlude after item 40 in `m=x`; SD3 agreement labels; n of 68 | | |
| FR-24 | Unit/property: v2 round-trip, v1 backward compatibility, extended golden vectors | | |
| FR-25 | HTTP: Extended result shows 3 DT bars + "not a diagnosis"; Standard result does not | | |
| FR-26 | Unit: Shadow never changes `sorted`; HTTP: "Lore, not science" badge, correct shadow name per golden vector | | |
| FR-27 | HTTP + log capture: `bm`/`by` absent from logs, URLs, hidden fields and codes | | |
| FR-28 | HTTP: for every item, the card returned for `v` = 1…5 is identical once the hidden answer state is masked. Content lint: quiz lines name no house or trait. Manual: Hat states | | |
| FR-29 | HTTP: hall markup present and `aria-hidden`, outside `#card`. Manual: cheer per house; scene does not restart between questions | | |
| NFR-S4 | HTTP: cross-site POST → 403; same-origin POST → 200 | | |
| NFR-P1…P9 | `docs/perf-report.md` | | |
| NFR-Q1 | CI green on `main` | | |
| NFR-Q2 | `grep -rn "unwrap()\|expect(" src/web` reviewed; `forbid(unsafe_code)` present | | |
| NFR-Q3 | `src/domain` has no `axum`/`askama` imports (grep in CI) | | |
| NFR-Q4 | `just conformance URL=http://127.0.0.1:3000` passes 100 % | | |
| NFR-S1 | HTTP: no `Set-Cookie` on any route; manual: no third-party requests in DevTools | | |
| NFR-S2 | HTTP: header assertions on `/`, `/quiz`, `/r/..` | | |
| NFR-S3 | HTTP: invalid inputs, 4 KB body limit | | |
| NFR-A1–A3 | 04 §5 checklist with evidence | | |
| NFR-A4 | Browser: the pause control stops all ambient motion, by keyboard and without JS | | |
| NFR-U1 | Content-lint test; owner read-through | | |
| NFR-E1 | HTTP: disclaimer on `/`, result, `/about` | | |

## 4. Defect handling

Each defect goes into `STATUS.md` → Defects table with: ID, severity (blocker/major/minor),
requirement, steps, fix commit. In Stage 3, only blockers and majors must be fixed before
sign-off. Minors can be deferred with the owner's agreement.

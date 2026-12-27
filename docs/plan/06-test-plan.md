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

## 3. Traceability matrix (filled in at checkpoint 3.5, 2026-12-26)

| Req | Verified by (planned) | Test(s) | Result |
|---|---|---|---|
| FR-01 | HTTP: `/` 200, contains CTA link to `/quiz` and `/about` | `the_landing_page_leads_to_the_age_gate`. The button leads to `/start`, as FR-01 says | pass |
| FR-02 | HTTP: `/quiz` contains stem, item 1 text, 5 labelled options | `a_question_shows_its_scale_and_source_but_not_its_trait`; conformance: every golden set is played | pass |
| FR-03 | Unit: item order equals `items.toml` order; trait counts | `items_keep_their_published_order`, `the_committed_data_is_valid` | pass |
| FR-04 | HTTP: fragment shows "n of 41" for n = 1, 20, 41 | `a_standard_walk_ends_at_the_expected_result` checks every number from 1 to 41 | pass |
| FR-05 | HTTP: back pre-selects the previous answer | `going_back_marks_the_earlier_answer`; headless Edge | pass |
| FR-06 | HTTP + unit: item 41 options; choice only affects ties | `a_hatstall_listens_to_a_wish_in_the_top_two`, `a_wish_never_changes_a_clear_result` | pass |
| FR-07 | Unit: golden vectors; reverse-keying; softmax sum | `golden_vectors_reach_the_expected_house`, `every_standard_item_is_keyed_correctly`, `match_percentages_sum_to_100` | pass |
| FR-08 | HTTP: golden codes render house, 4 bars, 7 radar points, 3 reasons, 2nd house, disclaimer | `golden_codes_show_the_expected_house`; conformance: 50 results | pass |
| FR-09 | Property: encode/decode round-trip; HTTP reload of `/r/{code}` is identical | `v1_round_trips`, `known_codes_never_change`; the reload in `golden_codes_show_the_expected_house` | pass |
| FR-10 | Unit + HTTP: `TIE_*` vectors | `a_hatstall_ignores_a_wish_outside_the_top_two`, `a_hatstall_is_explained` | pass |
| FR-11 | HTTP: `<details>` with 40 rows | `golden_codes_show_the_expected_house`: 40 or 67 rows | pass |
| FR-12 | HTTP: `/about` has 3 study citations, DSM-5 note, IP disclaimer | `the_about_page_explains_the_science_and_its_limits` | pass |
| FR-13 | HTTP: source footnote present, trait name absent on question pages | `no_question_page_names_a_trait`, and the source line on each question in the walks | pass |
| FR-14 | HTTP: full walk without `HX-Request` header | `a_standard_walk_ends_at_the_expected_result` without HTMX; a browser without JavaScript in 2.7 | pass |
| FR-15 | Manual: keys 1–5 and Backspace | headless Edge: a whole Extended quiz by keyboard, and Backspace | pass |
| FR-16 | Manual: copy link works; retake link | headless Edge: copy link, Take it again, and PDFs of four results without the address, with answers only when ticked | pass |
| FR-17 | HTTP: malformed codes/states → 400/404 themed, no panic | `invalid_quiz_state_is_a_bad_request`, `a_broken_code_is_a_bad_request`, `arbitrary_text_never_panics_and_only_canonical_codes_decode` | pass |
| FR-18 | HTTP: `/healthz` 200 | `healthz_is_ok`; the container's health status | pass |
| FR-19 | Manual: OG preview (if implemented) | Not built (priority C). See `PROGRESS.md`, 3.1 | deferred |
| FR-20 | Unit: `NEUTRAL` sets `low_effort`; `LION` does not. HTTP: notice rendered | `low_effort_needs_36_equal_answers_or_a_tiny_spread`, `uniform_answers_get_a_low_confidence_notice` | pass |
| FR-21 | Unit: `is_adult` boundaries. HTTP: under-18 path has no adult wording; empty defaults | `src/domain/age.rs` tests, `a_minor_goes_straight_to_the_first_question`, `the_age_gate_starts_empty_and_does_not_mention_a_threshold` | pass |
| FR-22 | HTTP: version page only reachable after an adult `POST /start`; consent text present | `an_adult_chooses_a_version` | pass |
| FR-23 | HTTP: interlude after item 40 in `m=x`; SD3 agreement labels; n of 68 | `an_extended_walk_ends_at_a_35_character_code` | pass |
| FR-24 | Unit/property: v2 round-trip, v1 backward compatibility, extended golden vectors | `v2_round_trips`, `v1_codes_decode_as_standard`, `extended_golden_vectors` | pass |
| FR-25 | HTTP: Extended result shows 3 DT bars + "not a diagnosis"; Standard result does not | `extended_results_add_both_panels`, `standard_results_stay_free_of_the_dark_traits` | pass |
| FR-26 | Unit: Shadow never changes `sorted`; HTTP: "Lore, not science" badge, correct shadow name per golden vector | `the_shadow_never_changes_the_house`, `extended_results_add_both_panels` | pass |
| FR-27 | HTTP + log capture: `bm`/`by` absent from logs, URLs, hidden fields and codes | `logs_never_contain_a_birth_month_or_answers`, `an_implausible_birth_month_is_refused_without_an_echo` | pass |
| FR-28 | HTTP: for every item, the card returned for `v` = 1…5 is identical once the hidden answer state is masked. Content lint: quiz lines name no house or trait. Manual: Hat states | `the_next_card_does_not_depend_on_the_answer`, `quiz_lines_are_neutral`; Hat states inspected in 2.6 | pass |
| FR-29 | HTTP: hall markup present and `aria-hidden`, outside `#card`. Manual: cheer per house; scene does not restart between questions | `the_hall_and_its_pause_control_are_outside_the_card`; headless Edge: the hall's 93 animations keep running between questions; cheer inspected in 2.6 | pass |
| FR-30 | HTTP: every page, a whole quiz, results and errors per language. Lint: tone rules per language. Manual: layout | `tests/languages.rs`, `every_translated_item_names_its_translator`, `translations_match_the_original_in_everything_but_words`, the tone tests in `content.rs`; conformance: four checks; headless Edge at 360 and 1280 px, with a switch in the middle of a quiz | pass; read-through of both translations: owner |
| FR-31 | Unit: nothing private on the card, in every language. Browser: both shapes, sharing, saving | tests in `share_card.rs` (golden vectors, an all-dark Slytherin and 400 pseudo-random answer sets, in three languages); headless Edge: 60 pictures, keyboard, a stubbed share window, saving over plain http, no JavaScript | pass; a real share window on a phone: owner |
| FR-32 | HTTP: the explanations are on `/`, `/about` and a result, in every language | `every_page_explains_the_test_in_plain_words`, `the_note_under_a_question_is_plain`; conformance `short_explanations_are_in_plain_view` | pass |
| NFR-S4 | HTTP: cross-site POST → 403; same-origin POST → 200 | `cross_site_posts_are_refused`, `rejects_other_sites` | pass |
| NFR-P1…P9 | `docs/perf-report.md` | Final run of 2026-12-27: P1–P7 and P9 within limits. P8: 86 and 81, below the target of 95, accepted by CR-003 | pass; P8 accepted |
| NFR-Q1 | CI green on `main` | CI on `main` and on the stage's pull request | CI |
| NFR-Q2 | `grep -rn "unwrap()\|expect(" src/web` reviewed; `forbid(unsafe_code)` present | `clippy` refuses `unwrap`, `expect` and `panic!` outside tests; `forbid(unsafe_code)` in all three crates | pass |
| NFR-Q3 | `src/domain` has no `axum`/`askama` imports (grep in CI) | Domain purity step in CI | pass |
| NFR-Q4 | `just conformance URL=http://127.0.0.1:3000` passes 100 % | 26 of 26 checks since CR-006. Two faults planted on purpose were both caught | pass |
| NFR-S1 | HTTP: no `Set-Cookie` on any route; manual: no third-party requests in DevTools | `pages_carry_the_security_headers_and_no_cookies`; headless Edge: 948 requests, all to the app itself | pass |
| NFR-S2 | HTTP: header assertions on `/`, `/quiz`, `/r/..` | `pages_carry_the_security_headers_and_no_cookies`; conformance: headers on every response | pass |
| NFR-S3 | HTTP: invalid inputs, 4 KB body limit | `a_body_over_4_kb_is_refused`, `a_stalled_body_times_out_after_ten_seconds` | pass |
| NFR-A1–A3 | 04 §5 checklist with evidence | 04 §5 checklist; headless Edge: no sideways scrolling from 360 to 1440 px, no motion with reduced motion | pass; VoiceOver: pass (owner, 2026-12-27) |
| NFR-A4 | Browser: the pause control stops all ambient motion, by keyboard and without JS | headless Edge: by keyboard, with and without JavaScript, two screenshots 1.5 s apart are identical | pass |
| NFR-U1 | Content-lint test; owner read-through | `standard_copy_follows_the_tone_rules`, `extended_copy_follows_the_tone_rules` | pass; read-through: owner |
| NFR-E1 | HTTP: disclaimer on `/`, result, `/about` | `the_landing_page_leads_to_the_age_gate`, `golden_codes_show_the_expected_house`, `the_about_page_explains_the_science_and_its_limits` | pass |

## 4. Defect handling

Each defect goes into `STATUS.md` → Defects table with: ID, severity (blocker/major/minor),
requirement, steps, fix commit. In Stage 3, only blockers and majors must be fixed before
sign-off. Minors can be deferred with the owner's agreement.

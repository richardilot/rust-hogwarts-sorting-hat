# Conformance suite

This folder defines what the Sorting Hat does, independent of Rust (NFR-Q4). A port to another language
must pass all of it before its benchmark numbers mean anything.

```bash
just run                                        # in one terminal
just conformance URL=http://127.0.0.1:3000      # in another
```

The runner needs Python 3.9 or later and nothing else. Every check prints the requirement it covers. The
exit status is 0 only if all of them pass. One check waits 10 seconds for a timeout.

## Fixtures

| File | What it holds |
|---|---|
| `fixtures/results.json` | 10 golden answer sets (06 §2) and 40 pseudo-random ones, each with its code and everything that is computed from it |
| `fixtures/invalid-codes.json` | Result codes that must be refused with a 400 |
| `fixtures/quiz.json` | The items in order, their answer labels and source labels |
| `fixtures/languages.json` | The items, labels, trait names and house names in the other languages, by language code (CR-006) |
| `fixtures/age.json` | The age rule, judged in June 2026 |

A port should also test its scoring directly against `results.json`, because the pages show only rounded numbers.
Allow a difference of 0.001: the reference uses 32-bit floats, and the file has four decimals.
`answers` holds the raw responses in quiz order, before reverse-keying. The `key` of a trait is the one in
`data/scoring.toml`. `match_pct` adds up to 100. A Standard result has seven traits and `"shadow": null`.
Test the age rule against `age.json` in the same way, because the runner can only use today's date.

The files are generated. After changing the data, the scoring or the codes, run `just fixtures` and review the
difference. `cargo test` fails while they are out of date.

## The HTTP contract

Routes, forms and status codes are in `docs/plan/03-architecture.md` §4. The texts come from `data/*.toml`.
Beyond that, the runner relies on these hooks in the HTML:

| Hook | Where |
|---|---|
| `<input type="hidden" name="m" …>` and `name="a"` | Every quiz card, with the attributes in the order type, name, value |
| `<html lang="…">`, and one `<a href="…" lang="…">` per language, in that order | Every page with an address of its own |
| `<section id="card" aria-live="polite">` | The card that HTMX swaps |
| `name="v" value="1"`…`"5"`, `name="c" value="0"`…`"4"` | The answer buttons. The earlier answer has `class="selected"` |
| `class="hall" aria-hidden="true"`, `id="still"` | The scene and its pause control, outside the card |
| `<h1 id="house">`, `id="low-confidence"` | The result's house, and the notice for uniform answers |
| `<ul class="bars">` with `<li data-house="…">` and `class="pct"` | Match percentages, the sorted house first |
| `<ul class="reasons">` with an `<h3>` each | The three reasons |
| `<table class="traits">` with `class="pct"`, and one `<circle>` per trait | The trait profile |
| `<section id="explain">`, `<section id="minute">` | The short explanations on a result and on `/about` (FR-32) |
| `<details>` on a result | The answer breakdown, with the score in the last cell |
| `<section id="dark-traits">`, `<section id="shadow">` | Extended results only |

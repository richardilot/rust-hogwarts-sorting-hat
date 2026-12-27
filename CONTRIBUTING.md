# Contributing

Thank you for looking at the Sorting Hat. It is an unofficial, research-inspired fan project, and the rules below
protect the visitors, the science and the Hat's voice. Read [`CLAUDE.md`](CLAUDE.md) first, because it holds the
rules that the code and the tests enforce.

## Before you change anything

- **Requirements and design are signed off.** Do not change them silently. Propose a change request in
  [`docs/plan/STATUS.md`](docs/plan/STATUS.md), with the requirement IDs it affects, and wait for the owner's decision.
- **Items keep their verbatim IPIP wording.** Never reword an item. Changing the order of items, or adding or
  removing one, breaks existing result codes, so it needs a new code version
  ([`docs/technical/scoring.md`](docs/technical/scoring.md#10-the-result-code)).
- **Science needs a source.** Every trait, item, weight and norm names a published source or says it is a
  judgement. Do not invent items or weights. Label anything unvalidated as such.

## Content rules

- The audience includes 13-year-olds. Write warmly, in the second person, with strengths first and gentle
  watch-outs.
- Standard copy never uses the words psychopath, narcissist, manipulative, evil, dark triad or neurotic. The tests in
  `tests/http.rs` check the copy for these words.
- Extended-mode result pages may name the constructs Machiavellianism, Narcissism, Psychopathy and Dark Triad. Each
  time, frame them as everyday, subclinical and not a diagnosis. Never write "evil".
- Never reproduce blood-purity or supremacy framing, even as lore.
- Quote nothing from the Harry Potter books or films. Use original art only, apart from the private-use exception in
  CR-003 (see the README's licenses section and RB-3).
- Keep the "for fun, not a diagnosis" disclaimer on every result and every Extended page.
- During the quiz, the Hat reacts the same way to every answer and judges only at the reveal.

## Code rules

- Write idiomatic Rust. `#![forbid(unsafe_code)]` stays. No `unwrap()` or `expect()` on a request path. Errors are
  `AppError`.
- `src/domain` must not import axum or askama. CI checks this.
- No inline `<script>` and no `style=""`, because the Content-Security-Policy is strict. Pages make no third-party
  requests.
- No cookies, no database, and no server-side storage of answers.
- Tag code with its requirement IDs where it helps, for example `// FR-07`.
- Keep the answers and the birth data out of logs. The privacy test covers the logs.

## Checks

Run these before you open a pull request. CI runs the same checks on the pull request.

```bash
just lint                                   # cargo fmt --check, then clippy with -D warnings
just test                                   # unit, HTTP, language and privacy tests
just run                                    # in one terminal
just conformance URL=http://127.0.0.1:3000  # in another terminal
```

After you change the data, the scoring or the codes, run `just fixtures` and review the diff, then run
`just conformance` against a running server. For changed house offsets, run `just calibrate`
([`docs/technical/scoring.md`](docs/technical/scoring.md#14-changing-the-science)).

A port to another language must pass the whole conformance suite before its benchmark numbers mean anything
([`conformance/README.md`](conformance/README.md)).

## Branches, commits and pull requests

- Work on a branch, never directly on `main`. Open a pull request. The owner reviews and merges it.
- Name a branch after its stage or change request, for example `stage/4-docs` or `stage/cr-008-some-change`.
- Write commit messages as `<checkpoint or CR>: <short summary>`, for example `4.2: architecture and HTTP API`.
  Use a `wip` prefix for an unfinished save.
- Explain in the pull request what works, how to try it, and any decision you made without asking.

## Licence

The code is under the MIT License ([`LICENSE`](LICENSE)). Unless agreed otherwise, your contribution is licensed under
the same terms. The IPIP items are public domain, and the Short Dark Triad is used with attribution (see the README).

# The Witch and Wizard Sorting Hat

> *For fun, not a psychological assessment.* This is an unofficial fan project, not affiliated with
> Warner Bros. or Wizarding World.

A fast, Rust-powered web app that sorts you into a Hogwarts house. It asks 40 real, published
personality-psychology items, plus one question for the Hat, and then explains *why* the result fits you,
with the research behind it. The app is in English, Indonesian (Bahasa Indonesia) and Dutch (Nederlands).

Working title in the repository: **Rust Sorting Hat**.

**Status:** version 1.0.0. The app is finished and tested, but it is
**not yet cleared for public deployment**. See [Release blockers](#release-blockers).

## Screenshots

| Landing page | Question |
|---|---|
| ![Landing page, wide screen](docs/screenshots/stage-2/landing-wide.jpg) | ![A question, wide screen](docs/screenshots/stage-2/question-wide.jpg) |
| **The reveal** | **Extended result** |
| ![The reveal, wide screen](docs/screenshots/stage-2/reveal-wide.jpg) | ![Extended result, wide screen](docs/screenshots/stage-2/result-extended-wide.jpg) |
| **The four houses** | **On a phone** |
| ![The four houses](docs/screenshots/stage-2/houses.jpg) | ![The result page on a phone](docs/screenshots/stage-2/phone.jpg) |

The share card, in its story and post sizes, is in [`docs/screenshots/cr-007/`](docs/screenshots/cr-007/).

## Features

- **Standard sorting:** 40 items from the public-domain IPIP inventories, plus the Hat's Question. The result
  is a house, a match percentage for each of the four houses, the three traits that pulled hardest, and a
  radar chart of the seven measured traits.
- **Honest uncertainty:** when the top two houses are nearly tied, the Hat says so ("Hatstall"), and the
  visitor's own preference decides only in that case. Answers that are almost all the same get a notice.
- **Extended sorting (18+, opt-in):** an adults-only block of the 27-item Short Dark Triad, with its own
  panel. It never changes the house. A separate "Shadow Side" panel adds a lore layer, labelled as lore.
- **Shareable result card:** the visitor's house, with text that shares nothing private (see
  [`docs/screenshots/cr-007/`](docs/screenshots/cr-007/)). Results can also be saved as a PDF, with answers
  optional.
- **Three languages:** every page exists in each language, with a switcher. The language is part of the
  address (`/`, `/id`, `/nl`), so there are no cookies and no automatic choice by browser setting.
- **Private by design:** no cookies, no database, no server-side storage of answers, and no third-party
  requests. A result code holds every answer, so the server remembers nothing. The age question is never
  stored or logged.
- **Accessible:** semantic HTML that works without JavaScript, with keyboard support and reduced-motion
  handling.

## Quickstart

You need [Rust](https://rustup.rs/) 1.88 or later. [`just`](https://github.com/casey/just) is optional.

```bash
just run                  # or: cargo run --release
# open http://127.0.0.1:3000
```

Other commands:

| Command | What it does |
|---|---|
| `just test` | All unit, HTTP, privacy and language tests |
| `just lint` | `cargo fmt --check` and `clippy` with warnings as errors |
| `just conformance URL=http://127.0.0.1:3000` | Checks a running server against [`conformance/`](conformance/README.md) |
| `just calibrate` | Regenerates the house offsets in `data/scoring.toml` |
| `just bench` / `just perf` | Scoring benchmark / the full performance measurement (about 7 minutes) |
| `just docker` | Builds the container image |

Run the container:

```bash
docker build -t rust-sorting-hat .
docker run --rm -p 3000:3000 rust-sorting-hat
```

Settings come from environment variables: `HOST` (default `127.0.0.1`), `PORT` (default `3000`) and
`RUST_LOG` (default `info`). The image sets `HOST=0.0.0.0`. Read the deployment notes before you put it on a
server.

## Performance

Measured on one Apple M5 Pro with the release build, by the owner, on 2026-12-27. Server and load generator
shared the machine over localhost, so these are not network figures.

| Measure | Result | Limit |
|---|---|---|
| Decode, score and explain a Standard result (median) | 291 ns | 5 µs |
| `GET /r/{code}` throughput | 75,704 req/s | ≥ 20,000 req/s |
| `GET /r/{code}` p99 latency | 2.70 ms | 5 ms |
| `POST /quiz/answer` p99 latency | 1.28 ms | 3 ms |
| Binary size, with all assets | 5.0 MB | 15 MB |
| Memory under the result load (highest) | 29.4 MiB | 60 MB |
| Cold start to first response (median) | 11.2 ms | 50 ms |

Every limit is met except the Lighthouse Performance target of 95 on mobile (the scores were 86 and 81). The
artwork is the known cause, and the owner accepted it in CR-003. The full method, the tools and their versions
are in [`docs/perf-report.md`](docs/perf-report.md). These figures are for this Rust build only. The planned
comparison with Node.js and PHP has not been run yet.

## The science, in brief

- The items are the public-domain IPIP Big-Five, HEXACO and VIA proxy scales. Their wording is verbatim and was
  checked against the published sources.
- The Hat measures seven traits and maps them to the four houses, using weights based on published studies
  (Crysel et al., 2015; Jakob et al., 2019; Baran et al., 2025). The weights are judgement calls informed by
  effect sizes, not fitted coefficients.
- The published effects are small to moderate, and some depend on fans wanting a house. The norms are
  provisional, so percentiles are approximate.
- Extended mode uses the Short Dark Triad (Jones & Paulhus, 2014) for adults who opt in, and its results are
  labelled as everyday, subclinical traits, not a diagnosis.
- The full evidence, the limitations and the references are on the app's `/about` page and in
  [`docs/plan/02-psychometrics.md`](docs/plan/02-psychometrics.md).

*Houses don't make anyone good or bad. This is not a validated test and not a clinical, hiring or selection
tool.*

## Documentation

- [`docs/plan/`](docs/plan/): the requirements, psychometric design, architecture, UI design and test plan,
  plus the stage plan, the decision log and the change requests (`STATUS.md`, `PROGRESS.md`).
- [`docs/perf-report.md`](docs/perf-report.md): the performance measurements and their method.
- [`conformance/README.md`](conformance/README.md): the contract for any port to another language.
- [`docs/technical/architecture.md`](docs/technical/architecture.md) and
  [`docs/technical/http-api.md`](docs/technical/http-api.md): how the app is built, and every route.
- [`docs/technical/scoring.md`](docs/technical/scoring.md): the scoring, step by step, with a worked example.
- [`docs/science.md`](docs/science.md): the research behind the houses, its limits, and the references.
- [`docs/deploy.md`](docs/deploy.md): running the app, the settings, and the checklist before a public release.
- [`CHANGELOG.md`](CHANGELOG.md): what changed in each release.

## Release blockers

The app must not be put on the public internet until these are cleared (see
[`docs/plan/STATUS.md`](docs/plan/STATUS.md)):

- **RB-1:** the Short Dark Triad is licensed for research use with attribution, not public domain. Permission
  is needed for a public, non-commercial app.
- **RB-2:** the age gate processes the birth month and year of possible minors. Legal review is needed under
  Indonesia's personal-data law (UU PDP, Article 25) and COPPA for US users.
- **RB-3:** the Hat and the four crest animals are a private-use exception (CR-003). They must be replaced or
  cleared, and the reference image must be removed from the repository's history.

## Licenses and notices

- **Code:** MIT License, see [`LICENSE`](LICENSE).
- **Items:** the IPIP items are public domain ([ipip.ori.org](https://ipip.ori.org/)). The Short Dark Triad items
  are used with attribution to Jones & Paulhus (2014), pending RB-1.
- **Fonts:** Cinzel, Cormorant Garamond and Cormorant SC, under the SIL Open Font License 1.1 (see
  [`static/fonts/OFL.txt`](static/fonts/OFL.txt)).
- **htmx:** Zero-Clause BSD (see [`static/js/htmx.LICENSE.txt`](static/js/htmx.LICENSE.txt)).
- **Art:** the Hat and the four crest animals, see RB-3 above.
- **Trademarks:** the house names come from the Harry Potter books. This project is an unofficial fan project, and
  it quotes nothing from the books or films.

## Contributing

Read the project rules in [`CLAUDE.md`](CLAUDE.md) first, then [`CONTRIBUTING.md`](CONTRIBUTING.md) for the
checks and the pull request process. Changes to requirements or scoring go through a change
request in [`docs/plan/STATUS.md`](docs/plan/STATUS.md). Changing the order of items, or adding or removing them,
breaks existing result codes, so it needs a new code version. Item wording is never changed: it is verbatim IPIP.

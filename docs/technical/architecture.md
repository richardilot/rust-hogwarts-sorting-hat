# Architecture

This page describes how the code is organised and how a request flows through it. The requirements and the
design decisions are in [`docs/plan/03-architecture.md`](../plan/03-architecture.md). The HTTP routes are in
[`http-api.md`](http-api.md), and the scoring maths is in [`scoring.md`](scoring.md).

## Principles

- **The pure domain is separate from the web layer.** Everything under `src/domain` is plain Rust: no axum,
  no askama, no I/O. The CI job "Domain purity" fails if either crate is imported there. Scoring can therefore
  be unit-tested, benchmarked and reused without a server.
- **Stateless.** A result code holds every answer, and the quiz carries its progress in hidden form fields.
  The server stores no answers, sets no cookies and has no database.
- **Everything is in the binary.** The data files (`data/*.toml`) are compiled in with `include_str!`, the
  templates are compiled by askama, and the static files are embedded by `rust-embed`. The release binary
  is about 5 MB and needs no files next to it.
- **One complete edition per language.** English, Indonesian and Dutch are loaded at startup as three
  independent editions. The address chooses one.

## Module map

```mermaid
flowchart LR
    subgraph bin["Binaries and tools"]
        main["main.rs"]
        calibrate["bin/calibrate.rs"]
        fixtures["examples/fixtures.rs"]
        bench["benches/scoring.rs"]
    end

    subgraph web["src/web: axum and askama"]
        router["mod.rs router"]
        handlers["handlers: pages, start, quiz, result"]
        edition["edition.rs"]
        templates["templates.rs and templates/"]
        resultpage["result_page.rs"]
        sharecard["share_card.rs"]
        ui["ui.rs"]
        security["security.rs"]
        errors["error.rs and form.rs"]
        assets["assets.rs"]
        svg["svg.rs"]
    end

    subgraph domain["src/domain: pure Rust"]
        model["model.rs"]
        mode["mode.rs"]
        code["code.rs"]
        age["age.rs"]
        scoring["scoring.rs"]
        explain["explain.rs"]
        stats["stats.rs"]
        data["data.rs"]
        content["content.rs"]
        translation["translation.rs"]
        lang["lang.rs"]
    end

    config["config.rs"]
    health["healthcheck.rs"]
    data_files[("data/*.toml")]
    static_files[("static/")]
    template_files[("templates/")]

    main --> config
    main --> health
    main --> edition
    main --> router
    router --> handlers
    handlers --> edition
    handlers --> templates
    handlers --> resultpage
    handlers --> code
    handlers --> age
    router --> security
    router --> errors
    router --> assets
    resultpage --> sharecard
    resultpage --> svg
    resultpage --> scoring
    templates --> ui
    edition --> data
    edition --> ui
    edition --> lang
    data --> model
    data --> content
    data --> translation
    scoring --> explain
    scoring --> stats
    scoring --> model
    code --> mode
    code --> model
    calibrate --> scoring
    fixtures --> scoring
    bench --> code
    bench --> scoring
    data -. include_str .-> data_files
    ui -. include_str .-> data_files
    assets -. rust-embed .-> static_files
    templates -. askama .-> template_files
```

The arrows point from the user of a module to the module it depends on. Dotted lines are compile-time
embedding.

| Area | Files | Responsibility |
|---|---|---|
| Domain | `src/domain/*` | Items, modes, result codes, the age rule, scoring, explanations, and the content and translations loaded from data |
| Web | `src/web/*` | Routes, handlers, HTML templates, security headers, errors, static files, the result card and the radar chart |
| Bootstrap | `src/main.rs`, `src/config.rs`, `src/healthcheck.rs` | Reads `HOST`, `PORT` and `RUST_LOG`, loads the data, binds the port, shuts down cleanly, and answers `--healthcheck` |
| Tools | `src/bin/calibrate.rs`, `examples/fixtures.rs`, `benches/scoring.rs`, `scripts/bench.sh` | Calibrates the house offsets, regenerates the conformance fixtures, benchmarks the scoring, and measures the whole server |

## Startup

```mermaid
sequenceDiagram
    participant M as main
    participant C as Config
    participant E as Editions
    participant D as Domain (per language)
    participant L as TcpListener
    participant S as axum::serve

    M->>C: from_env (HOST, PORT)
    alt --healthcheck
        M->>M: healthcheck::run, then exit
    end
    M->>M: tracing subscriber (RUST_LOG, default info)
    M->>E: Editions::load
    loop English, Indonesian, Dutch
        E->>D: Domain::load_in (validates the data)
        E->>E: Ui::load
    end
    Note over E: bad data stops here, before any port is opened
    M->>L: bind HOST:PORT
    M->>S: serve web::router(editions), graceful shutdown
    Note over S: Ctrl-C or SIGTERM ends the server
```

Bad data stops the program before it binds a port, and the error names the problem. The editions are leaked
into a `'static` reference, so they live as long as the process and every handler can borrow them.

## Request path

Every request passes through the same stack, outermost first:

1. **Tracing.** One span per request, named by the route pattern (`/r/{code}`), never by the real address.
   The real address can hold a birth date in its query string, or every answer in a result code.
2. **Compression.** Brotli or gzip, at the fastest level. zstd is off. See
   [`docs/perf-report.md`](../perf-report.md) for why.
3. **Security headers.** Content-Security-Policy, `nosniff`, referrer policy, permissions policy and
   opener policy, added to every response, including errors and static files.
4. **Body limit.** 4 KB. Larger bodies are refused with 413.
5. **Themed errors.** Any error response becomes a small page in the language of the address.
6. **Same-origin check.** A POST from another site is refused with 403 (see [`http-api.md`](http-api.md)).
7. **Timeout.** 10 seconds for the whole request, after which the client gets 408.
8. **Handler.** The route, then the domain.

## Request sequences

### Answering a quiz question

The quiz works with JavaScript (HTMX swaps only the card) and without it (a plain form post gets a whole page).

```mermaid
sequenceDiagram
    participant B as Browser
    participant R as Router and middleware
    participant Q as quiz::answer
    participant S as QuizState (domain)
    participant T as Card template

    B->>R: POST /quiz/answer (m, a, v)
    R->>R: body limit, same-origin check, timeout
    R->>Q: StrictForm
    Q->>S: parse digits a, push v
    Note over S: after 40 answers, Standard asks the Hat's Question and Extended shows the interlude
    Q->>T: Card::next or Card::interlude
    alt HX-Request: true
        T-->>B: the card only, swapped into #card
    else no HX-Request
        T-->>B: the whole quiz page
    end
```

The last answer is sent as `c` (the Hat's Question). The handler then computes the result code and redirects
to `/r/{code}`, with a 303 for a plain post and an `HX-Redirect` header for HTMX.

### Showing a result

```mermaid
sequenceDiagram
    participant B as Browser
    participant H as result::show
    participant C as code (domain)
    participant S as scoring (domain)
    participant P as ResultPage

    B->>H: GET /r/{code}
    H->>C: decode (rejects anything encode could not make)
    alt invalid code
        H-->>B: 400, themed "bad code" page
    else valid
        H->>S: score (deterministic, no state)
        H->>P: render the result, radar and share card
        P-->>B: 200, Cache-Control: public, max-age=86400
    end
```

Because the code is the result, the same URL always shows the same page. That is why it can be cached.

## Data and state

| What | Where it lives | Notes |
|---|---|---|
| Quiz progress | Hidden fields `m` and `a` in each card | Digits 1–5, one per answer. Rejected if out of range or too long |
| The result | The code in the URL `/r/{code}` | 24 characters in Standard, 35 in Extended. See [`scoring.md`](scoring.md) |
| Items, weights, content | `data/*.toml`, compiled in | Changing them changes the codes, so see the rules in [`CONTRIBUTING.md`](../../CONTRIBUTING.md) |
| Templates | `templates/`, compiled by askama | Escaping is on, so the output is safe by default |
| Static files | `static/`, embedded by rust-embed | Each URL carries a hash of its content, so caching is safe |
| Birth month and year | Read once in `start::submit` | Never stored, logged, echoed or passed on (FR-27) |

## Languages

The address chooses the language. English keeps its addresses without a prefix. Indonesian uses `/id` and
Dutch uses `/nl`. `edition::prefix` and `edition::localised` build addresses, and `Editions::for_path` reads the
first part of the path. Because nothing is stored per visitor, a shared link always shows the same language.
The data for each language is in `data/<code>/`, and the English files are the source of the numbers. A
translation changes only text, never keying or weights.

## Errors

Every failure is an `AppError`: bad request (400), bad result code (400), cross-site POST (403), not found (404),
method not allowed (405), body too large (413), timeout (408) or internal (500). The `error::render` middleware
turns each one into a themed page in the language of the address. Request code uses no `unwrap` or `expect`. The
ones in the source are in test modules (CLAUDE.md).

## Tests and checks

| Where | What it covers |
|---|---|
| Unit tests in `src/domain/*` | Scoring, keying, codes, the age rule, shadow intensity, and the golden vectors |
| `tests/http.rs` | Every route, status code and header, with an in-process server |
| `tests/languages.rs` | Every page in every language, and the switcher |
| `tests/privacy.rs` | Tracing output never contains a birth month or a run of answers |
| `examples/fixtures.rs` | Writes `conformance/fixtures`; a test fails if the files are out of date |
| `conformance/run.py` | Checks any running server, in any language, against the same fixtures |
| CI (`.github/workflows/ci.yml`) | fmt, clippy with warnings as errors, tests, release build, conformance on the binary and on the container |

For the commands, see the quickstart in the [`README`](../../README.md).

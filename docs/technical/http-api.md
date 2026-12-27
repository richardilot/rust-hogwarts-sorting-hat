# HTTP API

Every route in the app, with its parameters, responses and headers. The app is server-rendered HTML, so the
"API" is the set of pages and forms. There is no JSON. The same contract is checked against any server by
[`conformance/run.py`](../../conformance/README.md), in any language.

Examples use `http://127.0.0.1:3000`, the default address.

## Conventions

**Languages.** Every page exists in three languages, and the address chooses the language:

| Language | Prefix | Example |
|---|---|---|
| English | none | `/start`, `/r/{code}` |
| Indonesian | `/id` | `/id/start`, `/id/r/{code}` |
| Dutch | `/nl` | `/nl/start`, `/nl/r/{code}` |

The landing page is `/`, `/id` or `/nl`, and each also answers with a trailing slash. An address that matches no
language, such as `/idea`, gets its error page in English. Result codes are the same in every language.

**No state.** The app sets no cookies (`Set-Cookie` is never sent). All progress travels in form fields and in
the result code.

**Forms** are `application/x-www-form-urlencoded`. A body larger than 4 KB is refused with 413.

**HTMX.** The quiz pages use HTMX. A request with the header `HX-Request: true` gets the card only, and a plain
request gets the whole page. Every quiz form also works without JavaScript.

**Headers on every response** (from `src/web/security.rs`):

| Header | Value |
|---|---|
| `Content-Security-Policy` | `default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'` |
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `same-origin` |
| `Permissions-Policy` | `camera=(), microphone=(), geolocation=()` |
| `Cross-Origin-Opener-Policy` | `same-origin` |

Responses are compressed with brotli or gzip, depending on `Accept-Encoding`. zstd is not offered.

**Same-origin POSTs.** A POST is refused with 403 when another site caused it. It is allowed when
`Sec-Fetch-Site` is `same-origin` or `none`, or when the header is absent. If `Origin` is present, its host
must match the `Host` header. An `Origin` of `null` is allowed only when `Sec-Fetch-Site` vouches for it.

**Timeouts.** A request that takes longer than 10 seconds gets 408.

## Routes

The routes marked "all languages" exist at the English address and at `/id` and `/nl`.

### Landing and information

| Method | Path | Response | Notes |
|---|---|---|---|
| GET | `/` (all languages) | 200, HTML | The landing page, with the disclaimer and a link to the age gate |
| GET | `/about` (all languages) | 200, HTML | A one-minute summary, then the science, the limitations and the references |
| GET | `/healthz` | 200, `ok` | Liveness. Used by `--healthcheck`, the container and CI |

### The age gate and the version choice

The birth month and year exist only inside the request that carries them. They are never stored, logged, echoed
or passed on (FR-27). Only the resulting mode travels further.

| Method | Path | Form fields | Response |
|---|---|---|---|
| GET | `/start` (all languages) | none | 200, the age gate |
| POST | `/start` (all languages) | `bm`: birth month, 1 or 2 digits, 1–12. `by`: birth year, exactly 4 digits | See below |
| POST | `/start/version` (all languages) | `v`: `s` (Standard) or `x` (Extended) | 200, the first question in that mode, or 400 |

`POST /start` answers in one of three ways:

- **Adult (18 or older on the server's current UTC date):** 200, the version choice, with `v=s` and `v=x`
  buttons.
- **Under 18, or 18 in the current birth month:** 200, the first Standard question. There is no message, so
  nothing hints at another answer.
- **Invalid month or year, a year older than 120 years, or a date in the future:** 400, the age gate again.

The adult check uses the birth month and year together, so a person whose 18th birthday falls in the current
month counts as not yet 18.

`GET /quiz` (all languages) has no page of its own. It redirects with 303 to `/start` in the same language.

### The quiz

Each card carries two hidden fields, `m` and `a`. `m` is the mode, `s` or `x`. `a` is every answer so far, as
digits 1–5, in order. Each answer is one digit, so a Standard quiz has at most 40 digits and an Extended quiz
at most 67.

| Method | Path | Form fields | Response |
|---|---|---|---|
| POST | `/quiz/answer` | `m`, `a`, and either `v` (answer 1–5) or `c` (the Hat's Question, 0–4) | See below |
| POST | `/quiz/back` | `m`, `a` | 200, the previous question with its answer selected. 400 if there are no answers |
| POST | `/quiz/language` | `m`, `a`. The address names the language | 200, the whole quiz page in that language |

`POST /quiz/answer` does one of four things:

- **`v` given:** adds the answer and returns the next card. After the 40th answer, an Extended quiz returns the
  interlude card, and a Standard quiz returns the Hat's Question.
- **`c` given, with all items answered:** computes the result code and redirects to `/r/{code}`. A plain post
  gets 303 with `Location`. An HTMX request gets 200 with the `HX-Redirect` header.
- **Neither `v` nor `c`, on the interlude:** the Continue button. Returns the next card.
- **Anything else, including `c` before the last item:** 400.

`c` is the Hat's Question: `0` lets the Hat decide, and `1` to `4` name the houses in the order Gryffindor,
Hufflepuff, Ravenclaw, Slytherin. A `c` that is not 0–4 is rejected.

The steps are fixed. A Standard walk has 41 posts (40 answers, then the Hat's Question). An Extended walk has
68 (40 answers, the interlude, 27 more answers, then the Hat's Question). The Extended result code is 35
characters, and the Standard one is 24.

### The result

| Method | Path | Response |
|---|---|---|
| GET | `/r/{code}` (all languages) | 200, the result page. `Cache-Control: public, max-age=86400`. 400 for a code that `encode` could not have made |

The code is 24 characters (Standard, version 1) or 35 characters (Extended, version 2), in URL-safe base64. The
result is computed from the code alone, so the same code always shows the same page. The full layout of a code
is in [`scoring.md`](scoring.md).

### Static files

| Method | Path | Response |
|---|---|---|
| GET | `/static/{path}` | 200 with the file, or 404 |

Every file is served at a URL that carries a hash of its content, for example `/static/css/app.css?v=<hash>`.
When the `v` parameter matches the current hash, the response has `Cache-Control: public, max-age=31536000,
immutable`. Otherwise it has `public, no-cache`. Each response has an `ETag`, and a matching `If-None-Match` gets
304.

## Errors

Every error is a themed HTML page in the language of the address, with the status code below.

| Status | When |
|---|---|
| 400 | A malformed form, an invalid quiz state, an invalid result code, a `c` before the last item, or a bad age |
| 403 | A POST from another site |
| 404 | An unknown address, or an unknown static file |
| 405 | A wrong method, such as `GET /quiz/answer` |
| 408 | The request took longer than 10 seconds |
| 413 | A body larger than 4 KB |
| 500 | An internal error. This is our fault, and the page says so |

## Quick check with curl

```bash
curl -i http://127.0.0.1:3000/healthz                         # 200, "ok"
curl -i http://127.0.0.1:3000/quiz                            # 303 to /start
curl -i -X POST http://127.0.0.1:3000/quiz/answer \
     -d 'm=s&a=&v=3'                                          # 200, the second question
curl -i http://127.0.0.1:3000/r/not-a-code                    # 400
```

The fourth check needs a real code. `conformance/fixtures/results.json` holds 50 of them, with their expected
results.

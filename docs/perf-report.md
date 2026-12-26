# Performance report

> **Trial run.** These figures show that the script works and that every limit is within reach. The ones that count for
> NFR-P1 to P9 come from checkpoint 3.6, on an otherwise idle Mac.

| Setting | Value |
|---|---|
| Date | 2026-12-26 22:54, full run |
| Commit | 87b9ce9 |
| Machine | Apple M5 Pro, 15 cores, Darwin arm64 macOS 27.3.1 |
| Power | AC Power |
| Load average before the load tests | 13.29 16.83 10.66 |
| Tools | rustc 1.100.1, oha 1.17.0, hyperfine 2.0.0 |
| Load | 100 connections with keep-alive, 5 s warm-up, then 3 × 30 s; medians of the runs |

| Requirement | Measured | Limit | Result |
|---|---|---|---|
| NFR-P1 decode, score and explain, median | 314 ns Standard, 380 ns Extended | 5000 ns | pass |
| NFR-P2 `GET /r/{code}`, throughput | 69834 req/s | ≥ 20000 req/s | pass |
| NFR-P2 `GET /r/{code}`, p99 | 2.97 ms | 5 ms | pass |
| NFR-P3 `POST /quiz/answer`, p99 | 1.12 ms | 3 ms | pass |
| NFR-P4 binary with all assets | 5.4 MB | 15 MB | pass |
| NFR-P5 memory, idle | 6.1 MiB | 25 MB | pass |
| NFR-P5 memory, highest under the NFR-P2 load | 29.3 MiB | 60 MB | pass |
| NFR-P6 cold start to first response, median | 8.6 ms | 50 ms | pass |
| NFR-P9 calibrator, 1M samples, median | 110 ms | 1000 ms | pass |

| Load test | Requests/s | p50 | p95 | p99 | Body |
|---|---|---|---|---|---|
| `result` | 69834 | 1.39 ms | 2.32 ms | 2.97 ms | 10.7 KB |
| `extended-result` | 55278 | 1.72 ms | 3.00 ms | 3.97 ms | 12.4 KB |
| `answer` | 119690 | 0.83 ms | 0.97 ms | 1.12 ms | 0.9 KB |
| `landing` | 88840 | 1.08 ms | 1.84 ms | 2.43 ms | 5.4 KB |

The Mac was still busy from an earlier benchmark, as the load average shows. The run before it gave 79,000 to 86,000
requests per second for `result`.

`result` is a Standard result page, `extended-result` an Extended one, `answer` the HTMX answer to one question, and
`landing` the first page.

## Method

Run it with `just perf`. It takes about 7 minutes and writes `bench-out/report.md`, with the raw output beside it.

- **What runs:** the release build with its default settings, so it logs every request (to `/dev/null`) and compresses
  every page. The load generator sends the `Accept-Encoding` header of a real browser, and gets brotli.
- **Where:** server and load generator share one machine and talk over localhost. There is no network in these figures, and
  the two compete for the processor.
- **Scoring (P1):** `criterion`, decoding a code, scoring it and choosing the explanations. Median.
- **Load (P2, P3):** `oha` with 100 keep-alive connections. A 5 s warm-up, then three runs of 30 s. Each figure is the
  median of the three runs. The script stops if any answer is not a 200.
- **Memory (P5):** resident memory from `ps`, one second after the start, and twice a second during the P2 load. The limits
  are in MB and the figures in MiB; the script converts.
- **Cold start (P6):** `hyperfine`, 30 runs, from starting the process until `/healthz` has answered. This includes starting the
  small program that asks, so the real figure is a little lower.
- **Calibrator (P9):** `hyperfine`, 10 runs of one million simulated visitors, Standard mode.
- **By hand (P7, P8):** page weight and Lighthouse, in a browser.

## Compression

Compressing the page is most of the work of a request: without it, the server answers about 90,000 requests per second.
The library's default level did not fit the memory limit comfortably, so the app uses the fastest brotli level. Runs of
8 s on a Standard result page:

| Setting | Requests/s | p99 | Memory after the run | Page |
|---|---|---|---|---|
| Brotli, default level | 46,000 | 4.2 ms | 57 MiB | 8.5 KB |
| zstd, fastest | 107,000 | 1.8 ms | 56 MiB | 9.7 KB |
| gzip, fastest | 79,000 | 2.4 ms | 29 MiB | 11.5 KB |
| **Brotli, fastest (used)** | **83,000** | **2.3 ms** | **29 MiB** | **10.7 KB** |

zstd is the quickest, but its memory is right at the limit of 60 MB (57 MiB), and browsers would choose it if it were
offered. The faster level adds about 7 KB to a first visit of at most 1000 KB.

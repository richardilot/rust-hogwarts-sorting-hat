# Deploying

## Before anything is public

Do not put the app on the public internet until the release blockers are cleared. They are in
[`docs/plan/STATUS.md`](plan/STATUS.md) and summarised in the [README](../README.md#release-blockers):

- **RB-1:** permission for the Short Dark Triad, which is licensed for research use with attribution.
- **RB-2:** a legal review of the age gate and the privacy notice, under Indonesia's UU PDP (Article 25) and COPPA.
- **RB-3:** the Hat and the four crest animals must be replaced or cleared, and the reference image
  (`docs/mockup/art-source/crest-reference.png`) removed from the repository, including its history.

A private test deployment, such as a local network or a staging address that no one else can reach, does not
need these.

## What the app needs

- It is stateless. It needs no database, no volume, no files next to the binary and no cookie store.
- It listens on one TCP port and speaks plain HTTP. Put TLS in front of it, with a reverse proxy or a load balancer.
- It is one binary of about 5 MB, or the container image built from the `Dockerfile`.

## Settings

All settings come from environment variables. There is no configuration file.

| Variable | Default | Meaning |
|---|---|---|
| `HOST` | `127.0.0.1` | The address to listen on. The container image sets `0.0.0.0` |
| `PORT` | `3000` | The port. Anything other than a number from 0 to 65535 stops the program with a message |
| `RUST_LOG` | `info` | Log filter, in the `tracing` syntax, for example `warn` or `rust_sorting_hat=debug` |

The log holds one line per request. The span records the method and the route pattern (such as `/r/{code}`), not
the full address, so a birth date in a query string or a result code in a path never reaches the log (FR-27,
NFR-S1).

## Run it with Docker

```bash
docker build -t rust-sorting-hat .
docker run -d --name hat -p 127.0.0.1:3000:3000 rust-sorting-hat
curl -i http://127.0.0.1:3000/healthz            # 200, ok
docker exec hat /rust_sorting_hat --healthcheck  # exit 0 when healthy
```

The image has two stages. The first builds the release binary with `rust:1-bookworm`. The second is
`gcr.io/distroless/cc-debian12:nonroot`, which has no shell and no package manager. The process runs as user
65532. Its `HEALTHCHECK` runs `--healthcheck` every 30 seconds, so the binary checks itself.

Publish the port only on the address you mean. `-p 127.0.0.1:3000:3000` keeps it on the host, and a proxy on the
same host can reach it there.

To push to a private registry:

```bash
docker tag rust-sorting-hat registry.example.com/rust-sorting-hat:1.0.0
docker push registry.example.com/rust-sorting-hat:1.0.0
```

## Run it without Docker

```bash
cargo build --release --locked --bin rust_sorting_hat
HOST=127.0.0.1 PORT=3000 ./target/release/rust_sorting_hat
```

If the program cannot load its embedded data at start-up, it stops with an error before it binds the port.

## Put it behind a reverse proxy

The reverse proxy must:

- **Terminate TLS.** The app does not handle certificates.
- **Forward the `Host` header unchanged.** The same-origin check compares the host in `Origin` with the `Host`
  header. If the proxy rewrites `Host` to the upstream address, every form post is refused with 403.
- **Cut off slow clients.** The app stops a request that takes longer than 10 seconds and answers 408. It counts from
  the moment the request headers arrive, so a client that never finishes its headers is not cut off by the app. The
  proxy must time those out (`axum::serve` has no such setting; see decision 3.1 in `docs/plan/PROGRESS.md`).

An nginx example:

```nginx
server {
    listen 443 ssl;
    server_name hat.example.org;
    # ssl_certificate and ssl_certificate_key go here

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_set_header Host $host;
    }
}
```

The app sends no `Strict-Transport-Security` header. If you serve it over HTTPS, add that header at the proxy.
The app already sends the other security headers on every response, and it sends no cookies.

## Health checks and monitoring

- `GET /healthz` returns `200` with the body `ok`. Use it for load balancer checks.
- `--healthcheck` asks a running server whether it is well, with a 3-second timeout. The container uses it.

## Capacity

The measurements in [`perf-report.md`](perf-report.md) were taken on one Apple M5 Pro, with the server and the load
generator on the same machine over localhost:

| Measure | Measured |
|---|---|
| Memory when idle | 6.0 MiB |
| Highest memory under the result-page load | 29.4 MiB |
| `GET /r/{code}` throughput, with 100 connections | 75,704 requests per second |
| Cold start to first response (median) | 11.2 ms |

A real deployment will have a network between the client and the server, and a proxy. Measure it again there
before you rely on these figures.

## Upgrades and rollbacks

The app keeps no state, so there is nothing to migrate. A rolling restart is safe. Result links keep working
across upgrades as long as their code version is still supported. A change that breaks old codes needs a new
version, as explained in [`technical/scoring.md`](technical/scoring.md#10-the-result-code). Check the
[`CHANGELOG.md`](../CHANGELOG.md) before you upgrade.

## Checklist

- [ ] RB-1, RB-2 and RB-3 are cleared, and the owner has approved the public release.
- [ ] TLS is in place at the proxy, and the `Host` header is forwarded.
- [ ] `HOST` and `PORT` are set as intended, and the port is not published more widely than needed.
- [ ] `/healthz` answers `200`, and `--healthcheck` exits with 0.
- [ ] The conformance suite passes against the deployed address: `just conformance URL=https://hat.example.org`.
- [ ] A quiz from the age gate to the reveal works on a phone, over the deployed address.

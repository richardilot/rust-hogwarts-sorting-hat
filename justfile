# List the available commands
default:
    @just --list

# Run the app at http://127.0.0.1:3000
run:
    cargo run --release

# Run a debug build. Restart it to pick up changed static files
dev:
    RUST_LOG=${RUST_LOG:-debug} cargo run

test:
    cargo test

lint:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings

# Benchmark only the scoring
bench:
    cargo bench

# Measure everything in NFR-P1 to P6 and P9 (about 7 minutes; `--quick` for a trial of 1 minute)
perf *ARGS:
    scripts/bench.sh {{ARGS}}

# Regenerate the house offsets, e.g. `just calibrate --mode extended`
calibrate *ARGS:
    cargo run --release --bin calibrate -- {{ARGS}}

# Rewrite `conformance/fixtures` after a change to the data, the scoring or the codes
fixtures:
    cargo run --example fixtures

# Test any running server against the contract, e.g. `just conformance URL=http://127.0.0.1:3000`
conformance URL="http://127.0.0.1:3000":
    python3 conformance/run.py {{trim_start_match(URL, "URL=")}}

# Build the container image. Run it with `docker run --rm -p 3000:3000 rust-sorting-hat`
docker:
    docker build -t rust-sorting-hat .

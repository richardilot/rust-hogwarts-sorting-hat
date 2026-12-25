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

bench:
    cargo bench

# Regenerate the house offsets, e.g. `just calibrate --mode extended`
calibrate *ARGS:
    cargo run --release --bin calibrate -- {{ARGS}}

# Build the container image. Run it with `docker run --rm -p 3000:3000 rust-sorting-hat`
docker:
    docker build -t rust-sorting-hat .

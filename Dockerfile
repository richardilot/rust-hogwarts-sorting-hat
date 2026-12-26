# syntax=docker/dockerfile:1

FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock askama.toml ./
# Cargo.toml names the benchmark and the example, so Cargo wants to see them.
COPY benches benches
COPY examples examples
COPY data data
COPY static static
COPY templates templates
COPY src src
# The cache mounts keep crates and build output between builds, so the binary is copied out of them.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked --bin rust_sorting_hat \
    && cp target/release/rust_sorting_hat /rust_sorting_hat

# No shell and no package manager. Runs as user 65532.
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /rust_sorting_hat /rust_sorting_hat
ENV HOST=0.0.0.0 PORT=3000
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --start-interval=1s \
    CMD ["/rust_sorting_hat", "--healthcheck"]
ENTRYPOINT ["/rust_sorting_hat"]

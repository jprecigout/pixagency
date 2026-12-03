# syntax=docker/dockerfile:1

# --- Build stage: compiles the release binary (assets are embedded in it). ---
# Pinned toolchain for reproducible builds (bump together with CI).
FROM rust:1.97-slim-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock rustfmt.toml ./
COPY crates ./crates
# Cache mounts keep the registry and target dir between builds.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked --bin pixagency \
    && cp target/release/pixagency /usr/local/bin/pixagency

# --- Runtime stage: minimal image, non-root user, single binary. ---
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /usr/local/bin/pixagency /usr/local/bin/pixagency
ENV PIXAGENCY_ADDR=0.0.0.0:8080 \
    RUST_LOG=info
EXPOSE 8080
USER nonroot
ENTRYPOINT ["/usr/local/bin/pixagency"]

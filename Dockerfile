# freya-operator Harbor image (library/freya-operator).
# Build: docker build -t freya-operator:local .
#
# Distroless nonroot (UID 65532) — matches monorepo operator stage.
# cargo-chef: cook workspace deps when Cargo.lock unchanged.
# Stay on rust:1.88 — do not COPY rust-toolchain.toml (stable+components)
# into planner/builder or rustup re-downloads on every crates change.
# Do NOT add a `# syntax=docker/dockerfile:…` line (GitLab rootless buildkit).

FROM rust:1.88-bookworm AS chef
WORKDIR /src
RUN cargo install cargo-chef --locked --version 0.1.72

FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /src/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release -p freya-operator

FROM gcr.io/distroless/cc-debian12:nonroot AS operator
COPY --from=builder /src/target/release/freya-operator /usr/local/bin/freya-operator
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/freya-operator"]

# freya-operator Harbor image (library/freya-operator).
# Build: docker build -t freya-operator:local .
#
# Distroless nonroot (UID 65532) — matches monorepo operator stage.
# Do NOT add a `# syntax=docker/dockerfile:…` line (GitLab rootless buildkit).

FROM rust:1.88-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
RUN cargo build --release -p freya-operator

FROM gcr.io/distroless/cc-debian12:nonroot AS operator
COPY --from=builder /src/target/release/freya-operator /usr/local/bin/freya-operator
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/freya-operator"]

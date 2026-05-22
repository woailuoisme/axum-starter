# syntax=docker/dockerfile:1

ARG RUST_VERSION=1.95
ARG APP_NAME=laxum

# ── Build stage ───────────────────────────────────────────────────────────────
FROM rust:${RUST_VERSION}-slim-trixie AS build
ARG APP_NAME
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    libpq-dev libsqlite3-dev pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

RUN --mount=type=bind,source=app,target=app \
    --mount=type=bind,source=Cargo.toml,target=Cargo.toml \
    --mount=type=bind,source=Cargo.lock,target=Cargo.lock \
    --mount=type=bind,source=databases/migrations,target=databases/migrations \
    --mount=type=cache,target=/app/target/ \
    --mount=type=cache,target=/usr/local/cargo/registry/ <<EOF
set -e
cargo build --locked --release
cp -r ./databases/migrations /bin/migrations
cp ./target/release/$APP_NAME /bin/server
EOF

# ── Runtime stage ─────────────────────────────────────────────────────────────
FROM debian:trixie-slim AS final

ARG UID=10001
RUN apt-get update && apt-get install -y --no-install-recommends \
    libpq-dev libsqlite3-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --shell /sbin/nologin --no-create-home --uid "${UID}" appuser \
    && mkdir /app && chown appuser:appuser /app

WORKDIR /app

# Copy binary and migrations
COPY --from=build /bin/server /bin/server
COPY --from=build /bin/migrations /app/databases/migrations

# Copy runtime config files (needed by the app at startup)
COPY app/configs /app/app/configs

USER appuser

EXPOSE 8000

CMD ["/bin/server"]

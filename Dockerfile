# syntax=docker/dockerfile:1

ARG RUST_VERSION=1.95
ARG APP_NAME=axum-diesel-starter
FROM rust:${RUST_VERSION}-slim-trixie AS build
ARG APP_NAME
WORKDIR /app

RUN apt update && apt install -y libpq-dev libsqlite3-dev pkg-config libssl-dev

# Build the application
RUN --mount=type=bind,source=src,target=src \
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

FROM debian:trixie-slim AS final

ARG UID=10001
RUN apt update && apt install -y libpq-dev libsqlite3-dev && \
    useradd --shell /sbin/nologin --no-create-home --uid "${UID}" appuser && \
    mkdir /app && chown appuser:appuser /app

WORKDIR /app

USER appuser

COPY --from=build /bin/server /bin/

EXPOSE 3000

CMD ["/bin/server"]

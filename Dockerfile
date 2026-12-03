# syntax=docker/dockerfile:1

# ----------------------------------------------------------------------------
# 1. Frontend: build the Vite assets into public/build
# ----------------------------------------------------------------------------
FROM node:24-slim AS frontend
WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

# ----------------------------------------------------------------------------
# 2. Backend: compile the release binary
# ----------------------------------------------------------------------------
FROM rust:1-slim-trixie AS backend
WORKDIR /app

# Keep build artifacts in target/ (not the shared build dir from .cargo/config.toml),
# so the cache mounts below can reuse them between builds.
ENV CARGO_BUILD_BUILD_DIR=/app/target

COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/huis-app /usr/local/bin/huis-app

# ----------------------------------------------------------------------------
# 3. Runtime: just the binary and the files it reads at runtime
# ----------------------------------------------------------------------------
FROM debian:trixie-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home /app app

WORKDIR /app

COPY --from=backend /usr/local/bin/huis-app ./huis-app
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
RUN mkdir -p storage/app storage/logs && chown -R app:app storage

USER app

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

EXPOSE 8000

# No arguments: serve the app. Other commands work too, e.g. `docker run <image> migrate --force`.
ENTRYPOINT ["/app/huis-app"]

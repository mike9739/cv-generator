# syntax=docker/dockerfile:1

# ---------- Build stage ----------
FROM rust:1.100-slim-bookworm AS builder

# Node.js for the frontend build
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl gnupg \
    && curl -fsSL https://deb.nodesource.com/setup_22.x | bash - \
    && apt-get install -y --no-install-recommends nodejs \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Compile the Rust app (dependencies cached separately from app source)
COPY Cargo.toml Cargo.lock build.rs ./
COPY database ./database
COPY src ./src
RUN cargo build --release

# Build the frontend assets
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY public ./public
COPY vite.config.ts tsconfig.json ./
RUN npm run build

# ---------- Runtime stage ----------
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/cv-generator ./cv-generator
COPY --from=builder /app/public ./public
COPY --from=builder /app/resources/views ./resources/views
RUN mkdir -p storage/app storage/framework/sessions storage/framework/cache storage/framework/views storage/logs

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0

EXPOSE 8000

CMD ["sh", "-c", "./cv-generator migrate --force && SERVER_PORT=${PORT:-8000} exec ./cv-generator"]

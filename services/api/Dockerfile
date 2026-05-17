# syntax=docker/dockerfile:1.7
FROM rust:1.82-slim-bookworm AS build
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
        pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*

# Cache deps separately from source
COPY Cargo.toml Cargo.lock* ./
RUN mkdir -p src && echo 'fn main(){}' > src/main.rs && \
    cargo build --release && rm -rf src target/release/halve-api*

COPY . .
ENV SQLX_OFFLINE=true
RUN cargo build --release --bin halve-api

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/target/release/halve-api /usr/local/bin/halve-api
ENV BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
CMD ["halve-api"]

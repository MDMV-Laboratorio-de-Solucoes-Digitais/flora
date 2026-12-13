FROM rust:1.98.1-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release -p flora-api && cp /app/target/release/flora-api /app/flora-api-bin

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/flora-api-bin /usr/local/bin/flora-api
EXPOSE 3000
CMD ["/usr/local/bin/flora-api"]

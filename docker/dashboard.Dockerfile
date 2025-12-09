# Unykorn Proof-of-Work Dashboard
FROM rust:1.75-slim as builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY proof-of-work-dashboard ./proof-of-work-dashboard

RUN cargo build --release --bin pow-dashboard

# Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/pow-dashboard /usr/local/bin/

EXPOSE 3003

HEALTHCHECK --interval=15s --timeout=5s --retries=3 \
    CMD curl -f http://localhost:3003/api/state || exit 1

CMD ["pow-dashboard"]

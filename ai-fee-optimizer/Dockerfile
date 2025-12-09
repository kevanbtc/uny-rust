FROM rust:1.75 as builder

WORKDIR /build

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY common ./common
COPY ai-fee-optimizer ./ai-fee-optimizer

# Build the optimizer
RUN cargo build --release -p ai-fee-optimizer

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /build/target/release/ai-fee-optimizer /app/ai-fee-optimizer

# Create data directory
RUN mkdir -p /data

EXPOSE 8788

CMD ["/app/ai-fee-optimizer"]

FROM rust:1.75 as builder

WORKDIR /build

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY common ./common
COPY ai-orchestrator ./ai-orchestrator

# Build release binary
RUN cargo build --release -p ai-orchestrator

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary
COPY --from=builder /build/target/release/ai-orchestrator /app/ai-orchestrator

# Expose port
EXPOSE 8790

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8790/health || exit 1

CMD ["/app/ai-orchestrator"]

# Multi-stage build for Unykorn L1 Node
FROM rust:1.75-bullseye as builder

WORKDIR /build

# Copy workspace manifests
COPY Cargo.toml Cargo.lock ./

# Copy all workspace members
COPY common ./common
COPY ledger ./ledger
COPY state ./state
COPY vm ./vm
COPY consensus ./consensus
COPY genesis ./genesis
COPY rpc ./rpc
COPY policy ./policy
COPY automation ./automation
COPY node ./node
COPY ai-policy-server ./ai-policy-server
COPY ai-fee-optimizer ./ai-fee-optimizer
COPY system-modules ./system-modules

# Build release binary
RUN cargo build --release --bin node

# Runtime stage
FROM debian:bullseye-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl1.1 \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -m -u 1000 unykorn

WORKDIR /app

# Copy binary from builder
COPY --from=builder /build/target/release/node /app/node

# Change ownership
RUN chown -R unykorn:unykorn /app

USER unykorn

# Expose RPC port
EXPOSE 3030

# Run node
CMD ["/app/node"]

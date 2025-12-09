# Unykorn Validator Node
FROM rust:1.75-slim as builder

WORKDIR /app

# Install system dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY common ./common
COPY ledger ./ledger
COPY state ./state
COPY vm ./vm
COPY consensus ./consensus
COPY genesis ./genesis
COPY rpc ./rpc
COPY policy ./policy
COPY node ./node
COPY contracts ./contracts
COPY system-modules ./system-modules
COPY pallets ./pallets

# Build release binary
RUN cargo build --release --bin node

# Runtime image
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libpq5 \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/node /usr/local/bin/unykorn-node

# Copy genesis and config files
COPY genesis /app/genesis
COPY init /app/init

# Create data directory
RUN mkdir -p /app/data

# Expose RPC and P2P ports
EXPOSE 9000 9001

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=60s --retries=3 \
    CMD curl -f http://localhost:9000/health || exit 1

# Run validator
ENTRYPOINT ["unykorn-node"]
CMD ["--validator", "--rpc-host", "0.0.0.0", "--p2p-host", "0.0.0.0"]

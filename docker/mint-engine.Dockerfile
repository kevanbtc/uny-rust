# Unykorn Autonomous Mint Engine
FROM rust:1.75-slim as builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY system-modules/autonomous-minter ./system-modules/autonomous-minter
COPY contracts/uss ./contracts/uss
COPY common ./common

# Build autonomous minter
RUN cargo build --release -p autonomous-minter

# Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libpq5 \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/libautonomous_minter.so /usr/local/lib/
COPY genesis/ssi_genesis.json /app/genesis/
COPY ipfs/ssi /app/ipfs/ssi

# Create mint engine runner script
RUN echo '#!/bin/bash\n\
set -e\n\
echo "🚀 Starting Autonomous SSI-USD Mint Engine..."\n\
echo "Oracle Endpoint: $ORACLE_ENDPOINT"\n\
echo "Validator RPC: $VALIDATOR_RPC"\n\
echo "IPFS API: $IPFS_API"\n\
echo "Min Collateral Ratio: $MIN_COLLATERAL_RATIO"\n\
exec /app/mint-engine-runner' > /app/entrypoint.sh && chmod +x /app/entrypoint.sh

EXPOSE 8080

HEALTHCHECK --interval=20s --timeout=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

ENTRYPOINT ["/app/entrypoint.sh"]

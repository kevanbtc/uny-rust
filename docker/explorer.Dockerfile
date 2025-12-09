# Unykorn Block Explorer
FROM rust:1.75-slim as builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY common ./common
COPY ledger ./ledger
COPY state ./state

# Placeholder explorer binary
RUN mkdir -p explorer/src && \
    echo 'fn main() { println!("Explorer placeholder"); }' > explorer/src/main.rs && \
    echo '[package]\nname = "explorer"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\ntokio = { version = "1", features = ["full"] }\nwarp = "0.3"\nserde = { version = "1", features = ["derive"] }\nserde_json = "1"' > explorer/Cargo.toml

RUN cargo build --release -p explorer

# Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/explorer /usr/local/bin/
COPY explorer-ui /app/ui

EXPOSE 8000

CMD ["explorer"]

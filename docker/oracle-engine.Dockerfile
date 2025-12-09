# Unykorn Oracle Engine
FROM rust:1.75-slim as builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY common ./common

# Create oracle engine binary
RUN mkdir -p oracle-engine/src && \
    echo 'fn main() { println!("Oracle engine placeholder"); }' > oracle-engine/src/main.rs && \
    echo '[package]\nname = "oracle-engine"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\ntokio = { version = "1", features = ["full"] }\nreqwest = { version = "0.11", features = ["json"] }\nserde = { version = "1", features = ["derive"] }\nserde_json = "1"' > oracle-engine/Cargo.toml

RUN cargo build --release -p oracle-engine

# Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/oracle-engine /usr/local/bin/

EXPOSE 8080

CMD ["oracle-engine"]

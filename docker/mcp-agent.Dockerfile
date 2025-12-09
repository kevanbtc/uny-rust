# Unykorn MCP AI Audit Agent
FROM rust:1.75-slim as builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    python3 \
    python3-pip \
    && rm -rf /var/lib/apt/lists/*

# Install Python MCP SDK
RUN pip3 install --break-system-packages \
    mcp \
    anthropic \
    requests \
    psycopg2-binary

COPY Cargo.toml Cargo.lock ./
COPY common ./common

# Create MCP agent runner
RUN mkdir -p mcp-agent/src && \
    echo 'fn main() { println!("MCP agent placeholder"); }' > mcp-agent/src/main.rs && \
    echo '[package]\nname = "mcp-agent"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\ntokio = { version = "1", features = ["full"] }\nreqwest = { version = "0.11", features = ["json"] }\nserde = { version = "1", features = ["derive"] }\nserde_json = "1"' > mcp-agent/Cargo.toml

RUN cargo build --release -p mcp-agent

# Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    libpq5 \
    python3 \
    python3-pip \
    && rm -rf /var/lib/apt/lists/*

RUN pip3 install --break-system-packages \
    mcp \
    anthropic \
    requests \
    psycopg2-binary

WORKDIR /app

COPY --from=builder /app/target/release/mcp-agent /usr/local/bin/
COPY mcp-agents /app/agents

# Create logs directory
RUN mkdir -p /app/logs

# Set Python path
ENV PYTHONPATH=/app/agents

WORKDIR /app/agents

CMD ["python3", "agent_router.py"]

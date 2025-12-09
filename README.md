# Unykorn L1 – Automated AI Blockchain

This workspace contains a minimal yet fully runnable sovereign L1 chain (chain id 8810) that layers in an AI-assisted policy engine and automation tasks. It is intentionally lightweight so that it can be compiled, tested, and demonstrated locally without external dependencies.

## Workspace Layout

- `common` – shared primitives (blocks, transactions, policy decisions).
- `ledger` – append-only ledger storage.
- `state` – high-level chain state, agent registry, vault snapshots.
- `vm` – declarative execution pipeline that applies transactions to state.
- `consensus` – single-node consensus placeholder with hooks for block proposals.
- `genesis` – genesis block builder with deterministic seed data.
- `rpc` – simple query surface used by the node for receipts.
- `system-modules/*` – domain-specific modules (treasury, identity, vaults, rwa, governance).
- `policy` – deterministic policy engine + optional AI advisory backend trait.
- `automation` – async controllers that watch telemetry and feed hints into the policy engine.
- `node` – Tokio binary that wires everything together and emits telemetry.
- `tests` – smoke / integration tests.

## Quick Start

```powershell
# From the workspace root (this directory)
cargo build
cargo test
cargo run -p node
```

The node prints the current block height along with the latest policy decisions produced by the automation subsystem. By default, the policy engine is fully deterministic; enabling the `ai-policy` feature allows integration with experimental AI backends (mocked in this workspace).

## Build Receipts

| Command | Status | Notes |
| --- | --- | --- |
| `cargo build` | ✅ | Compiles all workspace crates including automation + policy |
| `cargo test` | ✅ | Runs crate unit tests plus `tests/smoke.rs` |
| `cargo run -p node` | ✅ | Boots the node, executes a demo block, and prints telemetry |

## AI Policy Mode

Remote advisory backends can be enabled behind the optional `ai-policy` feature. This swaps the default deterministic policy engine for an HTTP client that calls an external service defined by `AI_POLICY_ENDPOINT`.

```powershell
$env:AI_POLICY_ENDPOINT = "http://localhost:8787/policy"
cargo run -p node --features ai-policy
```

The node will automatically fall back to the local rules engine if the feature is disabled or the endpoint variable is empty/unreachable.

### Running the stub AI policy server

A lightweight Axum server is included to satisfy the AI policy client locally. It exposes `POST /policy` and `GET /health` on port 8787.

```powershell
# Terminal 1: start the AI policy server
cargo run -p ai-policy-server

# Terminal 2: point the node at it and run with the feature enabled
$env:AI_POLICY_ENDPOINT = "http://localhost:8787/policy"
cargo run -p node --features ai-policy
```

The server applies a simple heuristic: metadata `{ "flag": true }` will be denied; everything else is allowed. Modify `ai-policy-server/src/main.rs` to plug in your own model or heuristic.

### Switching AI backends (local Ollama, OpenAI, Copilot)

`ai-policy-server` now routes to multiple AI engines via environment variables:

```powershell
# Choose backend: heuristic | ollama | openai | copilot
$env:AI_BACKEND = "ollama"

# Ollama (local, sovereign)
$env:OLLAMA_URL = "http://localhost:11434/api/generate"
$env:OLLAMA_MODEL = "deepseek-r1"

# OpenAI
$env:OPENAI_API_KEY = "sk-..."
$env:OPENAI_MODEL = "gpt-4.1-mini"

# Copilot (OpenAI-compatible endpoint)
$env:COPILOT_API_KEY = "<token>"
$env:COPILOT_MODEL = "gpt-4o-copilot"

# Port override (optional)
$env:AI_POLICY_PORT = "8787"

cargo run -p ai-policy-server
```

The node continues to call `AI_POLICY_ENDPOINT` with `PolicyDecision` JSON. If a backend errors or keys are missing, the server returns a safe fallback decision.

## Devnet Helpers

Operational runbooks live in `Untitled-1.yml` for now (mirroring the user’s preferred format). They describe how to bring up dockerized agents, AI services, and L1 deployment tooling.

## Licensing

Apache-2.0

# Unykorn L1 – Automated AI Blockchain Expansion

## 1. Objectives
- Preserve existing Rust sovereign chain (chain id 8810) that already compiles, tests, and boots.
- Layer in automated AI-driven services that assist with policy enforcement, fee tuning, and orchestration without violating deterministic consensus rules.
- Provide a roadmap from the current v0.0.1 state to an observably automated network that can be demonstrated on devnet / localnet.

## 2. Architecture Overview
```
┌───────────┐       ┌─────────────┐       ┌─────────────┐
│  Clients  │──────▶│   RPC/API   │──────▶│ Policy Bus  │
└───────────┘       └─────────────┘       └────┬────────┘
                                               │
                                      ┌────────▼────────┐
                                      │  AI Policy Hub  │
                                      │(rules + LLMs)   │
                                      └────────┬────────┘
                                               │
      ┌────────────┐      ┌──────────────┐     │     ┌───────────────┐
      │ Consensus  │◀────▶│ Block Builder│◀────┴────▶│ Execution/VM  │
      └────────────┘      └──────────────┘           └───────────────┘
                ▲                    │                        │
                │                    ▼                        │
          ┌─────┴──────┐      ┌────────────┐        ┌─────────▼────────┐
          │ Telemetry  │◀────▶│ Automation │◀──────▶│ State + Ledger   │
          └────────────┘      └────────────┘        └──────────────────┘
```

### Key Additions
1. **AI Policy Hub** – core trait-based engine inside Rust that can host:
   - Deterministic rule sets compiled into the binary.
   - Optional LLM-based advisors (off-chain, feature-gated) for human-in-the-loop experiments.
2. **Automation subsystem** – async tasks that watch telemetry, propose fee/risk adjustments, and feed hints to the block builder.
3. **Telemetry + Observability** – metrics and structured logs (Prometheus/OpenTelemetry) for AI-related decisions.
4. **Devnet Orchestrator** – scripts/docker compose to spin multiple nodes + policy services for demos.

## 3. Implementation Phases

### Phase A – Baseline Cleanup (Day 0)
- Remove `workspace.authors` warning and unused `common::BlockId` import.
- Add README "build receipts" table for `cargo build`, `cargo test`, `cargo run -p node`.

### Phase B – Deterministic Policy Engine (Days 1-2)
- Create `policy` crate with a `PolicyEngine` trait returning deterministic `PolicyDecision` objects (fee multiplier, risk tags, tx priority).
- Implement `LocalRulesEngine` using static heuristics (e.g., vault risk scoring, treasury budget caps).
- Expose hooks inside `node` crate to let `PolicyDecision` annotate transactions before inclusion.
- Add integration tests ensuring identical block hashes when policy operates in "advisory" mode.

### Phase C – Automation Tasks (Days 3-4)
- Add `automation` crate with async tasks:
  - **FeeAdjusterTask** – monitors average block fullness and adjusts a base fee hint.
  - **TxRiskScannerTask** – replays mempool through `PolicyEngine`, tagging suspicious txs.
  - **TreasuryGuardTask** – enforces treasury/vault governance thresholds.
- Wire tasks into node start-up with configurable intervals.

### Phase D – AI Assist Integration (Days 5-7)
- Define a `PolicyBackend` trait that can be implemented by:
  - `Backend::Local` (deterministic rules).
  - `Backend::LLM` (feature-gated, behind `ai-policy` cargo feature).
- Provide an HTTP client adapter that calls a prompt-serving microservice (can be powered by Azure OpenAI, Hugging Face, etc.).
- Guard all nondeterministic responses by:
  - Forcing advisory-only outputs (no consensus-critical fields derived from LLM).
  - Requiring canonicalization so that absence of AI results falls back to deterministic defaults.

### Phase E – Devnet + Tooling (Days 7-10)
- Extend `docker-compose` to spin:
  - `node_a`, `node_b`, `node_c`.
  - `policy_service` (optional, only when AI feature is enabled).
  - `telemetry` stack (Prometheus + Grafana).
- Add `scripts/devnet.ps1` & `scripts/devnet.sh` to automate key/post funding, policy configuration, and health checks.
- Provide load generators (Hardhat/Foundry) that drive txs for demo scenarios (treasury spending, vault onboarding, RWA issuance).

## 4. Testing Strategy
- **Unit tests** inside `policy` and `automation` crates for rules, serialization, and scheduling.
- **Integration tests** (Rust) that spin an in-memory node + mock policy backend to ensure deterministic hashing.
- **Scenario tests** (in `tests/`) that simulate multi-block flows: RWA issuance, treasury enforcement, identity gating.
- **Smoke tests** for docker devnet verifying block height convergence and telemetry endpoints.

## 5. Telemetry & Observability
- Expose counters: `policy_decisions_total`, `policy_alerts_total`, `automation_reconfigs_total`.
- Gauges: `base_fee_hint`, `avg_block_fullness`, `ai_latency_ms`.
- Structured logs (JSON) containing `decision_id`, `tx_hash`, `risk_level`, `actor_id`.

## 6. Deployment & Ops Notes
- Default behavior must remain deterministic; AI advisory components should never alter consensus-critical data without explicit governance approval.
- Feature flags:
  - `--features advisory-policy` – enables deterministic policy hints.
  - `--features ai-policy` – additionally enables external AI backend (requires signed config + secrets via `.env`).
- Use Kubernetes or Nomad to deploy AI services separately; nodes communicate via authenticated gRPC/Websocket with strict timeouts.

## 7. Next Actions Checklist
1. ✅ Document plan (this file).
2. ☐ Clean warnings + add build receipts.
3. ☐ Scaffold `policy` crate and advisory hooks.
4. ☐ Add automation tasks and telemetry.
5. ☐ Create devnet orchestrator + demos.

Let’s proceed with Phase A unless priorities shift.

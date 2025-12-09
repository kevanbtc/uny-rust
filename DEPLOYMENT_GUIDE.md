# Unykorn L1 - Production Deployment Guide

## Quick Start

### Prerequisites
- Docker & Docker Compose
- Rust toolchain (for building node)
- OpenAI API key (for AI policy backend)

### Environment Setup

1. **Set OpenAI API Key**:
```powershell
$env:OPENAI_API_KEY = "sk-your-key-here"
```

2. **Build the Node**:
```powershell
cd "C:\Users\Kevan\uny-L1 Rust"
cargo build --release -p node
```

3. **Start Monitoring Stack**:
```powershell
docker-compose up -d
```

This starts:
- **Prometheus** on http://localhost:9090
- **Grafana** on http://localhost:3000 (admin/unykorn)

4. **Start the Node**:
```powershell
./target/release/node
```

Node runs on http://localhost:3030

---

## Service Overview

### Node (Port 3030)
**Endpoints**:
- `GET /status` - Node health check
- `POST /submit` - Submit external transactions
- `GET /dashboard` - Revenue dashboard (HTML)
- `GET /metrics` - Prometheus metrics exposition

**Key Features**:
- AI-priority mempool with dynamic reordering
- MEV transparency logging
- Spam protection (MIN_FEE_THRESHOLD = 1)
- 27 Prometheus metrics across 6 categories

### Prometheus (Port 9090)
**Configuration**: `prometheus.yml`
- Scrapes node metrics every 5 seconds
- 30-day TSDB retention
- External labels: cluster=unykorn, environment=production

**Useful Queries**:
```promql
# Current block height
unykorn_block_height

# Transactions per second
rate(unykorn_blocks_produced_total[1m]) * 
  avg(unykorn_transactions_per_block)

# Revenue rate (per minute)
rate(unykorn_protocol_revenue_total[1m]) * 60

# AI evaluation p99 latency
histogram_quantile(0.99, rate(unykorn_ai_evaluation_seconds_bucket[2m]))

# MEV reordering percentage
rate(unykorn_mev_reordered_total[5m]) / 
  rate(unykorn_transactions_submitted_total[5m]) * 100
```

### Grafana (Port 3000)
**Credentials**: admin / unykorn

**Pre-configured Dashboard**: "Unykorn L1 - AI-Optimized Blockchain"

**Dashboard Sections**:
1. **Block Production Health** (4 panels)
   - Block Height (stat)
   - Block Production Rate (timeseries)
   - Block Production Time p50/p90/p99 (histogram)
   - Transactions per Block (bars)

2. **AI Governance** (3 panels)
   - AI Risk Distribution (pie chart)
   - AI Evaluation Latency p90/p99 (timeseries)
   - AI Fee Multiplier (avg, timeseries)

3. **Revenue Engine** (2 panels)
   - Protocol Revenue Growth (timeseries)
   - Revenue Rate per minute (timeseries)

4. **MEV Analysis** (3 panels)
   - MEV Reordering Activity (timeseries)
   - Total Value Reordered (timeseries)
   - Protocol Revenue (stat - top right)

5. **Mempool Dynamics** (2 panels)
   - Submission vs Rejection Rate (timeseries)
   - Mempool Total Value (timeseries)

6. **System Health** (1 panel)
   - Mempool Size (stat with thresholds)

**Auto-refresh**: 5 seconds

---

## Metrics Reference

### Block Production Metrics
| Metric | Type | Description |
|--------|------|-------------|
| `unykorn_blocks_produced_total` | Counter | Total blocks produced |
| `unykorn_block_height` | Gauge | Current block height |
| `unykorn_block_production_seconds` | Histogram | Time to produce a block |
| `unykorn_transactions_per_block` | Gauge | Transactions in last block |

### Mempool Metrics
| Metric | Type | Description |
|--------|------|-------------|
| `unykorn_mempool_size` | Gauge | Current pending transactions |
| `unykorn_mempool_total_value` | Gauge | Sum of all pending tx amounts |
| `unykorn_transactions_submitted_total` | Counter | Total submissions (all time) |
| `unykorn_transactions_rejected_total` | Counter | Total rejections (spam filter) |

### AI Policy Metrics
| Metric | Type | Description |
|--------|------|-------------|
| `unykorn_ai_evaluation_seconds` | Histogram | AI policy evaluation time |
| `unykorn_ai_evaluations_total` | Counter | Total AI evaluations |
| `unykorn_ai_fee_multiplier` | Histogram | AI-determined fee multipliers |
| `unykorn_ai_risk_low_total` | Counter | Low-risk transactions |
| `unykorn_ai_risk_medium_total` | Counter | Medium-risk transactions |
| `unykorn_ai_risk_high_total` | Counter | High-risk transactions |

### Revenue Metrics
| Metric | Type | Description |
|--------|------|-------------|
| `unykorn_protocol_revenue_total` | Counter | Total protocol revenue |
| `unykorn_total_fees_collected` | Counter | Total fees collected |
| `unykorn_revenue_per_block` | Gauge | Revenue from last block |
| `unykorn_average_transaction_fee` | Gauge | Average fee per transaction |

### MEV Metrics
| Metric | Type | Description |
|--------|------|-------------|
| `unykorn_mev_reordered_total` | Counter | Transactions reordered by AI |
| `unykorn_mev_rejected_total` | Counter | Transactions rejected by AI |
| `unykorn_mev_blocks_reordered_total` | Counter | Blocks with reordering |
| `unykorn_mev_reordered_value_total` | Counter | Total value of reordered txs |
| `unykorn_average_reorder_position_change` | Gauge | Avg position delta (MEV impact) |

### System Health Metrics
| Metric | Type | Description |
|--------|------|-------------|
| `unykorn_node_uptime_seconds` | Counter | Node uptime (increments every 10s) |
| `unykorn_consensus_errors_total` | Counter | Consensus failures |

---

## External Transaction Submission

### HTTP API

**Endpoint**: `POST http://localhost:3030/submit`

**Request Body**:
```json
{
  "from": "external_source_1",
  "to": "recipient_account",
  "amount": 100,
  "nonce": 42
}
```

**Success Response** (200 OK):
```json
{
  "status": "submitted",
  "priority": 150.5,
  "mempool_size": 5
}
```

**Rejection Response** (400 Bad Request):
```json
{
  "error": "Transaction fee too low (minimum: 1)"
}
```

### PowerShell Example

```powershell
$body = @{
    from = "trader_bot_1"
    to = "exchange_wallet"
    amount = 1000
    nonce = 123
} | ConvertTo-Json

Invoke-RestMethod -Uri "http://localhost:3030/submit" `
    -Method Post `
    -ContentType "application/json" `
    -Body $body
```

### Python Example

```python
import requests

response = requests.post('http://localhost:3030/submit', json={
    'from': 'python_client',
    'to': 'destination',
    'amount': 500,
    'nonce': 1
})

print(response.json())
```

---

## Revenue Dashboard

**URL**: http://localhost:3030/dashboard

**Features**:
- Real-time protocol revenue
- Total fees collected
- Average transaction fee
- Transaction counts (submitted, rejected)
- Mempool status (size, total value)
- Auto-refresh every 2 seconds

---

## Monitoring Best Practices

### Alert Recommendations

**Critical Alerts**:
```promql
# Block production stopped
increase(unykorn_blocks_produced_total[5m]) == 0

# Revenue dropping
rate(unykorn_protocol_revenue_total[15m]) < 
  rate(unykorn_protocol_revenue_total[1h] offset 1h) * 0.5

# High rejection rate
rate(unykorn_transactions_rejected_total[5m]) / 
  rate(unykorn_transactions_submitted_total[5m]) > 0.3
```

**Warning Alerts**:
```promql
# AI evaluation latency spike
histogram_quantile(0.99, rate(unykorn_ai_evaluation_seconds_bucket[5m])) > 1.0

# Mempool growing
unykorn_mempool_size > 50

# MEV reordering excessive
rate(unykorn_mev_reordered_total[5m]) > 10
```

### Dashboard Usage Tips

1. **Time Range**: Default is 15 minutes, adjust for deeper analysis
2. **Auto-refresh**: Enabled at 5s for live monitoring
3. **Zoom**: Click and drag on any graph to zoom
4. **Inspect**: Hover over panels → More → Inspect → Query to see PromQL
5. **Export**: Share → Export to save dashboard JSON

---

## Performance Tuning

### Block Production
- **Current**: ~5 second block time
- **Configurable**: Adjust `Duration::from_secs(5)` in node/src/main.rs
- **Trade-off**: Faster blocks = lower throughput per block

### AI Evaluation
- **Current**: OpenAI backend (~100-500ms per eval)
- **Optimization**: Switch to `AiBackend::Heuristic` for <1ms latency
- **Cost**: ~$0.0001 per transaction with GPT-4-mini

### Mempool Pressure
- **Spam Protection**: MIN_FEE_THRESHOLD = 1
- **Priority Calculation**: `amount × AI_multiplier × (1.0 + age_bonus)`
- **Age Bonus**: Up to 50% boost for 60+ second old transactions

---

## Troubleshooting

### Node Won't Start
```powershell
# Check if port 3030 is in use
netstat -ano | findstr :3030

# Kill existing process if needed
Stop-Process -Id <PID> -Force
```

### Metrics Not Appearing in Grafana
1. Check Prometheus targets: http://localhost:9090/targets
2. Should see `unykorn-node` with State = UP
3. If DOWN, ensure node is running and accessible at host.docker.internal:3030

### Docker Compose Issues
```powershell
# View logs
docker-compose logs prometheus
docker-compose logs grafana

# Restart services
docker-compose restart

# Clean restart
docker-compose down
docker-compose up -d
```

### High Rejection Rate
- Increase MIN_FEE_THRESHOLD in node/src/main.rs if spam is overwhelming
- Decrease if legitimate transactions are being rejected
- Monitor `unykorn_transactions_rejected_total` metric

### AI Evaluation Timeouts
- Check OpenAI API status: https://status.openai.com
- Verify OPENAI_API_KEY is valid
- Switch to Heuristic backend temporarily:
  ```rust
  let backend = AiBackend::Heuristic;
  ```

---

## Next Steps: AI Fee Optimizer

See `AI_FEE_OPTIMIZER.md` for architecture and implementation plan.

**Quick Summary**:
- Feedback loop: Metrics → Analysis → Policy Recommendations → Live Updates
- Reinforcement Learning: Q-Learning to optimize fee strategies
- Expected Outcome: 15-30% revenue increase through dynamic pricing

**Deployment Timeline**:
- Phase 1: Metrics storage backend (1 week)
- Phase 2: Correlation analyzer (1 week)
- Phase 3: Price elasticity model (1 week)
- Phase 4: Reinforcement learning engine (2 weeks)
- Phase 5: Policy recommendation engine (1 week)
- Phase 6: AI policy server integration (1 week)

Total: ~7 weeks to production-ready AI fee optimizer

---

## Support & Resources

- **Metrics Endpoint**: http://localhost:3030/metrics (raw Prometheus format)
- **Prometheus UI**: http://localhost:9090
- **Grafana Dashboards**: http://localhost:3000
- **Revenue Dashboard**: http://localhost:3030/dashboard

For questions about architecture, see:
- `AI_FEE_OPTIMIZER.md` - Fee optimization design
- `node/src/metrics.rs` - Metrics definitions
- `node/src/main.rs` - Main node logic with instrumentation

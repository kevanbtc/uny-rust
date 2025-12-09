# AI Fee Optimizer - Quick Start Guide

## Overview

The AI Fee Optimizer is Phase 1 of the reinforcement learning system that will adaptively tune fee policies. This initial implementation provides:

- **Prometheus metrics collection** (every 60s)
- **SQLite time-series cache** for fast local analysis
- **Correlation analysis** (fee ↔ revenue relationships)
- **Price elasticity modeling** (optimal fee discovery)
- **Time-based pattern detection** (hourly revenue cycles)
- **HTTP API** for querying insights

## Architecture

```
Node (:3030/metrics) 
    ↓ scrape every 5s
Prometheus (:9090)
    ↓ query every 60s
AI Fee Optimizer (:8788)
    ↓ analyze
SQLite Cache (metrics_cache.db)
    ↓ API endpoints
Grafana Dashboards
```

## Running the Optimizer

### Option 1: Docker Compose (Recommended)

```powershell
# Build and start all services
docker-compose up -d

# Check logs
docker-compose logs -f ai-fee-optimizer

# Stop services
docker-compose down
```

The optimizer will be available at http://localhost:8788

### Option 2: Standalone Binary

```powershell
# Build
cargo build --release -p ai-fee-optimizer

# Run with defaults
./target/release/ai-fee-optimizer

# Run with custom config
$env:PROMETHEUS_URL = "http://localhost:9090"
$env:DB_PATH = "./metrics_cache.db"
$env:COLLECTION_INTERVAL_SECS = "60"
$env:API_PORT = "8788"
./target/release/ai-fee-optimizer
```

## API Endpoints

### Health Check
```bash
curl http://localhost:8788/health
```

**Response**:
```json
{
  "status": "healthy",
  "service": "ai-fee-optimizer",
  "version": "0.1.0"
}
```

### Database Statistics
```bash
curl http://localhost:8788/stats
```

**Response**:
```json
{
  "total_snapshots": 142,
  "latest_timestamp": 1733445600
}
```

### Correlation Analysis
```bash
curl "http://localhost:8788/analyze/correlations?hours=24"
```

**Response**:
```json
{
  "fee_revenue_correlation": 0.73,
  "rejection_revenue_correlation": -0.42,
  "mempool_fee_correlation": 0.58,
  "latency_throughput_correlation": -0.81,
  "mev_revenue_correlation": 0.31,
  "sample_size": 142,
  "time_range_hours": 24.0
}
```

**Interpretation**:
- `fee_revenue_correlation: 0.73` → Strong positive correlation (higher fees = more revenue)
- `rejection_revenue_correlation: -0.42` → Moderate negative (more rejections = less revenue)
- `latency_throughput_correlation: -0.81` → Strong inverse (lower latency = higher throughput)

### Elasticity Analysis
```bash
curl "http://localhost:8788/analyze/elasticity?hours=24"
```

**Response**:
```json
{
  "elasticity": -0.52,
  "optimal_fee_multiplier": 1.8,
  "expected_revenue_at_optimal": 12.5,
  "current_fee_multiplier": 1.5,
  "improvement_potential_pct": 18.3
}
```

**Interpretation**:
- `elasticity: -0.52` → Inelastic demand (can raise fees without losing much volume)
- `optimal_fee_multiplier: 1.8` → Should increase fees from 1.5 to 1.8
- `improvement_potential_pct: 18.3%` → Expected revenue increase

### Time Pattern Analysis
```bash
curl "http://localhost:8788/analyze/time-patterns?hours=72"
```

**Response**:
```json
{
  "hourly_revenue": [5.2, 4.8, 3.1, 2.9, 3.5, 4.7, 6.8, 9.2, 11.5, 12.3, 13.1, 14.2, 13.8, 12.9, 11.4, 10.3, 9.8, 10.5, 11.2, 10.8, 9.5, 8.1, 7.2, 6.3],
  "peak_hour": 11,
  "low_hour": 3,
  "revenue_variance": 12.4
}
```

**Interpretation**:
- Peak revenue at 11:00 UTC (14.2)
- Low revenue at 03:00 UTC (2.9)
- High variance (12.4) suggests strong time-based patterns

### Comprehensive Analysis
```bash
curl "http://localhost:8788/analyze/comprehensive?hours=24"
```

**Response**: Combined JSON with all three analyses plus timestamp.

## Grafana Integration

Two new panels have been added to the Unykorn L1 dashboard:

1. **AI Optimizer: Fee-Revenue Correlation (24h)**
   - Shows real-time correlation between fees and revenue
   - Updates every 5 seconds

2. **AI Optimizer: Optimal Fee Multiplier**
   - Displays AI-calculated optimal fee
   - Color-coded: red (<1.0), yellow (1.0-1.5), green (>1.5)

Access at http://localhost:3000 (admin/unykorn)

## Data Collection

The optimizer collects these metrics every 60 seconds:

| Metric | Source |
|--------|--------|
| `protocol_revenue` | `unykorn_protocol_revenue_total` |
| `revenue_rate` | `rate(unykorn_protocol_revenue_total[5m]) * 60` |
| `avg_fee_multiplier` | `histogram_quantile(0.50, rate(unykorn_ai_fee_multiplier_bucket[5m]))` |
| `mempool_size` | `unykorn_mempool_size` |
| `rejection_rate` | `rate(unykorn_transactions_rejected_total[5m]) / rate(unykorn_transactions_submitted_total[5m])` |
| `ai_latency_p99` | `histogram_quantile(0.99, rate(unykorn_ai_evaluation_seconds_bucket[5m]))` |
| `mev_reorder_rate` | `rate(unykorn_mev_reordered_total[5m]) / rate(unykorn_transactions_submitted_total[5m])` |

Data is stored in `metrics_cache.db` (SQLite).

## Analysis Algorithms

### Pearson Correlation
Measures linear relationship between two variables (-1.0 to 1.0):
- `1.0` = Perfect positive correlation
- `0.0` = No correlation
- `-1.0` = Perfect negative correlation

### Price Elasticity
Calculates demand sensitivity to price changes:
- `elasticity > 1` = Elastic (volume-sensitive)
- `elasticity < 1` = Inelastic (can raise prices)
- `elasticity < 0` = Inferior good

### Time Pattern Detection
Groups metrics by hour of day to identify:
- Peak demand periods
- Low activity windows
- Revenue volatility (variance)

## Troubleshooting

### No Data in Database
```powershell
# Check if Prometheus is accessible
curl http://localhost:9090/api/v1/query?query=unykorn_block_height

# Check optimizer logs
docker-compose logs ai-fee-optimizer
```

### Insufficient Data for Analysis
The optimizer requires at least 10 data points (10 minutes of collection). Wait for data to accumulate.

### API Returns Errors
```powershell
# Check service health
curl http://localhost:8788/health

# Verify Prometheus connection
curl http://localhost:9090/targets
```

### Database Locked
SQLite uses file-level locking. If you see "database is locked" errors, ensure only one instance is running.

## Performance

- **Collection interval**: 60s (configurable via `COLLECTION_INTERVAL_SECS`)
- **Database size**: ~1MB per 10,000 snapshots
- **Memory usage**: ~20MB
- **CPU usage**: <1% (collection + analysis)

## Data Retention

By default, all snapshots are kept indefinitely. To prune old data:

```rust
use ai_fee_optimizer::TimeSeriesDB;

let db = TimeSeriesDB::new("./metrics_cache.db")?;
let week_ago = chrono::Utc::now().timestamp() - (7 * 24 * 3600);
db.prune_old(week_ago)?;
```

## Next Steps (Phase 2)

With correlation and elasticity data flowing, we can now build:

1. **Q-Learning Agent** - Train on historical data
2. **Policy Recommendation Engine** - Generate fee adjustments
3. **A/B Testing Framework** - Validate recommendations
4. **Auto-pilot Mode** - Apply optimizations live

See `AI_FEE_OPTIMIZER.md` for full implementation plan.

## Example Workflow

```powershell
# 1. Start full stack
docker-compose up -d

# 2. Wait for data collection (10+ minutes)
Start-Sleep -Seconds 600

# 3. Query correlation
$corr = Invoke-RestMethod "http://localhost:8788/analyze/correlations?hours=1"
Write-Host "Fee-Revenue Correlation: $($corr.fee_revenue_correlation)"

# 4. Query optimal fee
$elast = Invoke-RestMethod "http://localhost:8788/analyze/elasticity?hours=1"
Write-Host "Optimal Fee Multiplier: $($elast.optimal_fee_multiplier)"
Write-Host "Improvement Potential: $($elast.improvement_potential_pct)%"

# 5. View in Grafana
Start-Process "http://localhost:3000/d/unykorn-l1-main"
```

## Production Considerations

- **Backup database**: `cp metrics_cache.db metrics_cache.db.backup`
- **Monitor disk space**: Database grows ~100KB/day
- **Set log levels**: `RUST_LOG=ai_fee_optimizer=info` for production
- **Enable TLS**: Use reverse proxy (nginx) for HTTPS
- **Rate limiting**: Add nginx rate limits to API endpoints

## Support

For issues or questions:
- Check logs: `docker-compose logs -f ai-fee-optimizer`
- Review metrics: http://localhost:9090
- Inspect database: `sqlite3 metrics_cache.db "SELECT COUNT(*) FROM metrics;"`

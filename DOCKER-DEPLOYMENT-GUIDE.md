# Unykorn L1 - Docker Deployment Guide

## Overview
Complete sovereign L1 blockchain deployment with:
- **12 containerized services** (node, RPC, indexer, AI engines, oracles, monitoring)
- **Zero cloud dependencies** (runs 100% locally or on private infrastructure)
- **Dual AI inference** (Ollama CPU + vLLM GPU)
- **Multi-sector support** (Energy, Carbon, Education, Governance)
- **Real-time monitoring** (Prometheus + Grafana dashboards)

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     UNYKORN SOVEREIGN L1                     │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────┐   ┌──────────────┐   ┌──────────────┐    │
│  │  L1 Node     │───│  Indexer     │───│  Postgres    │    │
│  │  (Port 3030) │   │              │   │  Data Lake   │    │
│  └──────────────┘   └──────────────┘   └──────────────┘    │
│         │                                                    │
│         ├──────┬──────────┬────────────┬──────────┐        │
│         │      │          │            │          │        │
│  ┌──────▼──┐ ┌▼───────┐ ┌▼─────────┐ ┌▼───────┐ ┌▼──────┐│
│  │Energy   │ │Carbon  │ │AI Agents │ │Ollama  │ │vLLM   ││
│  │Oracle   │ │Oracle  │ │Kernel    │ │(CPU)   │ │(GPU)  ││
│  └─────────┘ └────────┘ └──────────┘ └────────┘ └───────┘│
│                                                               │
│  ┌──────────────┐   ┌──────────────┐   ┌──────────────┐    │
│  │  Prometheus  │───│   Grafana    │   │  Dashboard   │    │
│  │  (Port 9090) │   │  (Port 3000) │   │  (Port 8080) │    │
│  └──────────────┘   └──────────────┘   └──────────────┘    │
│                                                               │
│  ┌──────────────┐                                            │
│  │  IPFS Node   │  (Optional - for decentralized storage)   │
│  │  (Port 5001) │                                            │
│  └──────────────┘                                            │
└─────────────────────────────────────────────────────────────┘
```

## Prerequisites

### Required:
- **Docker Desktop** (Windows/Mac) or **Docker Engine + Docker Compose** (Linux)
- **8GB RAM minimum** (16GB recommended)
- **20GB disk space** for containers and data
- **Rust toolchain** (for building node binary)

### Optional (for GPU acceleration):
- **NVIDIA GPU** with CUDA support
- **NVIDIA Container Toolkit**

## Quick Start

### 1. Start Docker Desktop
Ensure Docker Desktop is running before proceeding.

### 2. Build and Start All Services

**Development mode** (faster startup, less resource limits):
```bash
make dev
```

**Production mode** (resource limits, health checks):
```bash
make prod
```

**Manual start** (if Make not available):
```bash
docker compose up --build -d
```

### 3. Bootstrap Sector Identities

Register initial identities for Energy, Carbon, and Education sectors:

**Linux/Mac:**
```bash
chmod +x init/sector-bootstrap.sh
docker exec unykorn-node /bin/sh /init/sector-bootstrap.sh
```

**Windows (PowerShell):**
```powershell
docker exec unykorn-node sh -c "apk add --no-cache curl bash && bash /init/sector-bootstrap.sh"
```

### 4. Verify Services

Check all services are healthy:
```bash
docker compose ps
```

Expected output:
```
NAME                   STATUS
unykorn-node           Up (healthy)
unykorn-postgres       Up (healthy)
unykorn-indexer        Up
unykorn-ai-ollama      Up (healthy)
unykorn-ai-vllm        Up
unykorn-agents         Up
unykorn-oracle-energy  Up
unykorn-oracle-carbon  Up
unykorn-prometheus     Up
unykorn-grafana        Up
unykorn-dashboard      Up
unykorn-ipfs           Up
```

### 5. Access Services

- **L1 Node RPC**: http://localhost:3030
- **Dashboard**: http://localhost:8080
- **Grafana**: http://localhost:3000 (admin/unykorn)
- **Prometheus**: http://localhost:9090
- **Postgres**: postgresql://localhost:5432/unykorn (user: unykorn, pass: dev_password)
- **IPFS**: http://localhost:5001
- **Ollama API**: http://localhost:11434
- **vLLM API**: http://localhost:8000

## Service Details

### Core Services

#### unykorn-node
- **Purpose**: L1 consensus engine and state machine
- **Port**: 3030 (RPC API)
- **Data**: Persisted to `./data/` volume
- **Health**: GET /status endpoint

#### unykorn-postgres
- **Purpose**: Indexed blockchain data storage
- **Port**: 5432
- **Schema**: Auto-initialized from `init/init-db.sql`
- **Tables**: indexed_blocks, indexed_transactions, sector_events, identity_snapshots

#### unykorn-indexer
- **Purpose**: Polls L1 for new blocks and indexes to Postgres
- **Polling**: Every 5 seconds
- **Dependencies**: Requires node + postgres healthy

### AI Services

#### unykorn-ai-ollama
- **Purpose**: CPU-friendly inference (Qwen2, Llama3-Instruct)
- **Port**: 11434
- **Models**: Auto-downloaded to `./ai/models/`
- **Memory**: 4GB recommended

#### unykorn-ai-vllm
- **Purpose**: GPU-accelerated inference
- **Port**: 8000
- **Requires**: NVIDIA GPU with CUDA
- **Memory**: 8GB VRAM minimum

#### unykorn-agents
- **Purpose**: AI agent task executor
- **Connects**: L1 node, Ollama, vLLM
- **Function**: Polls for agent tasks, executes via inference, submits results

### Oracle Services

#### unykorn-oracle-energy
- **Purpose**: Simulates energy meter readings
- **Interval**: Every 15 minutes (900s)
- **Output**: 50-200 kWh with SHA256 validation hash
- **Sector**: Energy

#### unykorn-oracle-carbon
- **Purpose**: Simulates carbon MRV reports
- **Interval**: Every 1 hour (3600s)
- **Output**: 100-500 tons CO2e with proof
- **Sector**: Carbon

### Monitoring

#### prometheus
- **Purpose**: Metrics collection
- **Scrape interval**: 15 seconds
- **Targets**: All Unykorn services
- **Retention**: 30 days

#### grafana
- **Purpose**: Visualization dashboards
- **Dashboards**:
  - Unykorn L1 Chain Overview (block height, TPS, identities)
  - Sector Activity (Energy kWh, Carbon CO2e, event rates)
- **Auto-provisioned**: Yes (from config/grafana/)

#### unykorn-dashboard
- **Purpose**: Web UI for L1 explorer
- **Features**: Chain status, identity search, vault balances, event submission
- **Tech**: Nginx + vanilla HTML/JS

## Management Commands

```bash
# Start development environment
make dev

# Start production environment
make prod

# Stop all services
make down

# View logs (all services)
make logs

# View logs (specific service)
docker compose logs -f unykorn-node

# Restart a service
make restart SERVICE=unykorn-node

# Shell into node container
make shell

# Postgres shell
make db-shell

# Run tests
make test

# Clean everything (removes volumes!)
make clean
```

## Testing End-to-End Workflow

### 1. Check Node Status
```bash
curl http://localhost:3030/status
```

Expected:
```json
{
  "status": "healthy",
  "block_height": 123,
  "mempool_size": 0,
  "identities": 10
}
```

### 2. Register Energy Identity
```bash
curl -X POST http://localhost:3030/identity/register \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "test_solar.energy",
    "sector": "Energy",
    "metadata": {
      "producer_type": "solar",
      "capacity_kw": 1000,
      "location_zone": "TEST"
    }
  }'
```

### 3. Submit Energy Event
```bash
curl -X POST http://localhost:3030/sector/Energy/submit-event \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "test_solar.energy",
    "event_data": "{\"meter_reading\": {\"timestamp\": \"2024-01-15T10:00:00Z\", \"kwh_produced\": 100, \"validation_proof\": {\"proof_type\": \"Oracle_Attestation\", \"signature\": \"test_sig\", \"validator_id\": \"oracle_1\", \"timestamp\": \"2024-01-15T10:00:00Z\"}, \"reading_hash\": \"abc123\"}}"
  }'
```

### 4. Check Indexed Data
```bash
docker exec -it unykorn-postgres psql -U unykorn -d unykorn \
  -c "SELECT * FROM sector_events ORDER BY timestamp DESC LIMIT 5;"
```

### 5. View Metrics in Grafana
1. Open http://localhost:3000
2. Login: admin / unykorn
3. Navigate to "Unykorn L1 - Sector Activity" dashboard
4. Verify Energy kWh metrics visible

## Troubleshooting

### Service won't start
```bash
# Check logs
docker compose logs unykorn-node

# Check health
docker inspect unykorn-node | grep -A 10 Health
```

### Postgres connection failed
```bash
# Verify Postgres is healthy
docker exec unykorn-postgres pg_isready -U unykorn

# Check schema initialized
docker exec unykorn-postgres psql -U unykorn -d unykorn -c "\dt"
```

### Oracle not submitting events
```bash
# Check oracle logs
docker compose logs unykorn-oracle-energy

# Verify identity registered
curl http://localhost:3030/identity/solar_farm_1/state
```

### GPU not detected for vLLM
```bash
# Install NVIDIA Container Toolkit
# https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/install-guide.html

# Verify GPU accessible
docker run --rm --gpus all nvidia/cuda:11.8.0-base-ubuntu22.04 nvidia-smi
```

### Grafana dashboards not loading
```bash
# Check provisioning
docker exec unykorn-grafana ls -la /etc/grafana/provisioning/dashboards
docker exec unykorn-grafana ls -la /var/lib/grafana/dashboards

# Restart Grafana
docker compose restart grafana
```

## Production Deployment

### Security Hardening

1. **Change default passwords**:
   - Postgres: Update `DB_PASSWORD` in `config/env/.env.prod`
   - Grafana: Update `GF_SECURITY_ADMIN_PASSWORD`

2. **Enable TLS**:
   - Add Nginx reverse proxy with Let's Encrypt
   - Terminate TLS at proxy, forward to internal services

3. **Restrict network exposure**:
   ```yaml
   # Only expose reverse proxy port
   ports:
     - "443:443"  # HTTPS only
   ```

4. **Enable authentication**:
   - Add API key validation to node RPC
   - Enable Grafana OAuth (GitHub, Google, etc.)

### Resource Limits

Add to `docker-compose.yml`:
```yaml
services:
  unykorn-node:
    deploy:
      resources:
        limits:
          cpus: '2'
          memory: 4G
        reservations:
          cpus: '1'
          memory: 2G
```

### Backup Strategy

```bash
# Backup Postgres data
docker exec unykorn-postgres pg_dump -U unykorn unykorn > backup.sql

# Backup chain state
tar -czf chain-data-backup.tar.gz ./data/

# Backup Grafana dashboards
tar -czf grafana-backup.tar.gz ./config/grafana/
```

### Monitoring Alerts

Add to Prometheus `config/prometheus.yml`:
```yaml
alerting:
  alertmanagers:
    - static_configs:
        - targets: ['alertmanager:9093']

rule_files:
  - 'alerts.yml'
```

Create `config/alerts.yml`:
```yaml
groups:
  - name: unykorn_alerts
    rules:
      - alert: NodeDown
        expr: up{job="unykorn-node"} == 0
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "Unykorn node is down"
```

## Scaling

### Horizontal Scaling (Multiple Nodes)

1. Update `docker-compose.yml`:
   ```yaml
   services:
     unykorn-node-1:
       # ... node config ...
     unykorn-node-2:
       # ... node config ...
     unykorn-node-3:
       # ... node config ...
   ```

2. Add load balancer:
   ```yaml
   nginx-lb:
     image: nginx:alpine
     volumes:
       - ./nginx.conf:/etc/nginx/nginx.conf
     ports:
       - "3030:3030"
     depends_on:
       - unykorn-node-1
       - unykorn-node-2
       - unykorn-node-3
   ```

### Vertical Scaling (More Resources)

For high-throughput deployments:
- **CPU**: 8+ cores recommended
- **RAM**: 32GB+ for large state
- **Disk**: NVMe SSD, 100GB+
- **Network**: 1Gbps+

## Support

- **Documentation**: See `/docs` directory
- **Issues**: Create GitHub issue with logs
- **Community**: Join Discord (link TBD)

## License

Sovereign L1 - Unlicensed, Public Domain

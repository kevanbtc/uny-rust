# Unykorn Docker Deployment Guide

## 🚀 Quick Start

Deploy the entire Unykorn sovereign monetary system:

```powershell
# Set environment variables
$env:POSTGRES_PASSWORD="secure_password_here"
$env:GRAFANA_PASSWORD="admin_password_here"

# Build and start all services
docker compose -f docker-compose.unykorn.yml up --build -d

# View logs
docker compose -f docker-compose.unykorn.yml logs -f

# Check service health
docker compose -f docker-compose.unykorn.yml ps
```

## 📦 Services Deployed

### Core Infrastructure
- **PostgreSQL** (172.25.0.10:5432) - State persistence
- **IPFS Kubo** (172.25.0.20:5001) - Proof anchoring
- **Oracle Engine** (172.25.0.30:8080) - Market data feeds

### Validator Cluster
- **Validator 1** (172.25.0.100:9000) - Primary validator
- **Validator 2** (172.25.0.101:9010) - Secondary validator
- **Validator 3** (172.25.0.102:9020) - Secondary validator

### Monetary System
- **Mint Engine** (172.25.0.40:8080) - Autonomous SSI-USD minting
- **PoW Dashboard** (172.25.0.50:3003) - Live proof dashboard
- **Explorer** (172.25.0.60:8000) - Block explorer

### MCP AI Audit Agents
- **Reserve Auditor** (172.25.0.70) - Verifies reserves every 5 min
- **Compliance Scanner** (172.25.0.71) - FATF/Basel/MiCA checks
- **Stress Tester** (172.25.0.72) - Runs attack scenarios hourly
- **Fraud Detector** (172.25.0.73) - Anomaly detection every 2 min

### Monitoring
- **Prometheus** (172.25.0.80:9090) - Metrics collection
- **Grafana** (172.25.0.81:3000) - Visualization

## 🌐 Access Points

| Service | URL | Description |
|---------|-----|-------------|
| Proof Dashboard | http://localhost:3003/dashboard | Live minting cycles |
| Block Explorer | http://localhost:8000 | Transaction history |
| Validator RPC | http://localhost:9000 | Primary validator API |
| IPFS Gateway | http://localhost:8080 | Reserve proofs |
| IPFS API | http://localhost:5001 | IPFS operations |
| Prometheus | http://localhost:9090 | Metrics |
| Grafana | http://localhost:3000 | Dashboards (admin/admin) |

## 🔧 Configuration

### Environment Variables

Create `.env` file:

```env
POSTGRES_PASSWORD=your_secure_password
GRAFANA_PASSWORD=your_admin_password
```

### Scaling Validators

Add more validators:

```yaml
validator-4:
  extends: validator-3
  container_name: unykorn-validator-4
  environment:
    VALIDATOR_ID: validator-4
    PEER_VALIDATORS: validator-1:9001,validator-2:9001,validator-3:9001
  networks:
    unykorn-net:
      ipv4_address: 172.25.0.103
  ports:
    - "9030:9000"
    - "9031:9001"
```

## 🧪 Testing MCP Agents

### Reserve Auditor

```powershell
# View audit logs
docker logs unykorn-mcp-audit-reserves -f

# Force audit
docker exec unykorn-mcp-audit-reserves mcp-agent trigger-audit
```

### Compliance Scanner

```powershell
# Check compliance report
docker exec unykorn-mcp-audit-compliance mcp-agent compliance-report
```

### Stress Tester

```powershell
# Run stress test manually
docker exec unykorn-mcp-stress-test mcp-agent run-scenario mint_flood
```

## 📊 Monitoring

### View Metrics

```powershell
# Prometheus targets
curl http://localhost:9090/targets

# Query minting rate
curl 'http://localhost:9090/api/v1/query?query=ssi_usd_minted_total'

# Query collateralization ratio
curl 'http://localhost:9090/api/v1/query?query=ssi_usd_collateral_ratio'
```

### Grafana Dashboards

1. Open http://localhost:3000
2. Login (admin/admin)
3. Import dashboards from `/grafana-dashboards/`

## 🔍 Debugging

### View All Container Status

```powershell
docker compose -f docker-compose.unykorn.yml ps
```

### Check Container Health

```powershell
docker inspect unykorn-validator-1 --format='{{.State.Health.Status}}'
```

### View Service Logs

```powershell
# All services
docker compose -f docker-compose.unykorn.yml logs -f

# Specific service
docker logs unykorn-mint-engine -f

# Last 100 lines
docker logs unykorn-validator-1 --tail 100
```

### Enter Container Shell

```powershell
docker exec -it unykorn-validator-1 /bin/bash
```

## 🛠 Maintenance

### Restart Services

```powershell
# Restart all
docker compose -f docker-compose.unykorn.yml restart

# Restart specific service
docker compose -f docker-compose.unykorn.yml restart mint-engine
```

### Update Images

```powershell
docker compose -f docker-compose.unykorn.yml pull
docker compose -f docker-compose.unykorn.yml up -d
```

### Backup Data

```powershell
# Backup PostgreSQL
docker exec unykorn-postgres pg_dump -U unykorn unykorn > backup.sql

# Backup IPFS
docker cp unykorn-ipfs:/data/ipfs ./ipfs-backup

# Backup validator data
docker cp unykorn-validator-1:/app/data ./validator-1-backup
```

### Clean Up

```powershell
# Stop all services
docker compose -f docker-compose.unykorn.yml down

# Remove volumes (WARNING: deletes all data)
docker compose -f docker-compose.unykorn.yml down -v

# Remove images
docker compose -f docker-compose.unykorn.yml down --rmi all
```

## 🚨 Troubleshooting

### Service Won't Start

```powershell
# Check logs
docker logs unykorn-<service-name>

# Check health
docker inspect unykorn-<service-name> --format='{{.State.Health}}'

# Rebuild
docker compose -f docker-compose.unykorn.yml up --build <service-name>
```

### Database Connection Issues

```powershell
# Test PostgreSQL connection
docker exec unykorn-postgres psql -U unykorn -c "SELECT 1"

# Check if database is ready
docker exec unykorn-postgres pg_isready -U unykorn
```

### IPFS Issues

```powershell
# Check IPFS daemon
docker exec unykorn-ipfs ipfs id

# View IPFS peers
docker exec unykorn-ipfs ipfs swarm peers
```

### Network Issues

```powershell
# Inspect network
docker network inspect unykorn-net

# Test connectivity between containers
docker exec unykorn-validator-1 ping -c 3 postgres
```

## 📋 System Requirements

- Docker 24.0+
- Docker Compose 2.0+
- 16GB RAM minimum
- 100GB disk space
- CPU: 4 cores minimum (8 recommended)

## 🔐 Security Notes

- Change default passwords before production
- Use secrets management for sensitive data
- Configure firewall rules for exposed ports
- Enable TLS for external access
- Rotate validator keys regularly
- Monitor MCP agent alerts

## 📝 Next Steps

1. Deploy to production environment
2. Configure real oracle data feeds
3. Connect to mainnet IPFS
4. Set up external monitoring (Datadog, New Relic)
5. Configure backup automation
6. Set up CI/CD pipeline
7. Enable real-time alerts
8. Configure disaster recovery

## 🆘 Support

- Documentation: `/docs`
- Issues: GitHub Issues
- Logs: `/var/log/unykorn/`
- MCP Agent Logs: `docker logs unykorn-mcp-*`

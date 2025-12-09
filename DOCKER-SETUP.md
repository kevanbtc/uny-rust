# Unykorn L1 - Docker Setup Guide

## Quick Start

### 1. Login to Docker Hub
```bash
docker login -u kevanbtc
# Password: dckr_pat_doeVQqmqtLuDDYXn5910FOoa_yE
```

### 2. Build and Run
```bash
# Build the image
docker-compose build

# Start all services
docker-compose up -d

# View logs
docker-compose logs -f node
```

### 3. Access Services
- **Node RPC**: http://localhost:3030
  - Status: http://localhost:3030/status
  - Dashboard: http://localhost:3030/dashboard
  - Metrics: http://localhost:3030/metrics
  
- **Prometheus**: http://localhost:9090
  
- **Grafana**: http://localhost:3000
  - Username: admin
  - Password: admin

## Architecture

```
┌─────────────────────────────────────────────────┐
│                  Grafana :3000                  │
│              (Visualization Layer)              │
└────────────────────┬────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────┐
│              Prometheus :9090                   │
│              (Metrics Storage)                  │
└────────────────────┬────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────┐
│             Unykorn L1 Node :3030               │
│   ┌──────────────────────────────────────┐     │
│   │  RPC Server                          │     │
│   │  - Universal Identity Registration   │     │
│   │  - Multi-Sector Event Processing     │     │
│   │  - Vault Operations                  │     │
│   │  - LearnCoin (Education)             │     │
│   │  - EnergyToken (Energy)              │     │
│   ├──────────────────────────────────────┤     │
│   │  Economic Engine                     │     │
│   │  - Education Module (LearnCoin)      │     │
│   │  - Energy Module (EnergyToken)       │     │
│   │  - Carbon Module (future)            │     │
│   ├──────────────────────────────────────┤     │
│   │  Blockchain Core                     │     │
│   │  - Ledger (blocks, transactions)     │     │
│   │  - Consensus Engine                  │     │
│   │  - AI-Priority Mempool               │     │
│   │  - MEV Analysis                      │     │
│   └──────────────────────────────────────┘     │
└─────────────────────────────────────────────────┘
```

## Management Commands

### Container Management
```bash
# Start services
docker-compose up -d

# Stop services
docker-compose down

# Restart node only
docker-compose restart node

# View all container status
docker-compose ps

# Remove all containers and volumes
docker-compose down -v
```

### Logs
```bash
# Follow node logs
docker-compose logs -f node

# Last 100 lines
docker-compose logs --tail=100 node

# All services
docker-compose logs -f
```

### Shell Access
```bash
# Access node container
docker-compose exec node /bin/bash

# Run commands as root
docker-compose exec -u root node /bin/bash
```

### Health Checks
```bash
# Check node status
curl http://localhost:3030/status

# Check metrics
curl http://localhost:3030/metrics

# Node health (from inside container)
docker-compose exec node curl -f http://localhost:3030/status
```

## Multi-Sector Testing

### 1. Register Energy Identity
```bash
curl -X POST http://localhost:3030/identity/register \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "solar_farm_1.energy",
    "sector": "Energy",
    "controller_ids": [],
    "age_restricted": false
  }'
```

### 2. Submit Meter Reading Event
```bash
curl -X POST http://localhost:3030/sector/Energy/submit-event \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "solar_farm_1.energy",
    "event_data": "{\"identity_id\":\"solar_farm_1.energy\",\"event_type\":\"meter_reading\",\"meter_reading\":{\"timestamp\":\"2025-12-06T10:00:00Z\",\"kwh_produced\":50,\"validation_proof\":{\"proof_type\":\"IoT_Signature\",\"signature\":\"mock_sig_12345\",\"validator_id\":\"meter_001\",\"timestamp\":\"2025-12-06T10:00:00Z\"},\"reading_hash\":\"computed_hash\"},\"metadata\":{}}"
  }'
```

### 3. Check Balance
```bash
curl http://localhost:3030/identity/solar_farm_1.energy/state
```

### 4. Education Sector (Legacy)
```bash
# Register student
curl -X POST http://localhost:3030/identity/register-student \
  -H "Content-Type: application/json" \
  -d '{
    "student_id": "alice.edu",
    "guardian_ids": [],
    "age": 15,
    "grade_level": 10
  }'

# Submit effort
curl -X POST http://localhost:3030/learncoin/submit-effort \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "alice.edu",
    "effort": {
      "Academic": {
        "subject": "Math",
        "duration_minutes": 60,
        "difficulty": 8
      }
    },
    "timestamp": "2025-12-06T10:00:00Z",
    "validation_proof": {
      "proof_type": "Self_Report",
      "data_hash": "abc123",
      "signatures": []
    }
  }'
```

## Production Deployment

### Environment Variables
Create `.env` file:
```bash
RUST_LOG=info
RUST_BACKTRACE=0
CHAIN_ID=8810
RPC_PORT=3030
```

### Build Production Image
```bash
docker build -t kevanbtc/unykorn-node:latest .
```

### Push to Docker Hub
```bash
docker login -u kevanbtc
docker push kevanbtc/unykorn-node:latest
```

### Pull and Run on Server
```bash
docker pull kevanbtc/unykorn-node:latest
docker run -d \
  --name unykorn-node \
  -p 3030:3030 \
  -e RUST_LOG=info \
  --restart unless-stopped \
  kevanbtc/unykorn-node:latest
```

## Monitoring

### Prometheus Metrics
- Block height: `blockchain_block_height`
- Transaction count: `blockchain_transaction_total`
- Mempool size: `blockchain_mempool_size`
- Student registrations: `student_registrations_total`
- LearnCoin minted: `learncoin_minted_total`
- Bond conversions: `bond_conversions_total`
- Stable redemptions: `stable_redemptions_total`

### Grafana Dashboards
Access Grafana at http://localhost:3000 and create dashboards for:
- Blockchain metrics (blocks, transactions, mempool)
- Economic metrics (token minting, conversions, redemptions)
- Multi-sector metrics (Energy, Education, Carbon)
- Performance metrics (request latency, throughput)

## Troubleshooting

### Node Won't Start
```bash
# Check logs
docker-compose logs node

# Check if port is in use
netstat -ano | findstr :3030

# Recreate container
docker-compose down
docker-compose up -d --force-recreate node
```

### Build Failures
```bash
# Clean build
docker-compose build --no-cache

# Check Rust version
docker run --rm rust:1.75-bullseye rustc --version
```

### Connection Issues
```bash
# Test from inside container
docker-compose exec node curl http://localhost:3030/status

# Test from host
curl http://localhost:3030/status

# Check network
docker network inspect unykorn-l1-rust_unykorn-network
```

### Database/Volume Issues
```bash
# Remove volumes and restart
docker-compose down -v
docker-compose up -d
```

## Security Notes

⚠️ **IMPORTANT**: The Docker token in this guide is temporary and should be changed immediately after first use.

To revoke and create new token:
1. Go to https://hub.docker.com/settings/security
2. Delete token named "ai"
3. Generate new token with appropriate permissions
4. Update this guide with new token

### Production Security Checklist
- [ ] Change Grafana admin password
- [ ] Use secrets management for tokens
- [ ] Enable TLS for RPC endpoint
- [ ] Set up firewall rules
- [ ] Implement rate limiting
- [ ] Enable audit logging
- [ ] Regular security updates
- [ ] Backup volumes regularly

## Next Steps

1. **Monitor Performance**: Set up Grafana dashboards
2. **Scale**: Add more node instances with load balancer
3. **Add Sectors**: Implement Carbon and AI Agent modules
4. **Persistence**: Configure proper data backups
5. **CI/CD**: Set up automated builds and deployments

## Support

- GitHub Issues: https://github.com/unykorn/uny-L1/issues
- Documentation: https://docs.unykorn.io
- Discord: https://discord.gg/unykorn

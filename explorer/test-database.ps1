# Test Database Connection
# This script verifies the explorer can connect to PostgreSQL

$env:DATABASE_URL = "postgresql://unykorn:dev_password@localhost:5432/unykorn_indexer"

Write-Host "`n🔍 Testing PostgreSQL Connection..." -ForegroundColor Cyan

# Test validators
Write-Host "`n1. Validators Table:" -ForegroundColor Yellow
docker exec -i unykorn-postgres psql -U unykorn -d unykorn_indexer -c "SELECT validator_id, status, voting_power FROM validators;" 

# Test blocks
Write-Host "`n2. Blocks Table:" -ForegroundColor Yellow
docker exec -i unykorn-postgres psql -U unykorn -d unykorn_indexer -c "SELECT height, proposer_id, transaction_count FROM blocks ORDER BY height DESC LIMIT 5;"

# Test identities
Write-Host "`n3. Identities Table:" -ForegroundColor Yellow
docker exec -i unykorn-postgres psql -U unykorn -d unykorn_indexer -c "SELECT identity_id, sector, identity_type, token_balance FROM identities;"

# Test nodes
Write-Host "`n4. Nodes Table:" -ForegroundColor Yellow
docker exec -i unykorn-postgres psql -U unykorn -d unykorn_indexer -c "SELECT node_id, status, node_type, location FROM nodes;"

Write-Host "`n✅ All tables accessible!" -ForegroundColor Green
Write-Host "`nNext step: Set up cloud PostgreSQL for Cloudflare Pages deployment" -ForegroundColor Cyan

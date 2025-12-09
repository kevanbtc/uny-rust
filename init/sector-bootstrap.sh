#!/bin/bash
# Sector Bootstrap Script - Registers initial identities for all sectors

set -e

NODE_URL="${UNYKORN_NODE_URL:-http://unykorn-node:3030}"

echo "Waiting for node to be ready..."
until curl -f "$NODE_URL/status" > /dev/null 2>&1; do
  echo "Node not ready yet, waiting..."
  sleep 2
done

echo "Node is ready! Registering sector identities..."

# ========== ENERGY SECTOR ==========
echo "Registering Energy sector identities..."

curl -X POST "$NODE_URL/identity/register" \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "solar_farm_1.energy",
    "sector": "Energy",
    "metadata": {
      "producer_type": "solar",
      "capacity_kw": 5000,
      "location_zone": "CA-ISO",
      "grid_operator": "PG&E"
    }
  }' || echo "Failed to register solar_farm_1.energy"

curl -X POST "$NODE_URL/identity/register" \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "wind_farm_1.energy",
    "sector": "Energy",
    "metadata": {
      "producer_type": "wind",
      "capacity_kw": 10000,
      "location_zone": "ERCOT",
      "grid_operator": "ERCOT"
    }
  }' || echo "Failed to register wind_farm_1.energy"

# ========== CARBON SECTOR ==========
echo "Registering Carbon sector identities..."

curl -X POST "$NODE_URL/identity/register" \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "reforestation_001.carbon",
    "sector": "Carbon",
    "metadata": {
      "project_type": "reforestation",
      "methodology": "VCS",
      "jurisdiction": "BR",
      "vintage_year": 2024
    }
  }' || echo "Failed to register reforestation_001.carbon"

curl -X POST "$NODE_URL/identity/register" \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "dac_facility_1.carbon",
    "sector": "Carbon",
    "metadata": {
      "project_type": "direct_air_capture",
      "methodology": "Gold_Standard",
      "jurisdiction": "US",
      "vintage_year": 2024
    }
  }' || echo "Failed to register dac_facility_1.carbon"

# ========== EDUCATION SECTOR (Legacy) ==========
echo "Registering Education sector identities..."

curl -X POST "$NODE_URL/identity/register-student" \
  -H "Content-Type: application/json" \
  -d '{
    "student_id": "demo_student.edu",
    "age": 15,
    "grade_level": 10,
    "interests": ["math", "science", "coding"]
  }' || echo "Failed to register demo_student.edu"

# ========== GOVERNANCE SECTOR ==========
echo "Registering Governance sector identities..."

curl -X POST "$NODE_URL/identity/register" \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "dao_treasury.gov",
    "sector": "Governance",
    "metadata": {
      "governance_model": "quadratic_voting",
      "proposal_threshold": 1000000
    }
  }' || echo "Failed to register dao_treasury.gov"

echo "Bootstrap complete! All sector identities registered."

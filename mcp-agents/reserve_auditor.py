#!/usr/bin/env python3
"""
MCP AI Audit Agent - Reserve Verifier

Continuously monitors SSI-USD reserves and validates collateralization ratios.
Alerts when reserves drift below minimum thresholds.
"""

import os
import time
import json
import requests
from datetime import datetime

class ReserveAuditor:
    def __init__(self):
        self.validator_rpc = os.getenv('VALIDATOR_RPC', 'http://localhost:9000')
        self.ipfs_api = os.getenv('IPFS_API', 'http://localhost:5001')
        self.oracle_api = os.getenv('ORACLE_API', 'http://localhost:8080')
        self.audit_interval = int(os.getenv('AUDIT_INTERVAL_SECS', '300'))
        self.alert_threshold = float(os.getenv('ALERT_THRESHOLD_RATIO', '1.05'))
        
    def fetch_current_reserves(self):
        """Fetch current reserve state from validator"""
        try:
            response = requests.get(f"{self.validator_rpc}/api/ssi-usd/reserves")
            return response.json() if response.status_code == 200 else None
        except Exception as e:
            print(f"❌ Failed to fetch reserves: {e}")
            return None
    
    def verify_ipfs_proofs(self, reserve_data):
        """Verify IPFS attestations exist"""
        if not reserve_data or 'ipfs_attestation' not in reserve_data:
            return False
        
        cid = reserve_data['ipfs_attestation']
        try:
            response = requests.post(f"{self.ipfs_api}/api/v0/cat", params={'arg': cid})
            return response.status_code == 200
        except Exception as e:
            print(f"⚠️  IPFS proof verification failed for {cid}: {e}")
            return False
    
    def cross_verify_oracles(self, reserve_value):
        """Cross-check reserve value with oracle consensus"""
        try:
            response = requests.get(f"{self.oracle_api}/api/reserves/consensus")
            if response.status_code != 200:
                return False
            
            oracle_value = response.json().get('verified_value_usd', 0)
            variance = abs(oracle_value - reserve_value) / reserve_value
            return variance < 0.01  # Allow 1% variance
        except Exception as e:
            print(f"⚠️  Oracle verification failed: {e}")
            return False
    
    def audit_cycle(self):
        """Run complete audit cycle"""
        print(f"\n🔍 [{datetime.now().isoformat()}] Starting reserve audit...")
        
        reserves = self.fetch_current_reserves()
        if not reserves:
            print("❌ CRITICAL: Unable to fetch reserve data")
            return
        
        total_reserves = reserves.get('total_reserves_usd', 0)
        circulating_supply = reserves.get('circulating_supply', 0)
        collateral_ratio = reserves.get('collateralization_ratio', 0)
        
        print(f"📊 Total Reserves: ${total_reserves:,.0f}")
        print(f"💰 Circulating Supply: ${circulating_supply:,.0f}")
        print(f"📈 Collateral Ratio: {collateral_ratio * 100:.2f}%")
        
        # Check threshold
        if collateral_ratio < self.alert_threshold:
            print(f"🚨 ALERT: Collateralization below threshold!")
            print(f"   Current: {collateral_ratio * 100:.2f}%")
            print(f"   Minimum: {self.alert_threshold * 100:.2f}%")
        
        # Verify IPFS proofs
        if self.verify_ipfs_proofs(reserves):
            print("✅ IPFS attestations verified")
        else:
            print("❌ IPFS attestation verification failed")
        
        # Cross-verify with oracles
        if self.cross_verify_oracles(total_reserves):
            print("✅ Oracle consensus verified")
        else:
            print("⚠️  Oracle consensus mismatch detected")
        
        print("✅ Audit cycle complete\n")
    
    def run(self):
        """Main audit loop"""
        print("🚀 MCP Reserve Auditor starting...")
        print(f"   Validator RPC: {self.validator_rpc}")
        print(f"   IPFS API: {self.ipfs_api}")
        print(f"   Oracle API: {self.oracle_api}")
        print(f"   Audit Interval: {self.audit_interval}s")
        print(f"   Alert Threshold: {self.alert_threshold * 100}%\n")
        
        while True:
            try:
                self.audit_cycle()
                time.sleep(self.audit_interval)
            except KeyboardInterrupt:
                print("\n👋 Reserve auditor shutting down...")
                break
            except Exception as e:
                print(f"❌ Audit error: {e}")
                time.sleep(30)

if __name__ == '__main__':
    agent = ReserveAuditor()
    agent.run()

#!/usr/bin/env python3
"""
MCP Agent Router - Entry point for all MCP agents

Routes to specific agent based on MCP_AGENT_TYPE environment variable.
"""

import os
import sys

def main():
    agent_type = os.getenv('MCP_AGENT_TYPE', 'reserve_auditor')
    
    print(f"🤖 MCP Agent Router starting...")
    print(f"   Agent Type: {agent_type}\n")
    
    if agent_type == 'reserve_auditor':
        from reserve_auditor import ReserveAuditor
        agent = ReserveAuditor()
        agent.run()
    
    elif agent_type == 'compliance_scanner':
        from compliance_scanner import ComplianceScanner
        agent = ComplianceScanner()
        agent.run()
    
    elif agent_type == 'stress_tester':
        from stress_tester import StressTester
        agent = StressTester()
        agent.run()
    
    elif agent_type == 'fraud_detector':
        from fraud_detector import FraudDetector
        agent = FraudDetector()
        agent.run()
    
    else:
        print(f"❌ Unknown agent type: {agent_type}")
        print("   Valid types: reserve_auditor, compliance_scanner, stress_tester, fraud_detector")
        sys.exit(1)

if __name__ == '__main__':
    main()

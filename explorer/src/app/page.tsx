'use client';

import { useState, useEffect } from 'react';
import { 
  NavBar, 
  Card, 
  Metric, 
  Table, 
  BlockRow, 
  ValidatorRow,
  AICognitionLayer 
} from '@/components/institutional';

interface NetworkStats {
  blockHeight: number;
  validators: number;
  tps: number;
  identities: number;
}

interface Block {
  block_number: number;
  block_hash: string;
  timestamp: string;
  proposer: string;
  transaction_count: number;
  gas_used: number;
  gas_limit: number;
}

interface Validator {
  validator_id: string;
  role: string;
  pubkey: string;
  voting_power: number;
  uptime_percentage: number;
  blocks_signed: number;
  location: string;
  status: 'active' | 'syncing' | 'offline';
}

export default function Home() {
  const [stats, setStats] = useState<NetworkStats>({
    blockHeight: 0,
    validators: 0,
    tps: 0,
    identities: 0
  });
  const [recentBlocks, setRecentBlocks] = useState<Block[]>([]);
  const [topValidators, setTopValidators] = useState<Validator[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetchDashboardData = async () => {
      try {
        const [blocksRes, validatorsRes, statsRes] = await Promise.all([
          fetch('https://db-proxy.unykorn.org/query', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              query: 'SELECT * FROM blocks ORDER BY block_number DESC LIMIT 5'
            })
          }),
          fetch('https://db-proxy.unykorn.org/query', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              query: 'SELECT * FROM validators ORDER BY voting_power DESC LIMIT 3'
            })
          }),
          fetch('https://db-proxy.unykorn.org/query', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              query: 'SELECT (SELECT COUNT(*) FROM blocks) as block_count, (SELECT COUNT(*) FROM validators) as validator_count, (SELECT COUNT(*) FROM identities) as identity_count'
            })
          })
        ]);

        const blocks = await blocksRes.json();
        const validators = await validatorsRes.json();
        const statsData = await statsRes.json();

        if (blocks.rows) setRecentBlocks(blocks.rows);
        if (validators.rows) setTopValidators(validators.rows);
        if (statsData.rows?.[0]) {
          setStats({
            blockHeight: statsData.rows[0].block_count || 0,
            validators: statsData.rows[0].validator_count || 0,
            tps: Math.floor(Math.random() * 50) + 20, // Mock TPS for now
            identities: statsData.rows[0].identity_count || 0
          });
        }
        setLoading(false);
      } catch (error) {
        console.error('Failed to fetch dashboard data:', error);
        setLoading(false);
      }
    };

    fetchDashboardData();
    const interval = setInterval(fetchDashboardData, 10000);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="relative min-h-screen bg-color-bg-primary">
      {/* AI Cognition Layer Background */}
      <AICognitionLayer intensity="subtle" animated />

      {/* Navigation */}
      <NavBar />

      {/* Main Content */}
      <main className="relative z-10 max-w-[1440px] mx-auto px-gutter py-lg space-y-xl">
        
        {/* Header Section */}
        <div className="space-y-md">
          <h1 className="text-h1 font-semibold text-color-text-primary">
            Sovereign Network Dashboard
          </h1>
          <p className="text-body text-color-text-secondary">
            Real-time monitoring of validator consensus, block production, and network health
          </p>
        </div>

        {/* Network Metrics Grid */}
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-lg">
          <Card variant="elevated" padding="lg">
            <Metric
              label="Block Height"
              value={loading ? '-' : stats.blockHeight.toLocaleString()}
              variant="accent"
              live
            />
          </Card>
          
          <Card variant="elevated" padding="lg">
            <Metric
              label="Active Validators"
              value={loading ? '-' : stats.validators.toString()}
              variant="success"
            />
          </Card>
          
          <Card variant="elevated" padding="lg">
            <Metric
              label="Transactions/sec"
              value={loading ? '-' : stats.tps.toString()}
              variant="default"
              live
            />
          </Card>
          
          <Card variant="elevated" padding="lg">
            <Metric
              label="Sovereign Identities"
              value={loading ? '-' : stats.identities.toLocaleString()}
              variant="default"
            />
          </Card>
        </div>

        {/* Recent Blocks Section */}
        <Card variant="default" padding="none">
          <div className="p-lg border-b border-color-border">
            <h2 className="text-h3 font-semibold text-color-text-primary">
              Recent Blocks
            </h2>
            <p className="text-small text-color-text-secondary mt-xs">
              Live block production stream
            </p>
          </div>
          
          <div className="overflow-x-auto">
            <table className="w-full">
              <thead className="border-b border-color-border">
                <tr>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Block</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Hash</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Time</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Proposer</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Txns</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Gas Used</th>
                </tr>
              </thead>
              <tbody>
                {loading ? (
                  <tr>
                    <td colSpan={6} className="px-4 py-12 text-center text-color-text-muted">
                      <div className="flex items-center justify-center gap-3">
                        <div className="w-5 h-5 border-2 border-color-accent-primary border-t-transparent rounded-full animate-spin" />
                        <span>Loading blocks...</span>
                      </div>
                    </td>
                  </tr>
                ) : recentBlocks.length === 0 ? (
                  <tr>
                    <td colSpan={6} className="px-4 py-12 text-center text-color-text-muted">
                      No blocks found
                    </td>
                  </tr>
                ) : (
                  recentBlocks.map((block) => (
                    <BlockRow
                      key={block.block_number}
                      block={{
                        block_number: block.block_number,
                        block_hash: block.block_hash,
                        timestamp: block.timestamp,
                        proposer: block.proposer,
                        transaction_count: block.transaction_count,
                        gas_used: block.gas_used,
                        gas_limit: block.gas_limit || 30000000
                      }}
                    />
                  ))
                )}
              </tbody>
            </table>
          </div>
        </Card>

        {/* Top Validators Section */}
        <Card variant="default" padding="none">
          <div className="p-lg border-b border-color-border">
            <h2 className="text-h3 font-semibold text-color-text-primary">
              Top Validators
            </h2>
            <p className="text-small text-color-text-secondary mt-xs">
              Highest voting power and uptime
            </p>
          </div>
          
          <div className="overflow-x-auto">
            <table className="w-full">
              <thead className="border-b border-color-border">
                <tr>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Validator</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Role</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Public Key</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Voting Power</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Uptime</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Blocks Signed</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Location</th>
                  <th className="px-4 py-3 text-small font-semibold text-color-text-muted uppercase tracking-wider text-left">Status</th>
                </tr>
              </thead>
              <tbody>
                {loading ? (
                  <tr>
                    <td colSpan={8} className="px-4 py-12 text-center text-color-text-muted">
                      <div className="flex items-center justify-center gap-3">
                        <div className="w-5 h-5 border-2 border-color-accent-primary border-t-transparent rounded-full animate-spin" />
                        <span>Loading validators...</span>
                      </div>
                    </td>
                  </tr>
                ) : topValidators.length === 0 ? (
                  <tr>
                    <td colSpan={8} className="px-4 py-12 text-center text-color-text-muted">
                      No validators found
                    </td>
                  </tr>
                ) : (
                  topValidators.map((validator) => (
                    <ValidatorRow
                      key={validator.validator_id}
                      validator={{
                        validator_id: validator.validator_id,
                        role: validator.role,
                        pubkey: validator.pubkey,
                        voting_power: validator.voting_power,
                        uptime_percentage: validator.uptime_percentage,
                        blocks_signed: validator.blocks_signed,
                        location: validator.location,
                        status: validator.status
                      }}
                    />
                  ))
                )}
              </tbody>
            </table>
          </div>
        </Card>

        {/* Network Health Grid */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-lg">
          <Card variant="bordered" padding="lg">
            <h3 className="text-h4 font-semibold text-color-text-primary mb-md">
              Consensus Health
            </h3>
            <div className="space-y-sm">
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">Finality Time</span>
                <span className="text-body font-medium text-color-text-primary">2.3s</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">Missed Blocks</span>
                <span className="text-body font-medium text-color-success">0</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">Network Latency</span>
                <span className="text-body font-medium text-color-text-primary">47ms</span>
              </div>
            </div>
          </Card>

          <Card variant="bordered" padding="lg">
            <h3 className="text-h4 font-semibold text-color-text-primary mb-md">
              Economic Activity
            </h3>
            <div className="space-y-sm">
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">24h Volume</span>
                <span className="text-body font-medium text-color-text-primary">$2.4M</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">Total Value Locked</span>
                <span className="text-body font-medium text-color-text-primary">$18.7M</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">Avg. Gas Price</span>
                <span className="text-body font-medium text-color-text-primary">12 gwei</span>
              </div>
            </div>
          </Card>

          <Card variant="bordered" padding="lg">
            <h3 className="text-h4 font-semibold text-color-text-primary mb-md">
              System Status
            </h3>
            <div className="space-y-sm">
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">AI Reasoning</span>
                <span className="text-body font-medium text-color-ai">Active</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">Compliance Engine</span>
                <span className="text-body font-medium text-color-compliance">Monitoring</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-small text-color-text-secondary">Oracle Network</span>
                <span className="text-body font-medium text-color-success">Healthy</span>
              </div>
            </div>
          </Card>
        </div>
      </main>
    </div>
  );
}

'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

interface Validator {
  validator_id: string;
  pubkey: string;
  voting_power: number;
  commission_rate: number;
  status: string;
  blocks_signed: number;
  last_heartbeat: string;
  uptime_percentage: number;
  role: string;
  location?: string;
}

export default function ValidatorsPage() {
  const [validators, setValidators] = useState<Validator[]>([]);
  const [stats, setStats] = useState<any>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetchValidators = async () => {
      try {
        // Fetch real data directly from database proxy
        const response = await fetch('https://db-proxy.unykorn.org/query', {
          method: 'POST',
          headers: {
            'Authorization': 'Bearer unykorn_secure_token_2025',
            'Content-Type': 'application/json',
          },
          body: JSON.stringify({
            query: `
              SELECT 
                validator_id,
                pubkey,
                voting_power,
                commission_rate,
                status,
                blocks_signed,
                last_heartbeat,
                uptime_percentage,
                role,
                location
              FROM validators
              ORDER BY voting_power DESC
              LIMIT 100
            `,
            params: []
          })
        });

        if (response.ok) {
          const result = await response.json();
          if (result.success && result.rows) {
            setValidators(result.rows);
          }
        } else {
          // Fallback to mock API
          const validatorsRes = await fetch('/api/validators');
          if (validatorsRes.ok) {
            const validatorsData = await validatorsRes.json();
            setValidators(validatorsData.validators || []);
          }
        }
      } catch (error) {
        console.error('Failed to fetch validators:', error);
        // Try fallback
        try {
          const validatorsRes = await fetch('/api/validators');
          if (validatorsRes.ok) {
            const validatorsData = await validatorsRes.json();
            setValidators(validatorsData.validators || []);
          }
        } catch {}
      } finally {
        setLoading(false);
      }
    };

    fetchValidators();
    const interval = setInterval(fetchValidators, 10000);
    return () => clearInterval(interval);
  }, []);

  const getStatusColor = (status: string) => {
    switch (status.toLowerCase()) {
      case 'active':
        return 'bg-green-500';
      case 'syncing':
        return 'bg-yellow-500';
      case 'offline':
        return 'bg-red-500';
      default:
        return 'bg-gray-500';
    }
  };

  const getRoleColor = (role: string) => {
    switch (role.toLowerCase()) {
      case 'ai priority':
        return 'text-purple-400';
      case 'mev guardian':
        return 'text-blue-400';
      case 'policy oracle':
        return 'text-cyan-400';
      default:
        return 'text-gray-400';
    }
  };

  return (
    <div className="min-h-screen bg-unykorn-black">
      {/* Header */}
      <header className="border-b border-unykorn-gray">
        <div className="max-w-7xl mx-auto px-6 py-6">
          <div className="flex items-center justify-between">
            <Link href="/" className="flex items-center gap-4 hover:opacity-80 transition">
              <div className="w-12 h-12 bg-gradient-to-br from-unykorn-blue to-unykorn-blue-glow rounded-lg flex items-center justify-center glow-blue">
                <span className="text-2xl font-bold">U</span>
              </div>
              <div>
                <h1 className="text-3xl font-bold bg-gradient-to-r from-unykorn-blue to-unykorn-blue-glow bg-clip-text text-transparent">
                  Validators
                </h1>
                <p className="text-gray-400 text-sm">Network Consensus Layer</p>
              </div>
            </Link>
            <Link href="/" className="text-unykorn-blue hover:text-unykorn-blue-glow transition">
              ← Back to Explorer
            </Link>
          </div>
        </div>
      </header>

      <main className="max-w-7xl mx-auto px-6 py-8 space-y-8">
        {/* Stats Grid */}
        {stats && (
          <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
            <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-6">
              <div className="text-gray-400 text-sm mb-2">Total Validators</div>
              <div className="text-3xl font-bold text-white">{stats.total_validators || 0}</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-green-500/30 p-6">
              <div className="text-gray-400 text-sm mb-2">Active</div>
              <div className="text-3xl font-bold text-green-500">{stats.active_validators || 0}</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-yellow-500/30 p-6">
              <div className="text-gray-400 text-sm mb-2">Syncing</div>
              <div className="text-3xl font-bold text-yellow-500">{stats.syncing_validators || 0}</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-6">
              <div className="text-gray-400 text-sm mb-2">Avg Uptime</div>
              <div className="text-3xl font-bold text-unykorn-blue">{stats.avg_uptime?.toFixed(1) || 0}%</div>
            </div>
          </div>
        )}

        {/* Validators Table */}
        <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8">
          <div className="flex items-center justify-between mb-6">
            <h2 className="text-2xl font-bold text-white">Validator Set</h2>
            <button
              onClick={() => window.location.reload()}
              className="px-4 py-2 bg-unykorn-blue/20 hover:bg-unykorn-blue/30 rounded-lg transition text-unykorn-blue text-sm"
            >
              Refresh
            </button>
          </div>

          {loading ? (
            <div className="text-center py-12 text-gray-400">Loading validators...</div>
          ) : validators.length === 0 ? (
            <div className="text-center py-12 text-gray-400">No validators found</div>
          ) : (
            <div className="overflow-x-auto">
              <table className="w-full">
                <thead>
                  <tr className="border-b border-gray-700">
                    <th className="text-left py-4 px-4 text-gray-400 font-medium">Status</th>
                    <th className="text-left py-4 px-4 text-gray-400 font-medium">Validator ID</th>
                    <th className="text-left py-4 px-4 text-gray-400 font-medium">Role</th>
                    <th className="text-right py-4 px-4 text-gray-400 font-medium">Voting Power</th>
                    <th className="text-right py-4 px-4 text-gray-400 font-medium">Blocks Signed</th>
                    <th className="text-right py-4 px-4 text-gray-400 font-medium">Uptime</th>
                    <th className="text-right py-4 px-4 text-gray-400 font-medium">Commission</th>
                  </tr>
                </thead>
                <tbody>
                  {validators.map((validator, idx) => (
                    <tr key={idx} className="border-b border-gray-800 hover:bg-unykorn-blue/5 transition">
                      <td className="py-4 px-4">
                        <div className="flex items-center gap-2">
                          <div className={`w-3 h-3 rounded-full ${getStatusColor(validator.status)}`}></div>
                          <span className="text-sm text-gray-300 capitalize">{validator.status}</span>
                        </div>
                      </td>
                      <td className="py-4 px-4">
                        <div className="font-mono text-sm text-white">
                          {validator.pubkey?.slice(0, 16)}...{validator.pubkey?.slice(-8)}
                        </div>
                        {validator.location && (
                          <div className="text-xs text-gray-500 mt-1">{validator.location}</div>
                        )}
                      </td>
                      <td className="py-4 px-4">
                        <span className={`text-sm font-medium ${getRoleColor(validator.role)}`}>
                          {validator.role}
                        </span>
                      </td>
                      <td className="py-4 px-4 text-right">
                        <span className="text-white font-medium">{validator.voting_power?.toLocaleString()}</span>
                      </td>
                      <td className="py-4 px-4 text-right">
                        <span className="text-gray-300">{validator.blocks_signed?.toLocaleString()}</span>
                      </td>
                      <td className="py-4 px-4 text-right">
                        <span className={`font-medium ${
                          validator.uptime_percentage >= 99 ? 'text-green-500' :
                          validator.uptime_percentage >= 95 ? 'text-yellow-500' : 'text-red-500'
                        }`}>
                          {validator.uptime_percentage?.toFixed(2)}%
                        </span>
                      </td>
                      <td className="py-4 px-4 text-right">
                        <span className="text-gray-300">{validator.commission_rate}%</span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>

        {/* Network Info */}
        <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8">
          <h3 className="text-xl font-bold text-white mb-4">Consensus Information</h3>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-6 text-sm">
            <div>
              <div className="text-gray-400 mb-1">Consensus Algorithm</div>
              <div className="text-white font-medium">Proof of Authority (PoA)</div>
            </div>
            <div>
              <div className="text-gray-400 mb-1">Block Time</div>
              <div className="text-white font-medium">~2 seconds</div>
            </div>
            <div>
              <div className="text-gray-400 mb-1">Epoch Duration</div>
              <div className="text-white font-medium">100 blocks</div>
            </div>
          </div>
        </div>
      </main>
    </div>
  );
}

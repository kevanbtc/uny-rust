'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

interface Identity {
  identity_id: string;
  identity_type: string;
  controller: string;
  vault_balance: number;
  ai_dna_version: string;
  reputation_score: number;
  sector: string;
  compliance_status: string;
  created_at: string;
  last_active: string;
  metadata?: any;
}

export default function IdentitiesPage() {
  const [identities, setIdentities] = useState<Identity[]>([]);
  const [stats, setStats] = useState<any>(null);
  const [loading, setLoading] = useState(true);
  const [selectedIdentity, setSelectedIdentity] = useState<Identity | null>(null);
  const [filter, setFilter] = useState<string>('all');

  useEffect(() => {
    const fetchIdentities = async () => {
      try {
        // Fetch real data directly from database proxy
        const query = filter !== 'all'
          ? `SELECT * FROM identities WHERE identity_type = $1 ORDER BY created_at DESC LIMIT 50`
          : `SELECT * FROM identities ORDER BY created_at DESC LIMIT 50`;

        const response = await fetch('https://db-proxy.unykorn.org/query', {
          method: 'POST',
          headers: {
            'Authorization': 'Bearer unykorn_secure_token_2025',
            'Content-Type': 'application/json',
          },
          body: JSON.stringify({
            query,
            params: filter !== 'all' ? [filter] : []
          })
        });

        const statsResponse = await fetch('https://db-proxy.unykorn.org/query', {
          method: 'POST',
          headers: {
            'Authorization': 'Bearer unykorn_secure_token_2025',
            'Content-Type': 'application/json',
          },
          body: JSON.stringify({
            query: `
              SELECT 
                COUNT(*) as total_identities,
                COUNT(DISTINCT identity_type) as unique_types,
                SUM(vault_balance) as total_vault_balance
              FROM identities
            `,
            params: []
          })
        });

        if (response.ok) {
          const result = await response.json();
          if (result.success && result.rows) {
            setIdentities(result.rows);
          }
        } else {
          // Fallback to mock API
          const identitiesRes = await fetch(`/api/identities?filter=${filter}`);
          if (identitiesRes.ok) {
            const data = await identitiesRes.json();
            setIdentities(data.identities || []);
          }
        }

        if (statsResponse.ok) {
          const result = await statsResponse.json();
          if (result.success && result.rows && result.rows[0]) {
            setStats(result.rows[0]);
          }
        }
      } catch (error) {
        console.error('Failed to fetch identities:', error);
        // Try fallback
        try {
          const identitiesRes = await fetch(`/api/identities?filter=${filter}`);
          if (identitiesRes.ok) {
            const data = await identitiesRes.json();
            setIdentities(data.identities || []);
          }
        } catch {}
      } finally {
        setLoading(false);
      }
    };

    fetchIdentities();
    const interval = setInterval(fetchIdentities, 10000);
    return () => clearInterval(interval);
  }, [filter]);

  const getTypeColor = (type: string) => {
    switch (type.toLowerCase()) {
      case 'energy':
        return 'bg-yellow-500/20 text-yellow-500 border-yellow-500/30';
      case 'agent':
        return 'bg-purple-500/20 text-purple-500 border-purple-500/30';
      case 'private':
        return 'bg-blue-500/20 text-blue-500 border-blue-500/30';
      case 'carbon':
        return 'bg-green-500/20 text-green-500 border-green-500/30';
      default:
        return 'bg-gray-500/20 text-gray-500 border-gray-500/30';
    }
  };

  const getComplianceColor = (status: string) => {
    switch (status.toLowerCase()) {
      case 'approved':
        return 'text-green-500';
      case 'pending':
        return 'text-yellow-500';
      case 'rejected':
        return 'text-red-500';
      default:
        return 'text-gray-500';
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
                  Identities
                </h1>
                <p className="text-gray-400 text-sm">Sovereign Digital Identities</p>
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
              <div className="text-gray-400 text-sm mb-2">Total Identities</div>
              <div className="text-3xl font-bold text-white">{stats.total_identities || 0}</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-yellow-500/30 p-6">
              <div className="text-gray-400 text-sm mb-2">.energy</div>
              <div className="text-3xl font-bold text-yellow-500">{stats.energy_count || 0}</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-purple-500/30 p-6">
              <div className="text-gray-400 text-sm mb-2">.agent</div>
              <div className="text-3xl font-bold text-purple-500">{stats.agent_count || 0}</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-blue-500/30 p-6">
              <div className="text-gray-400 text-sm mb-2">.private</div>
              <div className="text-3xl font-bold text-blue-500">{stats.private_count || 0}</div>
            </div>
          </div>
        )}

        {/* Filter Tabs */}
        <div className="flex gap-2 overflow-x-auto pb-2">
          {['all', 'energy', 'agent', 'private', 'carbon'].map((f) => (
            <button
              key={f}
              onClick={() => setFilter(f)}
              className={`px-4 py-2 rounded-lg transition whitespace-nowrap ${
                filter === f
                  ? 'bg-unykorn-blue text-white'
                  : 'bg-unykorn-gray text-gray-400 hover:bg-unykorn-blue/20'
              }`}
            >
              {f.charAt(0).toUpperCase() + f.slice(1)}
            </button>
          ))}
        </div>

        {/* Identities Grid */}
        <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8">
          <div className="flex items-center justify-between mb-6">
            <h2 className="text-2xl font-bold text-white">Registered Identities</h2>
            <button
              onClick={() => window.location.reload()}
              className="px-4 py-2 bg-unykorn-blue/20 hover:bg-unykorn-blue/30 rounded-lg transition text-unykorn-blue text-sm"
            >
              Refresh
            </button>
          </div>

          {loading ? (
            <div className="text-center py-12 text-gray-400">Loading identities...</div>
          ) : identities.length === 0 ? (
            <div className="text-center py-12 text-gray-400">No identities found</div>
          ) : (
            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              {identities.map((identity) => (
                <div
                  key={identity.identity_id}
                  onClick={() => setSelectedIdentity(identity)}
                  className="bg-unykorn-black rounded-xl border border-gray-800 p-6 hover:border-unykorn-blue/50 transition cursor-pointer"
                >
                  <div className="flex items-start justify-between mb-4">
                    <div className="flex-1">
                      <div className="text-white font-bold text-lg mb-2">{identity.identity_id}</div>
                      <div className={`inline-block px-3 py-1 rounded-lg text-xs font-medium border ${getTypeColor(identity.identity_type)}`}>
                        .{identity.identity_type}
                      </div>
                    </div>
                    <div className={`text-sm font-medium ${getComplianceColor(identity.compliance_status)}`}>
                      {identity.compliance_status}
                    </div>
                  </div>

                  <div className="space-y-3 text-sm">
                    <div className="flex justify-between">
                      <span className="text-gray-400">Sector</span>
                      <span className="text-white font-medium">{identity.sector}</span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-gray-400">Vault Balance</span>
                      <span className="text-unykorn-blue font-medium">{identity.vault_balance?.toLocaleString()} UNY</span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-gray-400">Reputation</span>
                      <span className="text-green-500 font-medium">{identity.reputation_score}</span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-gray-400">AI-DNA</span>
                      <span className="text-purple-400 font-mono text-xs">{identity.ai_dna_version}</span>
                    </div>
                  </div>

                  <div className="mt-4 pt-4 border-t border-gray-800">
                    <div className="text-gray-400 text-xs mb-1">Controller</div>
                    <div className="font-mono text-xs text-gray-500 break-all">
                      {identity.controller?.slice(0, 20)}...{identity.controller?.slice(-10)}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Identity Details Modal */}
        {selectedIdentity && (
          <div
            className="fixed inset-0 bg-black/80 flex items-center justify-center p-6 z-50"
            onClick={() => setSelectedIdentity(null)}
          >
            <div
              className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8 max-w-3xl w-full max-h-[80vh] overflow-y-auto"
              onClick={(e) => e.stopPropagation()}
            >
              <div className="flex items-center justify-between mb-6">
                <h3 className="text-2xl font-bold text-white">{selectedIdentity.identity_id}</h3>
                <button
                  onClick={() => setSelectedIdentity(null)}
                  className="text-gray-400 hover:text-white transition text-2xl"
                >
                  ×
                </button>
              </div>

              <div className="space-y-6">
                <div className="grid grid-cols-2 gap-4">
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Type</div>
                    <div className={`inline-block px-3 py-1 rounded-lg text-sm font-medium border ${getTypeColor(selectedIdentity.identity_type)}`}>
                      .{selectedIdentity.identity_type}
                    </div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Compliance Status</div>
                    <div className={`text-sm font-bold ${getComplianceColor(selectedIdentity.compliance_status)}`}>
                      {selectedIdentity.compliance_status}
                    </div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Sector</div>
                    <div className="text-white font-medium">{selectedIdentity.sector}</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Vault Balance</div>
                    <div className="text-unykorn-blue font-bold">{selectedIdentity.vault_balance?.toLocaleString()} UNY</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Reputation Score</div>
                    <div className="text-green-500 font-bold">{selectedIdentity.reputation_score}</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">AI-DNA Version</div>
                    <div className="text-purple-400 font-mono text-sm">{selectedIdentity.ai_dna_version}</div>
                  </div>
                  <div className="col-span-2">
                    <div className="text-gray-400 text-sm mb-1">Controller Address</div>
                    <div className="font-mono text-xs text-white break-all bg-unykorn-black p-3 rounded-lg">
                      {selectedIdentity.controller}
                    </div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Created</div>
                    <div className="text-white text-sm">{new Date(selectedIdentity.created_at).toLocaleString()}</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Last Active</div>
                    <div className="text-white text-sm">{new Date(selectedIdentity.last_active).toLocaleString()}</div>
                  </div>
                </div>

                {selectedIdentity.metadata && (
                  <div>
                    <div className="text-gray-400 text-sm mb-2">Metadata</div>
                    <pre className="bg-unykorn-black p-4 rounded-lg text-xs text-gray-300 overflow-x-auto">
                      {JSON.stringify(selectedIdentity.metadata, null, 2)}
                    </pre>
                  </div>
                )}
              </div>
            </div>
          </div>
        )}
      </main>
    </div>
  );
}

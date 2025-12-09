'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

interface Vault {
  vault_id: string;
  owner_identity: string;
  token_balance: number;
  bond_balance: number;
  stable_balance: number;
  total_value_usd: number;
  last_conversion: string;
  lifetime_yield: number;
  status: string;
}

export default function VaultsPage() {
  const [vaults, setVaults] = useState<Vault[]>([]);
  const [stats, setStats] = useState<any>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetchVaults = async () => {
      try {
        const [vaultsRes, statsRes] = await Promise.all([
          fetch('/api/vaults'),
          fetch('/api/vaults/stats'),
        ]);
        
        if (vaultsRes.ok) {
          const data = await vaultsRes.json();
          setVaults(data.vaults || []);
        }
        
        if (statsRes.ok) {
          const data = await statsRes.json();
          setStats(data);
        }
      } catch (error) {
        console.error('Failed to fetch vaults:', error);
      } finally {
        setLoading(false);
      }
    };

    fetchVaults();
    const interval = setInterval(fetchVaults, 10000);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="min-h-screen bg-unykorn-black">
      <header className="border-b border-unykorn-gray">
        <div className="max-w-7xl mx-auto px-6 py-6">
          <div className="flex items-center justify-between">
            <Link href="/" className="flex items-center gap-4 hover:opacity-80 transition">
              <div className="w-12 h-12 bg-gradient-to-br from-unykorn-blue to-unykorn-blue-glow rounded-lg flex items-center justify-center glow-blue">
                <span className="text-2xl font-bold">U</span>
              </div>
              <div>
                <h1 className="text-3xl font-bold bg-gradient-to-r from-unykorn-blue to-unykorn-blue-glow bg-clip-text text-transparent">
                  Vaults
                </h1>
                <p className="text-gray-400 text-sm">Asset Management Layer</p>
              </div>
            </Link>
            <Link href="/" className="text-unykorn-blue hover:text-unykorn-blue-glow transition">
              ← Back to Explorer
            </Link>
          </div>
        </div>
      </header>

      <main className="max-w-7xl mx-auto px-6 py-8 space-y-8">
        {stats && (
          <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
            <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-6">
              <div className="text-gray-400 text-sm mb-2">Total Vaults</div>
              <div className="text-3xl font-bold text-white">{stats.total_vaults || 0}</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-green-500/30 p-6">
              <div className="text-gray-400 text-sm mb-2">Total Value Locked</div>
              <div className="text-3xl font-bold text-green-500">${stats.total_tvl?.toLocaleString() || 0}</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-yellow-500/30 p-6">
              <div className="text-gray-400 text-sm mb-2">Avg Yield</div>
              <div className="text-3xl font-bold text-yellow-500">{stats.avg_yield?.toFixed(2) || 0}%</div>
            </div>
            <div className="bg-unykorn-gray rounded-2xl border border-blue-500/30 p-6">
              <div className="text-gray-400 text-sm mb-2">Active Vaults</div>
              <div className="text-3xl font-bold text-blue-500">{stats.active_vaults || 0}</div>
            </div>
          </div>
        )}

        <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8">
          <h2 className="text-2xl font-bold text-white mb-6">Active Vaults</h2>

          {loading ? (
            <div className="text-center py-12 text-gray-400">Loading vaults...</div>
          ) : vaults.length === 0 ? (
            <div className="text-center py-12 text-gray-400">No vaults found</div>
          ) : (
            <div className="space-y-4">
              {vaults.map((vault) => (
                <div
                  key={vault.vault_id}
                  className="bg-unykorn-black rounded-xl border border-gray-800 p-6 hover:border-unykorn-blue/50 transition"
                >
                  <div className="flex items-start justify-between mb-4">
                    <div>
                      <div className="text-white font-bold text-lg mb-1">{vault.vault_id}</div>
                      <div className="text-gray-500 text-sm">Owner: {vault.owner_identity}</div>
                    </div>
                    <div className="text-right">
                      <div className="text-gray-400 text-xs mb-1">Total Value</div>
                      <div className="text-green-500 font-bold text-xl">${vault.total_value_usd?.toLocaleString()}</div>
                    </div>
                  </div>

                  <div className="grid grid-cols-4 gap-4 text-sm">
                    <div>
                      <div className="text-gray-400 mb-1">Tokens</div>
                      <div className="text-white font-medium">{vault.token_balance?.toLocaleString()} UNY</div>
                    </div>
                    <div>
                      <div className="text-gray-400 mb-1">Bonds</div>
                      <div className="text-blue-400 font-medium">{vault.bond_balance?.toLocaleString()} BOND</div>
                    </div>
                    <div>
                      <div className="text-gray-400 mb-1">Stables</div>
                      <div className="text-green-400 font-medium">${vault.stable_balance?.toLocaleString()}</div>
                    </div>
                    <div>
                      <div className="text-gray-400 mb-1">Lifetime Yield</div>
                      <div className="text-yellow-400 font-medium">{vault.lifetime_yield?.toFixed(2)}%</div>
                    </div>
                  </div>

                  <div className="mt-4 pt-4 border-t border-gray-800 flex items-center justify-between text-xs">
                    <span className="text-gray-500">Last conversion: {new Date(vault.last_conversion).toLocaleString()}</span>
                    <span className={`px-3 py-1 rounded-lg ${vault.status === 'Active' ? 'bg-green-500/20 text-green-500' : 'bg-gray-500/20 text-gray-500'}`}>
                      {vault.status}
                    </span>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </main>
    </div>
  );
}

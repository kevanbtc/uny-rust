'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

interface Sector {
  sector_name: string;
  total_volume: number;
  active_identities: number;
  total_transactions: number;
  avg_transaction_value: number;
  status: string;
  description: string;
}

export default function SectorsPage() {
  const [sectors, setSectors] = useState<Sector[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetchSectors = async () => {
      try {
        const res = await fetch('/api/sectors');
        if (res.ok) {
          const data = await res.json();
          setSectors(data.sectors || []);
        }
      } catch (error) {
        console.error('Failed to fetch sectors:', error);
      } finally {
        setLoading(false);
      }
    };

    fetchSectors();
    const interval = setInterval(fetchSectors, 15000);
    return () => clearInterval(interval);
  }, []);

  const getSectorIcon = (name: string) => {
    switch (name.toLowerCase()) {
      case 'energy': return '⚡';
      case 'carbon': return '🌱';
      case 'ai': return '🤖';
      case 'finance': return '💰';
      case 'identity': return '🆔';
      default: return '📊';
    }
  };

  const getSectorColor = (name: string) => {
    switch (name.toLowerCase()) {
      case 'energy': return 'border-yellow-500/30 bg-yellow-500/10';
      case 'carbon': return 'border-green-500/30 bg-green-500/10';
      case 'ai': return 'border-purple-500/30 bg-purple-500/10';
      case 'finance': return 'border-blue-500/30 bg-blue-500/10';
      case 'identity': return 'border-cyan-500/30 bg-cyan-500/10';
      default: return 'border-gray-500/30 bg-gray-500/10';
    }
  };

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
                  Sectors
                </h1>
                <p className="text-gray-400 text-sm">Multi-Sector Economy</p>
              </div>
            </Link>
            <Link href="/" className="text-unykorn-blue hover:text-unykorn-blue-glow transition">
              ← Back to Explorer
            </Link>
          </div>
        </div>
      </header>

      <main className="max-w-7xl mx-auto px-6 py-8 space-y-8">
        {loading ? (
          <div className="text-center py-12 text-gray-400">Loading sectors...</div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            {sectors.map((sector) => (
              <div key={sector.sector_name} className={`rounded-2xl border p-8 ${getSectorColor(sector.sector_name)}`}>
                <div className="flex items-start justify-between mb-4">
                  <div className="flex items-center gap-4">
                    <div className="text-5xl">{getSectorIcon(sector.sector_name)}</div>
                    <div>
                      <h3 className="text-2xl font-bold text-white mb-1">{sector.sector_name}</h3>
                      <p className="text-gray-400 text-sm">{sector.description}</p>
                    </div>
                  </div>
                  <span className={`px-3 py-1 rounded-lg text-xs font-medium ${sector.status === 'Active' ? 'bg-green-500/20 text-green-500' : 'bg-gray-500/20 text-gray-500'}`}>
                    {sector.status}
                  </span>
                </div>

                <div className="grid grid-cols-2 gap-4 mt-6">
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Total Volume</div>
                    <div className="text-white font-bold text-xl">{sector.total_volume?.toLocaleString()} UNY</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Active Identities</div>
                    <div className="text-white font-bold text-xl">{sector.active_identities}</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Transactions</div>
                    <div className="text-white font-bold text-xl">{sector.total_transactions}</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Avg Value</div>
                    <div className="text-white font-bold text-xl">{sector.avg_transaction_value?.toLocaleString()} UNY</div>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </main>
    </div>
  );
}

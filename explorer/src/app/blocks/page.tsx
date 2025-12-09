'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

interface Block {
  block_number: number;
  block_hash: string;
  timestamp: string;
  proposer: string;
  transaction_count: number;
  gas_used: number;
  gas_limit: number;
  size_bytes: number;
}

export default function BlocksPage() {
  const [blocks, setBlocks] = useState<Block[]>([]);
  const [loading, setLoading] = useState(true);
  const [selectedBlock, setSelectedBlock] = useState<Block | null>(null);

  useEffect(() => {
    const fetchBlocks = async () => {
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
                height as block_number,
                block_hash,
                timestamp,
                proposer_id as proposer,
                transaction_count,
                gas_used,
                gas_limit,
                size_bytes
              FROM blocks
              ORDER BY height DESC
              LIMIT 20
            `,
            params: []
          })
        });

        if (response.ok) {
          const result = await response.json();
          if (result.success && result.rows) {
            setBlocks(result.rows);
          }
        } else {
          // Fallback to mock API if database unavailable
          const res = await fetch('/api/blocks?limit=20');
          if (res.ok) {
            const data = await res.json();
            setBlocks(data.blocks || []);
          }
        }
      } catch (error) {
        console.error('Failed to fetch blocks:', error);
        // Try fallback
        try {
          const res = await fetch('/api/blocks?limit=20');
          if (res.ok) {
            const data = await res.json();
            setBlocks(data.blocks || []);
          }
        } catch {}
      } finally {
        setLoading(false);
      }
    };

    fetchBlocks();
    const interval = setInterval(fetchBlocks, 3000);
    return () => clearInterval(interval);
  }, []);

  const formatTimestamp = (timestamp: string) => {
    const date = new Date(timestamp);
    const now = new Date();
    const diff = Math.floor((now.getTime() - date.getTime()) / 1000);
    
    if (diff < 60) return `${diff}s ago`;
    if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
    return date.toLocaleString();
  };

  const getGasUsageColor = (used: number, limit: number) => {
    const percentage = (used / limit) * 100;
    if (percentage > 80) return 'text-red-500';
    if (percentage > 50) return 'text-yellow-500';
    return 'text-green-500';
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
                  Blocks
                </h1>
                <p className="text-gray-400 text-sm">Live Block Production</p>
              </div>
            </Link>
            <Link href="/" className="text-unykorn-blue hover:text-unykorn-blue-glow transition">
              ← Back to Explorer
            </Link>
          </div>
        </div>
      </header>

      <main className="max-w-7xl mx-auto px-6 py-8 space-y-8">
        {/* Blocks Table */}
        <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8">
          <div className="flex items-center justify-between mb-6">
            <h2 className="text-2xl font-bold text-white">Recent Blocks</h2>
            <div className="flex items-center gap-2 px-4 py-2 bg-green-500/20 rounded-lg border border-green-500/30">
              <div className="w-2 h-2 bg-green-500 rounded-full animate-pulse"></div>
              <span className="text-sm text-green-500">Live</span>
            </div>
          </div>

          {loading ? (
            <div className="text-center py-12 text-gray-400">Loading blocks...</div>
          ) : blocks.length === 0 ? (
            <div className="text-center py-12 text-gray-400">No blocks found</div>
          ) : (
            <div className="space-y-4">
              {blocks.map((block) => (
                <div
                  key={block.block_number}
                  onClick={() => setSelectedBlock(block)}
                  className="bg-unykorn-black rounded-xl border border-gray-800 p-6 hover:border-unykorn-blue/50 transition cursor-pointer"
                >
                  <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
                    {/* Block Number */}
                    <div>
                      <div className="text-gray-400 text-xs mb-1">Block</div>
                      <div className="text-unykorn-blue font-bold text-lg">#{block.block_number}</div>
                      <div className="text-gray-500 text-xs mt-1">{formatTimestamp(block.timestamp)}</div>
                    </div>

                    {/* Proposer */}
                    <div>
                      <div className="text-gray-400 text-xs mb-1">Proposer</div>
                      <div className="font-mono text-sm text-white">
                        {block.proposer?.slice(0, 10)}...{block.proposer?.slice(-6)}
                      </div>
                    </div>

                    {/* Transactions */}
                    <div>
                      <div className="text-gray-400 text-xs mb-1">Transactions</div>
                      <div className="text-white font-medium">{block.transaction_count} txs</div>
                      <div className="text-gray-500 text-xs mt-1">{(block.size_bytes / 1024).toFixed(2)} KB</div>
                    </div>

                    {/* Gas Usage */}
                    <div>
                      <div className="text-gray-400 text-xs mb-1">Gas Used</div>
                      <div className={`font-medium ${getGasUsageColor(block.gas_used, block.gas_limit)}`}>
                        {((block.gas_used / block.gas_limit) * 100).toFixed(1)}%
                      </div>
                      <div className="text-gray-500 text-xs mt-1">
                        {block.gas_used.toLocaleString()} / {block.gas_limit.toLocaleString()}
                      </div>
                    </div>
                  </div>

                  {/* Block Hash */}
                  <div className="mt-4 pt-4 border-t border-gray-800">
                    <div className="text-gray-400 text-xs mb-1">Block Hash</div>
                    <div className="font-mono text-xs text-gray-500">
                      {block.block_hash}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Block Details Modal */}
        {selectedBlock && (
          <div
            className="fixed inset-0 bg-black/80 flex items-center justify-center p-6 z-50"
            onClick={() => setSelectedBlock(null)}
          >
            <div
              className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8 max-w-3xl w-full max-h-[80vh] overflow-y-auto"
              onClick={(e) => e.stopPropagation()}
            >
              <div className="flex items-center justify-between mb-6">
                <h3 className="text-2xl font-bold text-white">Block #{selectedBlock.block_number}</h3>
                <button
                  onClick={() => setSelectedBlock(null)}
                  className="text-gray-400 hover:text-white transition text-2xl"
                >
                  ×
                </button>
              </div>

              <div className="space-y-4">
                <div className="grid grid-cols-2 gap-4">
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Block Number</div>
                    <div className="text-white font-medium">{selectedBlock.block_number}</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Timestamp</div>
                    <div className="text-white font-medium">{new Date(selectedBlock.timestamp).toLocaleString()}</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Transactions</div>
                    <div className="text-white font-medium">{selectedBlock.transaction_count}</div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-1">Size</div>
                    <div className="text-white font-medium">{(selectedBlock.size_bytes / 1024).toFixed(2)} KB</div>
                  </div>
                  <div className="col-span-2">
                    <div className="text-gray-400 text-sm mb-1">Block Hash</div>
                    <div className="font-mono text-xs text-white break-all bg-unykorn-black p-3 rounded-lg">
                      {selectedBlock.block_hash}
                    </div>
                  </div>
                  <div className="col-span-2">
                    <div className="text-gray-400 text-sm mb-1">Proposer</div>
                    <div className="font-mono text-xs text-white break-all bg-unykorn-black p-3 rounded-lg">
                      {selectedBlock.proposer}
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        )}
      </main>
    </div>
  );
}

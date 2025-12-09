'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

interface NodeHealth {
  node_id: string;
  node_type: string;
  status: string;
  cpu_usage: number;
  memory_usage: number;
  disk_usage: number;
  block_height: number;
  sync_status: string;
  peers_connected: number;
  uptime_hours: number;
  location: string;
}

export default function NodesPage() {
  const [nodes, setNodes] = useState<NodeHealth[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetchNodes = async () => {
      try {
        const res = await fetch('/api/nodes');
        if (res.ok) {
          const data = await res.json();
          setNodes(data.nodes || []);
        }
      } catch (error) {
        console.error('Failed to fetch nodes:', error);
      } finally {
        setLoading(false);
      }
    };

    fetchNodes();
    const interval = setInterval(fetchNodes, 5000);
    return () => clearInterval(interval);
  }, []);

  const getStatusColor = (status: string) => {
    switch (status.toLowerCase()) {
      case 'healthy': return 'bg-green-500';
      case 'syncing': return 'bg-yellow-500';
      case 'degraded': return 'bg-orange-500';
      case 'offline': return 'bg-red-500';
      default: return 'bg-gray-500';
    }
  };

  const getUsageColor = (usage: number) => {
    if (usage > 80) return 'text-red-500';
    if (usage > 60) return 'text-yellow-500';
    return 'text-green-500';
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
                  Node Health
                </h1>
                <p className="text-gray-400 text-sm">Network Infrastructure Monitoring</p>
              </div>
            </Link>
            <Link href="/" className="text-unykorn-blue hover:text-unykorn-blue-glow transition">
              ← Back to Explorer
            </Link>
          </div>
        </div>
      </header>

      <main className="max-w-7xl mx-auto px-6 py-8 space-y-8">
        <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8">
          <div className="flex items-center justify-between mb-6">
            <h2 className="text-2xl font-bold text-white">Active Nodes</h2>
            <div className="flex items-center gap-2 px-4 py-2 bg-green-500/20 rounded-lg border border-green-500/30">
              <div className="w-2 h-2 bg-green-500 rounded-full animate-pulse"></div>
              <span className="text-sm text-green-500">Monitoring</span>
            </div>
          </div>

          {loading ? (
            <div className="text-center py-12 text-gray-400">Loading node health data...</div>
          ) : nodes.length === 0 ? (
            <div className="text-center py-12 text-gray-400">No nodes found</div>
          ) : (
            <div className="grid grid-cols-1 gap-6">
              {nodes.map((node) => (
                <div
                  key={node.node_id}
                  className="bg-unykorn-black rounded-xl border border-gray-800 p-6"
                >
                  <div className="flex items-start justify-between mb-4">
                    <div className="flex items-center gap-4">
                      <div className={`w-4 h-4 rounded-full ${getStatusColor(node.status)}`}></div>
                      <div>
                        <div className="text-white font-bold text-lg">{node.node_id}</div>
                        <div className="text-gray-500 text-sm">{node.node_type} · {node.location}</div>
                      </div>
                    </div>
                    <div className="text-right">
                      <div className="text-gray-400 text-xs mb-1">Uptime</div>
                      <div className="text-white font-bold">{node.uptime_hours}h</div>
                    </div>
                  </div>

                  <div className="grid grid-cols-2 md:grid-cols-5 gap-4 text-sm">
                    <div>
                      <div className="text-gray-400 mb-2">CPU Usage</div>
                      <div className={`font-bold ${getUsageColor(node.cpu_usage)}`}>
                        {node.cpu_usage}%
                      </div>
                      <div className="w-full bg-gray-700 h-2 rounded-full mt-2">
                        <div
                          className={`h-2 rounded-full ${node.cpu_usage > 80 ? 'bg-red-500' : node.cpu_usage > 60 ? 'bg-yellow-500' : 'bg-green-500'}`}
                          style={{ width: `${node.cpu_usage}%` }}
                        ></div>
                      </div>
                    </div>

                    <div>
                      <div className="text-gray-400 mb-2">Memory</div>
                      <div className={`font-bold ${getUsageColor(node.memory_usage)}`}>
                        {node.memory_usage}%
                      </div>
                      <div className="w-full bg-gray-700 h-2 rounded-full mt-2">
                        <div
                          className={`h-2 rounded-full ${node.memory_usage > 80 ? 'bg-red-500' : node.memory_usage > 60 ? 'bg-yellow-500' : 'bg-green-500'}`}
                          style={{ width: `${node.memory_usage}%` }}
                        ></div>
                      </div>
                    </div>

                    <div>
                      <div className="text-gray-400 mb-2">Disk</div>
                      <div className={`font-bold ${getUsageColor(node.disk_usage)}`}>
                        {node.disk_usage}%
                      </div>
                      <div className="w-full bg-gray-700 h-2 rounded-full mt-2">
                        <div
                          className={`h-2 rounded-full ${node.disk_usage > 80 ? 'bg-red-500' : node.disk_usage > 60 ? 'bg-yellow-500' : 'bg-green-500'}`}
                          style={{ width: `${node.disk_usage}%` }}
                        ></div>
                      </div>
                    </div>

                    <div>
                      <div className="text-gray-400 mb-2">Block Height</div>
                      <div className="text-unykorn-blue font-bold">#{node.block_height}</div>
                      <div className="text-gray-500 text-xs mt-2">{node.sync_status}</div>
                    </div>

                    <div>
                      <div className="text-gray-400 mb-2">Peers</div>
                      <div className="text-white font-bold">{node.peers_connected}</div>
                      <div className="text-gray-500 text-xs mt-2">connected</div>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
          <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-6">
            <h3 className="text-white font-bold mb-2">Network Info</h3>
            <div className="space-y-2 text-sm">
              <div className="flex justify-between">
                <span className="text-gray-400">Total Nodes</span>
                <span className="text-white">{nodes.length}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-gray-400">Healthy</span>
                <span className="text-green-500">{nodes.filter(n => n.status === 'Healthy').length}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-gray-400">Syncing</span>
                <span className="text-yellow-500">{nodes.filter(n => n.status === 'Syncing').length}</span>
              </div>
            </div>
          </div>

          <div className="bg-unykorn-gray rounded-2xl border border-green-500/30 p-6">
            <h3 className="text-white font-bold mb-2">Avg Performance</h3>
            <div className="space-y-2 text-sm">
              <div className="flex justify-between">
                <span className="text-gray-400">CPU</span>
                <span className="text-white">{(nodes.reduce((acc, n) => acc + n.cpu_usage, 0) / nodes.length).toFixed(1)}%</span>
              </div>
              <div className="flex justify-between">
                <span className="text-gray-400">Memory</span>
                <span className="text-white">{(nodes.reduce((acc, n) => acc + n.memory_usage, 0) / nodes.length).toFixed(1)}%</span>
              </div>
              <div className="flex justify-between">
                <span className="text-gray-400">Disk</span>
                <span className="text-white">{(nodes.reduce((acc, n) => acc + n.disk_usage, 0) / nodes.length).toFixed(1)}%</span>
              </div>
            </div>
          </div>

          <div className="bg-unykorn-gray rounded-2xl border border-blue-500/30 p-6">
            <h3 className="text-white font-bold mb-2">Network Health</h3>
            <div className="space-y-2 text-sm">
              <div className="flex justify-between">
                <span className="text-gray-400">Uptime</span>
                <span className="text-green-500">99.8%</span>
              </div>
              <div className="flex justify-between">
                <span className="text-gray-400">Total Peers</span>
                <span className="text-white">{nodes.reduce((acc, n) => acc + n.peers_connected, 0)}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-gray-400">Sync Status</span>
                <span className="text-green-500">Synced</span>
              </div>
            </div>
          </div>
        </div>
      </main>
    </div>
  );
}

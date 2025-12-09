'use client';

import { useState, useEffect } from 'react';

interface ComplianceStats {
  totalReceipts: number;
  approvedCount: number;
  approvalRate: number;
  avgRiskScore: number;
  uniqueIdentities: number;
}

interface ComplianceReceipt {
  receipt_id: string;
  identity_id: string;
  event_type: string;
  economic_nature: string;
  instrument_type: string;
  risk_score: number;
  decision: string;
  timestamp: string;
}

export default function ComplianceReceipts() {
  const [stats, setStats] = useState<ComplianceStats | null>(null);
  const [receipts, setReceipts] = useState<ComplianceReceipt[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    fetchData();
    const interval = setInterval(fetchData, 10000);
    return () => clearInterval(interval);
  }, []);

  const fetchData = async () => {
    try {
      const [statsRes, receiptsRes] = await Promise.all([
        fetch('/api/compliance/stats'),
        fetch('/api/compliance?limit=10'),
      ]);

      const statsData = await statsRes.json();
      const receiptsData = await receiptsRes.json();

      if (statsData.success) setStats(statsData.stats);
      if (receiptsData.success) setReceipts(receiptsData.receipts);
      setLoading(false);
    } catch (error) {
      console.error('Failed to fetch compliance data:', error);
      setLoading(false);
    }
  };

  return (
    <div className="bg-unykorn-gray rounded-2xl border border-unykorn-blue/30 p-8">
      <div className="flex items-center justify-between mb-6">
        <div>
          <h2 className="text-2xl font-bold text-white mb-2">🌐 Global Compliance Receipts</h2>
          <p className="text-gray-400 text-sm">SEC/ESMA/MiCA/FATF-Compliant Transaction Monitoring</p>
        </div>
        <div className="flex gap-3">
          <button 
            onClick={fetchData}
            className="px-4 py-2 bg-unykorn-blue text-white rounded-lg hover:bg-unykorn-blue-glow transition-colors text-sm font-medium"
          >
            Refresh
          </button>
        </div>
      </div>

      {/* Compliance Stats */}
      <div className="grid grid-cols-4 gap-4 mb-8">
        <div className="bg-unykorn-black rounded-xl p-4 border border-gray-700">
          <p className="text-gray-400 text-xs mb-1">Total Receipts</p>
          <p className="text-2xl font-bold text-white">
            {loading ? '...' : stats?.totalReceipts.toLocaleString() || '0'}
          </p>
        </div>
        <div className="bg-unykorn-black rounded-xl p-4 border border-gray-700">
          <p className="text-gray-400 text-xs mb-1">Approved Rate</p>
          <p className="text-2xl font-bold text-green-400">
            {loading ? '...' : `${stats?.approvalRate || 0}%`}
          </p>
        </div>
        <div className="bg-unykorn-black rounded-xl p-4 border border-gray-700">
          <p className="text-gray-400 text-xs mb-1">Avg Risk Score</p>
          <p className="text-2xl font-bold text-unykorn-blue">
            {loading ? '...' : stats?.avgRiskScore.toFixed(2) || '0.00'}
          </p>
        </div>
        <div className="bg-unykorn-black rounded-xl p-4 border border-gray-700">
          <p className="text-gray-400 text-xs mb-1">Status</p>
          <p className="text-2xl font-bold text-green-400">● LIVE</p>
        </div>
      </div>

      {/* Receipt Table */}
      <div className="overflow-hidden rounded-xl border border-gray-700">
        <table className="w-full">
          <thead className="bg-unykorn-black border-b border-gray-700">
            <tr>
              <th className="px-4 py-3 text-left text-xs font-semibold text-gray-400 uppercase">Receipt ID</th>
              <th className="px-4 py-3 text-left text-xs font-semibold text-gray-400 uppercase">Identity</th>
              <th className="px-4 py-3 text-left text-xs font-semibold text-gray-400 uppercase">Event Type</th>
              <th className="px-4 py-3 text-left text-xs font-semibold text-gray-400 uppercase">Economic Nature</th>
              <th className="px-4 py-3 text-left text-xs font-semibold text-gray-400 uppercase">Risk</th>
              <th className="px-4 py-3 text-left text-xs font-semibold text-gray-400 uppercase">Decision</th>
              <th className="px-4 py-3 text-left text-xs font-semibold text-gray-400 uppercase">Timestamp</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-gray-700">
            {loading ? (
              <tr>
                <td colSpan={7} className="px-4 py-8 text-center text-gray-400">
                  Loading compliance receipts...
                </td>
              </tr>
            ) : receipts.length === 0 ? (
              <tr>
                <td colSpan={7} className="px-4 py-8 text-center text-gray-400">
                  No compliance receipts found
                </td>
              </tr>
            ) : (
              receipts.map((receipt) => (
                <tr key={receipt.receipt_id} className="hover:bg-unykorn-black/50 transition-colors">
                  <td className="px-4 py-4">
                    <span className="font-mono text-xs text-unykorn-blue">
                      {receipt.receipt_id.slice(0, 8)}...{receipt.receipt_id.slice(-6)}
                    </span>
                  </td>
                  <td className="px-4 py-4 text-sm text-white">{receipt.identity_id}</td>
                  <td className="px-4 py-4">
                    <span className="px-2 py-1 bg-purple-500/20 text-purple-300 rounded text-xs">
                      {receipt.event_type.replace(/"/g, '')}
                    </span>
                  </td>
                  <td className="px-4 py-4 text-sm text-gray-300">
                    {receipt.economic_nature.replace(/"/g, '')}
                  </td>
                  <td className="px-4 py-4">
                    <div className="flex items-center gap-2">
                      <div className="w-16 h-2 bg-gray-700 rounded-full overflow-hidden">
                        <div 
                          className={`h-full ${receipt.risk_score < 0.3 ? 'bg-green-500' : receipt.risk_score < 0.7 ? 'bg-yellow-500' : 'bg-red-500'}`}
                          style={{ width: `${receipt.risk_score * 100}%` }}
                        ></div>
                      </div>
                      <span className="text-xs text-gray-400">{receipt.risk_score.toFixed(2)}</span>
                    </div>
                  </td>
                  <td className="px-4 py-4">
                    <span className={`px-2 py-1 rounded text-xs font-medium ${
                      receipt.decision.includes('Approved')
                        ? 'bg-green-500/20 text-green-300'
                        : 'bg-red-500/20 text-red-300'
                    }`}>
                      {receipt.decision.includes('Approved') ? '✓ Approved' : '✗ Rejected'}
                    </span>
                  </td>
                  <td className="px-4 py-4 text-xs text-gray-400">
                    {new Date(receipt.timestamp).toLocaleString()}
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>

      {/* Compliance Framework */}
      <div className="mt-8 p-6 bg-green-500/10 border border-green-500/30 rounded-xl">
        <h3 className="text-lg font-bold text-green-400 mb-4">✅ Enterprise Compliance Framework</h3>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
          <div>
            <p className="text-gray-400 mb-1">SEC Form 1099</p>
            <p className="text-green-300 font-medium">✓ Ready</p>
          </div>
          <div>
            <p className="text-gray-400 mb-1">ESMA/MiCA Art. 5</p>
            <p className="text-green-300 font-medium">✓ Compliant</p>
          </div>
          <div>
            <p className="text-gray-400 mb-1">FATF Rule 16</p>
            <p className="text-green-300 font-medium">✓ Active</p>
          </div>
          <div>
            <p className="text-gray-400 mb-1">Basel III AML</p>
            <p className="text-green-300 font-medium">✓ Monitored</p>
          </div>
        </div>
      </div>
    </div>
  );
}

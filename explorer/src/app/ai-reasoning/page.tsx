'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

interface AIDecision {
  decision_id: string;
  timestamp: string;
  decision_type: string;
  input_data: any;
  output: any;
  confidence: number;
  reasoning: string;
  model_version: string;
}

export default function AIReasoningPage() {
  const [decisions, setDecisions] = useState<AIDecision[]>([]);
  const [selectedDecision, setSelectedDecision] = useState<AIDecision | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetchDecisions = async () => {
      try {
        const res = await fetch('/api/ai-decisions');
        if (res.ok) {
          const data = await res.json();
          setDecisions(data.decisions || []);
        }
      } catch (error) {
        console.error('Failed to fetch AI decisions:', error);
      } finally {
        setLoading(false);
      }
    };

    fetchDecisions();
    const interval = setInterval(fetchDecisions, 10000);
    return () => clearInterval(interval);
  }, []);

  const getDecisionTypeColor = (type: string) => {
    switch (type.toLowerCase()) {
      case 'compliance': return 'text-green-500';
      case 'risk_scoring': return 'text-yellow-500';
      case 'classification': return 'text-blue-500';
      case 'optimization': return 'text-purple-500';
      default: return 'text-gray-500';
    }
  };

  return (
    <div className="min-h-screen bg-unykorn-black">
      <header className="border-b border-unykorn-gray">
        <div className="max-w-7xl mx-auto px-6 py-6">
          <div className="flex items-center justify-between">
            <Link href="/" className="flex items-center gap-4 hover:opacity-80 transition">
              <div className="w-12 h-12 bg-gradient-to-br from-purple-500 to-purple-700 rounded-lg flex items-center justify-center glow-purple">
                <span className="text-2xl">🧠</span>
              </div>
              <div>
                <h1 className="text-3xl font-bold bg-gradient-to-r from-purple-500 to-purple-700 bg-clip-text text-transparent">
                  AI Reasoning
                </h1>
                <p className="text-gray-400 text-sm">Transparent AI Decision Making</p>
              </div>
            </Link>
            <Link href="/" className="text-purple-500 hover:text-purple-400 transition">
              ← Back to Explorer
            </Link>
          </div>
        </div>
      </header>

      <main className="max-w-7xl mx-auto px-6 py-8 space-y-8">
        <div className="bg-purple-500/10 border border-purple-500/30 rounded-2xl p-6">
          <div className="flex items-start gap-4">
            <div className="text-3xl">💡</div>
            <div>
              <h3 className="text-white font-bold mb-2">AI Transparency Layer</h3>
              <p className="text-gray-400 text-sm">
                Unykorn is the first Layer 1 to expose AI reasoning publicly. Every compliance decision, 
                risk assessment, and classification is explained here in real-time.
              </p>
            </div>
          </div>
        </div>

        <div className="bg-unykorn-gray rounded-2xl border border-purple-500/30 p-8">
          <h2 className="text-2xl font-bold text-white mb-6">Recent AI Decisions</h2>

          {loading ? (
            <div className="text-center py-12 text-gray-400">Loading AI decisions...</div>
          ) : decisions.length === 0 ? (
            <div className="text-center py-12 text-gray-400">No AI decisions recorded yet</div>
          ) : (
            <div className="space-y-4">
              {decisions.map((decision) => (
                <div
                  key={decision.decision_id}
                  onClick={() => setSelectedDecision(decision)}
                  className="bg-unykorn-black rounded-xl border border-gray-800 p-6 hover:border-purple-500/50 transition cursor-pointer"
                >
                  <div className="flex items-start justify-between mb-4">
                    <div>
                      <div className={`text-sm font-bold mb-1 ${getDecisionTypeColor(decision.decision_type)}`}>
                        {decision.decision_type.replace('_', ' ').toUpperCase()}
                      </div>
                      <div className="text-gray-500 text-xs">{new Date(decision.timestamp).toLocaleString()}</div>
                    </div>
                    <div className="text-right">
                      <div className="text-gray-400 text-xs mb-1">Confidence</div>
                      <div className={`text-lg font-bold ${decision.confidence >= 0.9 ? 'text-green-500' : decision.confidence >= 0.7 ? 'text-yellow-500' : 'text-red-500'}`}>
                        {(decision.confidence * 100).toFixed(1)}%
                      </div>
                    </div>
                  </div>

                  <div className="text-gray-300 text-sm mb-3">
                    {decision.reasoning}
                  </div>

                  <div className="flex items-center justify-between text-xs">
                    <span className="text-gray-500">Model: {decision.model_version}</span>
                    <span className="text-purple-400">View full chain-of-thought →</span>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        {selectedDecision && (
          <div
            className="fixed inset-0 bg-black/80 flex items-center justify-center p-6 z-50"
            onClick={() => setSelectedDecision(null)}
          >
            <div
              className="bg-unykorn-gray rounded-2xl border border-purple-500/30 p-8 max-w-4xl w-full max-h-[80vh] overflow-y-auto"
              onClick={(e) => e.stopPropagation()}
            >
              <div className="flex items-center justify-between mb-6">
                <h3 className="text-2xl font-bold text-white">AI Decision Details</h3>
                <button
                  onClick={() => setSelectedDecision(null)}
                  className="text-gray-400 hover:text-white transition text-2xl"
                >
                  ×
                </button>
              </div>

              <div className="space-y-6">
                <div>
                  <div className="text-gray-400 text-sm mb-2">Decision Type</div>
                  <div className={`text-xl font-bold ${getDecisionTypeColor(selectedDecision.decision_type)}`}>
                    {selectedDecision.decision_type.replace('_', ' ').toUpperCase()}
                  </div>
                </div>

                <div>
                  <div className="text-gray-400 text-sm mb-2">Reasoning</div>
                  <div className="text-white bg-unykorn-black p-4 rounded-lg">
                    {selectedDecision.reasoning}
                  </div>
                </div>

                <div className="grid grid-cols-2 gap-4">
                  <div>
                    <div className="text-gray-400 text-sm mb-2">Confidence Score</div>
                    <div className={`text-2xl font-bold ${selectedDecision.confidence >= 0.9 ? 'text-green-500' : selectedDecision.confidence >= 0.7 ? 'text-yellow-500' : 'text-red-500'}`}>
                      {(selectedDecision.confidence * 100).toFixed(1)}%
                    </div>
                  </div>
                  <div>
                    <div className="text-gray-400 text-sm mb-2">Model Version</div>
                    <div className="text-white font-mono text-sm">{selectedDecision.model_version}</div>
                  </div>
                </div>

                <div>
                  <div className="text-gray-400 text-sm mb-2">Input Data</div>
                  <pre className="bg-unykorn-black p-4 rounded-lg text-xs text-gray-300 overflow-x-auto">
                    {JSON.stringify(selectedDecision.input_data, null, 2)}
                  </pre>
                </div>

                <div>
                  <div className="text-gray-400 text-sm mb-2">Output</div>
                  <pre className="bg-unykorn-black p-4 rounded-lg text-xs text-gray-300 overflow-x-auto">
                    {JSON.stringify(selectedDecision.output, null, 2)}
                  </pre>
                </div>
              </div>
            </div>
          </div>
        )}
      </main>
    </div>
  );
}

import { NextResponse } from 'next/server';

export async function GET() {
  // Mock AI decision data - in production this would log actual AI reasoning
  const decisions = [
    {
      decision_id: 'ai_001',
      timestamp: new Date(Date.now() - 300000).toISOString(),
      decision_type: 'compliance',
      input_data: {
        identity_id: 'testcomp.energy',
        jurisdiction: 'US',
        transaction_value: 50000,
      },
      output: {
        decision: 'Approved',
        risk_score: 0.05,
      },
      confidence: 0.98,
      reasoning: 'Identity has strong compliance history, risk indicators below threshold, jurisdiction supports transaction type. AI-DNA v1.2.3 analysis shows 98% pattern match with approved profiles.',
      model_version: 'UNY-AI v2.1.0',
    },
    {
      decision_id: 'ai_002',
      timestamp: new Date(Date.now() - 600000).toISOString(),
      decision_type: 'risk_scoring',
      input_data: {
        transaction_type: 'REC_conversion',
        amount: 25000,
        sector: 'Energy',
      },
      output: {
        risk_score: 0.15,
        risk_factors: ['new_identity', 'high_value'],
      },
      confidence: 0.92,
      reasoning: 'Transaction flagged for elevated monitoring due to new identity profile. Value within acceptable range but requires secondary approval. Market conditions favorable.',
      model_version: 'UNY-AI v2.1.0',
    },
    {
      decision_id: 'ai_003',
      timestamp: new Date(Date.now() - 900000).toISOString(),
      decision_type: 'classification',
      input_data: {
        sector: 'AI',
        metadata_type: 'agent_decision',
      },
      output: {
        classification: 'autonomous_agent',
        confidence_level: 'high',
      },
      confidence: 0.95,
      reasoning: 'Metadata pattern matches autonomous agent behavior. Decision tree analysis confirms high autonomy indicators. Sector alignment verified.',
      model_version: 'UNY-AI v2.1.0',
    },
  ];

  return NextResponse.json({ success: true, decisions });
}

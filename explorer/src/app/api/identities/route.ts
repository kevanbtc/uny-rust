import { NextResponse } from 'next/server';

// Simple mock data endpoint - real data fetched client-side from database proxy
export async function GET(request: Request) {
  try {
    const { searchParams } = new URL(request.url);
    const filter = searchParams.get('filter') || 'all';

    // Return mock data for static generation
    // Client will fetch real data directly from https://db-proxy.unykorn.org/query
    return NextResponse.json({
      success: true,
      identities: [
        {
          identity_id: 'testcomp.energy',
          identity_type: 'energy',
          controller: '0x1a2b3c4d5e6f7890abcdef1234567890abcdef12',
          vault_balance: 50000,
          ai_dna_version: 'v1.2.3',
          reputation_score: 95,
          sector: 'Energy',
          compliance_status: 'Approved',
          created_at: new Date(Date.now() - 86400000 * 30).toISOString(),
          last_active: new Date().toISOString(),
        },
        {
          identity_id: 'kevan.agent',
          identity_type: 'agent',
          controller: '0x2b3c4d5e6f7890abcdef1234567890abcdef1234',
          vault_balance: 125000,
          ai_dna_version: 'v2.0.1',
          reputation_score: 88,
          sector: 'AI',
          compliance_status: 'Approved',
          created_at: new Date(Date.now() - 86400000 * 15).toISOString(),
          last_active: new Date(Date.now() - 3600000).toISOString(),
        },
        {
          identity_id: 'vault001.private',
          identity_type: 'private',
          controller: '0x3c4d5e6f7890abcdef1234567890abcdef123456',
          vault_balance: 500000,
          ai_dna_version: 'v1.5.0',
          reputation_score: 92,
          sector: 'Finance',
          compliance_status: 'Approved',
          created_at: new Date(Date.now() - 86400000 * 45).toISOString(),
          last_active: new Date(Date.now() - 7200000).toISOString(),
        },
      ],
    });
  } catch (error) {
    console.error('Failed to generate identities:', error);
    return NextResponse.json(
      { success: false, error: 'Failed to generate identities' },
      { status: 500 }
    );
  }
}

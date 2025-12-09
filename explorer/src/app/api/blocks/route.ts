import { NextResponse } from 'next/server';

// Simple mock data endpoint - real data fetched client-side from database proxy
export async function GET(request: Request) {
  try {
    const { searchParams } = new URL(request.url);
    const limit = parseInt(searchParams.get('limit') || '20');

    // Return mock data for static generation
    // Client will fetch real data directly from https://db-proxy.unykorn.org/query
    const mockBlocks = [];
    const now = Date.now();
    for (let i = 0; i < Math.min(limit, 20); i++) {
      mockBlocks.push({
        block_number: 12 - i,
        block_hash: `0x${Math.random().toString(16).slice(2).padStart(64, '0')}`,
        timestamp: new Date(now - i * 2000).toISOString(),
        proposer: `val_${(i % 3) + 1}`,
        transaction_count: Math.floor(Math.random() * 10) + 1,
        gas_used: Math.floor(Math.random() * 8000000) + 2000000,
        gas_limit: 10000000,
        size_bytes: Math.floor(Math.random() * 50000) + 10000,
      });
    }

    return NextResponse.json({ success: true, blocks: mockBlocks });
  } catch (error) {
    console.error('Failed to generate blocks:', error);
    return NextResponse.json(
      { success: false, error: 'Failed to generate blocks' },
      { status: 500 }
    );
  }
}

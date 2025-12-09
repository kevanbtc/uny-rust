import { NextResponse } from 'next/server';

export async function GET() {
  return NextResponse.json({
    success: true,
    total_vaults: 3,
    active_vaults: 3,
    total_tvl: 2285000,
    avg_yield: 15.5,
  });
}

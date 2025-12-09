import { NextResponse } from 'next/server';

export async function GET() {
  try {
    const nodeUrl = process.env.NEXT_PUBLIC_NODE_URL || 'http://localhost:3030';
    const res = await fetch(`${nodeUrl}/status`, {
      cache: 'no-store',
    });
    
    if (!res.ok) {
      throw new Error(`Node returned ${res.status}`);
    }
    
    const data = await res.json();
    return NextResponse.json(data);
  } catch (error) {
    console.error('Failed to fetch node status:', error);
    return NextResponse.json(
      { error: 'Failed to fetch node status' },
      { status: 500 }
    );
  }
}

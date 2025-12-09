import { NextResponse } from 'next/server';
import { Pool } from 'pg';

const pool = new Pool({
  connectionString: process.env.DATABASE_URL || 'postgresql://unykorn:dev_password@localhost:5432/unykorn_indexer',
});

export async function GET(request: Request) {
  try {
    const { searchParams } = new URL(request.url);
    const identityId = searchParams.get('identity_id');
    const limit = parseInt(searchParams.get('limit') || '10');

    let query = `
      SELECT 
        receipt_id,
        identity_id,
        event_type,
        economic_nature,
        instrument_type,
        risk_score,
        decision,
        timestamp,
        metadata
      FROM compliance_receipts
    `;

    const params: any[] = [];
    
    if (identityId) {
      query += ' WHERE identity_id = $1';
      params.push(identityId);
    }

    query += ' ORDER BY timestamp DESC LIMIT $' + (params.length + 1);
    params.push(limit);

    const result = await pool.query(query, params);

    return NextResponse.json({
      success: true,
      count: result.rows.length,
      receipts: result.rows,
    });
  } catch (error) {
    console.error('Failed to fetch compliance receipts:', error);
    return NextResponse.json(
      { 
        success: false,
        error: 'Failed to fetch compliance receipts',
        details: error instanceof Error ? error.message : 'Unknown error'
      },
      { status: 500 }
    );
  }
}

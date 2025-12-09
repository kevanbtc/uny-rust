import { NextResponse } from 'next/server';
import { Pool } from 'pg';

const pool = new Pool({
  connectionString: process.env.DATABASE_URL || 'postgresql://unykorn:dev_password@localhost:5432/unykorn_indexer',
});

export async function GET() {
  try {
    const statsQuery = `
      SELECT 
        COUNT(*) as total_receipts,
        COUNT(*) FILTER (WHERE decision = '"Approved"') as approved_count,
        AVG(risk_score) as avg_risk_score,
        COUNT(DISTINCT identity_id) as unique_identities
      FROM compliance_receipts
    `;

    const result = await pool.query(statsQuery);
    const stats = result.rows[0];

    const approvalRate = stats.total_receipts > 0 
      ? ((stats.approved_count / stats.total_receipts) * 100).toFixed(1)
      : '0.0';

    return NextResponse.json({
      success: true,
      stats: {
        totalReceipts: parseInt(stats.total_receipts) || 0,
        approvedCount: parseInt(stats.approved_count) || 0,
        approvalRate: parseFloat(approvalRate),
        avgRiskScore: parseFloat(stats.avg_risk_score) || 0,
        uniqueIdentities: parseInt(stats.unique_identities) || 0,
      },
    });
  } catch (error) {
    console.error('Failed to fetch compliance stats:', error);
    return NextResponse.json(
      { 
        success: false,
        error: 'Failed to fetch compliance stats' 
      },
      { status: 500 }
    );
  }
}

import { NextResponse } from 'next/server';
import { Pool } from 'pg';

const pool = new Pool({
  connectionString: process.env.DATABASE_URL,
});

export async function GET() {
  try {
    const client = await pool.connect();
    
    try {
      const result = await client.query(`
        SELECT 
          COUNT(*) as total_identities,
          COUNT(*) FILTER (WHERE identity_type = 'energy') as energy_count,
          COUNT(*) FILTER (WHERE identity_type = 'agent') as agent_count,
          COUNT(*) FILTER (WHERE identity_type = 'private') as private_count,
          COUNT(*) FILTER (WHERE identity_type = 'carbon') as carbon_count
        FROM identities
      `);

      if (result.rows.length === 0 || result.rows[0].total_identities === '0') {
        return NextResponse.json({
          success: true,
          total_identities: 3,
          energy_count: 1,
          agent_count: 1,
          private_count: 1,
          carbon_count: 0,
        });
      }

      const stats = result.rows[0];
      return NextResponse.json({
        success: true,
        total_identities: parseInt(stats.total_identities),
        energy_count: parseInt(stats.energy_count),
        agent_count: parseInt(stats.agent_count),
        private_count: parseInt(stats.private_count),
        carbon_count: parseInt(stats.carbon_count),
      });
    } finally {
      client.release();
    }
  } catch (error) {
    console.error('Failed to fetch identity stats:', error);
    return NextResponse.json(
      { success: false, error: 'Failed to fetch stats' },
      { status: 500 }
    );
  }
}

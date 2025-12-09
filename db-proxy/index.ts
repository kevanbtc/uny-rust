// PostgreSQL HTTP Proxy for Cloudflare Pages
// This allows secure database access through Cloudflare Tunnel

import { Pool } from 'pg';

const pool = new Pool({
  connectionString: process.env.DATABASE_URL || 'postgresql://unykorn:dev_password@localhost:5432/unykorn_indexer',
  max: 20,
  idleTimeoutMillis: 30000,
  connectionTimeoutMillis: 2000,
});

export default async function handler(req: Request) {
  // Simple authentication
  const authHeader = req.headers.get('authorization');
  const expectedToken = process.env.DB_PROXY_TOKEN || 'dev_token_change_in_production';
  
  if (authHeader !== `Bearer ${expectedToken}`) {
    return new Response('Unauthorized', { status: 401 });
  }

  if (req.method !== 'POST') {
    return new Response('Method not allowed', { status: 405 });
  }

  try {
    const { query, params } = await req.json();
    const result = await pool.query(query, params);
    
    return new Response(JSON.stringify({
      success: true,
      rows: result.rows,
      rowCount: result.rowCount,
    }), {
      headers: { 'Content-Type': 'application/json' },
    });
  } catch (error: any) {
    return new Response(JSON.stringify({
      success: false,
      error: error.message,
    }), {
      status: 500,
      headers: { 'Content-Type': 'application/json' },
    });
  }
}

// Direct database access for client-side components
const DB_PROXY_URL = 'https://db-proxy.unykorn.org/query';
const DB_PROXY_TOKEN = 'unykorn_secure_token_2025';

export async function queryDatabase(query: string, params: any[] = []) {
  try {
    const response = await fetch(DB_PROXY_URL, {
      method: 'POST',
      headers: {
        'Authorization': `Bearer ${DB_PROXY_TOKEN}`,
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({ query, params })
    });

    if (!response.ok) {
      throw new Error(`Database query failed: ${response.statusText}`);
    }

    const result = await response.json();
    return result;
  } catch (error) {
    console.error('Database query error:', error);
    return { success: false, error: String(error) };
  }
}

// Specific queries
export async function fetchValidators() {
  return queryDatabase(`
    SELECT 
      validator_id,
      pubkey,
      voting_power,
      commission_rate,
      status,
      blocks_signed,
      last_heartbeat,
      uptime_percentage,
      role,
      location
    FROM validators
    ORDER BY voting_power DESC
    LIMIT 100
  `);
}

export async function fetchBlocks(limit = 20) {
  return queryDatabase(`
    SELECT 
      height as block_number,
      block_hash,
      timestamp,
      proposer_id as proposer,
      transaction_count,
      gas_used,
      gas_limit,
      size_bytes
    FROM blocks
    ORDER BY height DESC
    LIMIT $1
  `, [limit]);
}

export async function fetchIdentities(filter = 'all') {
  const query = `
    SELECT 
      identity_id,
      identity_type,
      controller,
      vault_balance,
      ai_dna_version,
      reputation_score,
      sector,
      compliance_status,
      created_at,
      last_active,
      metadata
    FROM identities
    ${filter !== 'all' ? 'WHERE identity_type = $1' : ''}
    ORDER BY created_at DESC
    LIMIT 50
  `;
  
  return queryDatabase(query, filter !== 'all' ? [filter] : []);
}

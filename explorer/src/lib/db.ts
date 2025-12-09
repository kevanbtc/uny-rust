const DB_PROXY_URL = process.env.DB_PROXY_URL || 'https://db-proxy.unykorn.org/query';
const DB_PROXY_TOKEN = process.env.DB_PROXY_TOKEN || 'unykorn_secure_token_2025';

export async function queryDatabase(query: string, params: any[] = []) {
  const response = await fetch(DB_PROXY_URL, {
    method: 'POST',
    headers: {
      'Authorization': `Bearer ${DB_PROXY_TOKEN}`,
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ query, params })
  });

  return response.json();
}

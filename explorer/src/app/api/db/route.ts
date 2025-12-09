import { NextResponse } from 'next/server';

export async function POST(request: Request) {
  try {
    const { query, params = [] } = await request.json();
    
    // Forward to database proxy
    const proxyUrl = 'https://db-proxy.unykorn.org/query';
    const proxyToken = 'unykorn_secure_token_2025';
    
    const response = await fetch(proxyUrl, {
      method: 'POST',
      headers: {
        'Authorization': `Bearer ${proxyToken}`,
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({ query, params })
    });

    const result = await response.json();
    
    return NextResponse.json(result, {
      headers: {
        'Access-Control-Allow-Origin': '*',
        'Access-Control-Allow-Methods': 'POST, OPTIONS',
        'Access-Control-Allow-Headers': 'Content-Type, Authorization',
        'Cache-Control': 'no-store'
      }
    });
  } catch (error) {
    return NextResponse.json(
      { success: false, error: String(error) },
      { 
        status: 500,
        headers: {
          'Access-Control-Allow-Origin': '*'
        }
      }
    );
  }
}

export async function OPTIONS() {
  return new NextResponse(null, {
    status: 200,
    headers: {
      'Access-Control-Allow-Origin': '*',
      'Access-Control-Allow-Methods': 'POST, OPTIONS',
      'Access-Control-Allow-Headers': 'Content-Type, Authorization'
    }
  });
}

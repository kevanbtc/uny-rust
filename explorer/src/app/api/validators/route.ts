import { NextResponse } from 'next/server';

export async function GET() {
  try {
    // Return lightweight response - client fetches real data via /api/db
        return NextResponse.json({
          success: true,
          validators: [
            {
              validator_id: '1',
              pubkey: '0x1a2b3c4d5e6f7890abcdef1234567890abcdef1234567890abcdef1234567890',
              voting_power: 1000000,
              commission_rate: 5,
              status: 'Active',
              blocks_signed: 1250,
              last_heartbeat: new Date().toISOString(),
              uptime_percentage: 99.98,
              role: 'AI Priority',
              location: 'US-East',
            },
            {
              validator_id: '2',
              pubkey: '0x2b3c4d5e6f7890abcdef1234567890abcdef1234567890abcdef1234567890ab',
              voting_power: 850000,
              commission_rate: 7,
              status: 'Active',
              blocks_signed: 1180,
              last_heartbeat: new Date().toISOString(),
              uptime_percentage: 99.75,
              role: 'MEV Guardian',
              location: 'EU-West',
            },
            {
              validator_id: '3',
              pubkey: '0x3c4d5e6f7890abcdef1234567890abcdef1234567890abcdef1234567890abcd',
              voting_power: 750000,
              commission_rate: 6,
              status: 'Syncing',
              blocks_signed: 890,
              last_heartbeat: new Date(Date.now() - 300000).toISOString(),
              uptime_percentage: 98.50,
              role: 'Policy Oracle',
              location: 'Asia-Pacific',
            },
          ],
        });
  } catch (error) {
    console.error('Failed to fetch validators:', error);
    return NextResponse.json(
      { success: false, error: 'Failed to fetch validators' },
      { status: 500 }
    );
  }
}

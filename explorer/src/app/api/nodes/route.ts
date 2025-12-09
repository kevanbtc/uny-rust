import { NextResponse } from 'next/server';

export async function GET() {
  const nodes = [
    {
      node_id: 'unykorn-node-01',
      node_type: 'Validator',
      status: 'Healthy',
      cpu_usage: 45,
      memory_usage: 62,
      disk_usage: 38,
      block_height: 12,
      sync_status: 'Synced',
      peers_connected: 8,
      uptime_hours: 720,
      location: 'US-East',
    },
    {
      node_id: 'unykorn-indexer-01',
      node_type: 'Indexer',
      status: 'Healthy',
      cpu_usage: 32,
      memory_usage: 55,
      disk_usage: 42,
      block_height: 12,
      sync_status: 'Synced',
      peers_connected: 5,
      uptime_hours: 720,
      location: 'US-East',
    },
    {
      node_id: 'unykorn-api-01',
      node_type: 'API Node',
      status: 'Healthy',
      cpu_usage: 28,
      memory_usage: 48,
      disk_usage: 25,
      block_height: 12,
      sync_status: 'Synced',
      peers_connected: 12,
      uptime_hours: 720,
      location: 'US-East',
    },
  ];

  return NextResponse.json({ success: true, nodes });
}

import { NextResponse } from 'next/server';

export async function GET() {
  // Mock sector data - in production this would query the database
  const sectors = [
    {
      sector_name: 'Energy',
      total_volume: 2500000,
      active_identities: 45,
      total_transactions: 1250,
      avg_transaction_value: 2000,
      status: 'Active',
      description: 'REC conversions and energy tokenization',
    },
    {
      sector_name: 'Carbon',
      total_volume: 1800000,
      active_identities: 32,
      total_transactions: 890,
      avg_transaction_value: 2023,
      status: 'Active',
      description: 'Carbon credit lifecycle management',
    },
    {
      sector_name: 'AI',
      total_volume: 3200000,
      active_identities: 28,
      total_transactions: 2100,
      avg_transaction_value: 1524,
      status: 'Active',
      description: 'AI agent metadata and decision tracking',
    },
    {
      sector_name: 'Finance',
      total_volume: 5000000,
      active_identities: 67,
      total_transactions: 3400,
      avg_transaction_value: 1471,
      status: 'Active',
      description: 'Bond issuance and vault management',
    },
    {
      sector_name: 'Identity',
      total_volume: 950000,
      active_identities: 120,
      total_transactions: 580,
      avg_transaction_value: 1638,
      status: 'Active',
      description: 'Sovereign identity registration and management',
    },
  ];

  return NextResponse.json({ success: true, sectors });
}

import { NextResponse } from 'next/server';

export async function GET() {
  const vaults = [
    {
      vault_id: 'vault_001',
      owner_identity: 'testcomp.energy',
      token_balance: 50000,
      bond_balance: 25000,
      stable_balance: 75000,
      total_value_usd: 150000,
      last_conversion: new Date(Date.now() - 3600000).toISOString(),
      lifetime_yield: 12.5,
      status: 'Active',
    },
    {
      vault_id: 'vault_002',
      owner_identity: 'kevan.agent',
      token_balance: 125000,
      bond_balance: 60000,
      stable_balance: 200000,
      total_value_usd: 385000,
      last_conversion: new Date(Date.now() - 7200000).toISOString(),
      lifetime_yield: 15.8,
      status: 'Active',
    },
    {
      vault_id: 'vault_003',
      owner_identity: 'vault001.private',
      token_balance: 500000,
      bond_balance: 250000,
      stable_balance: 1000000,
      total_value_usd: 1750000,
      last_conversion: new Date(Date.now() - 1800000).toISOString(),
      lifetime_yield: 18.2,
      status: 'Active',
    },
  ];

  return NextResponse.json({ success: true, vaults });
}

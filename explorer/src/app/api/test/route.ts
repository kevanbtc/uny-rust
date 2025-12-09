import { NextResponse } from 'next/server';

export async function GET() {
  try {
    // Simple test - just return mock data to verify route works
    return NextResponse.json({
      success: true,
      message: "Test endpoint working",
      validators: [
        {
          validator_id: 'val_1',
          role: 'AI Priority',
          status: 'Active',
          voting_power: 1000000
        }
      ]
    }, {
      headers: {
        'Access-Control-Allow-Origin': '*',
        'Content-Type': 'application/json'
      }
    });
  } catch (error) {
    return NextResponse.json(
      { success: false, error: String(error) },
      { status: 500 }
    );
  }
}

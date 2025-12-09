import type { NextApiRequest, NextApiResponse } from 'next'
import Stripe from 'stripe'

const stripe = new Stripe(process.env.STRIPE_SECRET_KEY!, {
  apiVersion: '2023-10-16',
})

const L1_RPC_URL = process.env.L1_RPC_URL || 'http://localhost:3030'

export default async function handler(
  req: NextApiRequest,
  res: NextApiResponse
) {
  if (req.method !== 'POST') {
    return res.status(405).json({ error: 'Method not allowed' })
  }

  const { amount_usd, owner } = req.body

  if (!amount_usd || !owner) {
    return res.status(400).json({ error: 'Missing amount_usd or owner' })
  }

  if (amount_usd < 5000 || amount_usd > 100000) {
    return res.status(400).json({ error: 'Amount must be between $5,000 and $100,000' })
  }

  try {
    // Create Stripe Checkout Session
    const session = await stripe.checkout.sessions.create({
      payment_method_types: ['card'],
      line_items: [
        {
          price_data: {
            currency: 'usd',
            product_data: {
              name: 'HandshakeCredits',
              description: `${(amount_usd * 100).toLocaleString()} credits (convertible to HSK token after 18 months)`,
              images: ['https://handshake.ai/logo.png'],
            },
            unit_amount: amount_usd * 100, // Convert to cents
          },
          quantity: 1,
        },
      ],
      mode: 'payment',
      success_url: `${req.headers.origin}/success?session_id={CHECKOUT_SESSION_ID}&owner=${owner}`,
      cancel_url: `${req.headers.origin}/?canceled=true`,
      metadata: {
        owner,
        amount_usd: amount_usd.toString(),
        credits: (amount_usd * 100).toString(),
      },
    })

    res.status(200).json({ sessionId: session.id })
  } catch (err: any) {
    res.status(500).json({ error: err.message })
  }
}

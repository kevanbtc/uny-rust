import type { NextApiRequest, NextApiResponse } from 'next'
import Stripe from 'stripe'
import axios from 'axios'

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

  const sig = req.headers['stripe-signature'] as string

  let event: Stripe.Event

  try {
    event = stripe.webhooks.constructEvent(
      req.body,
      sig,
      process.env.STRIPE_WEBHOOK_SECRET!
    )
  } catch (err: any) {
    console.error('Webhook signature verification failed:', err.message)
    return res.status(400).send(`Webhook Error: ${err.message}`)
  }

  // Handle the event
  if (event.type === 'checkout.session.completed') {
    const session = event.data.object as Stripe.Checkout.Session

    const owner = session.metadata?.owner
    const amount_usd = parseInt(session.metadata?.amount_usd || '0')
    const payment_intent = session.payment_intent as string

    console.log('💳 Payment successful:', {
      owner,
      amount_usd,
      payment_intent,
    })

    try {
      // Call L1 to mint credits
      const response = await axios.post(`${L1_RPC_URL}/credits/purchase`, {
        owner,
        amount_usd,
        payment_reference: payment_intent,
        metadata: JSON.stringify({
          stripe_session_id: session.id,
          customer_email: session.customer_email,
          payment_status: session.payment_status,
        }),
      })

      console.log('✅ Credits minted on L1:', response.data)
    } catch (err: any) {
      console.error('❌ Failed to mint credits on L1:', err.message)
      // TODO: Implement retry logic or refund
    }
  }

  res.json({ received: true })
}

export const config = {
  api: {
    bodyParser: false,
  },
}

/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  env: {
    NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY: process.env.STRIPE_PUBLISHABLE_KEY,
    NEXT_PUBLIC_L1_RPC_URL: process.env.L1_RPC_URL || 'http://localhost:3030',
  },
}

module.exports = nextConfig

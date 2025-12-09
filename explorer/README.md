# 🦄 Unykorn Explorer

Enterprise-grade blockchain explorer with global compliance monitoring for Energy L1.

## Features

- **Real-time Network Monitoring** - Live block height, fees, and mempool stats
- **Global Compliance Dashboard** - SEC/ESMA/MiCA/FATF-compliant transaction receipts
- **Identity Management** - Sovereign identity tracking across sectors
- **AI Priority Insights** - Fee optimization and MEV protection metrics
- **Institutional Design** - Obsidian black + electric blue aesthetic

## Quick Start

### Development Mode

```bash
cd explorer
npm install
npm run dev
```

Open [http://localhost:3001](http://localhost:3001)

### Docker Deployment

```bash
# From uny-L1 Rust root directory
docker compose up -d unykorn-explorer
```

## Architecture

- **Framework**: Next.js 14 with App Router
- **Styling**: Tailwind CSS with custom Unykorn theme
- **API**: Direct connection to Rust node (port 3030)
- **Database**: PostgreSQL queries for compliance receipts
- **Charts**: Recharts for data visualization

## API Endpoints

Explorer connects to:
- `http://unykorn-node:3030/status` - Network status
- `http://unykorn-node:3030/compliance/:identity_id` - Compliance receipts
- Direct PostgreSQL queries for advanced analytics

## Customization

### Theme Colors

Edit `tailwind.config.ts`:

```typescript
colors: {
  unykorn: {
    black: '#0a0a0a',
    blue: '#0ea5e9',
    'blue-glow': '#38bdf8',
  }
}
```

### Add New Pages

Create files in `src/app/`:
- `blocks/page.tsx` - Block explorer
- `transactions/page.tsx` - Transaction details
- `identities/page.tsx` - Identity browser

## Production Deployment

```bash
npm run build
npm start
```

Or use Docker for production:

```bash
docker compose -f docker-compose.yml up -d
```

## License

MIT - Part of Unykorn Energy L1 Project

# 🌐 Cloudflare Deployment Guide

## Prerequisites

- Cloudflare account with domain (e.g., unykorn.energy)
- API Token: `iwdId_5-vrxzehNQwtw9st4Bp4HKqiT2nrbotR7o`
- Zone ID from Cloudflare dashboard

---

## 🚀 Deploy to Cloudflare Pages

### Option 1: Automatic Deployment (Recommended)

```bash
# Install Wrangler CLI
npm install -g wrangler

# Login with your API token
wrangler login

# Deploy from explorer directory
cd explorer
npx wrangler pages deploy .next/standalone --project-name=unykorn-explorer
```

### Option 2: GitHub Integration

1. Push your code to GitHub
2. Go to Cloudflare Dashboard > Pages
3. Connect your repository
4. Set build command: `npm run build`
5. Set output directory: `.next/standalone`
6. Add environment variables

---

## 📝 DNS Configuration

### Subdomain Setup

```dns
# Main Explorer
explorer.unykorn.energy -> CNAME -> unykorn-explorer.pages.dev

# API Endpoint
api.unykorn.energy -> A Record -> Your VPS IP

# WebSocket
ws.unykorn.energy -> A Record -> Your VPS IP
```

### Cloudflare Settings

1. **SSL/TLS**: Full (strict)
2. **Always Use HTTPS**: On
3. **WebSockets**: On
4. **Auto Minify**: JS, CSS, HTML
5. **Brotli Compression**: On

---

## ⚙️ Environment Variables (Cloudflare)

Add these in Cloudflare Pages Settings:

```env
NEXT_PUBLIC_NODE_URL=https://api.unykorn.energy
NEXT_PUBLIC_WS_URL=wss://ws.unykorn.energy
DATABASE_URL=postgresql://user:pass@db.unykorn.energy:5432/unykorn_indexer
NODE_ENV=production
```

---

## 🔒 Security Headers

Add in Cloudflare Pages Functions:

```typescript
// functions/_middleware.ts
export async function onRequest(context) {
  const response = await context.next();
  
  response.headers.set('X-Frame-Options', 'DENY');
  response.headers.set('X-Content-Type-Options', 'nosniff');
  response.headers.set('Referrer-Policy', 'strict-origin-when-cross-origin');
  
  return response;
}
```

---

## 🎯 Custom Domain Setup

```bash
# Via Wrangler CLI
wrangler pages domain add explorer.unykorn.energy --project-name=unykorn-explorer

# Or via Cloudflare Dashboard:
# Pages > unykorn-explorer > Custom Domains > Add Domain
```

---

## 📊 Cloudflare Workers (Optional API Layer)

Create `workers/api-proxy.ts`:

```typescript
export default {
  async fetch(request: Request) {
    const url = new URL(request.url);
    
    // Proxy to your Rust node
    if (url.pathname.startsWith('/api/')) {
      const nodeUrl = 'https://node.unykorn.energy' + url.pathname.replace('/api', '');
      return fetch(nodeUrl, {
        method: request.method,
        headers: request.headers,
        body: request.body,
      });
    }
    
    return new Response('Not Found', { status: 404 });
  },
};
```

Deploy:

```bash
wrangler deploy workers/api-proxy.ts --name unykorn-api
```

---

## 🔥 Performance Optimization

### 1. Enable Cloudflare Cache

Add cache rules in Cloudflare Dashboard:
- `/api/status` -> Cache for 5 seconds
- `/api/compliance/*` -> Cache for 10 seconds
- `/_next/static/*` -> Cache for 1 year

### 2. Edge Caching in Code

```typescript
// In API routes
export const runtime = 'edge';
export const revalidate = 5; // seconds
```

### 3. Image Optimization

Use Cloudflare Images for logos/assets

---

## 🧪 Test Deployment

```bash
# Verify API token
curl "https://api.cloudflare.com/client/v4/user/tokens/verify" \
  -H "Authorization: Bearer iwdId_5-vrxzehNQwtw9st4Bp4HKqiT2nrbotR7o"

# Test deployment
curl https://explorer.unykorn.energy
```

---

## 📦 Full Production Stack

```
┌─────────────────────────────────────┐
│   Cloudflare Pages (Static)         │
│   explorer.unykorn.energy            │
│   (Next.js Frontend)                 │
└──────────────┬──────────────────────┘
               │
               ↓
┌─────────────────────────────────────┐
│   Cloudflare Workers (Edge)          │
│   api.unykorn.energy                 │
│   (API Proxy + Rate Limiting)        │
└──────────────┬──────────────────────┘
               │
               ↓
┌─────────────────────────────────────┐
│   Your VPS (Docker)                  │
│   - Rust Node (Port 3030)            │
│   - PostgreSQL (Port 5432)           │
│   - Compliance Engine                │
└─────────────────────────────────────┘
```

---

## 🎨 Custom Subdomain Structure

```
explorer.unykorn.energy  -> Main Explorer UI
api.unykorn.energy       -> REST API
ws.unykorn.energy        -> WebSocket
docs.unykorn.energy      -> Documentation
status.unykorn.energy    -> Status Page
```

---

## ⚡ Quick Deploy Commands

```bash
# Build for production
npm run build

# Deploy to Cloudflare Pages
npx wrangler pages deploy .next/standalone \
  --project-name=unykorn-explorer \
  --branch=main

# Add custom domain
wrangler pages domain add explorer.unykorn.energy

# Check deployment status
wrangler pages deployment list --project-name=unykorn-explorer
```

---

## 🔧 Troubleshooting

**Issue**: Database connection fails from Cloudflare
**Solution**: Use Cloudflare Tunnel or expose PostgreSQL securely

**Issue**: WebSocket not connecting
**Solution**: Ensure WebSocket is enabled in Cloudflare settings

**Issue**: API calls timeout
**Solution**: Increase timeout in next.config.js and use edge runtime

---

## 📱 Mobile PWA Setup

Add `manifest.json`:

```json
{
  "name": "Unykorn Explorer",
  "short_name": "Unykorn",
  "theme_color": "#0ea5e9",
  "background_color": "#0a0a0a",
  "display": "standalone",
  "start_url": "/",
  "icons": [
    {
      "src": "/icon-192.png",
      "sizes": "192x192",
      "type": "image/png"
    }
  ]
}
```

---

Your explorer is ready for **global deployment** on Cloudflare's edge network! 🌍⚡

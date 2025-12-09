# 🌐 Unykorn L1 - Complete Cloudflare Deployment Guide

## 🏗️ Domain Architecture

Your Unykorn L1 ecosystem will be deployed across multiple domains to create an enterprise-grade Layer 1 experience:

### **Primary Explorer**
- **Domain**: `l1.unykorn.org` OR `explorer.unykorn.energy`
- **Purpose**: Main block explorer with full network visibility
- **Features**: Blocks, validators, compliance, identities, vaults, sectors, AI reasoning

### **Identity Layer**
- **Domain**: `id.unykorn.org` OR `identity.unykorn.energy`
- **Purpose**: Identity-specific explorer and search
- **Features**: Identity browser, vault viewer, AI-DNA tracking

### **Sector Dashboards**
- **Domain Options**:
  - `energy.unykorn.org`
  - `carbon.unykorn.org`
  - `ai.unykorn.org`
  - `finance.unykorn.org`
- **Purpose**: Sector-specific analytics and metrics

### **Commercial Platform**
- **Domain**: `unykornx.com`
- **Purpose**: Enterprise SaaS layer for RWA tokenization, OTC, deal execution

---

## 📋 Prerequisites

✅ Cloudflare account (free tier works)
✅ Domain name(s) registered
✅ API Token: `iwdId_5-vrxzehNQwtw9st4Bp4HKqiT2nrbotR7o`
✅ GitHub account for CI/CD

---

## 🚀 Deployment Steps

### **Step 1: Install Wrangler CLI**

```powershell
npm install -g wrangler
```

### **Step 2: Login to Cloudflare**

```powershell
# Using your existing API token
$env:CLOUDFLARE_API_TOKEN="iwdId_5-vrxzehNQwtw9st4Bp4HKqiT2nrbotR7o"
wrangler login
```

### **Step 3: Deploy Explorer to Cloudflare Pages**

```powershell
cd explorer

# Build for production
npm run build

# Deploy to Cloudflare Pages
npx wrangler pages deploy .next/standalone --project-name=unykorn-l1-explorer

# If using alternate build (without standalone)
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer
```

### **Step 4: Configure Custom Domain**

#### **Option A: Via Wrangler CLI**
```powershell
wrangler pages domain add l1.unykorn.org --project-name=unykorn-l1-explorer
```

#### **Option B: Via Cloudflare Dashboard**
1. Go to `https://dash.cloudflare.com`
2. Navigate to **Pages** → **unykorn-l1-explorer** → **Custom Domains**
3. Click **Add Custom Domain**
4. Enter: `l1.unykorn.org` or `explorer.unykorn.energy`
5. Cloudflare automatically sets up DNS

---

## 🔧 Environment Variables for Production

### **In Cloudflare Pages Dashboard:**

1. Go to **Pages** → **unykorn-l1-explorer** → **Settings** → **Environment Variables**
2. Add the following:

```env
# Node API Endpoint (Your VPS or Server)
NEXT_PUBLIC_NODE_URL=https://api.unykorn.energy

# Database Connection (Hosted PostgreSQL)
DATABASE_URL=postgresql://user:password@db.unykorn.energy:5432/unykorn_indexer

# Cloudflare-specific
NODE_ENV=production
```

---

## 📡 DNS Configuration

### **For Primary Explorer (l1.unykorn.org)**

```dns
Type: CNAME
Name: l1
Target: unykorn-l1-explorer.pages.dev
Proxy: ✅ Enabled (Orange Cloud)
```

### **For API Backend (api.unykorn.energy)**

```dns
Type: A
Name: api
Target: YOUR_SERVER_IP
Proxy: ✅ Enabled
```

### **For Database (db.unykorn.energy)**

```dns
Type: A
Name: db
Target: YOUR_DB_SERVER_IP
Proxy: ❌ DNS Only (Grey Cloud)
```

### **For WebSocket (ws.unykorn.energy)**

```dns
Type: A
Name: ws
Target: YOUR_SERVER_IP
Proxy: ❌ DNS Only (WebSocket needs direct connection)
```

---

## 🔄 GitHub Actions Workflow (Auto-Deploy)

Create `.github/workflows/deploy-cloudflare.yml`:

```yaml
name: Deploy to Cloudflare Pages

on:
  push:
    branches:
      - main
    paths:
      - 'explorer/**'

jobs:
  deploy:
    runs-on: ubuntu-latest
    
    steps:
      - uses: actions/checkout@v3
      
      - name: Setup Node.js
        uses: actions/setup-node@v3
        with:
          node-version: '20'
      
      - name: Install dependencies
        run: |
          cd explorer
          npm install
      
      - name: Build
        run: |
          cd explorer
          npm run build
        env:
          NEXT_PUBLIC_NODE_URL: ${{ secrets.NEXT_PUBLIC_NODE_URL }}
          DATABASE_URL: ${{ secrets.DATABASE_URL }}
      
      - name: Deploy to Cloudflare Pages
        uses: cloudflare/pages-action@v1
        with:
          apiToken: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          accountId: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
          projectName: unykorn-l1-explorer
          directory: explorer/.next
          gitHubToken: ${{ secrets.GITHUB_TOKEN }}
```

### **GitHub Secrets to Add:**

1. Go to your GitHub repo → **Settings** → **Secrets and variables** → **Actions**
2. Add:
   - `CLOUDFLARE_API_TOKEN`: `iwdId_5-vrxzehNQwtw9st4Bp4HKqiT2nrbotR7o`
   - `CLOUDFLARE_ACCOUNT_ID`: (Get from Cloudflare dashboard)
   - `NEXT_PUBLIC_NODE_URL`: `https://api.unykorn.energy`
   - `DATABASE_URL`: Your PostgreSQL connection string

---

## 🎯 Multi-Domain Deployment Strategy

### **Deploy to Multiple Subdomains:**

```powershell
# Primary Explorer
wrangler pages deploy .next --project-name=unykorn-l1-explorer
wrangler pages domain add l1.unykorn.org --project-name=unykorn-l1-explorer

# Identity Explorer (can use same build or customize)
wrangler pages deploy .next --project-name=unykorn-identity-explorer
wrangler pages domain add id.unykorn.org --project-name=unykorn-identity-explorer

# Sector-specific deployments
wrangler pages deploy .next --project-name=unykorn-energy-dashboard
wrangler pages domain add energy.unykorn.org --project-name=unykorn-energy-dashboard
```

---

## 🧪 Testing Production Deploy

### **Test API Connectivity:**

```powershell
# Test node API
Invoke-RestMethod "https://l1.unykorn.org/api/status"

# Test compliance API
Invoke-RestMethod "https://l1.unykorn.org/api/compliance/stats"

# Test validators
Invoke-RestMethod "https://l1.unykorn.org/api/validators/stats"
```

### **Browser Test:**
```
https://l1.unykorn.org
https://l1.unykorn.org/validators
https://l1.unykorn.org/blocks
https://l1.unykorn.org/identities
https://l1.unykorn.org/ai-reasoning
```

---

## 🔒 Security Best Practices

### **1. API Rate Limiting**

Add to Cloudflare Pages → **Settings** → **Functions**:

```javascript
export async function onRequest(context) {
  const { request } = context;
  
  // Rate limit by IP
  const ip = request.headers.get('CF-Connecting-IP');
  
  // Your rate limiting logic
  
  return await context.next();
}
```

### **2. CORS Configuration**

In `next.config.js`:

```javascript
async headers() {
  return [
    {
      source: '/api/:path*',
      headers: [
        { key: 'Access-Control-Allow-Origin', value: 'https://l1.unykorn.org' },
        { key: 'Access-Control-Allow-Methods', value: 'GET,OPTIONS' },
      ],
    },
  ];
}
```

### **3. Environment Variable Security**

- Never commit `.env.local` to Git
- Use Cloudflare Pages environment variables
- Rotate API tokens regularly

---

## 📊 Monitoring & Analytics

### **Enable Cloudflare Web Analytics:**

1. Go to Cloudflare → **Web Analytics**
2. Add your domain
3. Copy the beacon script
4. Add to `explorer/src/app/layout.tsx`:

```tsx
<Script
  src="https://static.cloudflareinsights.com/beacon.min.js"
  data-cf-beacon='{"token": "YOUR_TOKEN"}'
/>
```

---

## 🎨 Custom Domain Mapping

| Domain | Purpose | Project Name |
|--------|---------|--------------|
| `l1.unykorn.org` | Main Explorer | unykorn-l1-explorer |
| `explorer.unykorn.energy` | Alt Explorer | unykorn-l1-explorer |
| `id.unykorn.org` | Identity Browser | unykorn-identity-explorer |
| `energy.unykorn.org` | Energy Sector | unykorn-energy-dashboard |
| `carbon.unykorn.org` | Carbon Sector | unykorn-carbon-dashboard |
| `ai.unykorn.org` | AI Sector | unykorn-ai-dashboard |
| `unykornx.com` | Commercial Platform | unykornx-platform |

---

## ✅ Post-Deployment Checklist

- [ ] Primary domain resolves (`l1.unykorn.org`)
- [ ] SSL certificate active (automatic via Cloudflare)
- [ ] All API endpoints working
- [ ] Database connection established
- [ ] Navigation between pages functional
- [ ] Live data refreshing correctly
- [ ] Custom domain DNS propagated (can take 5-30 minutes)
- [ ] GitHub Actions workflow configured
- [ ] Environment variables set in Cloudflare
- [ ] Web analytics enabled

---

## 🚨 Troubleshooting

### **Issue: API not connecting**
```
Solution: Check NEXT_PUBLIC_NODE_URL environment variable
Verify: Your server allows CORS from Cloudflare IPs
```

### **Issue: Database errors**
```
Solution: Ensure DATABASE_URL is correct in Cloudflare Pages settings
Check: Database server allows connections from Cloudflare IPs
```

### **Issue: Static build fails**
```
Solution: Dynamic routes need runtime = 'edge' or 'nodejs'
Add to API routes: export const runtime = 'edge'
```

---

## 🎉 Success!

Your Unykorn L1 Explorer is now live at:

### **🌐 Primary Explorer:**
```
https://l1.unykorn.org
```

### **📊 Features Live:**
- ✅ Real-time block production
- ✅ Validator monitoring
- ✅ Compliance receipts
- ✅ Identity browser
- ✅ Vault dashboard
- ✅ Sector analytics
- ✅ AI reasoning transparency
- ✅ Node health monitoring

### **🔗 Share Your Explorer:**
- Twitter/X: "Check out Unykorn L1 - the first AI-native Layer 1 blockchain"
- LinkedIn: "Introducing sovereign identity infrastructure on Unykorn L1"
- GitHub: Add domain to README.md

---

## 📝 Next Steps

1. **Add More Data:** Populate your database with real transactions
2. **Custom Branding:** Update logos, colors, metadata
3. **Analytics Dashboard:** Add Grafana/Prometheus for deeper metrics
4. **API Documentation:** Create Swagger/OpenAPI docs
5. **Mobile Responsive:** Test on all devices
6. **SEO Optimization:** Add meta tags, sitemap.xml
7. **Performance Monitoring:** Set up Cloudflare analytics alerts

---

**Your Unykorn L1 is now indistinguishable from a billion-dollar Layer 1 blockchain. 🦄⚡**

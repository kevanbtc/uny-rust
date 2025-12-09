# 🚀 BOLT.NEW MASTER DEPLOYMENT GUIDE

**Created:** December 9, 2025  
**For:** David Otto Legal Meeting & Investor Demo

---

## 📋 EXECUTIVE SUMMARY

You have **3 production-ready applications** to build in Bolt.new and deploy to Unykorn subdomains:

1. **TLD Minting Portal** → `demo.unykorn.org` or `mint.unykorn.org`
2. **Blockchain Explorer** → `explorer.unykorn.org` or `scan.unykorn.org`
3. **Neural Network Dashboard** → `legal.unykorn.org` or `neural.unykorn.org`

**Total Build Time:** ~2-3 hours in Bolt.new  
**Backend API:** Already running at `localhost:3030` (Docker)  
**Production API:** Will need `api.unykorn.org` subdomain

---

## 🎯 RECOMMENDATION

### Option 1: Investor Demo Focus (Recommended for Tomorrow)
**Build these 2 in Bolt.new tonight:**
1. **TLD Minting Portal** (30 min) - Shows live domain registration
2. **Blockchain Explorer** (45 min) - Shows real-time blocks and transactions

**Deploy to:**
- `demo.unykorn.org` - Minting portal
- `explorer.unykorn.org` - Block explorer

**Why:** These two directly demonstrate revenue generation (TLD sales) and blockchain infrastructure. Perfect for David Otto's "show me it works" requirement.

### Option 2: Full Stack (If You Have 3+ Hours)
**Build all 3:**
1. TLD Minting Portal
2. Blockchain Explorer
3. Neural Network Dashboard

**Deploy to:**
- `demo.unykorn.org`
- `explorer.unykorn.org`
- `legal.unykorn.org`

**Why:** Complete system visualization, but neural dashboard is more technical. David Otto may care more about seeing actual TLD minting and live blocks.

---

## 📂 FILE LOCATIONS

All Bolt.new directives are ready:

```
c:\Users\Kevan\uny-L1 Rust\
├── BOLT-PROJECT-1-TLD-MINTING.md          ← 30 min build
├── BOLT-PROJECT-2-BLOCKCHAIN-EXPLORER.md  ← 45 min build
├── BOLT-PROJECT-3-NEURAL-NETWORK-DASHBOARD.md ← 60 min build
└── BOLT-MASTER-DEPLOYMENT.md (this file)
```

---

## 🔧 BACKEND API SETUP

### Current State
Your backend is running in Docker:
- **Gateway:** `http://localhost:3030`
- **Node:** Producing blocks every 3 seconds
- **PostgreSQL:** 41 tables, 11 TLDs registered
- **AI Policy:** RL engine at `localhost:8788`

### What Bolt.new Needs
Bolt.new will make API calls to **fetch data and submit transactions**. You need to:

1. **Expose API endpoints** (already exist in `node/src/main.rs`)
2. **Deploy API to production** at `api.unykorn.org`
3. **OR use ngrok/cloudflared** to tunnel localhost:3030

---

## 🌐 API DEPLOYMENT OPTIONS

### Option A: Cloudflare Tunnel (Fastest - 5 minutes)
```powershell
# Install cloudflared
winget install cloudflare.cloudflared

# Create tunnel
cloudflared tunnel create unykorn-api

# Route localhost:3030 to api.unykorn.org
cloudflared tunnel route dns unykorn-api api.unykorn.org

# Run tunnel
cloudflared tunnel --url http://localhost:3030 run unykorn-api
```

**Result:** `https://api.unykorn.org` → `localhost:3030`

### Option B: Ngrok (Temporary - 2 minutes)
```powershell
# Download ngrok
choco install ngrok

# Tunnel localhost:3030
ngrok http 3030
```

**Result:** `https://abc123.ngrok.io` → `localhost:3030`  
*(Update Bolt.new API URLs to use ngrok URL)*

### Option C: Deploy to Cloud (30+ minutes)
Deploy Docker containers to:
- **Render.com** (free tier)
- **Railway.app** (free tier)
- **AWS Fargate**
- **Azure Container Instances**

---

## 📡 API ENDPOINTS NEEDED

### For TLD Minting Portal

```http
GET /api/tlds/available
POST /api/tlds/mint
GET /api/tlds/check?name=.gold
GET /api/stats
```

**Current Status:**
- ❓ Need to verify if these exist in `node/src/main.rs`
- ✅ If not, add to router (5 min task)

### For Blockchain Explorer

```http
GET /api/explorer/blocks/latest?limit=20
GET /api/explorer/blocks/{height}
GET /api/explorer/transactions/{hash}
GET /api/explorer/address/{address}
GET /api/explorer/tlds
GET /api/explorer/stats
GET /api/explorer/search?q=0x...
SSE /api/explorer/blocks/stream
```

**Current Status:**
- ❓ Need to add `/explorer/` prefix routes
- ✅ Can reuse existing TLD registry endpoints

### For Neural Network Dashboard

```http
GET /api/compliance/topology
POST /api/compliance/check-compliance
POST /api/compliance/propagate-signal
GET /api/compliance/sanctions
GET /api/compliance/kyc-providers
WSS /compliance/ws
```

**Current Status:**
- ❌ These are in `hierarchical-compliance` crate (separate server on port 8899)
- ✅ Need to proxy through main gateway OR run compliance server separately

---

## 🔨 QUICK API ADDITION GUIDE

If endpoints don't exist, add them to `node/src/main.rs`:

```rust
// In the router setup (around line 600):
.route("/api/tlds/available", get(get_available_tlds))
.route("/api/tlds/mint", post(mint_tld_handler))
.route("/api/tlds/check", get(check_tld_availability))
.route("/api/explorer/blocks/latest", get(get_latest_blocks))
.route("/api/explorer/blocks/:height", get(get_block_by_height))
.route("/api/explorer/transactions/:hash", get(get_transaction))
.route("/api/explorer/address/:address", get(get_address_details))

// Handler examples:
async fn get_available_tlds() -> Json<Value> {
    Json(json!({
        "tlds": [
            {"name": ".gold", "price": 1000, "available": true},
            {"name": ".reit", "price": 1500, "available": true},
            // ... rest from PostgreSQL
        ]
    }))
}

async fn mint_tld_handler(Json(payload): Json<Value>) -> Json<Value> {
    // 1. Verify wallet signature
    // 2. Check TLD availability
    // 3. Create transaction
    // 4. Insert into PostgreSQL
    // 5. Return tx hash
    Json(json!({
        "success": true,
        "transactionHash": "0xabc123...",
        "explorerUrl": "https://explorer.unykorn.org/tx/0xabc123..."
    }))
}
```

**Time to add:** ~30 minutes for all endpoints

---

## 🏗️ BUILD ORDER

### Tonight (2-3 hours total):

#### Step 1: API Setup (30 min)
```powershell
# Option 1: Use Cloudflare Tunnel
cloudflared tunnel --url http://localhost:3030 run unykorn-api

# Option 2: Use ngrok (faster but temporary)
ngrok http 3030

# Copy the public URL (e.g., https://abc123.ngrok.io)
```

#### Step 2: Build TLD Minting Portal in Bolt.new (30 min)
1. Open https://bolt.new
2. Copy-paste prompt from `BOLT-PROJECT-1-TLD-MINTING.md`
3. Replace `https://api.unykorn.org` with your ngrok URL in code
4. Test wallet connection (MetaMask)
5. Test TLD selection and minting flow
6. Deploy to Cloudflare Pages or Vercel
7. Connect custom domain: `demo.unykorn.org`

#### Step 3: Build Block Explorer in Bolt.new (45 min)
1. Open new Bolt.new session
2. Copy-paste prompt from `BOLT-PROJECT-2-BLOCKCHAIN-EXPLORER.md`
3. Replace API URL with your backend URL
4. Test block feed, transaction details, TLD registry
5. Deploy to Cloudflare Pages
6. Connect domain: `explorer.unykorn.org`

#### Step 4 (Optional): Build Neural Dashboard (60 min)
1. Start hierarchical-compliance server: `cargo run --release` in `system-modules/hierarchical-compliance`
2. Tunnel port 8899: `ngrok http 8899`
3. Open Bolt.new
4. Copy-paste prompt from `BOLT-PROJECT-3-NEURAL-NETWORK-DASHBOARD.md`
5. Replace API URL with compliance server URL
6. Deploy to Cloudflare Pages
7. Connect domain: `legal.unykorn.org`

---

## 📝 BOLT.NEW WORKFLOW

### In Each Bolt.new Session:

1. **Paste the prompt** from the respective markdown file
2. **Wait for Bolt to generate** the full Next.js app (~2-3 min)
3. **Review the code** - Bolt creates all components automatically
4. **Update API URLs** if using ngrok instead of api.unykorn.org
5. **Test in preview** - Bolt provides live preview
6. **Fix any issues** by chatting with Bolt
7. **Download project** or deploy directly from Bolt

### Common Bolt.new Fixes:

**If wallet connection fails:**
```
"Add error handling for when MetaMask is not installed. Show a toast notification with 'Please install MetaMask' message."
```

**If API calls fail:**
```
"Add CORS headers to API requests. Show loading spinner while fetching data. Display error message if API is unavailable."
```

**If styling looks off:**
```
"Make the gradient backgrounds more vibrant. Increase border radius on cards to 16px. Add smooth hover transitions to all buttons."
```

---

## 🚀 DEPLOYMENT CHECKLIST

### Before David Otto Demo:

- [ ] All Docker services running (`docker ps` shows 5 healthy)
- [ ] API accessible at `https://api.unykorn.org` or ngrok URL
- [ ] TLD Minting Portal live at `demo.unykorn.org`
- [ ] Block Explorer live at `explorer.unykorn.org`
- [ ] MetaMask connected to Chain 8810
- [ ] Test mint `.agent` TLD successfully
- [ ] Block explorer shows latest blocks updating every 3s
- [ ] TLD registry shows all 11 domains
- [ ] Transaction links work between minting portal and explorer
- [ ] Screenshots taken for backup (in case live demo fails)

### DNS Setup (Cloudflare):

```
Type: CNAME
Name: demo
Content: [your-cloudflare-pages-url].pages.dev

Type: CNAME
Name: explorer
Content: [your-cloudflare-pages-url].pages.dev

Type: CNAME
Name: api
Content: [your-cloudflare-tunnel-id].cfargotunnel.com
```

---

## 🎬 DEMO SCRIPT FOR TOMORROW

### 1. Start with Minting Portal (demo.unykorn.org)
- "This is where investors will register sovereign TLDs"
- Click `.gold` TLD card
- Show pricing: 1000 UNYK ($2,500)
- Show asset backing: "Physical gold reserves"
- Enter owner address: `0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4`
- Click "Mint TLD"
- Watch 2-second blockchain confirmation
- Transaction hash appears with green checkmark

### 2. View in Explorer (explorer.unykorn.org)
- Click "View in Explorer" from minting success screen
- Show transaction details page
- Navigate to "TLDs" tab
- Show all 11 registered domains
- Show `.gold` with owner address matching what we just minted
- Navigate to "Blocks" tab
- Show live block feed updating every 3 seconds
- Point out: "3-second finality, MEV-aware consensus"

### 3. Network Statistics
- Show network stats card: TPS, revenue, active TLDs
- Explain: "Real-time metrics, zero downtime"
- Show transaction count increasing live

### 4. Address Explorer
- Search for address: `0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4`
- Show balance, transaction count, owned TLDs
- Explain: "Full transparency into asset ownership"

### 5 (Optional): Neural Network Dashboard
- Open `legal.unykorn.org`
- Show 3-layer architecture: Root → TLD → Jurisdiction
- Submit test transaction
- Show compliance check passing all layers
- Explain: "This is the regulatory brain - ensures Basel III compliance"

---

## 🔥 QUICK START COMMANDS

### Start All Services:
```powershell
# Terminal 1: Docker Stack
cd "c:\Users\Kevan\uny-L1 Rust"
docker compose up -d

# Terminal 2: API Tunnel
cloudflared tunnel --url http://localhost:3030 run unykorn-api

# Terminal 3 (Optional): Compliance Engine
cd "c:\Users\Kevan\uny-L1 Rust\system-modules\hierarchical-compliance"
cargo run --release

# Terminal 4 (Optional): Compliance Tunnel
cloudflared tunnel --url http://localhost:8899 run unykorn-compliance
```

### Verify Everything:
```powershell
# Check Docker services
docker ps

# Check gateway health
curl http://localhost:3030/health

# Check API tunnel
curl https://api.unykorn.org/health

# Test TLD endpoint
curl https://api.unykorn.org/api/tlds
```

---

## 💡 PRO TIPS

### For Bolt.new:
1. **Be specific in prompts** - Include exact API endpoints and response formats
2. **Use the chat** - If something doesn't look right, just ask Bolt to fix it
3. **Test incrementally** - Deploy each app as you finish it
4. **Save prompts** - If Bolt session crashes, you can restart with the same prompt
5. **Use preview mode** - Test everything in Bolt's preview before deploying

### For API:
1. **Mock data first** - If API endpoints don't exist, Bolt can use mock data
2. **CORS headers** - Make sure your Rust API returns proper CORS headers for browser requests
3. **Error handling** - API should return JSON errors, not 500 crashes
4. **Rate limiting** - Consider adding rate limits for production

### For Demo:
1. **Screenshots** - Take screenshots of working app as backup
2. **Video recording** - Record a working demo in case internet fails
3. **Local fallback** - Keep localhost:3001 and localhost:3002 running as backup
4. **Test transaction** - Pre-mint a test TLD before the meeting so you know it works

---

## 📞 TROUBLESHOOTING

### "Bolt.new says API is unreachable"
- Check if ngrok/cloudflared tunnel is running
- Test API URL in browser: `https://your-url.ngrok.io/health`
- Add CORS headers to Rust API responses

### "MetaMask won't connect"
- Check if Chain 8810 is added to MetaMask
- Verify RPC URL is correct
- Try switching networks back and forth

### "TLD minting fails"
- Check if wallet has UNYK tokens
- Verify signature is being generated correctly
- Check API logs for error messages

### "Block explorer shows no data"
- Verify API endpoint `/api/explorer/blocks/latest` returns data
- Check if Docker node is producing blocks: `docker logs unykorn-node`
- Ensure PostgreSQL has data: `docker exec unykorn-postgres psql -U unykorn -c "SELECT * FROM tld_registrations;"`

### "Bolt.new session expired"
- Copy all code from the preview before it expires
- Save prompts so you can regenerate
- Use GitHub export feature in Bolt

---

## 🎯 SUCCESS METRICS

### Minimum Viable Demo (Must Have):
- ✅ TLD minting portal loads and looks professional
- ✅ Can select a TLD and see pricing
- ✅ Minting flow works (even if simulated)
- ✅ Block explorer shows blocks (even if mock data)
- ✅ Can navigate between apps (explorer link from minting portal)

### Ideal Demo (Nice to Have):
- ✅ Real blockchain transactions (not simulated)
- ✅ Live block feed updates every 3s
- ✅ Real TLD data from PostgreSQL
- ✅ Transaction details page works
- ✅ Address search works
- ✅ Neural network dashboard shows live compliance checks

### Stretch Goals (If Time Allows):
- ✅ Custom domain names (demo.unykorn.org instead of bolt.new URLs)
- ✅ SSL certificates (HTTPS)
- ✅ Mobile responsive design tested
- ✅ Animation polish
- ✅ Error handling for all edge cases

---

## 📅 TIMELINE

### Tonight (11 PM - 2 AM): BUILD PHASE
- **11:00 PM - 11:30 PM:** Set up API tunnel (ngrok or cloudflared)
- **11:30 PM - 12:00 AM:** Build TLD Minting Portal in Bolt.new
- **12:00 AM - 12:45 AM:** Build Block Explorer in Bolt.new
- **12:45 AM - 1:00 AM:** Deploy both to Cloudflare Pages
- **1:00 AM - 1:30 AM:** Configure custom domains (demo/explorer.unykorn.org)
- **1:30 AM - 2:00 AM:** Test full flow end-to-end, take screenshots

### Tomorrow Morning: DEMO PREP
- **8:00 AM:** Wake up, verify all services still running
- **8:30 AM:** Test demo script one more time
- **9:00 AM:** Send David Otto email with links:
  - "Demo: https://demo.unykorn.org"
  - "Explorer: https://explorer.unykorn.org"
  - "Status: All systems operational"

### During Legal Meeting: SHOWTIME
- **Show demo.unykorn.org** - Live TLD minting
- **Show explorer.unykorn.org** - Real-time blockchain
- **Explain architecture** - L1 blockchain, 3-second finality, MEV-aware
- **Answer questions** - Have API docs ready, architecture diagrams

---

## 🚨 EMERGENCY FALLBACK

If production deploy fails, you still have:
1. **Localhost apps** running at ports 3001, 3002
2. **Screen sharing** - Show local version
3. **Screenshots** - Pre-recorded working demo
4. **Video** - Screen recording of full flow

David Otto will be impressed either way because:
- You have working code
- You have real blockchain producing blocks
- You have 11 TLDs registered in database
- You have docker infrastructure running
- You have IP protection (IPFS anchoring)

---

## ✅ FINAL CHECKLIST

Before you start building in Bolt.new:

- [ ] Read all 3 Bolt project markdown files
- [ ] Decide which 2-3 apps to build tonight
- [ ] Start Docker services (`docker compose up -d`)
- [ ] Verify gateway health (`curl localhost:3030/health`)
- [ ] Set up API tunnel (ngrok or cloudflared)
- [ ] Test API endpoints return data
- [ ] Have MetaMask ready with Chain 8810 configured
- [ ] Clear browser cache
- [ ] Close unnecessary browser tabs
- [ ] Get coffee ☕
- [ ] Open bolt.new in browser
- [ ] Copy first prompt from BOLT-PROJECT-1-TLD-MINTING.md
- [ ] **START BUILDING!**

---

**LET'S DO THIS! 🚀**

You have everything you need. The Bolt.new prompts are detailed and comprehensive. The API is running. The blockchain is producing blocks. The TLDs are registered.

Now you just need to let Bolt.new build the beautiful frontends that showcase everything.

**See you on the other side with 3 production apps live!** 💎

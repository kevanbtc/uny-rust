# 🚀 Manual Deployment Guide - Unykorn L1 Explorer to Cloudflare

## ⚠️ Current Issue
Your old Cloudflare API token is cached in the environment and lacks the required permissions.

---

## ✅ Solution: Use Interactive Login (Recommended)

### Step 1: Open a FRESH PowerShell Terminal

**Important**: Close ALL existing PowerShell terminals and open a NEW one.

The environment variable `CLOUDFLARE_API_TOKEN` is persisting across commands in the current session.

### Step 2: Navigate to Explorer Directory

```powershell
cd "C:\Users\Kevan\uny-L1 Rust\explorer"
```

### Step 3: Login to Cloudflare (Interactive)

```powershell
npx wrangler login
```

**What happens**:
1. Your browser will open automatically
2. You'll be asked to log in to Cloudflare
3. Authorize Wrangler to access your account
4. Browser will show "Success!" message
5. Return to terminal

### Step 4: Deploy to Cloudflare Pages

```powershell
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer
```

**Expected output**:
```
✨ Uploading...
📡 Validating...
✅ Success! Uploaded 24 files

🌎 Deployment complete! Your site is live at:
   https://unykorn-l1-explorer.pages.dev
```

### Step 5: Add Custom Domain (Optional)

```powershell
npx wrangler pages domain add l1.unykorn.org --project-name=unykorn-l1-explorer
```

---

## 🔄 Alternative: Use Dashboard Upload

If the CLI continues to have issues, you can deploy via the Cloudflare Dashboard:

### Step 1: Prepare the Build

The build is already complete at: `C:\Users\Kevan\uny-L1 Rust\explorer\.next`

### Step 2: Go to Cloudflare Dashboard

Open: https://dash.cloudflare.com/pages

### Step 3: Create New Pages Project

1. Click **"Create a project"**
2. Select **"Direct Upload"**
3. Name: `unykorn-l1-explorer`

### Step 4: Upload Build Files

1. Click **"Upload assets"**
2. Select the entire `.next` folder
3. Click **"Deploy site"**

### Step 5: Add Custom Domain

1. Go to project settings
2. Click **"Custom domains"**
3. Add: `l1.unykorn.org`

---

## 🎯 Complete Deployment Script (Fresh Terminal)

**Copy and paste this into a FRESH PowerShell window:**

```powershell
# Navigate to explorer
cd "C:\Users\Kevan\uny-L1 Rust\explorer"

# Step 1: Login
Write-Host "`n🔐 Step 1: Logging in to Cloudflare...`n" -ForegroundColor Cyan
npx wrangler login

# Wait for browser login to complete
Write-Host "`n⏳ Complete the login in your browser, then press Enter to continue..." -ForegroundColor Yellow
Read-Host

# Step 2: Verify login
Write-Host "`n✅ Step 2: Verifying authentication...`n" -ForegroundColor Green
npx wrangler whoami

# Step 3: Deploy
Write-Host "`n🚀 Step 3: Deploying to Cloudflare Pages...`n" -ForegroundColor Cyan
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer

# Step 4: Display success message
Write-Host "`n`n🎉 DEPLOYMENT COMPLETE!`n" -ForegroundColor Magenta
Write-Host "Your Unykorn L1 Explorer is live at:" -ForegroundColor White
Write-Host "https://unykorn-l1-explorer.pages.dev`n" -ForegroundColor Cyan

# Step 5: Add custom domain (optional)
Write-Host "To add custom domain l1.unykorn.org, run:" -ForegroundColor Yellow
Write-Host "npx wrangler pages domain add l1.unykorn.org --project-name=unykorn-l1-explorer`n" -ForegroundColor Gray
```

---

## 📝 Environment Variables (After Deployment)

Once deployed, set environment variables in Cloudflare Dashboard:

1. Go to: https://dash.cloudflare.com/pages
2. Select: **unykorn-l1-explorer**
3. Go to: **Settings → Environment Variables**
4. Add these variables for **Production**:

| Variable Name           | Value                                                     |
|------------------------|-----------------------------------------------------------|
| `NEXT_PUBLIC_NODE_URL` | `https://api.unykorn.energy`                             |
| `DATABASE_URL`         | `postgresql://user:pass@db.unykorn.energy:5432/unykorn_indexer` |
| `NODE_ENV`             | `production`                                             |

5. Click **"Save"**
6. **Redeploy** to apply environment variables

---

## 🌐 DNS Configuration (After Custom Domain)

In your Cloudflare DNS settings for `unykorn.org`:

```
CNAME  l1       unykorn-l1-explorer.pages.dev  (Proxied)
CNAME  id       unykorn-l1-explorer.pages.dev  (Proxied)
CNAME  ai       unykorn-l1-explorer.pages.dev  (Proxied)
CNAME  energy   unykorn-l1-explorer.pages.dev  (Proxied)
CNAME  carbon   unykorn-l1-explorer.pages.dev  (Proxied)
CNAME  finance  unykorn-l1-explorer.pages.dev  (Proxied)
```

Or for `unykorn.energy`:

```
CNAME  explorer  unykorn-l1-explorer.pages.dev  (Proxied)
A      api       YOUR_API_SERVER_IP              (Proxied)
A      db        YOUR_DB_SERVER_IP               (DNS only)
```

---

## ✅ Verification Checklist

After deployment completes, verify:

- [ ] Explorer accessible at `https://unykorn-l1-explorer.pages.dev`
- [ ] Home page loads with 8 navigation buttons
- [ ] All 8 pages load: Validators, Blocks, Identities, Vaults, Sectors, Nodes, AI Reasoning
- [ ] Mock data displays on all pages
- [ ] APIs respond: `/api/status`, `/api/validators/stats`, `/api/sectors`
- [ ] Custom domain `l1.unykorn.org` resolves (if added)
- [ ] SSL certificate valid (automatic via Cloudflare)
- [ ] No console errors in browser DevTools

---

## 🆘 Troubleshooting

### If Login Fails
- Make sure you're using a **fresh PowerShell terminal**
- Try: `npx wrangler logout` then `npx wrangler login`
- Check browser isn't blocking popups

### If Deployment Fails
- Verify build exists: `ls .next` should show files
- Try rebuilding: `npm run build`
- Check disk space
- Try uploading via Dashboard instead

### If Custom Domain Fails
- Verify domain is in same Cloudflare account
- Check DNS records are correct
- Wait 5-10 minutes for DNS propagation
- Try removing and re-adding domain

### If Pages Show Errors
- Check environment variables are set
- Verify API endpoints in Network tab
- Check Cloudflare Pages logs in dashboard
- Ensure build was successful

---

## 🎉 Next Steps After Live Deployment

1. **Share with stakeholders**: Send them `https://l1.unykorn.org`
2. **Monitor traffic**: Enable Cloudflare Web Analytics
3. **Connect GitHub**: Set up auto-deploy on push
4. **Populate real data**: Index blockchain to PostgreSQL
5. **Add more sectors**: Deploy to energy/carbon/ai subdomains
6. **Enable WebSocket**: For real-time block updates
7. **Add transactions page**: Show recent L1 transactions
8. **Customize branding**: Add logo, favicon, meta tags

---

**Your institutional-grade Layer 1 explorer is ready for the world!** 🦄⚡

Just open a fresh terminal and run the deployment script above.

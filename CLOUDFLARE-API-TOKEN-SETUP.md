# 🔑 Cloudflare API Token Setup for Unykorn L1 Explorer

## Current Issue

Your current API token (`iwdId_5-vrxzehNQwtw9st4Bp4HKqiT2nrbotR7o`) lacks the required permissions for Cloudflare Pages deployment.

**Error**: `Authentication error [code: 10000]` - Missing `User->User Details->Read` permission

---

## ✅ Create a New API Token with Correct Permissions

### Step 1: Go to Cloudflare Dashboard

Open: https://dash.cloudflare.com/profile/api-tokens

### Step 2: Create Custom Token

Click **"Create Token"** → **"Create Custom Token"**

### Step 3: Configure Token Permissions

**Token Name**: `Unykorn L1 Pages Deployer`

**Permissions**:
```
Account | Cloudflare Pages | Edit
User    | User Details     | Read
Account | Account Settings | Read
```

**Specific Configuration**:

| Type    | Permission                     | Access |
|---------|--------------------------------|--------|
| Account | Cloudflare Pages               | Edit   |
| User    | User Details                   | Read   |
| Account | Account Settings               | Read   |

### Step 4: Account Resources

**Select**: Include → **Specific Account** → [Your Cloudflare Account]

### Step 5: Additional Settings

**Client IP Address Filtering**: Leave blank (optional)
**TTL**: Start Date: Now, End Date: Never (or set expiration)

### Step 6: Create Token

1. Click **"Continue to summary"**
2. Review permissions
3. Click **"Create Token"**
4. **COPY THE TOKEN IMMEDIATELY** (you won't see it again)

---

## 🚀 Deploy Using New Token

### Option 1: Using Environment Variable (Recommended)

```powershell
# Set the new token
$env:CLOUDFLARE_API_TOKEN = "YOUR_NEW_TOKEN_HERE"

# Deploy
cd "C:\Users\Kevan\uny-L1 Rust\explorer"
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer
```

### Option 2: Using Wrangler Login (Interactive)

```powershell
# Login interactively
wrangler login

# Deploy (will use authenticated session)
cd "C:\Users\Kevan\uny-L1 Rust\explorer"
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer
```

### Option 3: Complete Deployment Script

```powershell
# Complete deployment with new token
$env:CLOUDFLARE_API_TOKEN = "YOUR_NEW_TOKEN_HERE"

cd "C:\Users\Kevan\uny-L1 Rust\explorer"

# Verify token works
Write-Host "🔍 Verifying Cloudflare authentication..." -ForegroundColor Yellow
npx wrangler whoami

# Deploy
Write-Host "`n🚀 Deploying Unykorn L1 Explorer..." -ForegroundColor Cyan
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer

# Add custom domain (optional)
Write-Host "`n🌐 Adding custom domain..." -ForegroundColor Green
npx wrangler pages domain add l1.unykorn.org --project-name=unykorn-l1-explorer
```

---

## 📋 Required Token Permissions (Summary)

For Cloudflare Pages deployment, your API token **MUST** have:

✅ **Account-level**: Cloudflare Pages - Edit
✅ **User-level**: User Details - Read  
✅ **Account-level**: Account Settings - Read

### Why These Permissions?

- **Cloudflare Pages - Edit**: Create/update Pages projects and deployments
- **User Details - Read**: Retrieve account email and user information
- **Account Settings - Read**: Access account resources and zones

---

## 🔒 Alternative: Use Wrangler Login (Easiest)

Instead of managing API tokens, you can use interactive login:

```powershell
# Login via browser (OAuth)
wrangler login
```

This will:
1. Open your browser
2. Authenticate with Cloudflare
3. Store credentials securely
4. Work for all wrangler commands

**Recommended for development/testing**

---

## 🎯 After Token Setup - Deploy Commands

### Quick Deploy
```powershell
cd "C:\Users\Kevan\uny-L1 Rust\explorer"
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer
```

### Deploy with Custom Domain
```powershell
# Deploy
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer

# Add domain
npx wrangler pages domain add l1.unykorn.org --project-name=unykorn-l1-explorer
```

### Deploy with Environment Variables
```powershell
# Set production environment variables
npx wrangler pages secret put NEXT_PUBLIC_NODE_URL --project-name=unykorn-l1-explorer
# Enter: https://api.unykorn.energy

npx wrangler pages secret put DATABASE_URL --project-name=unykorn-l1-explorer
# Enter: postgresql://user:pass@db.unykorn.energy:5432/unykorn_indexer
```

---

## 🆘 Troubleshooting

### Error: "Authentication error [code: 10000]"
**Solution**: Token lacks required permissions. Create new token with permissions above.

### Error: "Account not found"
**Solution**: Ensure "Account Resources" includes your specific Cloudflare account.

### Error: "Pages project not found"
**Solution**: First deployment will create the project automatically. Subsequent deploys will update it.

### Error: "Invalid token"
**Solution**: 
1. Token may be expired
2. Token may have been revoked
3. Check for typos when copying token

---

## 📝 Next Steps After Successful Deployment

1. **Verify deployment**:
   ```powershell
   Start-Process "https://unykorn-l1-explorer.pages.dev"
   ```

2. **Add custom domain**:
   - Via CLI: `wrangler pages domain add l1.unykorn.org`
   - Via Dashboard: Pages → unykorn-l1-explorer → Custom Domains

3. **Configure DNS** (in Cloudflare DNS):
   ```
   CNAME l1.unykorn.org → unykorn-l1-explorer.pages.dev
   ```

4. **Set environment variables**:
   - Go to Cloudflare Dashboard
   - Pages → unykorn-l1-explorer → Settings → Environment Variables
   - Add: `NEXT_PUBLIC_NODE_URL`, `DATABASE_URL`

5. **Enable Cloudflare Analytics**:
   - Web Analytics → Add site → unykorn-l1-explorer.pages.dev

6. **Set up GitHub auto-deploy** (optional):
   - Connect GitHub repository
   - Add `CLOUDFLARE_API_TOKEN` to GitHub Secrets
   - Push to main branch triggers automatic deployment

---

## 🎉 Success Indicators

After successful deployment, you'll see:

```
✨ Deployment complete! Take a peek over at
   https://unykorn-l1-explorer.pages.dev

🎉 Uploading...
📡 Validating...
✅ Success! Uploaded 24 files

🌎 Your deployment is live at:
   https://unykorn-l1-explorer.pages.dev
```

---

## 🔗 Useful Links

- **Cloudflare API Tokens**: https://dash.cloudflare.com/profile/api-tokens
- **Cloudflare Pages Dashboard**: https://dash.cloudflare.com/pages
- **Wrangler Documentation**: https://developers.cloudflare.com/workers/wrangler/
- **Pages Deployment Guide**: https://developers.cloudflare.com/pages/get-started/

---

**Your explorer is ready to go live! Just create the new API token and run the deployment command.** 🦄⚡

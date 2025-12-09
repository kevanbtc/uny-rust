# 🚀 QUICK FIX: Deploy Unykorn L1 Explorer NOW

## The Issue
OAuth login is timing out. Let's use a proper API token instead.

---

## ✅ SOLUTION: Create New Token (2 minutes)

### Step 1: Create Token in Cloudflare Dashboard

1. **Open**: https://dash.cloudflare.com/profile/api-tokens
2. **Click**: "Create Token" button
3. **Select**: "Create Custom Token"

### Step 2: Configure Token (Copy This Exactly)

**Token Name**: `Unykorn-Pages-Deploy`

**Permissions** (Add these 3):

| Type    | Permission           | Access |
|---------|---------------------|--------|
| Account | Cloudflare Pages    | Edit   |
| User    | User Details        | Read   |
| Account | Account Settings    | Read   |

### Step 3: Set Account Resources

- Select: **Include → Specific Account**
- Choose: **Your Cloudflare Account** from dropdown

### Step 4: Create and Copy Token

1. Click **"Continue to summary"**
2. Click **"Create Token"**
3. **COPY THE TOKEN** (you'll only see it once!)

---

## 🚀 Deploy NOW (Copy & Paste)

### Replace `YOUR_NEW_TOKEN_HERE` with the token you just created:

```powershell
# Navigate to explorer
cd "C:\Users\Kevan\uny-L1 Rust\explorer"

# Set the NEW token
$env:CLOUDFLARE_API_TOKEN = "YOUR_NEW_TOKEN_HERE"

# Verify it works
npx wrangler whoami

# Deploy!
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer
```

---

## 📋 Example (with fake token)

```powershell
cd "C:\Users\Kevan\uny-L1 Rust\explorer"
$env:CLOUDFLARE_API_TOKEN = "abc123XYZ789_REAL_TOKEN_HERE"
npx wrangler whoami
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer
```

---

## ✅ Expected Success Output

```
✨ Uploading... (24 files)
📡 Validating...
✅ Success! Uploaded 24 files

🌎 Deployment complete!
   https://unykorn-l1-explorer.pages.dev

🎉 View your site at: https://unykorn-l1-explorer.pages.dev
```

---

## 🌐 Add Custom Domain (After Deploy)

```powershell
# Add l1.unykorn.org
npx wrangler pages domain add l1.unykorn.org --project-name=unykorn-l1-explorer
```

Then in Cloudflare DNS:
```
CNAME  l1  unykorn-l1-explorer.pages.dev  (Proxied)
```

---

## 🆘 If You Get "Missing Permissions" Error

Make sure all 3 permissions are set:
- ✅ Account → Cloudflare Pages → Edit
- ✅ User → User Details → Read
- ✅ Account → Account Settings → Read

Delete the token and create a new one with all 3.

---

## 🎯 Alternative: Use Dashboard Upload

If CLI continues to fail:

1. Go to: https://dash.cloudflare.com/pages
2. Click: **"Create a project" → "Upload assets"**
3. Name: `unykorn-l1-explorer`
4. Upload: Select the `.next` folder from `C:\Users\Kevan\uny-L1 Rust\explorer\.next`
5. Click: **"Deploy site"**

---

**Your complete L1 explorer is ready - just need the right token to deploy!** 🦄⚡

**Estimated time to deploy: 2 minutes** ⏱️

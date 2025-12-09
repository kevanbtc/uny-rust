# 🔑 EXACT Token Permissions Needed

## Go to: https://dash.cloudflare.com/profile/api-tokens

## Edit Token: `permissions2`

## Set These EXACT Permissions:

### ✅ Required Permissions (5 total):

| Type    | Resource            | Permission       | Access |
|---------|---------------------|------------------|--------|
| Account | Account             | Read             | ✅      |
| Account | Cloudflare Pages    | Edit             | ✅      |
| Account | Account Settings    | Read             | ✅      |
| User    | Memberships         | Read             | ✅      |
| User    | User Details        | Read             | ✅      |

### Account Resources:
- **Include → All accounts**

## 🚀 After Saving, Run:

```powershell
cd "C:\Users\Kevan\uny-L1 Rust\explorer"
$env:CLOUDFLARE_API_TOKEN = "Q8flvxO4FEbs0hG4aHcGyIwS0vBd8sUdQIqfVyOF"
npx wrangler pages deploy .next --project-name=unykorn-l1-explorer
```

## ⚠️ Missing Permission Error?

If you still get errors, delete the token and create a **NEW** token with the **"Edit Cloudflare Workers" template**, then:
- Add: Account → Cloudflare Pages → Edit
- Add: User → Memberships → Read

This template includes all needed permissions by default.

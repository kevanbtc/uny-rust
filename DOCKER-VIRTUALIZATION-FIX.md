# Fixing Docker Desktop Virtualization Issue

## Problem
Docker Desktop requires hardware virtualization to be enabled in your system's BIOS/UEFI and Windows features.

## Solution Options

### Option 1: Enable Virtualization (Recommended for Full Stack)

#### Step 1: Enable in BIOS/UEFI
1. **Restart your computer**
2. **Enter BIOS/UEFI** (usually press F2, F10, Del, or Esc during boot)
3. **Find virtualization settings** (location varies by manufacturer):
   - Intel: Look for "Intel VT-x" or "Intel Virtualization Technology"
   - AMD: Look for "AMD-V" or "SVM Mode"
4. **Enable the setting**
5. **Save and exit BIOS**

Common BIOS locations:
- **HP**: Advanced → System Options → Virtualization Technology
- **Dell**: Virtualization Support → Enable Intel Virtualization Technology
- **Lenovo**: Security → Virtualization → Enable
- **ASUS**: Advanced → CPU Configuration → Intel Virtualization Technology
- **MSI**: OC → CPU Features → Intel Virtualization Tech

#### Step 2: Enable Windows Features
After enabling in BIOS, run PowerShell **as Administrator**:

```powershell
# Enable Hyper-V and related features
Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V -All
Enable-WindowsOptionalFeature -Online -FeatureName VirtualMachinePlatform
Enable-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform

# Restart required
Restart-Computer
```

Or manually enable via Windows Features:
1. Press `Win + R`, type `optionalfeatures`
2. Check these boxes:
   - ✅ Hyper-V
   - ✅ Virtual Machine Platform
   - ✅ Windows Hypervisor Platform
3. Click OK and restart

#### Step 3: Install WSL2 (Alternative to Hyper-V)
If you prefer WSL2 over Hyper-V:

```powershell
# Run as Administrator
wsl --install
wsl --set-default-version 2

# Restart required
Restart-Computer
```

After restart, Docker Desktop should work.

---

### Option 2: Run L1 Natively (No Docker Required) ⚡

You can run the Unykorn L1 **without Docker** using native Rust binaries and local services.

#### Quick Start - Native Mode

1. **Start the L1 node**:
```powershell
# Build and run
cargo run --release --bin node
```

2. **Start monitoring** (optional):
```powershell
# In a new terminal
cargo run --release -p ai-fee-optimizer
```

3. **Test the node**:
```powershell
curl http://localhost:3030/status
```

#### Benefits of Native Mode
✅ No virtualization required  
✅ Faster build times (no Docker overhead)  
✅ Direct access to all services  
✅ Easier debugging with Rust tools  
✅ Lower resource usage  

#### Limitations
❌ No automatic service orchestration  
❌ No built-in monitoring dashboards (Grafana)  
❌ Manual process management  
❌ Oracles must be run separately  

---

### Option 3: Use Ubuntu VM or Bare Metal Linux

Since Docker issues are Windows-specific, you could:

1. **Install Ubuntu** (dual boot or dedicated machine)
2. **Follow UBUNTU-SETUP-GUIDE.md** (already in this repo)
3. **Full Docker stack works perfectly** on Linux

Ubuntu 22.04/24.04 setup is ~15 minutes and has zero virtualization issues.

---

## Recommended Path Based on Your Needs

### For Development & Testing
→ **Option 2: Native Mode** (fastest to get started)
```powershell
cargo run --release --bin node
```

### For Full Production Stack
→ **Option 1: Enable Virtualization** + Docker Desktop
- All 12 services
- Grafana dashboards
- Automated oracles
- Production-ready

### For Long-term Production
→ **Option 3: Ubuntu Server**
- Most stable
- Best performance
- Industry standard
- No Windows licensing issues

---

## Next Steps

**If you want to continue now without Docker:**
```powershell
# Build the node
cargo build --release --bin node

# Start it
.\target\release\node.exe

# In another terminal, test it
curl http://localhost:3030/status

# Register an Energy identity
curl -X POST http://localhost:3030/identity/register `
  -H "Content-Type: application/json" `
  -d '{\"identity_id\":\"solar_test.energy\",\"sector\":\"Energy\",\"metadata\":{}}'

# Submit Energy event
curl -X POST http://localhost:3030/sector/Energy/submit-event `
  -H "Content-Type: application/json" `
  -d '{\"identity_id\":\"solar_test.energy\",\"event_data\":\"...\"}'
```

**If you want to enable Docker (takes ~10 min):**
1. Restart → Enter BIOS → Enable VT-x/AMD-V
2. Boot Windows → Run `start-docker.ps1` (I created this for you)
3. Run `.\quick-start.ps1 -Build`

Let me know which path you prefer!

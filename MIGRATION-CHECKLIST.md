# 🦄 UNYKORN MIGRATION CHECKLIST - Windows → Ubuntu

Complete pre-migration checklist to ensure zero data loss during OS transition.

---

## ⚠️ **CRITICAL: DO NOT SKIP BACKUPS**

**Migration Type:** Choose one before proceeding:
- [ ] **Dual Boot** (keep Windows, add Ubuntu) - Safest
- [ ] **Full Wipe** (replace Windows entirely) - Maximum performance
- [ ] **Separate Drive** (dedicated Ubuntu disk) - Best isolation

---

## 📦 **PHASE 1: BACKUP EVERYTHING**

### **1.1 Git Repositories**

Push ALL uncommitted changes:

```powershell
# Push Unykorn L1
cd "C:\Users\Kevan\uny-L1 Rust"
git add .
git commit -m "Pre-Ubuntu migration backup"
git push origin main

# Push any other repos
cd "C:\Users\Kevan\<other-repo>"
git add .
git commit -m "Pre-Ubuntu migration backup"
git push
```

Verify on GitHub:
- [ ] Unykorn L1 pushed
- [ ] AI optimizer code pushed
- [ ] All branches synced
- [ ] No uncommitted changes left

### **1.2 SSH Keys & Credentials**

Backup from: `C:\Users\Kevan\.ssh\`

```powershell
# Copy to USB or cloud
Copy-Item -Recurse "C:\Users\Kevan\.ssh" -Destination "D:\backup\ssh"
```

Files to backup:
- [ ] `id_rsa` (private key)
- [ ] `id_rsa.pub` (public key)
- [ ] `known_hosts`
- [ ] `config` (if exists)

### **1.3 Configuration Files**

Backup these if they exist:

```powershell
# Git config
Copy-Item "$HOME\.gitconfig" -Destination "D:\backup\"

# VS Code settings
Copy-Item -Recurse "$HOME\AppData\Roaming\Code\User" -Destination "D:\backup\vscode-settings"

# PowerShell profile
Copy-Item "$HOME\Documents\PowerShell\Microsoft.PowerShell_profile.ps1" -Destination "D:\backup\"
```

- [ ] `.gitconfig`
- [ ] VS Code settings & extensions list
- [ ] Shell profiles

### **1.4 Important Documents & Projects**

```powershell
# Projects
Copy-Item -Recurse "C:\Users\Kevan\uny-L1 Rust" -Destination "D:\backup\projects\"

# Documents
Copy-Item -Recurse "C:\Users\Kevan\Documents" -Destination "D:\backup\documents\"

# Desktop files (if any)
Copy-Item -Recurse "C:\Users\Kevan\Desktop" -Destination "D:\backup\desktop\"
```

- [ ] All projects backed up
- [ ] Important documents copied
- [ ] Desktop files saved
- [ ] Downloads folder checked

### **1.5 Database Files**

Backup any local databases:

```powershell
# AI optimizer metrics DB
Copy-Item "C:\Users\Kevan\uny-L1 Rust\ai-fee-optimizer\metrics.db" -Destination "D:\backup\databases\"

# Any SQLite/other DBs
Copy-Item "path\to\*.db" -Destination "D:\backup\databases\"
```

- [ ] Metrics database
- [ ] Any other local DBs
- [ ] Blockchain data (if applicable)

### **1.6 Environment Variables & Secrets**

Document any custom environment variables:

```powershell
# List all custom env vars
Get-ChildItem Env: | Where-Object { $_.Name -like "*API*" -or $_.Name -like "*KEY*" -or $_.Name -like "*TOKEN*" }
```

Save to file:
- [ ] API keys
- [ ] Access tokens
- [ ] Custom PATH entries
- [ ] Service URLs

---

## 💾 **PHASE 2: PREPARE INSTALLATION MEDIA**

### **2.1 Download Ubuntu**

- [ ] Download Ubuntu 24.04 LTS from https://ubuntu.com/download/desktop
- [ ] Verify SHA256 checksum
- [ ] File size should be ~5GB

### **2.2 Create Bootable USB**

Using **Rufus** (recommended for Windows):

1. [ ] Download Rufus from https://rufus.ie
2. [ ] Insert USB drive (8GB+, will be erased)
3. [ ] Open Rufus
4. [ ] Select Ubuntu ISO
5. [ ] Partition scheme: GPT
6. [ ] Target system: UEFI
7. [ ] Click START
8. [ ] Wait for completion (~10 minutes)

### **2.3 Verify USB**

- [ ] USB drive labeled "Ubuntu 24.04 LTS"
- [ ] Contains boot files
- [ ] Size ~5GB used

---

## 🖥️ **PHASE 3: PRE-INSTALLATION SYSTEM PREP**

### **3.1 BIOS/UEFI Settings**

Reboot and enter BIOS (usually F2, F10, F12, or Del during startup):

Changes needed:
- [ ] **Secure Boot**: Disable (or set to "Other OS")
- [ ] **Fast Boot**: Disable
- [ ] **Boot Order**: USB first
- [ ] **UEFI Mode**: Enabled (not Legacy/CSM)
- [ ] **Virtualization**: Enable Intel VT-x or AMD-V (for Docker/K8s)

Save and exit.

### **3.2 Disk Space Check**

For **dual boot**, need 100GB+ free:

```powershell
# Check available space
Get-PSDrive C | Select-Object Used,Free
```

If needed:
- [ ] Shrink Windows partition (via Disk Management)
- [ ] Leave 100GB+ unallocated for Ubuntu
- [ ] Defragment C: drive first

### **3.3 Windows Updates**

- [ ] Install all pending Windows updates
- [ ] Reboot to ensure system is stable
- [ ] Disable Fast Startup: Control Panel → Power Options → Choose what the power buttons do → Uncheck "Turn on fast startup"

---

## 🚀 **PHASE 4: INSTALLATION**

### **4.1 Boot from USB**

1. [ ] Insert Ubuntu USB
2. [ ] Reboot
3. [ ] Press boot menu key (F12, F8, or Esc)
4. [ ] Select USB drive
5. [ ] Choose "Try or Install Ubuntu"

### **4.2 Installation Type**

**For Dual Boot:**
- [ ] Select "Install Ubuntu alongside Windows"
- [ ] Allocate at least 100GB to Ubuntu
- [ ] Set swap size = RAM size (for hibernation)

**For Full Wipe:**
- [ ] Select "Erase disk and install Ubuntu"
- [ ] Confirm you backed up EVERYTHING

**For Separate Drive:**
- [ ] Select "Something else"
- [ ] Choose second drive
- [ ] Create partitions manually:
  - `/boot/efi` - 512MB (FAT32)
  - `/` - 50GB+ (ext4)
  - `/home` - Remaining space (ext4)
  - `swap` - Equal to RAM

### **4.3 Installation Settings**

- [ ] Language: English (or your preference)
- [ ] Keyboard: US (or your layout)
- [ ] Username: Same as Windows for consistency
- [ ] Computer name: unykorn-dev
- [ ] Password: Strong password
- [ ] Check "Require password to log in"
- [ ] Check "Download updates while installing"
- [ ] Check "Install third-party software"

### **4.4 Complete Installation**

- [ ] Installation takes 15-30 minutes
- [ ] Remove USB when prompted
- [ ] Reboot

---

## ✅ **PHASE 5: POST-INSTALLATION**

### **5.1 First Boot**

- [ ] Boot into Ubuntu (not Windows)
- [ ] Log in
- [ ] Connect to WiFi/Ethernet
- [ ] Open Terminal (Ctrl+Alt+T)

### **5.2 System Update**

```bash
sudo apt update && sudo apt upgrade -y
sudo reboot
```

### **5.3 Transfer Setup Script**

Copy `ubuntu-sovereign-dev-setup.sh` to Ubuntu:

**Option 1: USB**
```bash
cp /media/$USER/USB_NAME/ubuntu-sovereign-dev-setup.sh ~/
chmod +x ubuntu-sovereign-dev-setup.sh
```

**Option 2: Git Clone**
```bash
git clone https://github.com/YOUR_USERNAME/uny-L1-rust.git ~/sovereign/unykorn/uny-L1-rust
```

### **5.4 Run Setup Script**

```bash
cd ~
bash ubuntu-sovereign-dev-setup.sh
```

Wait 15-30 minutes for completion.

### **5.5 Restore SSH Keys**

```bash
mkdir -p ~/.ssh
chmod 700 ~/.ssh
# Copy keys from backup
cp /path/to/backup/id_rsa ~/.ssh/
cp /path/to/backup/id_rsa.pub ~/.ssh/
chmod 600 ~/.ssh/id_rsa
chmod 644 ~/.ssh/id_rsa.pub

# Test
ssh -T git@github.com
```

### **5.6 Restore Git Config**

```bash
git config --global user.name "Your Name"
git config --global user.email "your.email@example.com"
```

### **5.7 Clone Repositories**

```bash
cd ~/sovereign/unykorn
git clone https://github.com/YOUR_USERNAME/uny-L1-rust.git
cd uny-L1-rust
cargo build --release
```

### **5.8 Verify Everything Works**

```bash
# Rust
rustc --version
cargo --version

# Docker
docker run hello-world

# Kubernetes
kubectl version --client

# Node.js
node --version

# Python
python3 --version

# Build Unykorn
cd ~/sovereign/unykorn/uny-L1-rust/node
cargo build --release
```

---

## 🎯 **PHASE 6: OPTIMIZATION**

### **6.1 VS Code**

```bash
sudo snap install code --classic
code --install-extension rust-lang.rust-analyzer
```

### **6.2 Grafana (Optional)**

```bash
sudo apt install -y adduser libfontconfig1 musl
wget https://dl.grafana.com/oss/release/grafana_10.2.3_amd64.deb
sudo dpkg -i grafana_10.2.3_amd64.deb
sudo systemctl enable grafana-server
sudo systemctl start grafana-server
```

### **6.3 Ollama (Optional, for AI)**

```bash
curl -fsSL https://ollama.com/install.sh | sh
ollama serve
ollama pull llama2
```

---

## ✅ **FINAL CHECKLIST**

Before considering migration complete:

- [ ] Ubuntu boots successfully
- [ ] All tools installed via setup script
- [ ] Docker works (`docker run hello-world`)
- [ ] Rust compiles (`cargo build --release`)
- [ ] Git access works (`ssh -T git@github.com`)
- [ ] Unykorn node builds successfully
- [ ] AI optimizer builds successfully
- [ ] All repos cloned and accessible
- [ ] SSH keys restored and working
- [ ] No critical files left on Windows

---

## 🔄 **DUAL BOOT: CHOOSING OS AT STARTUP**

If dual boot:
- Grub menu appears at startup
- Default: Ubuntu (boots in 10 seconds)
- Select "Windows Boot Manager" to boot Windows
- Change default: Edit `/etc/default/grub`

---

## 🆘 **EMERGENCY RECOVERY**

If something goes wrong:

### **Can't boot Ubuntu:**
- Boot from USB again
- Select "Try Ubuntu"
- Access your files from `/media/username/Ubuntu`
- Copy to external drive

### **Can't boot Windows (dual boot):**
- Use Windows installation USB
- Select "Repair your computer"
- Run Startup Repair

### **Lost data:**
- Check your backups from Phase 1
- GitHub repos should have all code
- USB/external drive has documents

---

## 📞 **SUPPORT RESOURCES**

- Ubuntu Forums: https://ubuntuforums.org
- Ask Ubuntu: https://askubuntu.com
- Rust Discord: https://discord.gg/rust-lang
- Docker Docs: https://docs.docker.com

---

## 🎉 **MIGRATION COMPLETE**

Once all items checked:

**You now have:**
- ✅ Native Docker & Kubernetes
- ✅ Rust with WASM support
- ✅ Production-grade dev environment
- ✅ No Windows virtualization drama
- ✅ Full Unykorn development stack

**Continue building:**
```bash
cd ~/sovereign/unykorn/uny-L1-rust
cargo run --release
```

🦄 **Welcome to sovereign development on Ubuntu.**

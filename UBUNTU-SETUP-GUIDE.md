# 🦄 UNYKORN SOVEREIGN DEV ENVIRONMENT - UBUNTU SETUP GUIDE

Complete guide for setting up your Ubuntu-based blockchain development environment.

---

## 📋 **SYSTEM REQUIREMENTS**

- **Ubuntu 24.04 LTS** (Desktop or Server)
- **16GB RAM minimum** (32GB+ recommended for validators)
- **100GB free disk space** (500GB+ for full nodes)
- **SSD strongly recommended** (blockchain I/O intensive)
- Internet connection for downloads

---

## 🚀 **QUICK START**

### **1. Install Ubuntu 24.04 LTS**

Download from: https://ubuntu.com/download/desktop

Create bootable USB with Rufus (Windows) or Etcher (cross-platform).

**Installation Options:**
- **Dual Boot**: Keep Windows as backup (recommended for first-time Ubuntu users)
- **Full Wipe**: Replace Windows entirely (maximum performance)
- **Separate Drive**: Use dedicated SSD/HDD for Ubuntu

### **2. First Boot**

After installation, open Terminal (Ctrl+Alt+T) and update:

```bash
sudo apt update && sudo apt upgrade -y
```

### **3. Transfer Setup Script**

Copy `ubuntu-sovereign-dev-setup.sh` to Ubuntu:

**Option A: USB Drive**
```bash
cp /media/$USER/USB_NAME/ubuntu-sovereign-dev-setup.sh ~/
```

**Option B: GitHub** (if repos already pushed)
```bash
git clone https://github.com/YOUR_USERNAME/uny-L1-rust.git
cd uny-L1-rust
```

**Option C: Direct download** (if hosted)
```bash
wget https://your-domain.com/ubuntu-sovereign-dev-setup.sh
```

### **4. Run Setup Script**

```bash
chmod +x ubuntu-sovereign-dev-setup.sh
bash ubuntu-sovereign-dev-setup.sh
```

**Installation takes 15-30 minutes** depending on internet speed.

### **5. Reboot**

After script completes:

```bash
sudo reboot
```

---

## ✅ **VERIFICATION**

After reboot, verify all tools:

```bash
# Rust
rustc --version
cargo --version
rustup show

# Docker
docker --version
docker ps

# Kubernetes
kubectl version --client
sudo k3s kubectl get nodes

# Node.js
node --version
npm --version
yarn --version

# Python
python3 --version
pip3 --version

# Go
go version

# GitHub CLI
gh --version
```

---

## 📁 **PROJECT STRUCTURE**

Your workspace is automatically created at:

```
~/sovereign/
├── unykorn/        # Unykorn L1 blockchain
├── ai/             # AI fee optimizer & agents
├── agents/         # Autonomous agents
├── l1/             # L1 infrastructure
├── rwa/            # Real-world assets
├── tld/            # Top-level domain
├── vaults/         # Secure storage
└── tools/          # Developer tools
```

---

## 🔧 **WHAT'S INSTALLED**

### **Core Development**
- ✅ Docker & Docker Compose (native, no Hyper-V)
- ✅ Kubernetes (k3s lightweight distribution)
- ✅ Rancher Desktop (container management GUI)

### **Programming Languages**
- ✅ Rust (stable + nightly, WASM target)
- ✅ Node.js LTS (via nvm)
- ✅ Python 3 (with pip, venv)
- ✅ Go (latest stable)

### **Package Managers**
- ✅ Cargo (Rust)
- ✅ npm, yarn, pnpm (JavaScript)
- ✅ pip (Python)
- ✅ apt (system packages)

### **Developer Tools**
- ✅ GitHub CLI (gh)
- ✅ Git
- ✅ tmux (terminal multiplexer)
- ✅ vim (text editor)
- ✅ htop (system monitor)
- ✅ jq (JSON processor)

### **Performance Tuning**
- ✅ Network buffer optimization
- ✅ File descriptor limits increased
- ✅ Swap tuning for builds
- ✅ Docker BuildKit enabled

---

## 🐳 **DOCKER USAGE**

Docker runs natively (no virtualization overhead):

```bash
# Test Docker
docker run hello-world

# Run Prometheus
docker run -d -p 9090:9090 prom/prometheus

# Docker Compose
docker compose up -d
```

---

## ☸️ **KUBERNETES USAGE**

k3s is pre-configured:

```bash
# Check cluster
kubectl get nodes

# Or use k3s directly
sudo k3s kubectl get pods -A

# Deploy app
kubectl apply -f deployment.yaml
```

---

## 🦀 **RUST DEVELOPMENT**

Your Rust toolchain is ready:

```bash
# Create new project
cargo new my-blockchain
cd my-blockchain

# Build for WASM
cargo build --target wasm32-unknown-unknown --release

# Run tests
cargo test

# Format code
cargo fmt

# Lint
cargo clippy
```

---

## 📦 **MOVING YOUR REPOS**

### **Method 1: Git Clone** (Recommended)

```bash
cd ~/sovereign/unykorn
git clone https://github.com/YOUR_USERNAME/uny-L1-rust.git
cd uny-L1-rust
cargo build --release
```

### **Method 2: USB Transfer**

```bash
cp -r /media/$USER/USB_NAME/uny-L1-rust ~/sovereign/unykorn/
cd ~/sovereign/unykorn/uny-L1-rust
cargo build --release
```

### **Method 3: Tarball**

On Windows:
```powershell
tar -czf unykorn-backup.tar.gz "C:\Users\Kevan\uny-L1 Rust"
```

On Ubuntu:
```bash
tar -xzf unykorn-backup.tar.gz -C ~/sovereign/unykorn/
```

---

## 🔐 **SSH KEYS**

Copy your SSH keys from Windows:

```bash
# On Windows (save to USB or cloud)
# Keys at: C:\Users\Kevan\.ssh\

# On Ubuntu
mkdir -p ~/.ssh
chmod 700 ~/.ssh
# Copy id_rsa and id_rsa.pub
chmod 600 ~/.ssh/id_rsa
chmod 644 ~/.ssh/id_rsa.pub

# Test GitHub connection
ssh -T git@github.com
```

---

## 🚀 **START BUILDING**

### **Run Unykorn Node**

```bash
cd ~/sovereign/unykorn/uny-L1-rust/node
cargo run --release
```

### **Run AI Optimizer**

```bash
cd ~/sovereign/unykorn/uny-L1-rust/ai-fee-optimizer
cargo run --release
```

### **Start Prometheus**

```bash
cd ~/sovereign/unykorn/uny-L1-rust/ai-fee-optimizer/.tools/prometheus-*
./prometheus --config.file=prometheus.yml
```

---

## 🐛 **TROUBLESHOOTING**

### **Docker Permission Denied**

```bash
sudo usermod -aG docker $USER
# Log out and back in
```

### **Rust Not Found**

```bash
source "$HOME/.cargo/env"
# Or log out and back in
```

### **kubectl Not Found**

```bash
# Use k3s directly
sudo k3s kubectl get nodes

# Or fix PATH
echo 'export PATH=$PATH:/usr/local/bin' >> ~/.bashrc
source ~/.bashrc
```

### **Build Errors**

```bash
# Update Rust
rustup update

# Clean build
cargo clean
cargo build --release
```

---

## 📊 **OPTIONAL: AI ACCELERATORS**

For GPU-accelerated AI inference:

### **NVIDIA CUDA** (NVIDIA GPUs)

```bash
# Install CUDA toolkit
sudo apt install nvidia-cuda-toolkit

# Install cuDNN
# Follow: https://developer.nvidia.com/cudnn
```

### **AMD ROCm** (AMD GPUs)

```bash
# Add ROCm repo
wget https://repo.radeon.com/rocm/rocm.gpg.key -O - | gpg --dearmor | sudo tee /etc/apt/keyrings/rocm.gpg > /dev/null
echo "deb [arch=amd64 signed-by=/etc/apt/keyrings/rocm.gpg] https://repo.radeon.com/rocm/apt/debian jammy main" | sudo tee /etc/apt/sources.list.d/rocm.list

sudo apt update
sudo apt install rocm-hip-sdk
```

### **Ollama** (Local LLM inference)

```bash
curl -fsSL https://ollama.com/install.sh | sh
ollama serve
ollama pull llama2
```

---

## 🎯 **NEXT STEPS**

1. ✅ Verify all tools work
2. ✅ Clone your repos
3. ✅ Build and test Unykorn node
4. ✅ Set up Rancher Desktop
5. ✅ Deploy validator nodes
6. ✅ Configure monitoring (Prometheus + Grafana)
7. ✅ Resume Phase 3B development

---

## 📚 **RESOURCES**

- Ubuntu Docs: https://help.ubuntu.com
- Docker Docs: https://docs.docker.com
- Kubernetes Docs: https://kubernetes.io/docs
- Rust Book: https://doc.rust-lang.org/book/
- k3s Docs: https://docs.k3s.io

---

**You're now running a sovereign development environment. No Windows drama. No virtualization corruption. Just pure build power.**

🦄 **Welcome to Unykorn on Ubuntu.**

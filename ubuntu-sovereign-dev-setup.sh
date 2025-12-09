#!/bin/bash
################################################################################
# UNYKORN SOVEREIGN DEV ENVIRONMENT - UBUNTU 24.04 LTS
# One-command bootstrap for complete blockchain development stack
################################################################################

set -e

echo "🦄 UNYKORN SOVEREIGN DEV SETUP - Starting..."
echo "=============================================="

# Update system
echo "📦 Updating system packages..."
sudo apt update && sudo apt upgrade -y

# Essential build tools
echo "🔧 Installing essential build tools..."
sudo apt install -y \
    build-essential \
    curl \
    wget \
    git \
    vim \
    htop \
    tmux \
    jq \
    unzip \
    software-properties-common \
    apt-transport-https \
    ca-certificates \
    gnupg \
    lsb-release

# Docker (native, no Hyper-V)
echo "🐳 Installing Docker..."
curl -fsSL https://download.docker.com/linux/ubuntu/gpg | sudo gpg --dearmor -o /usr/share/keyrings/docker-archive-keyring.gpg
echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/docker-archive-keyring.gpg] https://download.docker.com/linux/ubuntu $(lsb_release -cs) stable" | sudo tee /etc/apt/sources.list.d/docker.list > /dev/null
sudo apt update
sudo apt install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
sudo usermod -aG docker $USER
sudo systemctl enable docker
sudo systemctl start docker

# Kubernetes (k3s lightweight)
echo "☸️ Installing k3s..."
curl -sfL https://get.k3s.io | sh -s - --write-kubeconfig-mode 644
mkdir -p ~/.kube
sudo cp /etc/rancher/k3s/k3s.yaml ~/.kube/config
sudo chown $USER:$USER ~/.kube/config

# Rust + cargo + WASM target
echo "🦀 Installing Rust..."
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup default stable
rustup update
rustup target add wasm32-unknown-unknown
rustup component add rustfmt clippy

# Node.js (latest LTS via nvm)
echo "📗 Installing Node.js..."
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash
export NVM_DIR="$HOME/.nvm"
[ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh"
nvm install --lts
nvm use --lts
npm install -g yarn pnpm

# Python + pip + venv
echo "🐍 Installing Python..."
sudo apt install -y python3 python3-pip python3-venv python3-dev
pip3 install --upgrade pip

# Go
echo "🔵 Installing Go..."
wget https://go.dev/dl/go1.21.5.linux-amd64.tar.gz
sudo rm -rf /usr/local/go
sudo tar -C /usr/local -xzf go1.21.5.linux-amd64.tar.gz
rm go1.21.5.linux-amd64.tar.gz
echo 'export PATH=$PATH:/usr/local/go/bin' >> ~/.bashrc
export PATH=$PATH:/usr/local/go/bin

# GitHub CLI
echo "🐙 Installing GitHub CLI..."
curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg | sudo dd of=/usr/share/keyrings/githubcli-archive-keyring.gpg
echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" | sudo tee /etc/apt/sources.list.d/github-cli.list > /dev/null
sudo apt update
sudo apt install -y gh

# Rancher Desktop (Linux native)
echo "🐄 Installing Rancher Desktop..."
wget https://github.com/rancher-sandbox/rancher-desktop/releases/download/v1.12.3/rancher-desktop-1.12.3-amd64.deb
sudo apt install -y ./rancher-desktop-1.12.3-amd64.deb
rm rancher-desktop-1.12.3-amd64.deb

# Performance tuning for blockchain nodes
echo "⚡ Applying performance tuning..."
sudo sysctl -w net.core.rmem_max=26214400
sudo sysctl -w net.core.rmem_default=26214400
sudo sysctl -w net.core.wmem_max=26214400
sudo sysctl -w net.core.wmem_default=26214400
echo "net.core.rmem_max=26214400" | sudo tee -a /etc/sysctl.conf
echo "net.core.wmem_max=26214400" | sudo tee -a /etc/sysctl.conf

# Increase file descriptors
echo "fs.file-max=2097152" | sudo tee -a /etc/sysctl.conf
echo "* soft nofile 65536" | sudo tee -a /etc/security/limits.conf
echo "* hard nofile 65536" | sudo tee -a /etc/security/limits.conf

# Swap tuning for Rust builds
sudo sysctl -w vm.swappiness=10
echo "vm.swappiness=10" | sudo tee -a /etc/sysctl.conf

# Create sovereign project structure
echo "📁 Creating project structure..."
mkdir -p ~/sovereign/{unykorn,ai,agents,l1,rwa,tld,vaults,tools}

# Environment variables
echo "🔐 Setting up environment..."
cat >> ~/.bashrc << 'EOF'

# Unykorn Sovereign Dev Environment
export SOVEREIGN_ROOT="$HOME/sovereign"
export UNYKORN_PATH="$SOVEREIGN_ROOT/unykorn"
export PATH="$HOME/.cargo/bin:$PATH"
export PATH="$HOME/.local/bin:$PATH"
export RUST_BACKTRACE=1
export DOCKER_BUILDKIT=1

# Aliases
alias k='kubectl'
alias d='docker'
alias dc='docker compose'
alias gs='git status'
alias gp='git pull'
alias gpu='git push'

# Rust build optimization
export CARGO_NET_GIT_FETCH_WITH_CLI=true
export CARGO_INCREMENTAL=1
EOF

source ~/.bashrc

# Verify installations
echo ""
echo "✅ INSTALLATION COMPLETE!"
echo "=========================="
echo ""
echo "🦀 Rust: $(rustc --version)"
echo "📦 Cargo: $(cargo --version)"
echo "🐳 Docker: $(docker --version)"
echo "☸️ Kubernetes: $(kubectl version --client --short 2>/dev/null || echo 'k3s installed')"
echo "📗 Node: $(node --version)"
echo "🧶 Yarn: $(yarn --version)"
echo "🐍 Python: $(python3 --version)"
echo "🔵 Go: $(go version)"
echo "🐙 GitHub CLI: $(gh --version | head -n1)"
echo ""
echo "📁 Project structure: ~/sovereign/"
echo ""
echo "⚠️ IMPORTANT: Log out and back in (or reboot) for all changes to take effect."
echo ""
echo "🚀 Ready to build Unykorn!"

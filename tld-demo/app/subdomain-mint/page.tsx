'use client';

import { useState, useEffect } from 'react';

// Unykorn L1 Chain Configuration
const UNYKORN_CHAIN_CONFIG = {
  chainId: '0x226A', // 8810 in hex
  chainName: 'Unykorn L1',
  nativeCurrency: {
    name: 'UNYK',
    symbol: 'UNYK',
    decimals: 18,
  },
  rpcUrls: ['http://localhost:3030/rpc', 'https://rpc.unykorn.org'],
  blockExplorerUrls: ['https://explorer.unykorn.org'],
};

interface Ecosystem {
  name: string;
  tld: string;
  icon: string;
  price: number;
  priceUSD: number;
  assetClass: string;
  description: string;
  examples: string[];
  capabilities: string[];
  complianceRules?: string[];
}

const ECOSYSTEMS: Ecosystem[] = [
  {
    name: 'Gold Identity Network',
    tld: '.gold',
    icon: '🥇',
    price: 1000,
    priceUSD: 1000,
    assetClass: 'Physical Gold Reserves (VaultProof-backed)',
    description: 'Precious metal identity network backed by physical gold reserves',
    examples: ['aurum.gold', 'vault001.gold', 'premium.gold'],
    capabilities: ['Sovereign Identity NFT', 'Asset Vault Wallet (ERC-6551)', 'Compliance Profile', 'Gold-Backed Identity'],
    complianceRules: ['GOLD-ASSAY', 'GOLD-CUSTODY', 'GOLD-PURITY'],
  },
  {
    name: 'Real Estate Network',
    tld: '.reit',
    icon: '🏢',
    price: 1500,
    priceUSD: 1500,
    assetClass: 'Commercial Real Estate Network',
    description: 'Tokenized real estate network for REIT participants and property vaults',
    examples: ['alpha.reit', 'fund3.reit', 'trust.reit'],
    capabilities: ['Property Vault Identity', 'REIT Participant Profile', 'Institutional Entity Account', 'Compliance Registry'],
    complianceRules: ['REIT-DEED', 'REIT-VALUATION', 'REIT-DISCLOSURE'],
  },
  {
    name: 'Energy Infrastructure',
    tld: '.energy',
    icon: '⚡',
    price: 2000,
    priceUSD: 2000,
    assetClass: 'Renewables, Production Credits, Mining Infrastructure',
    description: 'Energy infrastructure ecosystem for producers, meters, and carbon-linked devices',
    examples: ['node58.energy', 'gridlink.energy', 'solarhub.energy'],
    capabilities: ['Producer Identity', 'Smart Meter Account', 'Carbon Credit Registry', 'Mining Node Identity'],
  },
  {
    name: 'Carbon Offset Network',
    tld: '.carbon',
    icon: '🌱',
    price: 1200,
    priceUSD: 1200,
    assetClass: 'Carbon Credits & Environmental Assets',
    description: 'Global carbon offset network for certificate vaults and offset issuers',
    examples: ['offset22.carbon', 'forest.carbon', 'green.carbon'],
    capabilities: ['Offset Certificate Vault', 'Carbon Credit Registry', 'Environmental Compliance', 'Issuer Identity'],
  },
  {
    name: 'AI Agent Network',
    tld: '.agent',
    icon: '🤖',
    price: 800,
    priceUSD: 800,
    assetClass: 'Autonomous AI Infrastructure',
    description: 'AI agent identity network with autonomous wallet capabilities',
    examples: ['sales.agent', 'orion.agent', 'guardian.agent'],
    capabilities: ['AI Agent Wallet', 'Autonomous Identity', 'Smart Contract Automation', 'Agent Orchestration'],
  },
  {
    name: 'Private Banking Network',
    tld: '.private',
    icon: '🔒',
    price: 5000,
    priceUSD: 5000,
    assetClass: 'Private Banking & Sovereign Trusts',
    description: 'Private banking & sovereign trust network for high-value accounts',
    examples: ['famtrust.private', 'vault007.private', 'dynasty.private'],
    capabilities: ['Private Trust Vault', 'Family Office Identity', 'Sovereign Account', 'Institutional Custody'],
  },
  {
    name: 'Digital Vault System',
    tld: '.vault',
    icon: '🔐',
    price: 3000,
    priceUSD: 3000,
    assetClass: 'Multi-Asset Institutional Custody',
    description: 'Multi-asset digital vault system for institutional clients',
    examples: ['prime.vault', 'otc32.vault', 'custody.vault'],
    capabilities: ['Institutional Vault', 'Multi-Asset Custody', 'OTC Desk Identity', 'Multi-Sig Operations'],
  },
  {
    name: 'RWA Registry',
    tld: '.rwa',
    icon: '💎',
    price: 2500,
    priceUSD: 2500,
    assetClass: 'Real-World Asset Registry',
    description: 'Global real-world asset registry for tokenized asset issuers',
    examples: ['land47.rwa', 'carbon.rwa', 'bond.rwa'],
    capabilities: ['Asset Tokenization', 'SPV Identity', 'Issuer Registry', 'RWA Compliance Profile'],
  },
  {
    name: 'Oil & Gas Ecosystem',
    tld: '.oil',
    icon: '🛢️',
    price: 1800,
    priceUSD: 1800,
    assetClass: 'Oil & Gas Production Assets',
    description: 'Oil & gas asset ecosystem for production and operator identities',
    examples: ['well11.oil', 'midstream.oil', 'refinery.oil'],
    capabilities: ['Well Identity', 'Production Tracking', 'Operator Registry', 'Commodity Tokenization'],
  },
];

export default function SubdomainMintPage() {
  const [walletAddress, setWalletAddress] = useState<string>('');
  const [walletConnected, setWalletConnected] = useState(false);
  const [balance, setBalance] = useState<string>('0');
  const [selectedEcosystem, setSelectedEcosystem] = useState<Ecosystem | null>(null);
  const [subdomainName, setSubdomainName] = useState('');
  const [isChecking, setIsChecking] = useState(false);
  const [isAvailable, setIsAvailable] = useState<boolean | null>(null);
  const [isMinting, setIsMinting] = useState(false);
  const [mintSuccess, setMintSuccess] = useState<any>(null);
  const [error, setError] = useState<string>('');

  // Check if MetaMask is installed
  const hasMetaMask = typeof window !== 'undefined' && typeof (window as any).ethereum !== 'undefined';

  // Connect wallet
  const connectWallet = async () => {
    if (!hasMetaMask) {
      setError('Please install MetaMask to continue');
      return;
    }

    try {
      const ethereum = (window as any).ethereum;

      // Request accounts
      const accounts = await ethereum.request({ method: 'eth_requestAccounts' });
      const address = accounts[0];

      // Check if we're on Unykorn L1, if not, add/switch network
      try {
        await ethereum.request({
          method: 'wallet_switchEthereumChain',
          params: [{ chainId: UNYKORN_CHAIN_CONFIG.chainId }],
        });
      } catch (switchError: any) {
        // Chain doesn't exist, add it
        if (switchError.code === 4902) {
          try {
            await ethereum.request({
              method: 'wallet_addEthereumChain',
              params: [UNYKORN_CHAIN_CONFIG],
            });
          } catch (addError) {
            console.error('Failed to add Unykorn L1:', addError);
            setError('Failed to add Unykorn L1 network');
            return;
          }
        } else {
          console.error('Failed to switch to Unykorn L1:', switchError);
          setError('Failed to switch to Unykorn L1 network');
          return;
        }
      }

      // Get balance
      const balanceHex = await ethereum.request({
        method: 'eth_getBalance',
        params: [address, 'latest'],
      });
      const balanceWei = parseInt(balanceHex, 16);
      const balanceUNYK = (balanceWei / 1e18).toFixed(2);

      setWalletAddress(address);
      setBalance(balanceUNYK);
      setWalletConnected(true);
      setError('');
    } catch (err) {
      console.error('Wallet connection error:', err);
      setError('Failed to connect wallet');
    }
  };

  // Check subdomain availability
  const checkAvailability = async () => {
    if (!subdomainName || !selectedEcosystem) return;

    const fullDomain = `${subdomainName}${selectedEcosystem.tld}`;
    setIsChecking(true);
    setIsAvailable(null);

    try {
      const response = await fetch(`http://localhost:3030/subdomain/check?domain=${fullDomain}`);
      const data = await response.json();
      setIsAvailable(data.available);
    } catch (err) {
      console.error('Availability check failed:', err);
      // Assume available if backend check fails
      setIsAvailable(true);
    } finally {
      setIsChecking(false);
    }
  };

  // Mint subdomain
  const mintSubdomain = async () => {
    if (!walletConnected || !selectedEcosystem || !subdomainName) return;

    const fullDomain = `${subdomainName}${selectedEcosystem.tld}`;
    setIsMinting(true);
    setError('');

    try {
      const ethereum = (window as any).ethereum;

      // Create payment transaction (send UNYK to minting contract/treasury)
      const priceWei = `0x${(selectedEcosystem.price * 1e18).toString(16)}`;
      const treasuryAddress = '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4'; // Replace with actual treasury

      const txHash = await ethereum.request({
        method: 'eth_sendTransaction',
        params: [{
          from: walletAddress,
          to: treasuryAddress,
          value: priceWei,
          gas: '0x5208', // 21000 gas
        }],
      });

      console.log('Payment transaction sent:', txHash);

      // Wait for transaction confirmation (simplified - in production use proper receipt checking)
      await new Promise(resolve => setTimeout(resolve, 3000));

      // Call backend to mint subdomain (creates NFT + vault)
      const mintResponse = await fetch('http://localhost:3030/subdomain/mint', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          subdomain: subdomainName,
          tld: selectedEcosystem.tld,
          ownerAddress: walletAddress,
          paymentTxHash: txHash,
        }),
      });

      if (!mintResponse.ok) {
        throw new Error('Minting failed');
      }

      const mintData = await mintResponse.json();

      setMintSuccess({
        fullDomain,
        nftTokenId: mintData.nftTokenId,
        vaultAddress: mintData.vaultAddress,
        txHash: mintData.transactionHash,
        complianceStatus: mintData.complianceStatus,
      });

      // Update balance
      const balanceHex = await ethereum.request({
        method: 'eth_getBalance',
        params: [walletAddress, 'latest'],
      });
      const balanceWei = parseInt(balanceHex, 16);
      const balanceUNYK = (balanceWei / 1e18).toFixed(2);
      setBalance(balanceUNYK);

    } catch (err: any) {
      console.error('Minting error:', err);
      setError(err.message || 'Minting failed. Please try again.');
    } finally {
      setIsMinting(false);
    }
  };

  // Auto-check availability when inputs change
  useEffect(() => {
    if (subdomainName && selectedEcosystem && subdomainName.length >= 3) {
      const timer = setTimeout(() => {
        checkAvailability();
      }, 500);
      return () => clearTimeout(timer);
    } else {
      setIsAvailable(null);
    }
  }, [subdomainName, selectedEcosystem]);

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-900 via-indigo-950 to-slate-900">
      {/* Animated background */}
      <div className="fixed inset-0 overflow-hidden pointer-events-none">
        <div className="absolute -top-40 -right-40 w-80 h-80 bg-cyan-500 rounded-full mix-blend-multiply filter blur-xl opacity-10 animate-blob"></div>
        <div className="absolute -bottom-40 -left-40 w-80 h-80 bg-violet-500 rounded-full mix-blend-multiply filter blur-xl opacity-10 animate-blob animation-delay-2000"></div>
      </div>

      <div className="relative z-10">
        {/* Header */}
        <header className="bg-black/30 backdrop-blur-md border-b border-cyan-500/30">
          <div className="max-w-7xl mx-auto px-4 py-8">
            <div className="flex justify-between items-center">
              <div>
                <h1 className="text-5xl font-bold mb-2">
                  <span className="bg-gradient-to-r from-cyan-400 to-violet-500 bg-clip-text text-transparent">
                    MINT SOVEREIGN IDENTITIES
                  </span>
                </h1>
                <p className="text-xl text-slate-300">Identity, Vaults, AI Agents, and RWA Accounts</p>
              </div>
              
              {/* Wallet Connection */}
              <div>
                {!walletConnected ? (
                  <button
                    onClick={connectWallet}
                    className="px-6 py-3 bg-gradient-to-r from-cyan-500 to-violet-600 rounded-lg font-bold text-white hover:shadow-lg hover:shadow-cyan-500/50 transition"
                  >
                    Connect MetaMask
                  </button>
                ) : (
                  <div className="bg-slate-800/50 border border-cyan-500/30 rounded-lg px-6 py-3">
                    <div className="text-xs text-slate-400 mb-1">WALLET</div>
                    <div className="text-sm text-cyan-400 font-mono">{walletAddress.slice(0, 6)}...{walletAddress.slice(-4)}</div>
                    <div className="text-xs text-slate-300 mt-1">{balance} UNYK</div>
                  </div>
                )}
              </div>
            </div>
            
            {error && (
              <div className="mt-4 bg-red-500/20 border border-red-500 rounded-lg p-4">
                <p className="text-red-300">{error}</p>
              </div>
            )}
          </div>
        </header>

        {/* Success Modal */}
        {mintSuccess && (
          <div className="fixed inset-0 bg-black/80 backdrop-blur-sm flex items-center justify-center z-50 p-4">
            <div className="bg-slate-900 border-2 border-cyan-500 rounded-2xl p-8 max-w-2xl w-full">
              <div className="text-center mb-6">
                <div className="text-6xl mb-4">✅</div>
                <h2 className="text-4xl font-bold bg-gradient-to-r from-cyan-400 to-violet-500 bg-clip-text text-transparent mb-2">
                  Subdomain Minted!
                </h2>
                <p className="text-2xl text-cyan-400 font-mono">{mintSuccess.fullDomain}</p>
              </div>

              <div className="space-y-4">
                <div className="bg-slate-800/50 rounded-lg p-4">
                  <div className="text-xs text-slate-400 mb-1">NFT TOKEN ID</div>
                  <div className="text-sm text-white font-mono break-all">{mintSuccess.nftTokenId}</div>
                </div>

                <div className="bg-slate-800/50 rounded-lg p-4">
                  <div className="text-xs text-slate-400 mb-1">ERC-6551 VAULT ADDRESS</div>
                  <div className="text-sm text-violet-400 font-mono break-all">{mintSuccess.vaultAddress}</div>
                </div>

                <div className="bg-slate-800/50 rounded-lg p-4">
                  <div className="text-xs text-slate-400 mb-1">TRANSACTION HASH</div>
                  <div className="text-sm text-cyan-400 font-mono break-all">{mintSuccess.txHash}</div>
                </div>

                {mintSuccess.complianceStatus && (
                  <div className="bg-green-500/20 border border-green-500 rounded-lg p-4">
                    <div className="text-xs text-green-400 font-bold mb-2">✅ COMPLIANCE VERIFIED</div>
                    <div className="grid grid-cols-3 gap-2 text-xs">
                      <div>
                        <div className="text-slate-400">Root</div>
                        <div className="text-green-300">{mintSuccess.complianceStatus.rootCheck}</div>
                      </div>
                      <div>
                        <div className="text-slate-400">TLD</div>
                        <div className="text-green-300">{mintSuccess.complianceStatus.tldCheck}</div>
                      </div>
                      <div>
                        <div className="text-slate-400">Jurisdiction</div>
                        <div className="text-green-300">{mintSuccess.complianceStatus.jurisdictionCheck}</div>
                      </div>
                    </div>
                  </div>
                )}
              </div>

              <div className="mt-6 flex gap-3">
                <a
                  href={`http://localhost:3001/tx/${mintSuccess.txHash}`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="flex-1 px-4 py-3 bg-cyan-500 text-white rounded-lg hover:bg-cyan-600 transition text-center font-bold"
                >
                  View in Explorer
                </a>
                <button
                  onClick={() => {
                    setMintSuccess(null);
                    setSubdomainName('');
                    setSelectedEcosystem(null);
                  }}
                  className="flex-1 px-4 py-3 bg-slate-700 text-white rounded-lg hover:bg-slate-600 transition font-bold"
                >
                  Mint Another
                </button>
              </div>
            </div>
          </div>
        )}

        <div className="max-w-7xl mx-auto px-4 py-12">
          {/* Minting Form */}
          <div className="bg-slate-900/50 backdrop-blur-md border border-cyan-500/30 rounded-2xl p-8 mb-12">
            <h2 className="text-3xl font-bold text-white mb-6">Create Your Subdomain</h2>
            
            <div className="grid md:grid-cols-2 gap-6 mb-6">
              {/* Subdomain Input */}
              <div>
                <label className="block text-sm text-slate-400 mb-2">SUBDOMAIN NAME</label>
                <input
                  type="text"
                  value={subdomainName}
                  onChange={(e) => setSubdomainName(e.target.value.toLowerCase().replace(/[^a-z0-9-]/g, ''))}
                  placeholder="myvault"
                  className="w-full px-4 py-3 bg-slate-800 border border-slate-700 rounded-lg text-white font-mono text-lg focus:border-cyan-500 focus:outline-none"
                  disabled={isMinting}
                />
                <p className="text-xs text-slate-500 mt-1">3-32 characters, alphanumeric and hyphens only</p>
              </div>

              {/* TLD Selector */}
              <div>
                <label className="block text-sm text-slate-400 mb-2">ECOSYSTEM (TLD)</label>
                <select
                  value={selectedEcosystem?.tld || ''}
                  onChange={(e) => {
                    const eco = ECOSYSTEMS.find(eco => eco.tld === e.target.value);
                    setSelectedEcosystem(eco || null);
                  }}
                  className="w-full px-4 py-3 bg-slate-800 border border-slate-700 rounded-lg text-white text-lg focus:border-cyan-500 focus:outline-none"
                  disabled={isMinting}
                >
                  <option value="">Select ecosystem...</option>
                  {ECOSYSTEMS.map(eco => (
                    <option key={eco.tld} value={eco.tld}>
                      {eco.icon} {eco.tld} - {eco.name}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            {/* Preview */}
            {subdomainName && selectedEcosystem && (
              <div className="bg-slate-800/50 border border-cyan-500/30 rounded-lg p-6 mb-6">
                <div className="text-xs text-slate-400 mb-2">YOUR SUBDOMAIN WILL BE:</div>
                <div className="text-3xl font-bold text-cyan-400 font-mono mb-4">
                  {subdomainName}{selectedEcosystem.tld}
                </div>
                
                {isChecking && (
                  <div className="flex items-center gap-2 text-slate-400">
                    <div className="w-4 h-4 border-2 border-slate-400 border-t-transparent rounded-full animate-spin"></div>
                    Checking availability...
                  </div>
                )}
                
                {!isChecking && isAvailable === true && (
                  <div className="flex items-center gap-2 text-green-400">
                    <div className="w-4 h-4 bg-green-400 rounded-full"></div>
                    Available!
                  </div>
                )}
                
                {!isChecking && isAvailable === false && (
                  <div className="flex items-center gap-2 text-red-400">
                    <div className="w-4 h-4 bg-red-400 rounded-full"></div>
                    Already taken
                  </div>
                )}

                {selectedEcosystem && (
                  <div className="mt-4 pt-4 border-t border-slate-700">
                    <div className="text-xs text-slate-400 mb-2">MINT PRICE</div>
                    <div className="text-2xl font-bold text-white">
                      {selectedEcosystem.price.toLocaleString()} UNYK
                      <span className="text-sm text-slate-400 ml-2">≈ ${selectedEcosystem.priceUSD.toLocaleString()} U-USD</span>
                    </div>
                  </div>
                )}
              </div>
            )}

            {/* Mint Button */}
            <button
              onClick={mintSubdomain}
              disabled={!walletConnected || !subdomainName || !selectedEcosystem || isAvailable === false || isMinting || subdomainName.length < 3}
              className="w-full py-4 bg-gradient-to-r from-cyan-500 to-violet-600 rounded-lg font-bold text-white text-lg hover:shadow-lg hover:shadow-cyan-500/50 transition disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {isMinting ? (
                <span className="flex items-center justify-center gap-2">
                  <div className="w-5 h-5 border-2 border-white border-t-transparent rounded-full animate-spin"></div>
                  Minting...
                </span>
              ) : (
                'Mint Subdomain'
              )}
            </button>
          </div>

          {/* Ecosystem Cards */}
          <h2 className="text-3xl font-bold text-white mb-6">Sovereign Ecosystems</h2>
          <p className="text-slate-400 mb-8">TLD roots are owned by Unykorn. Subdomains are mintable as identity units, vaults, AI agents, and asset accounts.</p>

          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
            {ECOSYSTEMS.map(eco => (
              <div
                key={eco.tld}
                className="bg-slate-900/50 backdrop-blur-md border border-slate-700 rounded-xl p-6 hover:border-cyan-500/50 transition cursor-pointer"
                onClick={() => setSelectedEcosystem(eco)}
              >
                <div className="text-5xl mb-3">{eco.icon}</div>
                <h3 className="text-2xl font-bold text-cyan-400 mb-1">{eco.tld}</h3>
                <p className="text-sm text-slate-400 mb-4">{eco.description}</p>

                <div className="mb-4">
                  <div className="text-xs text-slate-400 mb-2">ASSET CLASS</div>
                  <div className="text-xs text-slate-300">{eco.assetClass}</div>
                </div>

                <div className="mb-4">
                  <div className="text-xs text-slate-400 mb-2">EXAMPLE SUBDOMAINS</div>
                  <div className="flex flex-wrap gap-1">
                    {eco.examples.map(ex => (
                      <span key={ex} className="px-2 py-1 bg-violet-500/20 text-violet-300 rounded text-xs font-mono">
                        {ex}
                      </span>
                    ))}
                  </div>
                </div>

                <div className="mb-4">
                  <div className="text-xs text-slate-400 mb-2">CAPABILITIES</div>
                  <ul className="text-xs text-slate-300 space-y-1">
                    {eco.capabilities.slice(0, 3).map(cap => (
                      <li key={cap} className="flex items-start">
                        <span className="text-cyan-400 mr-1">•</span>
                        {cap}
                      </li>
                    ))}
                  </ul>
                </div>

                <div className="bg-cyan-500/10 border border-cyan-500/30 rounded-lg p-3">
                  <div className="text-xs text-slate-400 mb-1">MINT PRICE</div>
                  <div className="text-xl font-bold text-cyan-400">{eco.price.toLocaleString()} UNYK</div>
                  <div className="text-xs text-slate-400">≈ ${eco.priceUSD.toLocaleString()} U-USD</div>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* Footer */}
        <footer className="bg-black/30 backdrop-blur-md border-t border-cyan-500/30 py-8 mt-12">
          <div className="max-w-7xl mx-auto px-4 text-center">
            <p className="text-slate-400 mb-2">© 2024 Unykorn. All rights reserved.</p>
            <p className="text-slate-500 text-sm">Chain ID: 8810 • Native Token: UNYK • 3-Second Finality</p>
          </div>
        </footer>
      </div>
    </div>
  );
}

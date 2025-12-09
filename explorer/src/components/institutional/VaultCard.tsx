import React from 'react';
import { Card } from './Card';
import { Tag } from './Tag';
import { StatusChip } from './StatusChip';

interface VaultCardProps {
  vault: {
    vault_id: string;
    identity_id: string;
    balance: number;
    asset_type: string;
    compliance_status: string;
    ipfs_proof?: string;
    last_audit: string;
  };
}

/**
 * VaultCard — RWA Vault Display Component
 * Tokenized real-world assets with IPFS proofs and compliance overlays
 */
export const VaultCard: React.FC<VaultCardProps> = ({ vault }) => {
  const formatBalance = (balance: number) => {
    return balance.toLocaleString('en-US', {
      style: 'currency',
      currency: 'USD',
      minimumFractionDigits: 0,
      maximumFractionDigits: 0,
    });
  };
  
  const formatDate = (date: string) => {
    return new Date(date).toLocaleDateString('en-US', {
      month: 'short',
      day: 'numeric',
      year: 'numeric',
    });
  };
  
  return (
    <Card variant="elevated" padding="lg" hover glow>
      <div className="space-y-6">
        {/* Header */}
        <div className="flex items-start justify-between">
          <div className="space-y-2">
            <h3 className="text-h3 font-semibold text-text-primary">
              {vault.vault_id}
            </h3>
            <p className="text-small text-text-muted">
              Linked to <span className="text-identity-purple">{vault.identity_id}</span>
            </p>
          </div>
          <Tag variant="rwa" size="md" glow>
            {vault.asset_type}
          </Tag>
        </div>
        
        {/* Balance */}
        <div className="py-6 px-4 bg-rwa-gold/5 border border-rwa-gold/20 rounded-lg">
          <div className="flex flex-col gap-1">
            <span className="text-small text-text-muted">Total Value Locked</span>
            <span className="text-h2 font-bold text-rwa-gold">
              {formatBalance(vault.balance)}
            </span>
          </div>
        </div>
        
        {/* Metadata */}
        <div className="grid grid-cols-2 gap-4">
          <div className="flex flex-col gap-1">
            <span className="text-micro text-text-muted uppercase tracking-wider">Compliance</span>
            <StatusChip status={vault.compliance_status.toLowerCase() as any} />
          </div>
          <div className="flex flex-col gap-1">
            <span className="text-micro text-text-muted uppercase tracking-wider">Last Audit</span>
            <span className="text-small text-text-secondary">{formatDate(vault.last_audit)}</span>
          </div>
        </div>
        
        {/* IPFS Proof */}
        {vault.ipfs_proof && (
          <div className="pt-4 border-t border-border">
            <div className="flex items-center justify-between">
              <span className="text-small text-text-muted">IPFS Proof</span>
              <a
                href={`https://ipfs.io/ipfs/${vault.ipfs_proof}`}
                target="_blank"
                rel="noopener noreferrer"
                className="text-small text-accent-secondary hover:text-accent-secondary-hover font-mono"
              >
                {vault.ipfs_proof.slice(0, 12)}...
              </a>
            </div>
          </div>
        )}
      </div>
    </Card>
  );
};

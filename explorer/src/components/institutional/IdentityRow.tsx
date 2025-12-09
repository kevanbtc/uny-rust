import React from 'react';
import Link from 'next/link';
import { Tag } from './Tag';
import { StatusChip } from './StatusChip';

interface IdentityRowProps {
  identity: {
    identity_id: string;
    identity_type: string;
    controller: string;
    vault_balance: number;
    compliance_status: string;
    ai_dna_version: string;
    reputation_score: number;
    sector: string;
  };
}

/**
 * IdentityRow — Institutional Identity Display
 * Sovereign digital identity with TLD, vault, compliance, and AI-DNA
 */
export const IdentityRow: React.FC<IdentityRowProps> = ({ identity }) => {
  const formatAddress = (address: string) => {
    return `${address.slice(0, 8)}...${address.slice(-6)}`;
  };
  
  const formatBalance = (balance: number) => {
    if (balance >= 1000000) return `${(balance / 1000000).toFixed(2)}M`;
    if (balance >= 1000) return `${(balance / 1000).toFixed(1)}K`;
    return balance.toString();
  };
  
  const getIdentityTypeTag = (type: string) => {
    const typeMap: Record<string, any> = {
      'energy': 'rwa',
      'carbon': 'rwa',
      'agent': 'ai',
      'private': 'identity',
    };
    return typeMap[type.toLowerCase()] || 'default';
  };
  
  const getReputationColor = (score: number) => {
    if (score >= 90) return 'text-success';
    if (score >= 70) return 'text-warning';
    return 'text-error';
  };
  
  return (
    <tr className="border-b border-border-subtle hover:bg-surface-hover transition-colors duration-150">
      {/* Identity ID (TLD) */}
      <td className="px-4 py-4">
        <Link
          href={`/identities/${identity.identity_id}`}
          className="font-semibold text-accent-primary hover:text-accent-primary-hover transition-colors"
        >
          {identity.identity_id}
        </Link>
      </td>
      
      {/* Type Tag */}
      <td className="px-4 py-4">
        <Tag variant={getIdentityTypeTag(identity.identity_type)} size="sm">
          .{identity.identity_type}
        </Tag>
      </td>
      
      {/* Sector */}
      <td className="px-4 py-4">
        <span className="text-text-secondary text-small">
          {identity.sector}
        </span>
      </td>
      
      {/* Controller */}
      <td className="px-4 py-4">
        <span className="font-mono text-text-muted text-small">
          {formatAddress(identity.controller)}
        </span>
      </td>
      
      {/* Vault Balance */}
      <td className="px-4 py-4 text-right">
        <span className="font-semibold text-rwa-gold">
          ${formatBalance(identity.vault_balance)}
        </span>
      </td>
      
      {/* AI-DNA Version */}
      <td className="px-4 py-4">
        <span className="font-mono text-ai-green text-small">
          {identity.ai_dna_version}
        </span>
      </td>
      
      {/* Reputation Score */}
      <td className="px-4 py-4 text-right">
        <span className={`font-semibold ${getReputationColor(identity.reputation_score)}`}>
          {identity.reputation_score}
        </span>
      </td>
      
      {/* Compliance Status */}
      <td className="px-4 py-4">
        <StatusChip 
          status={identity.compliance_status.toLowerCase() as any}
        />
      </td>
    </tr>
  );
};

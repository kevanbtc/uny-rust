import React from 'react';
import Link from 'next/link';
import { StatusChip } from './StatusChip';
import { Tag } from './Tag';

interface ValidatorRowProps {
  validator: {
    validator_id: string;
    pubkey: string;
    voting_power: number;
    status: string;
    role: string;
    location?: string;
    uptime_percentage: number;
    blocks_signed: number;
  };
}

/**
 * ValidatorRow — Institutional Validator Display
 * Full validator profile in table format
 */
export const ValidatorRow: React.FC<ValidatorRowProps> = ({ validator }) => {
  const formatPubkey = (pubkey: string) => {
    return `${pubkey.slice(0, 10)}...${pubkey.slice(-8)}`;
  };
  
  const formatVotingPower = (power: number) => {
    if (power >= 1000000) return `${(power / 1000000).toFixed(2)}M`;
    if (power >= 1000) return `${(power / 1000).toFixed(0)}K`;
    return power.toString();
  };
  
  const getUptimeColor = (uptime: number) => {
    if (uptime >= 99) return 'text-success';
    if (uptime >= 95) return 'text-warning';
    return 'text-error';
  };
  
  return (
    <tr className="border-b border-border-subtle hover:bg-surface-hover transition-colors duration-150">
      {/* Validator ID */}
      <td className="px-4 py-4">
        <Link
          href={`/validators/${validator.validator_id}`}
          className="font-mono text-accent-primary hover:text-accent-primary-hover transition-colors"
        >
          {validator.validator_id}
        </Link>
      </td>
      
      {/* Role */}
      <td className="px-4 py-4">
        <Tag variant="ai" size="sm">{validator.role}</Tag>
      </td>
      
      {/* Pubkey */}
      <td className="px-4 py-4">
        <span className="font-mono text-text-muted text-small">
          {formatPubkey(validator.pubkey)}
        </span>
      </td>
      
      {/* Voting Power */}
      <td className="px-4 py-4 text-right">
        <span className="font-semibold text-text-primary">
          {formatVotingPower(validator.voting_power)}
        </span>
      </td>
      
      {/* Uptime */}
      <td className="px-4 py-4 text-right">
        <span className={`font-semibold ${getUptimeColor(validator.uptime_percentage)}`}>
          {validator.uptime_percentage.toFixed(2)}%
        </span>
      </td>
      
      {/* Blocks Signed */}
      <td className="px-4 py-4 text-right">
        <span className="text-text-secondary">
          {validator.blocks_signed.toLocaleString()}
        </span>
      </td>
      
      {/* Location */}
      <td className="px-4 py-4">
        <span className="text-text-muted text-small">
          {validator.location || 'Unknown'}
        </span>
      </td>
      
      {/* Status */}
      <td className="px-4 py-4">
        <StatusChip 
          status={validator.status.toLowerCase() as any} 
          pulse={validator.status.toLowerCase() === 'active'}
        />
      </td>
    </tr>
  );
};

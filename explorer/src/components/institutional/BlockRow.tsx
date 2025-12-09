import React from 'react';
import Link from 'next/link';

interface BlockRowProps {
  block: {
    block_number: number;
    block_hash: string;
    timestamp: string;
    proposer: string;
    transaction_count: number;
    gas_used: number;
    gas_limit: number;
  };
}

/**
 * BlockRow — Institutional Block Display
 * Real-time block data in table format
 */
export const BlockRow: React.FC<BlockRowProps> = ({ block }) => {
  const formatHash = (hash: string) => {
    return `${hash.slice(0, 10)}...${hash.slice(-8)}`;
  };
  
  const formatTimestamp = (timestamp: string) => {
    const date = new Date(timestamp);
    const now = new Date();
    const diff = Math.floor((now.getTime() - date.getTime()) / 1000);
    
    if (diff < 60) return `${diff}s ago`;
    if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
    return date.toLocaleDateString();
  };
  
  const getGasUsagePercentage = () => {
    return ((block.gas_used / block.gas_limit) * 100).toFixed(1);
  };
  
  const getGasUsageColor = () => {
    const percentage = (block.gas_used / block.gas_limit) * 100;
    if (percentage > 80) return 'text-error';
    if (percentage > 50) return 'text-warning';
    return 'text-success';
  };
  
  return (
    <tr className="border-b border-border-subtle hover:bg-surface-hover transition-colors duration-150">
      {/* Block Number */}
      <td className="px-4 py-4">
        <Link
          href={`/blocks/${block.block_number}`}
          className="font-semibold text-accent-primary hover:text-accent-primary-hover transition-colors"
        >
          #{block.block_number}
        </Link>
      </td>
      
      {/* Block Hash */}
      <td className="px-4 py-4">
        <span className="font-mono text-text-muted text-small">
          {formatHash(block.block_hash)}
        </span>
      </td>
      
      {/* Timestamp */}
      <td className="px-4 py-4">
        <span className="text-text-secondary text-small">
          {formatTimestamp(block.timestamp)}
        </span>
      </td>
      
      {/* Proposer */}
      <td className="px-4 py-4">
        <Link
          href={`/validators/${block.proposer}`}
          className="font-mono text-accent-primary hover:text-accent-primary-hover transition-colors text-small"
        >
          {block.proposer}
        </Link>
      </td>
      
      {/* Transactions */}
      <td className="px-4 py-4 text-center">
        <span className="px-3 py-1 bg-accent-primary/10 text-accent-primary rounded-full text-small font-medium">
          {block.transaction_count} txs
        </span>
      </td>
      
      {/* Gas Usage */}
      <td className="px-4 py-4 text-right">
        <div className="flex flex-col items-end gap-1">
          <span className={`font-semibold ${getGasUsageColor()}`}>
            {getGasUsagePercentage()}%
          </span>
          <span className="text-micro text-text-muted">
            {block.gas_used.toLocaleString()} / {block.gas_limit.toLocaleString()}
          </span>
        </div>
      </td>
    </tr>
  );
};

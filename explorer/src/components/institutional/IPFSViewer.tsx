import React from 'react';
import { Card } from './Card';

interface IPFSViewerProps {
  cid: string;
  title?: string;
  description?: string;
  type?: 'document' | 'proof' | 'audit' | 'legal';
}

/**
 * IPFSViewer — Immutable Document Display
 * View notarized PDFs, proof bundles, vault documents, legal wrappers
 */
export const IPFSViewer: React.FC<IPFSViewerProps> = ({
  cid,
  title = 'IPFS Document',
  description,
  type = 'document',
}) => {
  const typeConfig = {
    document: { color: 'text-text-primary', bg: 'bg-surface' },
    proof: { color: 'text-ai-green', bg: 'bg-ai-green/10' },
    audit: { color: 'text-accent-secondary', bg: 'bg-accent-secondary/10' },
    legal: { color: 'text-rwa-gold', bg: 'bg-rwa-gold/10' },
  };
  
  const config = typeConfig[type];
  const ipfsUrl = `https://ipfs.io/ipfs/${cid}`;
  
  return (
    <Card variant="bordered" padding="lg">
      <div className="space-y-4">
        {/* Header */}
        <div className="flex items-start justify-between">
          <div className="space-y-1">
            <h4 className="text-h4 font-semibold text-text-primary">{title}</h4>
            {description && (
              <p className="text-small text-text-muted">{description}</p>
            )}
          </div>
          <div className={`px-3 py-1 rounded-lg text-micro font-semibold uppercase ${config.bg} ${config.color}`}>
            {type}
          </div>
        </div>
        
        {/* CID Display */}
        <div className="p-4 bg-bg-primary rounded-lg border border-border">
          <div className="flex flex-col gap-2">
            <span className="text-micro text-text-muted uppercase tracking-wider">IPFS CID</span>
            <code className="text-small font-mono text-accent-primary break-all">
              {cid}
            </code>
          </div>
        </div>
        
        {/* Actions */}
        <div className="flex gap-3">
          <a
            href={ipfsUrl}
            target="_blank"
            rel="noopener noreferrer"
            className="flex-1 px-4 py-2 bg-accent-primary text-white rounded-lg text-center font-medium hover:bg-accent-primary-hover transition-colors"
          >
            View on IPFS
          </a>
          <button
            onClick={() => navigator.clipboard.writeText(cid)}
            className="px-4 py-2 bg-surface border border-border text-text-primary rounded-lg font-medium hover:border-accent-primary transition-colors"
          >
            Copy CID
          </button>
        </div>
        
        {/* Verification Badge */}
        <div className="flex items-center gap-2 p-3 bg-success/10 border border-success/30 rounded-lg">
          <svg className="w-5 h-5 text-success" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
          <span className="text-small text-success font-medium">
            Immutably Stored on IPFS
          </span>
        </div>
      </div>
    </Card>
  );
};

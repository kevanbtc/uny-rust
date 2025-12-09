import React from 'react';

interface StatusChipProps {
  status: 'active' | 'syncing' | 'offline' | 'pending' | 'approved' | 'rejected' | 'processing';
  pulse?: boolean;
}

/**
 * StatusChip — Real-Time Status Indicator
 * For validator health, compliance status, transaction states, node connectivity
 */
export const StatusChip: React.FC<StatusChipProps> = ({
  status,
  pulse = false,
}) => {
  const statusConfig = {
    active: { color: 'bg-success', text: 'Active', textColor: 'text-success' },
    syncing: { color: 'bg-warning', text: 'Syncing', textColor: 'text-warning' },
    offline: { color: 'bg-error', text: 'Offline', textColor: 'text-error' },
    pending: { color: 'bg-warning', text: 'Pending', textColor: 'text-warning' },
    approved: { color: 'bg-success', text: 'Approved', textColor: 'text-success' },
    rejected: { color: 'bg-error', text: 'Rejected', textColor: 'text-error' },
    processing: { color: 'bg-accent-primary', text: 'Processing', textColor: 'text-accent-primary' },
  };

  const config = statusConfig[status];
  const pulseClass = pulse ? 'animate-pulse-soft' : '';

  return (
    <div className="inline-flex items-center gap-2">
      <span className={`w-2 h-2 rounded-full ${config.color} ${pulseClass}`} />
      <span className={`text-small font-medium ${config.textColor}`}>
        {config.text}
      </span>
    </div>
  );
};

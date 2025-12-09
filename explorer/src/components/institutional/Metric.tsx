import React from 'react';

interface MetricProps {
  label: string;
  value: string | number;
  change?: {
    value: string;
    positive?: boolean;
  };
  icon?: React.ReactNode;
  live?: boolean;
  variant?: 'default' | 'accent' | 'success' | 'warning' | 'error';
}

/**
 * Metric — Live Data Display Component
 * Real-time blockchain metrics (block height, TPS, validator count, etc.)
 */
export const Metric: React.FC<MetricProps> = ({
  label,
  value,
  change,
  icon,
  live = false,
  variant = 'default',
}) => {
  const variantColors = {
    default: 'text-text-primary',
    accent: 'text-accent-primary',
    success: 'text-success',
    warning: 'text-warning',
    error: 'text-error',
  };

  return (
    <div className="flex flex-col gap-2">
      {/* Label */}
      <div className="flex items-center gap-2">
        {icon && <div className="text-text-muted">{icon}</div>}
        <span className="text-small text-text-muted uppercase tracking-wider">
          {label}
        </span>
        {live && (
          <span className="flex items-center gap-1.5">
            <span className="w-2 h-2 bg-success rounded-full animate-pulse-soft" />
            <span className="text-micro text-success">LIVE</span>
          </span>
        )}
      </div>
      
      {/* Value */}
      <div className="flex items-baseline gap-3">
        <span className={`text-h2 font-semibold ${variantColors[variant]}`}>
          {value}
        </span>
        {change && (
          <span className={`text-small ${change.positive ? 'text-success' : 'text-error'}`}>
            {change.positive ? '+' : ''}{change.value}
          </span>
        )}
      </div>
    </div>
  );
};

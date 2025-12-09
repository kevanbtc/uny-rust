import React from 'react';

interface TagProps {
  children: React.ReactNode;
  variant?: 'default' | 'ai' | 'compliance' | 'rwa' | 'identity' | 'vault' | 'success' | 'warning' | 'error' | 'info';
  size?: 'sm' | 'md' | 'lg';
  glow?: boolean;
}

/**
 * Tag — Categorical Label Component
 * Used for: AI decisions, compliance status, RWA types, identity TLDs, vault categories
 */
export const Tag: React.FC<TagProps> = ({
  children,
  variant = 'default',
  size = 'md',
  glow = false,
}) => {
  const variantStyles = {
    default: 'bg-surface border-border text-text-secondary',
    ai: 'bg-ai-green/10 border-ai-green/30 text-ai-green',
    compliance: 'bg-accent-secondary/10 border-accent-secondary/30 text-accent-secondary',
    rwa: 'bg-rwa-gold/10 border-rwa-gold/30 text-rwa-gold',
    identity: 'bg-identity-purple/10 border-identity-purple/30 text-identity-purple',
    vault: 'bg-accent-primary/10 border-accent-primary/30 text-accent-primary',
    success: 'bg-success/10 border-success/30 text-success',
    warning: 'bg-warning/10 border-warning/30 text-warning',
    error: 'bg-error/10 border-error/30 text-error',
    info: 'bg-info/10 border-info/30 text-info',
  };

  const sizeStyles = {
    sm: 'px-2 py-0.5 text-micro',
    md: 'px-3 py-1 text-small',
    lg: 'px-4 py-1.5 text-body',
  };

  const glowStyles = glow ? {
    default: 'shadow-glow-accent',
    ai: 'shadow-[0_0_12px_rgba(0,211,149,0.3)]',
    compliance: 'shadow-[0_0_12px_rgba(66,232,255,0.3)]',
    rwa: 'shadow-[0_0_12px_rgba(207,168,89,0.3)]',
    identity: 'shadow-[0_0_12px_rgba(127,91,255,0.3)]',
    vault: 'shadow-glow-accent',
    success: 'shadow-[0_0_12px_rgba(0,211,149,0.3)]',
    warning: 'shadow-[0_0_12px_rgba(255,176,32,0.3)]',
    error: 'shadow-[0_0_12px_rgba(255,71,87,0.3)]',
    info: 'shadow-[0_0_12px_rgba(66,232,255,0.3)]',
  }[variant] || '' : '';

  return (
    <span
      className={`
        inline-flex items-center justify-center
        rounded-full border font-medium
        transition-all duration-150 ease-institutional
        ${variantStyles[variant]}
        ${sizeStyles[size]}
        ${glowStyles}
      `}
    >
      {children}
    </span>
  );
};

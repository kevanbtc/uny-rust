import React from 'react';

interface ButtonProps {
  children: React.ReactNode;
  onClick?: () => void;
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
  size?: 'sm' | 'md' | 'lg';
  disabled?: boolean;
  fullWidth?: boolean;
  icon?: React.ReactNode;
  loading?: boolean;
}

/**
 * Button — Institutional Action Component
 * Primary actions, secondary actions, ghost buttons, danger actions
 */
export const Button: React.FC<ButtonProps> = ({
  children,
  onClick,
  variant = 'primary',
  size = 'md',
  disabled = false,
  fullWidth = false,
  icon,
  loading = false,
}) => {
  const baseStyles = 'inline-flex items-center justify-center gap-2 rounded-lg font-medium transition-all duration-150 ease-institutional disabled:opacity-50 disabled:cursor-not-allowed';
  
  const variantStyles = {
    primary: 'bg-accent-primary text-white hover:bg-accent-primary-hover hover:shadow-glow-accent',
    secondary: 'bg-surface border border-border text-text-primary hover:border-accent-primary hover:bg-surface-hover',
    ghost: 'bg-transparent text-accent-primary hover:bg-accent-primary/10',
    danger: 'bg-error text-white hover:bg-error/90 hover:shadow-glow-error',
  };
  
  const sizeStyles = {
    sm: 'px-3 py-1.5 text-small',
    md: 'px-5 py-2.5 text-body',
    lg: 'px-7 py-3.5 text-h4',
  };
  
  const widthStyles = fullWidth ? 'w-full' : '';
  
  return (
    <button
      onClick={onClick}
      disabled={disabled || loading}
      className={`
        ${baseStyles}
        ${variantStyles[variant]}
        ${sizeStyles[size]}
        ${widthStyles}
      `}
    >
      {loading ? (
        <span className="w-4 h-4 border-2 border-current border-t-transparent rounded-full animate-spin" />
      ) : icon ? (
        <span>{icon}</span>
      ) : null}
      {children}
    </button>
  );
};

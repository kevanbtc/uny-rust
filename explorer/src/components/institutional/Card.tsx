import React from 'react';

interface CardProps {
  children: React.ReactNode;
  className?: string;
  variant?: 'default' | 'elevated' | 'bordered' | 'glass';
  padding?: 'none' | 'sm' | 'md' | 'lg' | 'xl';
  hover?: boolean;
  glow?: boolean;
}

/**
 * Card — Institutional Container Component
 * The foundational surface for all content blocks
 */
export const Card: React.FC<CardProps> = ({
  children,
  className = '',
  variant = 'default',
  padding = 'lg',
  hover = false,
  glow = false,
}) => {
  const baseStyles = 'rounded-xl transition-all duration-150 ease-institutional';
  
  const variantStyles = {
    default: 'bg-bg-secondary border border-border',
    elevated: 'bg-bg-tertiary border border-border-strong shadow-md',
    bordered: 'bg-bg-primary border-2 border-accent-primary',
    glass: 'bg-bg-secondary/50 backdrop-blur-sm border border-border',
  };
  
  const paddingStyles = {
    none: '',
    sm: 'p-4',
    md: 'p-6',
    lg: 'p-8',
    xl: 'p-12',
  };
  
  const hoverStyles = hover ? 'hover:border-accent-primary hover:shadow-glow-accent cursor-pointer' : '';
  const glowStyles = glow ? 'shadow-glow-accent' : '';
  
  return (
    <div
      className={`
        ${baseStyles}
        ${variantStyles[variant]}
        ${paddingStyles[padding]}
        ${hoverStyles}
        ${glowStyles}
        ${className}
      `}
    >
      {children}
    </div>
  );
};

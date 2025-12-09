'use client';

import React from 'react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';

/**
 * NavBar — Institutional Top Navigation
 * Primary navigation for the sovereign explorer
 */
export const NavBar: React.FC = () => {
  const pathname = usePathname();
  
  const navItems = [
    { label: 'Dashboard', href: '/' },
    { label: 'Validators', href: '/validators' },
    { label: 'Blocks', href: '/blocks' },
    { label: 'Identities', href: '/identities' },
    { label: 'Vaults', href: '/vaults' },
    { label: 'AI Reasoning', href: '/ai-reasoning' },
  ];
  
  const isActive = (href: string) => {
    if (href === '/') return pathname === '/';
    return pathname?.startsWith(href);
  };
  
  return (
    <nav className="fixed top-0 left-0 right-0 h-16 bg-bg-secondary/95 backdrop-blur-sm border-b border-border z-50">
      <div className="max-w-[1440px] mx-auto px-6 h-full flex items-center justify-between">
        {/* Logo */}
        <Link href="/" className="flex items-center gap-3 group">
          <div className="w-10 h-10 bg-gradient-to-br from-accent-primary to-accent-secondary rounded-lg flex items-center justify-center transition-all duration-150 group-hover:shadow-glow-accent">
            <span className="text-xl font-bold text-white">U</span>
          </div>
          <div className="flex flex-col">
            <span className="text-h4 font-semibold text-text-primary">UNYKORN</span>
            <span className="text-micro text-text-muted">SOVEREIGN L1</span>
          </div>
        </Link>
        
        {/* Navigation Links */}
        <div className="flex items-center gap-1">
          {navItems.map((item) => (
            <Link
              key={item.href}
              href={item.href}
              className={`
                px-4 py-2 rounded-lg text-small font-medium
                transition-all duration-150 ease-institutional
                ${isActive(item.href)
                  ? 'text-accent-primary bg-accent-primary/10 border border-accent-primary/30'
                  : 'text-text-secondary hover:text-text-primary hover:bg-surface-hover'
                }
              `}
            >
              {item.label}
            </Link>
          ))}
        </div>
        
        {/* Live Status Indicator */}
        <div className="flex items-center gap-4">
          <div className="flex items-center gap-2 px-3 py-1.5 bg-success/10 border border-success/30 rounded-lg">
            <span className="w-2 h-2 bg-success rounded-full animate-pulse-soft" />
            <span className="text-small text-success font-medium">LIVE</span>
          </div>
        </div>
      </div>
    </nav>
  );
};

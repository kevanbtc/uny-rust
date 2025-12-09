'use client';

import React from 'react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';

interface SidebarProps {
  sections: {
    title: string;
    items: {
      label: string;
      href: string;
      icon?: React.ReactNode;
      badge?: string;
    }[];
  }[];
}

/**
 * Sidebar — Institutional Secondary Navigation
 * Deep navigation for complex sections (validators, identities, vaults)
 */
export const Sidebar: React.FC<SidebarProps> = ({ sections }) => {
  const pathname = usePathname();
  
  const isActive = (href: string) => pathname === href;
  
  return (
    <aside className="w-[280px] h-[calc(100vh-64px)] bg-bg-secondary border-r border-border fixed left-0 top-16 overflow-y-auto">
      <div className="p-6 space-y-8">
        {sections.map((section) => (
          <div key={section.title} className="space-y-3">
            <h3 className="text-micro font-semibold text-text-muted uppercase tracking-wider">
              {section.title}
            </h3>
            <div className="space-y-1">
              {section.items.map((item) => (
                <Link
                  key={item.href}
                  href={item.href}
                  className={`
                    flex items-center justify-between
                    px-3 py-2 rounded-lg text-small
                    transition-all duration-150 ease-institutional
                    ${isActive(item.href)
                      ? 'text-accent-primary bg-accent-primary/10 border border-accent-primary/30'
                      : 'text-text-secondary hover:text-text-primary hover:bg-surface-hover'
                    }
                  `}
                >
                  <div className="flex items-center gap-2">
                    {item.icon && <span className="text-text-muted">{item.icon}</span>}
                    <span>{item.label}</span>
                  </div>
                  {item.badge && (
                    <span className="px-2 py-0.5 bg-accent-primary/20 text-accent-primary rounded text-micro">
                      {item.badge}
                    </span>
                  )}
                </Link>
              ))}
            </div>
          </div>
        ))}
      </div>
    </aside>
  );
};

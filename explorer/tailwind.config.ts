import type { Config } from "tailwindcss";

const config: Config = {
  content: [
    "./src/pages/**/*.{js,ts,jsx,tsx,mdx}",
    "./src/components/**/*.{js,ts,jsx,tsx,mdx}",
    "./src/app/**/*.{js,ts,jsx,tsx,mdx}",
  ],
  theme: {
    extend: {
      colors: {
        // Institutional Background Hierarchy
        'bg-primary': '#0A0A0C',
        'bg-secondary': '#121417',
        'bg-tertiary': '#1A1D21',
        'surface': '#1A1D21',
        'surface-hover': '#222529',
        
        // Border System
        'border-subtle': '#1F2226',
        'border': '#2A2D32',
        'border-strong': '#3A3E45',
        
        // Sovereign Blue System
        'accent-primary': '#117BFF',
        'accent-primary-hover': '#2A8CFF',
        'accent-secondary': '#42E8FF',
        
        // RWA & Identity Colors
        'rwa-gold': '#CFA859',
        'identity-purple': '#7F5BFF',
        'ai-green': '#00D395',
        
        // Status Colors
        'success': '#00D395',
        'warning': '#FFB020',
        'error': '#FF4757',
        'info': '#42E8FF',
        
        // Text Hierarchy
        'text-primary': '#E4E8F0',
        'text-secondary': '#9BA1B0',
        'text-muted': '#5F646D',
        'text-inverse': '#0A0A0C',
      },
      fontFamily: {
        'display': ['Inter', 'sans-serif'],
        'body': ['Inter', 'sans-serif'],
        'mono': ['JetBrains Mono', 'Fira Code', 'Consolas', 'monospace'],
      },
      fontSize: {
        'h1': '36px',
        'h2': '28px',
        'h3': '22px',
        'h4': '18px',
        'body': '16px',
        'small': '14px',
        'micro': '12px',
      },
      spacing: {
        'xs': '4px',
        'sm': '8px',
        'md': '16px',
        'lg': '24px',
        'xl': '32px',
        '2xl': '48px',
        '3xl': '64px',
      },
      borderRadius: {
        'sm': '4px',
        'md': '8px',
        'lg': '12px',
        'xl': '16px',
        '2xl': '24px',
      },
      boxShadow: {
        'sm': '0 1px 3px rgba(0, 0, 0, 0.3)',
        'md': '0 4px 12px rgba(0, 0, 0, 0.4)',
        'lg': '0 12px 32px rgba(0, 0, 0, 0.5)',
        'xl': '0 24px 64px rgba(0, 0, 0, 0.6)',
        'glow-accent': '0 0 24px rgba(17, 123, 255, 0.25)',
        'glow-success': '0 0 20px #00D395',
        'glow-warning': '0 0 20px #FFB020',
        'glow-error': '0 0 20px #FF4757',
      },
      animation: {
        'glow': 'glow 2s ease-in-out infinite alternate',
        'pulse-soft': 'pulse-soft 3s cubic-bezier(0.4, 0, 0.6, 1) infinite',
        'fade-in': 'fade-in 150ms cubic-bezier(0.16, 1, 0.3, 1)',
      },
      keyframes: {
        glow: {
          '0%': { boxShadow: '0 0 5px #117BFF, 0 0 10px #117BFF' },
          '100%': { boxShadow: '0 0 10px #117BFF, 0 0 20px #117BFF, 0 0 30px #117BFF' },
        },
        'pulse-soft': {
          '0%, 100%': { opacity: '1' },
          '50%': { opacity: '0.7' },
        },
        'fade-in': {
          '0%': { opacity: '0' },
          '100%': { opacity: '1' },
        },
      },
      transitionTimingFunction: {
        'institutional': 'cubic-bezier(0.16, 1, 0.3, 1)',
      },
    },
  },
  plugins: [],
};

export default config;

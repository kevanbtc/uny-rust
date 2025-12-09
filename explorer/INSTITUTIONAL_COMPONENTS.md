# 🏛️ UNYKORN INSTITUTIONAL COMPONENT LIBRARY

**Sovereign-grade UI components for blockchain infrastructure**

## Overview

The Unykorn Institutional Component Library is a comprehensive design system built specifically for institutional-grade blockchain explorers, RWA platforms, and sovereign identity systems. Every component follows strict design principles that prioritize clarity, trust, and professional presentation.

---

## Design Principles

### 1. **Institutional Dark**
- Deep obsidian backgrounds (#0A0A0C)
- Subtle hierarchy through elevation
- No "punk" or "neon" aesthetics
- Professional, trustworthy, sovereign

### 2. **Precise Typography**
- Inter font family for clarity
- Strict weight discipline (300-700)
- Consistent hierarchy (H1: 36px → Micro: 12px)
- Optimal readability at all scales

### 3. **Controlled Motion**
- 150ms transitions (institutional timing)
- cubic-bezier(0.16, 1, 0.3, 1) easing
- Subtle glows, no bouncing
- Intentional, never distracting

### 4. **Sovereign Color System**
- **Accent Primary**: #117BFF (Sovereign Blue)
- **Accent Secondary**: #42E8FF (Compliance Cyan)
- **RWA Gold**: #CFA859
- **Identity Purple**: #7F5BFF
- **AI Green**: #00D395

---

## Core Components

### **Card**
Institutional container for all content blocks.

**Variants**: `default | elevated | bordered | glass`  
**Padding**: `none | sm | md | lg | xl`  
**Props**: `hover`, `glow`

```tsx
<Card variant="elevated" padding="lg" hover glow>
  {children}
</Card>
```

---

### **Metric**
Live data display for blockchain metrics.

**Variants**: `default | accent | success | warning | error`  
**Features**: Live indicator, change tracking, icons

```tsx
<Metric
  label="Block Height"
  value="12,543,891"
  live
  change={{ value: "+1.2%", positive: true }}
  variant="accent"
/>
```

---

### **Tag**
Categorical labels for AI, compliance, RWA, identity.

**Variants**: `ai | compliance | rwa | identity | vault | success | warning | error`  
**Sizes**: `sm | md | lg`

```tsx
<Tag variant="ai" size="md" glow>
  AI Priority
</Tag>
```

---

### **StatusChip**
Real-time status indicators.

**Statuses**: `active | syncing | offline | pending | approved | rejected | processing`

```tsx
<StatusChip status="active" pulse />
```

---

### **Button**
Institutional action component.

**Variants**: `primary | secondary | ghost | danger`  
**Sizes**: `sm | md | lg`

```tsx
<Button variant="primary" size="md" fullWidth>
  Deploy Validator
</Button>
```

---

### **NavBar**
Fixed top navigation with live indicator.

```tsx
<NavBar />
```

**Features**:
- Active route highlighting
- Sovereign branding
- Live status indicator
- Smooth transitions

---

### **Sidebar**
Secondary navigation for deep sections.

```tsx
<Sidebar sections={[
  {
    title: "Validators",
    items: [
      { label: "Active", href: "/validators/active" },
      { label: "Pending", href: "/validators/pending", badge: "3" }
    ]
  }
]} />
```

---

### **Table**
Institutional data display.

```tsx
<Table
  columns={[
    { header: "Validator", accessor: "id", align: "left" },
    { header: "Voting Power", accessor: "power", align: "right" }
  ]}
  data={validators}
  hover
/>
```

---

### **ValidatorRow**
Specialized table row for validators.

**Displays**: ID, role, pubkey, voting power, uptime, blocks signed, location, status

```tsx
<ValidatorRow validator={validatorData} />
```

---

### **BlockRow**
Specialized table row for blocks.

**Displays**: Block number, hash, timestamp, proposer, tx count, gas usage

```tsx
<BlockRow block={blockData} />
```

---

### **IdentityRow**
Specialized table row for identities.

**Displays**: Identity ID (TLD), type, sector, controller, vault balance, AI-DNA, reputation, compliance

```tsx
<IdentityRow identity={identityData} />
```

---

### **VaultCard**
RWA vault display with IPFS proofs.

**Features**: Balance display, compliance status, last audit, IPFS link

```tsx
<VaultCard vault={vaultData} />
```

---

### **IPFSViewer**
Immutable document display.

**Types**: `document | proof | audit | legal`

```tsx
<IPFSViewer
  cid="QmXyz123..."
  title="Proof of Funds"
  type="proof"
/>
```

---

### **AICognitionLayer**
Signature background animation.

**Intensities**: `subtle | medium | strong`

```tsx
<AICognitionLayer intensity="subtle" animated />
```

**Visual**: Animated particle network symbolizing validator coordination, reasoning chains, compliance signals, and RWA proofs.

---

## Color System Reference

### Background Hierarchy
```
--color-bg-primary: #0A0A0C       (Obsidian)
--color-bg-secondary: #121417     (Midnight Graphite)
--color-bg-tertiary: #1A1D21      (Surface)
```

### Borders
```
--color-border-subtle: #1F2226
--color-border: #2A2D32
--color-border-strong: #3A3E45
```

### Text
```
--color-text-primary: #E4E8F0     (High contrast)
--color-text-secondary: #9BA1B0   (Body)
--color-text-muted: #5F646D       (Labels)
```

---

## Typography Scale

```
H1: 36px / Bold / Tight
H2: 28px / Semibold / Tight
H3: 22px / Semibold / Tight
H4: 18px / Semibold / Normal
Body: 16px / Normal / Normal
Small: 14px / Normal / Normal
Micro: 12px / Normal / Normal
```

---

## Spacing System

```
XS: 4px
SM: 8px
MD: 16px
LG: 24px
XL: 32px
2XL: 48px
3XL: 64px
```

---

## Motion Timing

```
Instant: 100ms
Fast: 150ms (primary)
Normal: 250ms
Slow: 400ms
```

**Easing**: `cubic-bezier(0.16, 1, 0.3, 1)` (institutional)

---

## Layout System

```
Max Width: 1440px
Gutter: 24px
Nav Height: 64px
Sidebar Width: 280px
```

---

## Usage Guidelines

### ✅ DO
- Use institutional dark backgrounds
- Apply consistent spacing (8px grid)
- Use sovereign blue for primary actions
- Add subtle glows for emphasis
- Keep motion minimal and purposeful
- Use Tags for categorization
- Display StatusChips for live data

### ❌ DON'T
- Use bright neon colors
- Add bouncing animations
- Over-use glows
- Break the 8px grid
- Mix font families
- Use emoji in institutional contexts

---

## Next Steps

With the component library complete, you can now:

1. **Build the Institutional Dashboard** - Live sovereign network overview
2. **Upgrade Block & Validator Pages** - Real institutional explorer
3. **Create Identity TLD Explorer** - .agent, .private, .energy browsing
4. **Add RWA Vault Pages** - Tokenized asset exploration
5. **Implement AI Reasoning Dashboard** - Decision transparency

---

## Component Manifest

✅ Card  
✅ Metric  
✅ Tag  
✅ StatusChip  
✅ Button  
✅ NavBar  
✅ Sidebar  
✅ Table  
✅ ValidatorRow  
✅ BlockRow  
✅ IdentityRow  
✅ VaultCard  
✅ IPFSViewer  
✅ AICognitionLayer  

**Status**: Complete institutional foundation — ready for page construction.

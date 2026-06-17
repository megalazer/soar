# 07 · Components

The Soar / Aero-Precision component library: every reusable UI block with a copy-paste snippet, its source trace, and a full state matrix.

**Load this when…** you are building or assembling any screen — chrome, buttons, cards, inputs, feedback, or data display. This is the canonical markup source; clone these snippets verbatim.

> Snippets assume the design tokens and custom CSS from [02-color](./02-color.md), [03-typography](./03-typography.md), [04-layout-spacing](./04-layout-spacing.md), and [05-effects-motion](./05-effects-motion.md) are already loaded (Tailwind config + `.glass-panel`, `.ai-shimmer`, `.shimmer`, `.toggle-checkbox`, `.custom-scrollbar`, `.safe-bottom`). Icons follow [06-iconography](./06-iconography.md). AI-specific surfaces are detailed in [09-ai-assistant](./09-ai-assistant.md).

> **Token rule (applies to every snippet below):** Consume tokens via Tailwind classes (`bg-surface`, `text-primary`, `border-border`, …); NEVER hardcode hex. The only literal values you will see are the inline `box-shadow`/`font-variation-settings` carried over from the mockups, where no Tailwind utility exists.

> **State legend.** Each component lists `default / hover / focus / active / disabled / loading / empty / error`. States literally present in the mockups are `[OBSERVED]` with a line ref; states inferred from the token system are `[DERIVED]` and give the exact class delta to apply.

---

## App Chrome

### TopAppBar (mobile h-16)

Fixed glass header with brand mark left, desktop nav center, mobile action right.

`[OBSERVED]` (L125, L819, L1153, L1484, L1860)

```html
<header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm flex items-center justify-between px-margin-mobile h-16">
  <div class="flex items-center gap-2">
    <span class="material-symbols-outlined text-primary text-2xl" data-icon="flight_takeoff">flight_takeoff</span>
    <span class="font-headline-lg-mobile text-headline-lg-mobile text-primary tracking-tighter">Soar</span>
  </div>
  <!-- Desktop nav (hidden on mobile) -->
  <nav class="hidden md:flex items-center gap-6 font-label-mono text-label-mono">
    <a class="text-on-surface-variant hover:bg-surface-hover transition-colors duration-200 active:scale-95 flex items-center gap-2 px-3 py-2 rounded-lg" href="#">
      <span class="material-symbols-outlined" data-icon="search">search</span> Search
    </a>
    <a class="text-primary border-b-2 border-primary active:scale-95 flex items-center gap-2 px-3 py-2" href="#">
      <span class="material-symbols-outlined" data-icon="luggage" style="font-variation-settings: 'FILL' 1;">luggage</span> Trips
    </a>
  </nav>
  <!-- Mobile action -->
  <div class="md:hidden flex items-center">
    <button class="text-on-surface-variant hover:bg-surface-hover p-2 rounded-full transition-colors">
      <span class="material-symbols-outlined">notifications</span>
    </button>
  </div>
</header>
```

**States**
- default — `[OBSERVED]` (L125) translucent `bg-glass-bg` + `backdrop-blur-md`, nav links `text-on-surface-variant`.
- hover (nav link) — `[OBSERVED]` (L132) `hover:bg-surface-hover`.
- focus (nav link) — `[DERIVED]` add `focus-visible:ring-1 focus-visible:ring-primary`.
- active (current nav link) — `[OBSERVED]` (L135) `text-primary border-b-2 border-primary`, glyph filled via `font-variation-settings:'FILL' 1;`. Press feedback `active:scale-95` (L132).
- disabled — `[DERIVED]` add `opacity-50 pointer-events-none` to the link/button.
- loading — `[DERIVED]` n/a; chrome is static. For an in-progress action put the spinner inside the triggered button, not the bar.
- empty — `[DERIVED]` n/a (chrome always renders brand + at least one nav target).
- error — `[DERIVED]` n/a.

### TopAppBar (desktop h-20)

Taller header variant for wide layouts (`px-gutter h-20`), nav always visible.

`[OBSERVED]` (L455)

```html
<header class="hidden md:flex items-center justify-between px-gutter h-20 w-full fixed top-0 z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm">
  <div class="flex items-center gap-8">
    <div class="flex items-center gap-3">
      <span class="material-symbols-outlined text-primary text-3xl" style="font-variation-settings: 'FILL' 1;">flight_takeoff</span>
      <span class="font-headline-lg text-headline-lg text-primary tracking-tighter">Soar</span>
    </div>
    <nav class="flex items-center gap-6">
      <a class="text-on-surface-variant hover:text-primary transition-colors font-body-md text-body-md flex items-center gap-2 px-3 py-2 rounded-lg hover:bg-surface-hover" href="#">
        <span class="material-symbols-outlined text-lg">search</span> Search
      </a>
      <a class="text-primary font-body-md text-body-md flex items-center gap-2 px-3 py-2 rounded-lg bg-primary/10" href="#">
        <span class="material-symbols-outlined text-lg" style="font-variation-settings: 'FILL' 1;">group</span> Friends
      </a>
    </nav>
  </div>
</header>
```

**States**
- default — `[OBSERVED]` (L455) `h-20`, brand glyph at `text-3xl`, nav uses `font-body-md` (not mono) on desktop.
- hover (nav link) — `[OBSERVED]` (L462) `hover:text-primary hover:bg-surface-hover`.
- active (current nav link) — `[OBSERVED]` (L468) `text-primary bg-primary/10` pill, glyph filled.
- focus — `[DERIVED]` `focus-visible:ring-1 focus-visible:ring-primary`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading / empty / error — `[DERIVED]` n/a (static chrome).

### BottomNav (mobile)

Fixed bottom tab bar, mobile-only, with safe-area padding.

`[OBSERVED]` (L265, L655, L940, L1287, L1680, L2297, L2649)

```html
<nav class="md:hidden fixed bottom-0 w-full z-50 backdrop-blur-md bg-glass-bg border-t border-border shadow-lg flex justify-around items-center px-4 py-2 pb-safe">
  <!-- Active item -->
  <a class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-3 py-1 transition-all active:scale-90 w-16" href="#">
    <span class="material-symbols-outlined mb-1" data-icon="luggage" style="font-variation-settings: 'FILL' 1;">luggage</span>
    <span class="font-label-mono text-[10px]">Trips</span>
  </a>
  <!-- Inactive item -->
  <a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 w-16" href="#">
    <span class="material-symbols-outlined mb-1" data-icon="group">group</span>
    <span class="font-label-mono text-[10px]">Friends</span>
  </a>
</nav>
```

**States**
- default / inactive — `[OBSERVED]` (L266) `text-on-surface-variant`, unfilled glyph.
- active (current tab) — `[OBSERVED]` (L270) `text-primary bg-primary/10 rounded-xl px-3 py-1`, glyph filled `'FILL' 1`.
- hover — `[OBSERVED]` (L266) `hover:text-primary`.
- press — `[OBSERVED]` (L266) `active:scale-90`.
- focus — `[DERIVED]` `focus-visible:ring-1 focus-visible:ring-primary rounded-xl`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading / empty / error — `[DERIVED]` n/a.

### Desktop Sidebar Nav

Fixed left rail below the header; icon-only, labels reveal on hover.

`[OBSERVED]` (L963)

```html
<aside class="hidden md:flex flex-col fixed left-0 top-16 bottom-0 w-24 bg-glass-bg border-r border-border items-center py-8 gap-8 z-40 backdrop-blur-md">
  <!-- Inactive -->
  <button class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all p-3 rounded-xl hover:bg-surface-hover group w-20">
    <span class="material-symbols-outlined mb-1" data-icon="search">search</span>
    <span class="font-label-mono text-[10px] uppercase tracking-wider opacity-0 group-hover:opacity-100 transition-opacity">Search</span>
  </button>
  <!-- Active (pinned to bottom with rail indicator) -->
  <div class="mt-auto">
    <button class="flex flex-col items-center justify-center text-primary bg-primary/10 p-3 rounded-xl w-20 relative before:content-[''] before:absolute before:-left-[1px] before:top-1/4 before:h-1/2 before:w-[3px] before:bg-primary before:rounded-r-full">
      <span class="material-symbols-outlined mb-1" data-icon="settings" style="font-variation-settings: 'FILL' 1;">settings</span>
      <span class="font-label-mono text-[10px] uppercase tracking-wider">Settings</span>
    </button>
  </div>
</aside>
```

**States**
- default / inactive — `[OBSERVED]` (L964) icon only, label `opacity-0` until hover.
- hover — `[OBSERVED]` (L964) `hover:text-primary hover:bg-surface-hover`, label `group-hover:opacity-100`.
- active — `[OBSERVED]` (L977) `text-primary bg-primary/10` + left rail indicator (`before:` pseudo bar), glyph filled, label always visible.
- focus — `[DERIVED]` `focus-visible:ring-1 focus-visible:ring-primary`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading / empty / error — `[DERIVED]` n/a.

---

## Actions

### Primary button (small)

Filled blue action for inline/secondary CTAs.

`[OBSERVED]` (L219, L1590)

```html
<button class="bg-primary text-on-primary px-4 py-2 rounded-lg font-label-mono active:scale-95 hover:brightness-110 transition-all">Boarding Pass</button>
```

**States**
- default — `[OBSERVED]` (L219) `bg-primary text-on-primary`.
- hover — `[OBSERVED]` (L219) `hover:brightness-110`.
- active (press) — `[OBSERVED]` (L219) `active:scale-95`.
- focus — `[DERIVED]` `focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-background`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none` (remove `hover:brightness-110`).
- loading — `[DERIVED]` `pointer-events-none` + swap label for `<span class="material-symbols-outlined animate-spin">progress_activity</span>`.
- empty — `[DERIVED]` n/a (label required).
- error — `[DERIVED]` recolor to `bg-error text-on-error` for a failed-action retry affordance.

### Large CTA button

Full-width primary container action (search, primary conversion).

`[OBSERVED]` (L1238)

```html
<button class="w-full bg-primary-container text-on-primary-container py-4 rounded-xl font-headline-md text-headline-md flex items-center justify-center gap-3 active:scale-[0.98] hover:brightness-110 transition-all shadow-lg shadow-primary-container/20">
  <span class="material-symbols-outlined text-2xl" data-icon="search">search</span>
  Search Flights
</button>
```

**States**
- default — `[OBSERVED]` (L1238) `bg-primary-container text-on-primary-container` + tinted shadow `shadow-primary-container/20`.
- hover — `[OBSERVED]` (L1238) `hover:brightness-110`.
- active (press) — `[OBSERVED]` (L1238) `active:scale-[0.98]`.
- focus — `[DERIVED]` `focus-visible:ring-2 focus-visible:ring-primary`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` swap glyph for `progress_activity` + `animate-spin`, keep label "Searching…".
- empty / error — `[DERIVED]` n/a / recolor to error palette.

> Bottom-sheet CTA variant uses `bg-primary text-on-primary py-4 rounded-xl font-headline-md` `[OBSERVED]` (L1998) — see [Bottom action sheet](#bottom-action-sheet).

### Secondary / outline button

Low-emphasis bordered action.

`[OBSERVED]` (L218)

```html
<button class="px-4 py-2 rounded-lg border border-border text-text-secondary hover:bg-surface-hover hover:text-text-primary transition-all duration-200 font-label-mono active:scale-95">Manage</button>
```

**States**
- default — `[OBSERVED]` (L218) `border border-border text-text-secondary`.
- hover — `[OBSERVED]` (L218) `hover:bg-surface-hover hover:text-text-primary`.
- active (press) — `[OBSERVED]` (L218) `active:scale-95`.
- focus — `[DERIVED]` `focus-visible:ring-1 focus-visible:ring-primary`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` `pointer-events-none` + inline spinner glyph.
- empty / error — `[DERIVED]` n/a / `border-error-container text-error`.

### Destructive button

Outlined error-tinted action for irreversible/danger operations.

`[OBSERVED]` (L933)

```html
<button class="flex items-center gap-2 px-6 py-3 rounded-lg border border-error-container text-error hover:bg-error-container/20 transition-colors duration-200 font-label-mono active:scale-95">
  <span class="material-symbols-outlined" data-icon="logout">logout</span>
  <span>Sign Out</span>
</button>
```

**States**
- default — `[OBSERVED]` (L933) `border-error-container text-error`.
- hover — `[OBSERVED]` (L933) `hover:bg-error-container/20`.
- active (press) — `[OBSERVED]` (L933) `active:scale-95`.
- focus — `[DERIVED]` `focus-visible:ring-1 focus-visible:ring-error`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` swap glyph for spinner, `pointer-events-none`.
- empty / error — `[DERIVED]` n/a (this button is already the error affordance).

### Icon button

Square/round icon-only control; neutral and primary variants.

`[OBSERVED]` neutral (L146); primary (L191)

```html
<!-- Neutral -->
<button class="text-on-surface-variant hover:bg-surface-hover p-2 rounded-full transition-colors">
  <span class="material-symbols-outlined">notifications</span>
</button>
<!-- Primary (accent) -->
<button class="text-primary hover:bg-primary/10 p-2 rounded-lg transition-colors border border-transparent hover:border-primary/20">
  <span class="material-symbols-outlined">more_horiz</span>
</button>
```

**States**
- default — `[OBSERVED]` neutral `text-on-surface-variant` (L146); primary `text-primary` (L191).
- hover — `[OBSERVED]` neutral `hover:bg-surface-hover` (L146); primary `hover:bg-primary/10 hover:border-primary/20` (L191).
- active (press) — `[DERIVED]` add `active:scale-90` (matches nav icon idiom).
- focus — `[DERIVED]` `focus-visible:ring-1 focus-visible:ring-primary`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- selected/toggled — `[DERIVED]` set glyph `style="font-variation-settings:'FILL' 1;"` + `text-primary` (per [06-iconography](./06-iconography.md)).
- loading — `[DERIVED]` swap glyph for `progress_activity animate-spin`.
- empty / error — `[DERIVED]` n/a.

### FAB

Floating contextual action, glass-tinted, above the bottom nav.

`[OBSERVED]` (L2643)

```html
<button class="fixed bottom-24 md:bottom-8 right-4 md:right-8 bg-surface-container-high border border-border text-primary rounded-full px-4 py-3 flex items-center gap-2 shadow-[0_8px_32px_rgba(0,0,0,0.6)] hover:bg-surface-hover transition-all z-40 backdrop-blur-md">
  <span class="material-symbols-outlined">map</span>
  <span class="font-label-mono text-label-mono">Show Map</span>
</button>
```

**States**
- default — `[OBSERVED]` (L2643) `bg-surface-container-high text-primary`, heavy shadow `shadow-[0_8px_32px_rgba(0,0,0,0.6)]`, `z-40`. Offset `bottom-24` (mobile, clears bottom nav) → `md:bottom-8`.
- hover — `[OBSERVED]` (L2643) `hover:bg-surface-hover`.
- active (press) — `[DERIVED]` add `active:scale-95`.
- focus — `[DERIVED]` `focus-visible:ring-2 focus-visible:ring-primary`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` swap glyph for spinner.
- empty / error — `[DERIVED]` n/a.

### Segmented control / tab group

Inline pill switcher inside a container; one active segment.

`[OBSERVED]` (L159) — also `bg-surface-container-high` variant (L2512)

```html
<div class="flex bg-surface-container rounded-lg p-1 border border-border w-full md:w-auto self-start">
  <button class="flex-1 md:flex-none px-6 py-2 rounded-md bg-surface-bright text-text-primary shadow-sm font-label-mono text-label-mono transition-colors active:scale-95">Upcoming</button>
  <button class="flex-1 md:flex-none px-6 py-2 rounded-md text-text-secondary hover:text-text-primary transition-colors font-label-mono text-label-mono active:scale-95">Past</button>
</div>
```

**States**
- default / inactive segment — `[OBSERVED]` (L161) `text-text-secondary`.
- active segment — `[OBSERVED]` (L160) `bg-surface-bright text-text-primary shadow-sm` (deals variant uses `bg-surface-variant`, L2513).
- hover (inactive) — `[OBSERVED]` (L161) `hover:text-text-primary`.
- active (press) — `[OBSERVED]` (L160) `active:scale-95`.
- focus — `[DERIVED]` `focus-visible:ring-1 focus-visible:ring-primary rounded-md`.
- disabled (segment) — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading / empty / error — `[DERIVED]` n/a.

---

## Surfaces

### Card (solid surface)

Opaque elevated container with lift-on-hover.

`[OBSERVED]` (L167); deals lift variant `hover:-translate-y-0.5` (L2534)

```html
<div class="bg-surface border border-border rounded-xl overflow-hidden hover:bg-surface-hover transition-all duration-200 hover:-translate-y-[2px] shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
  <!-- card content -->
</div>
```

**States**
- default — `[OBSERVED]` (L167) `bg-surface border-border`, drop shadow `shadow-[0_8px_32px_rgba(0,0,0,0.4)]`.
- hover — `[OBSERVED]` (L167) `hover:bg-surface-hover hover:-translate-y-[2px]` (or `hover:-translate-y-0.5`, L2534).
- focus (interactive card) — `[DERIVED]` `focus-within:border-primary/30`.
- active (press, if clickable) — `[DERIVED]` `active:scale-[0.99]`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` use the [Skeleton](#skeleton-loading-shimmer) variant.
- empty — `[DERIVED]` render an empty-state body (icon + caption) inside the same shell.
- error — `[DERIVED]` `border-error-container/40` + inline error message.

### Glass card / panel

Translucent blurred surface — the core Aero-Precision material.

`[OBSERVED]` `.glass-panel` (L503/glass-card, L1553/glass-panel); see [05-effects-motion](./05-effects-motion.md) for the CSS.

```html
<!-- Glass panel: rgba bg + blur(12px) + hairline border (from .glass-panel in 05) -->
<div class="glass-panel rounded-xl p-6">
  <!-- content -->
</div>
<!-- Solid variant: .glass-card = opaque #141418 surface, same border + blur -->
<div class="glass-card rounded-xl p-6 hover:border-primary/30 transition-colors duration-300">
  <!-- content -->
</div>
```

**States**
- default — `[OBSERVED]` (L1553) `.glass-panel` (`rgba(20,20,24,0.7)` + `backdrop-blur(12px)` + `border rgba(255,255,255,0.08)`).
- hover — `[OBSERVED]` (L503) `hover:border-primary/30`; lift variant `hover:bg-surface-hover hover:-translate-y-0.5` (L524). The `.glass-panel-hover` utility (`#1a1a20` bg, `border rgba(255,255,255,0.12)`, `translateY(-2px)`) is the canonical hover (see 05).
- focus — `[DERIVED]` `focus-within:border-primary/30`.
- active (press) — `[DERIVED]` `active:scale-[0.99]`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` overlay `.ai-shimmer` (AI work) or `.shimmer` (skeleton).
- empty / error — `[DERIVED]` see [Card](#card-solid-surface).

### Trip card (upcoming + completed)

Trip summary with status banner, airline header, flight-path row, and actions. Completed trips render grayscaled/dimmed.

`[OBSERVED]` upcoming (L167–222); completed (L224–261)

```html
<!-- Upcoming -->
<div class="bg-surface border border-border rounded-xl overflow-hidden relative group hover:bg-surface-hover transition-all duration-200 hover:-translate-y-[2px] shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
  <!-- Status banner (confirmed) -->
  <div class="bg-tertiary-container/10 border-b border-tertiary-container/20 px-4 py-2 flex justify-between items-center">
    <div class="flex items-center gap-2 text-tertiary">
      <span class="material-symbols-outlined text-sm" data-icon="check_circle">check_circle</span>
      <span class="font-label-mono text-label-mono uppercase">Confirmed</span>
    </div>
    <div class="font-label-mono text-label-mono text-primary flex items-center gap-2">
      <span class="material-symbols-outlined text-sm">schedule</span> 3 days to departure
    </div>
  </div>
  <div class="p-6">
    <div class="flex justify-between items-start mb-6">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-full bg-surface-container flex items-center justify-center border border-border">
          <span class="material-symbols-outlined text-on-surface-variant">airlines</span>
        </div>
        <div>
          <h3 class="font-headline-md text-headline-md">Delta Air Lines</h3>
          <p class="font-label-mono text-label-mono text-text-secondary">DL123 • June 23, 2024</p>
        </div>
      </div>
      <button class="text-primary hover:bg-primary/10 p-2 rounded-lg transition-colors border border-transparent hover:border-primary/20">
        <span class="material-symbols-outlined">more_horiz</span>
      </button>
    </div>
    <!-- Flight-path row -->
    <div class="flex items-center justify-between py-4">
      <div class="text-left w-1/3">
        <div class="font-display-lg text-display-lg text-text-primary">JFK</div>
        <div class="font-body-sm text-body-sm text-text-secondary">New York</div>
        <div class="font-price-display text-price-display mt-1">08:00</div>
      </div>
      <div class="flex-grow flex flex-col items-center justify-center px-4">
        <div class="text-text-secondary font-label-mono text-label-mono text-xs mb-1">Direct • 6h 15m</div>
        <div class="w-full flex items-center">
          <div class="h-px bg-border flex-grow"></div>
          <span class="material-symbols-outlined text-primary mx-2 text-xl" style="transform: rotate(90deg);">flight</span>
          <div class="h-px bg-border flex-grow"></div>
        </div>
      </div>
      <div class="text-right w-1/3">
        <div class="font-display-lg text-display-lg text-text-primary">LAX</div>
        <div class="font-body-sm text-body-sm text-text-secondary">Los Angeles</div>
        <div class="font-price-display text-price-display mt-1">11:15</div>
      </div>
    </div>
    <div class="mt-6 pt-6 border-t border-border flex justify-end gap-3">
      <button class="px-4 py-2 rounded-lg border border-border text-text-secondary hover:bg-surface-hover hover:text-text-primary transition-all duration-200 font-label-mono active:scale-95">Manage</button>
      <button class="px-4 py-2 rounded-lg bg-primary text-on-primary hover:brightness-110 transition-all duration-200 font-label-mono font-bold active:scale-95">Boarding Pass</button>
    </div>
  </div>
</div>

<!-- Completed (dimmed + grayscale) -->
<div class="bg-surface border border-border rounded-xl overflow-hidden relative group opacity-75 hover:opacity-100 transition-all duration-200">
  <div class="bg-surface-container/50 border-b border-border px-4 py-2 flex justify-between items-center">
    <div class="flex items-center gap-2 text-text-secondary">
      <span class="material-symbols-outlined text-sm" data-icon="history">history</span>
      <span class="font-label-mono text-label-mono uppercase">Completed</span>
    </div>
  </div>
  <div class="p-6">
    <div class="flex items-center gap-3 mb-6">
      <div class="w-10 h-10 rounded-full bg-surface-container flex items-center justify-center border border-border grayscale opacity-50">
        <span class="material-symbols-outlined text-on-surface-variant">airlines</span>
      </div>
      <div>
        <h3 class="font-body-lg text-body-lg text-text-secondary">British Airways</h3>
        <p class="font-label-mono text-label-mono text-text-secondary/60">BA172 • May 15, 2024</p>
      </div>
    </div>
    <div class="flex items-center justify-between py-2 opacity-60">
      <div class="text-left w-1/3">
        <div class="font-headline-lg text-headline-lg text-text-secondary">LHR</div>
        <div class="font-body-sm text-body-sm text-text-secondary/60">London</div>
      </div>
      <div class="flex-grow flex items-center px-4">
        <div class="h-px bg-border/50 flex-grow"></div>
        <span class="material-symbols-outlined text-border mx-2 text-sm" style="transform: rotate(90deg);">flight</span>
        <div class="h-px bg-border/50 flex-grow"></div>
      </div>
      <div class="text-right w-1/3">
        <div class="font-headline-lg text-headline-lg text-text-secondary">JFK</div>
        <div class="font-body-sm text-body-sm text-text-secondary/60">New York</div>
      </div>
    </div>
  </div>
</div>
```

**States**
- default (upcoming) — `[OBSERVED]` (L167) full-color, lift on hover.
- confirmed banner — `[OBSERVED]` (L169) `bg-tertiary-container/10` + `text-tertiary` + `check_circle`.
- countdown banner — `[OBSERVED]` (L174) `text-primary` + `schedule`.
- completed / past — `[OBSERVED]` (L224) shell `opacity-75 hover:opacity-100`; banner `bg-surface-container/50` + `history`; airline tile `grayscale opacity-50` (L234); path row `opacity-60` (L243), `display-lg` downgraded to `headline-lg`.
- hover — `[OBSERVED]` (L167) `hover:bg-surface-hover hover:-translate-y-[2px]`.
- focus — `[DERIVED]` `focus-within:border-primary/30`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` swap path/price rows for `.shimmer` blocks.
- empty — `[DERIVED]` "No upcoming trips" empty state inside the shell.
- error — `[DERIVED]` banner recolored `bg-error-container/10 text-error` with a sync-failure message.

### Flight result card (Best / Cheapest / Fastest)

Search-result row with left accent bar denoting the result category.

`[OBSERVED]` Best (L1553–1593), Cheapest (L1595–1632), Fastest (L1634–1669); accent bar L1554/L1596/L1635; badges L1563/L1604/L1643.

```html
<div class="glass-panel rounded-xl overflow-hidden hover:bg-surface-hover transition-all duration-200 group relative">
  <!-- Accent bar: Best=bg-primary | Cheapest=bg-tertiary | Fastest=bg-primary-container -->
  <div class="absolute top-0 left-0 w-1 h-full bg-primary"></div>
  <div class="p-5 md:p-6 flex flex-col md:flex-row items-center gap-6">
    <div class="flex items-center gap-4 w-full md:w-1/4">
      <div class="w-12 h-12 rounded-lg bg-white flex items-center justify-center p-2">
        <img alt="Delta Airlines" class="w-full object-contain" src="…"/>
      </div>
      <div>
        <p class="font-headline-md text-headline-md text-text-primary">Delta</p>
        <!-- Badge: Best=bg-primary/20 text-primary | Cheapest=bg-tertiary/20 text-tertiary | Fastest=bg-primary-container/20 text-primary -->
        <span class="px-2 py-0.5 rounded bg-primary/20 text-primary text-[10px] font-bold tracking-widest uppercase">Best</span>
      </div>
    </div>
    <div class="flex-1 w-full md:px-8 flex items-center gap-6">
      <div class="text-center">
        <p class="font-label-mono text-label-mono text-text-primary">08:30 AM</p>
        <p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">JFK</p>
      </div>
      <div class="flex-1 flex flex-col items-center gap-2">
        <p class="text-[11px] font-label-mono text-on-surface-variant">6h 15m</p>
        <div class="flight-path-arc w-full flex items-center justify-center">
          <span class="material-symbols-outlined text-primary text-sm absolute -top-[7px] right-[60%] rotate-90">flight</span>
        </div>
        <p class="text-[11px] font-label-mono text-tertiary">Nonstop</p>
      </div>
      <div class="text-center">
        <p class="font-label-mono text-label-mono text-text-primary">11:45 AM</p>
        <p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">LAX</p>
      </div>
    </div>
    <div class="w-full md:w-1/4 flex flex-row md:flex-col items-center md:items-end justify-between md:justify-center gap-4 md:border-l border-border md:pl-6">
      <div class="text-right">
        <p class="font-price-display text-price-display text-text-primary">$297</p>
        <p class="text-[12px] text-on-surface-variant">Round trip</p>
      </div>
      <button class="bg-primary text-on-primary-container font-label-mono text-label-mono px-6 py-2.5 rounded-lg active:scale-95 transition-transform">Book</button>
    </div>
  </div>
</div>
```

**States**
- default (Best) — `[OBSERVED]` (L1554) accent `bg-primary`, badge `bg-primary/20 text-primary`, Book button filled `bg-primary`.
- Cheapest variant — `[OBSERVED]` (L1596/L1604) accent `bg-tertiary`, badge `bg-tertiary/20 text-tertiary`; secondary Book button `bg-surface-variant text-text-primary border border-border` (L1629).
- Fastest variant — `[OBSERVED]` (L1635/L1643) accent `bg-primary-container`, badge `bg-primary-container/20 text-primary`.
- hover — `[OBSERVED]` (L1553) `hover:bg-surface-hover`.
- focus — `[DERIVED]` `focus-within:border-primary/30`.
- active (Book press) — `[OBSERVED]` (L1590) `active:scale-95`.
- disabled (sold-out fare) — `[DERIVED]` `opacity-50 pointer-events-none` on the row, or set Book button `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` swap times/price for `.shimmer` blocks (see deal-card skeleton at L2626).
- empty — `[DERIVED]` "No flights match your filters" panel in place of the list.
- error — `[DERIVED]` `border-error-container/40` + retry CTA.

### Deal card (image header, strikethrough price)

Destination deal tile with image header, deal-alert badge, old/new price, and View Deal CTA.

`[OBSERVED]` (L2534–2563); deal badge (L2540); strikethrough price (L2557)

```html
<div class="group bg-surface border border-border rounded-xl overflow-hidden hover:bg-surface-hover hover:-translate-y-0.5 transition-all duration-200 cursor-pointer flex flex-col h-full shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
  <div class="h-32 bg-surface-container-highest relative overflow-hidden">
    <div class="absolute inset-0 bg-gradient-to-t from-surface to-transparent z-10"></div>
    <div class="absolute inset-0 bg-surface-variant opacity-50"></div> <!-- destination image placeholder -->
    <div class="absolute top-3 right-3 z-20">
      <span class="bg-tertiary/20 text-tertiary border border-tertiary/30 px-2 py-1 rounded text-xs font-label-mono flex items-center gap-1">
        <span class="material-symbols-outlined" style="font-size: 14px;">notifications_active</span> Deal Alert
      </span>
    </div>
  </div>
  <div class="p-5 flex-grow flex flex-col">
    <div class="flex justify-between items-start mb-4">
      <div>
        <h3 class="font-headline-md text-headline-md text-text-primary">Reykjavik</h3>
        <p class="font-body-sm text-body-sm text-text-secondary">Oct 12 - Oct 19 • Nonstop</p>
      </div>
      <div class="w-8 h-8 rounded bg-surface-container-high border border-border flex items-center justify-center">
        <span class="material-symbols-outlined text-primary" style="font-size: 20px;">airlines</span>
      </div>
    </div>
    <div class="mt-auto pt-4 border-t border-border flex justify-between items-end">
      <div>
        <span class="block font-body-sm text-body-sm text-text-secondary line-through mb-0.5">$450</span>
        <span class="font-price-display text-price-display text-2xl text-text-primary">$298</span>
      </div>
      <button class="bg-primary/10 hover:bg-primary/20 text-primary border border-primary/20 px-4 py-2 rounded-lg font-body-sm text-body-sm transition-colors">View Deal</button>
    </div>
  </div>
</div>
```

**States**
- default — `[OBSERVED]` (L2534) solid card, image header, deal badge.
- hover — `[OBSERVED]` (L2534) `hover:bg-surface-hover hover:-translate-y-0.5`; CTA `hover:bg-primary/20` (L2560).
- focus — `[DERIVED]` `focus-within:border-primary/30`.
- active (press) — `[DERIVED]` `active:scale-[0.99]`.
- disabled (expired deal) — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[OBSERVED]` skeleton variant `opacity-60` with `.shimmer` blocks (L2626–2638).
- empty — `[DERIVED]` "No deals from your airport" panel.
- error — `[DERIVED]` `border-error-container/40` + retry.

### Bento feature card

Large glass marketing/feature panel with mono eyebrow and oversized background glyph.

`[OBSERVED]` (L1263–1273); loyalty variant (L1274–1283)

```html
<div class="glass-panel p-8 rounded-2xl relative overflow-hidden group">
  <div class="relative z-10 max-w-sm">
    <span class="text-primary font-label-mono text-label-mono uppercase tracking-widest block mb-4">Smart Routes</span>
    <h2 class="font-headline-lg text-headline-lg mb-4 text-text-primary">Precision in every booking.</h2>
    <p class="text-text-secondary font-body-md mb-6">Our AI engine analyzes millions of flight paths to find the perfect balance between price and duration.</p>
    <button class="border border-border bg-surface-variant px-6 py-2 rounded-lg font-label-mono text-label-mono hover:bg-surface-hover transition-all">Explore Insights</button>
  </div>
  <div class="absolute -right-12 -bottom-12 w-64 h-64 opacity-20 group-hover:opacity-40 transition-opacity">
    <span class="material-symbols-outlined text-[12rem] text-primary" style="font-variation-settings: 'FILL' 1;">rocket_launch</span>
  </div>
</div>
```

**States**
- default — `[OBSERVED]` (L1263) glass panel, eyebrow `text-primary` (or `text-tertiary` for loyalty, L1276), background glyph `opacity-20`.
- hover — `[OBSERVED]` (L1270) background glyph `group-hover:opacity-40`; CTA `hover:bg-surface-hover`.
- focus — `[DERIVED]` `focus-within:border-primary/30`.
- active / disabled / loading / empty / error — `[DERIVED]` n/a for the panel; the inner button follows [Secondary button](#secondary--outline-button) states.

### Stat card

Compact glass metric tile (icon + big mono number + mono caption).

`[OBSERVED]` (L2197)

```html
<div class="glass-panel p-4 md:p-6 rounded-xl flex flex-col items-center justify-center text-center gap-2">
  <span class="material-symbols-outlined text-outline mb-1">public</span>
  <div class="font-price-display text-price-display text-primary">14</div>
  <div class="font-label-mono text-label-mono text-xs text-text-secondary uppercase">Countries</div>
</div>
```

**States**
- default — `[OBSERVED]` (L2197) glass tile, value in `font-price-display text-primary`, caption mono uppercase.
- hover — `[DERIVED]` add `.glass-panel-hover` for the standard lift.
- loading — `[DERIVED]` replace number with a `.shimmer` block `h-6 w-12 rounded`.
- empty — `[DERIVED]` show `—` in the value slot.
- focus / active / disabled / error — `[DERIVED]` n/a (non-interactive display).

### Bottom action sheet

Glass sheet docked to the bottom for a contextual price breakdown + primary CTA.

`[OBSERVED]` (L1981–2002)

```html
<div class="fixed bottom-0 w-full z-50 transform translate-y-0 transition-transform duration-500 ease-in-out" id="priceSheet">
  <div class="glass-panel rounded-t-3xl p-6 safe-bottom shadow-lg">
    <div class="w-12 h-1 bg-surface-variant rounded-full mx-auto mb-6"></div>
    <div class="space-y-4 mb-8">
      <div class="flex justify-between items-center">
        <span class="font-body-md text-body-md text-on-surface-variant">Base Fare</span>
        <span class="font-price-display text-price-display text-primary">$240.00</span>
      </div>
      <div class="flex justify-between items-center">
        <span class="font-body-md text-body-md text-on-surface-variant">Taxes &amp; Fees</span>
        <span class="font-price-display text-price-display text-primary">$57.00</span>
      </div>
      <div class="flex justify-between items-center pt-4 border-t border-border">
        <span class="font-headline-md text-headline-md text-primary">Total Price</span>
        <span class="font-headline-md text-headline-md text-primary">$297.00</span>
      </div>
    </div>
    <button class="w-full py-4 bg-primary text-on-primary font-headline-md text-headline-md rounded-xl active:scale-95 transition-all shadow-lg shadow-primary/20">Continue to Seats</button>
  </div>
</div>
```

**States**
- shown (default) — `[OBSERVED]` (L1981) `translate-y-0`.
- hidden — `[OBSERVED]` (L2012) add `translate-y-full` (the close handler toggles this class).
- CTA press — `[OBSERVED]` (L1998) `active:scale-95`.
- CTA hover / focus / disabled / loading — `[DERIVED]` follow [Large CTA](#large-cta-button) deltas (`hover:brightness-110`, `focus-visible:ring-2`, `opacity-50 pointer-events-none`, spinner swap).
- empty / error — `[DERIVED]` n/a / show a fare-unavailable line in error palette.

### Settings list row + section heading

Tappable settings row inside a grouped list, with a mono section heading.

`[OBSERVED]` heading (L851); row (L854–862); two-line variant (L890–901)

```html
<!-- Section heading -->
<h3 class="font-label-mono text-label-mono text-text-secondary uppercase tracking-widest pl-2 border-l-2 border-primary/30">Account</h3>

<div class="bg-surface border border-border rounded-xl overflow-hidden flex flex-col">
  <!-- Row -->
  <button class="flex items-center justify-between p-4 hover:bg-surface-hover transition-colors border-b border-border text-left group">
    <div class="flex items-center gap-4">
      <div class="w-10 h-10 rounded-lg bg-surface-container flex items-center justify-center text-text-secondary group-hover:text-primary transition-colors">
        <span class="material-symbols-outlined" data-icon="person">person</span>
      </div>
      <span class="font-body-lg text-body-lg text-on-surface">Personal Information</span>
    </div>
    <span class="material-symbols-outlined text-text-secondary" data-icon="chevron_right">chevron_right</span>
  </button>
  <!-- Two-line row (value subtitle) -->
  <button class="flex items-center justify-between p-4 hover:bg-surface-hover transition-colors text-left group">
    <div class="flex items-center gap-4">
      <div class="w-10 h-10 rounded-lg bg-surface-container flex items-center justify-center text-text-secondary group-hover:text-primary transition-colors">
        <span class="material-symbols-outlined" data-icon="language">language</span>
      </div>
      <div>
        <span class="font-body-lg text-body-lg text-on-surface block">Language</span>
        <span class="font-body-sm text-body-sm text-text-secondary">English (US)</span>
      </div>
    </div>
    <span class="material-symbols-outlined text-text-secondary" data-icon="chevron_right">chevron_right</span>
  </button>
</div>
```

**States**
- default — `[OBSERVED]` (L854) icon tile `text-text-secondary`, label `text-on-surface`, `border-b` between rows (drop on the last row, L874).
- hover — `[OBSERVED]` (L854/L856) row `hover:bg-surface-hover`, icon `group-hover:text-primary`.
- focus — `[DERIVED]` `focus-visible:bg-surface-hover focus-visible:ring-1 focus-visible:ring-primary`.
- active (press) — `[DERIVED]` `active:scale-[0.99]`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading / empty / error — `[DERIVED]` n/a / show a placeholder value / error caption in `text-error`.

> A row may host a [Toggle switch](#toggle-switch) instead of `chevron_right` — `[OBSERVED]` (L916). Section heading uses the left-rule accent `border-l-2 border-primary/30`.

---

## Inputs

### Filled input (with inner label)

Boxed field with a mono label stacked above an icon + borderless input.

`[OBSERVED]` (L1185–1190)

```html
<div class="bg-surface-container-low rounded-xl border border-border p-3 hover:border-outline-variant transition-colors group/input">
  <label class="block text-xs font-label-mono text-on-surface-variant mb-1">From</label>
  <div class="flex items-center gap-2">
    <span class="material-symbols-outlined text-primary text-xl">location_on</span>
    <input class="bg-transparent border-none p-0 text-body-md font-body-md focus:ring-0 w-full" type="text" value="JFK - New York"/>
  </div>
</div>
```

**States**
- default — `[OBSERVED]` (L1185) `bg-surface-container-low border-border`.
- hover — `[OBSERVED]` (L1185) `hover:border-outline-variant`.
- focus — `[OBSERVED]` (L1189) inner input `focus:ring-0` (the wrapper, not the input, carries the border). `[DERIVED]` for a visible focus ring add `group-focus-within/input:border-primary` to the wrapper.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` overlay `.shimmer` on the wrapper.
- empty — `[OBSERVED]` placeholder text `placeholder:text-on-surface-variant` (see search input L589).
- error — `[DERIVED]` wrapper `border-error` + helper text `text-error`.

### Search input (icon prefix, focus ring)

Single-line search with leading icon and an explicit focus ring.

`[OBSERVED]` (L587–589)

```html
<div class="relative">
  <span class="material-symbols-outlined absolute left-3 top-1/2 -translate-y-1/2 text-on-surface-variant text-sm">search</span>
  <input class="w-full bg-surface-container border-none rounded-lg py-2.5 pl-10 pr-4 font-body-sm text-body-sm text-text-primary placeholder:text-on-surface-variant focus:ring-1 focus:ring-primary focus:bg-surface-hover transition-colors" placeholder="Search friends..." type="text"/>
</div>
```

**States**
- default — `[OBSERVED]` (L589) `bg-surface-container border-none`.
- focus — `[OBSERVED]` (L589) `focus:ring-1 focus:ring-primary focus:bg-surface-hover`.
- hover — `[DERIVED]` `hover:bg-surface-hover`.
- empty — `[OBSERVED]` placeholder `placeholder:text-on-surface-variant`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` swap leading glyph for `progress_activity animate-spin`.
- error — `[DERIVED]` `focus:ring-error` + helper text `text-error`.

### Autocomplete dropdown

Suggestion list revealed when the parent input group has focus.

`[OBSERVED]` (L1203–1208)

```html
<div class="hidden group-focus-within/input:block absolute top-full left-0 right-0 mt-2 bg-surface-container-highest border border-border rounded-xl shadow-2xl z-20 py-2">
  <div class="px-4 py-2 hover:bg-surface-hover cursor-pointer flex items-center gap-3">
    <span class="material-symbols-outlined text-tertiary">public</span>
    <span class="font-body-md">🌎 Explore everywhere</span>
  </div>
</div>
```

**States**
- hidden (default) — `[OBSERVED]` (L1203) `hidden`, shown via `group-focus-within/input:block`.
- visible — `[OBSERVED]` (L1203) `bg-surface-container-highest` floating panel, `z-20`.
- row hover / highlighted — `[OBSERVED]` (L1204) `hover:bg-surface-hover cursor-pointer`.
- row active/selected — `[DERIVED]` `bg-primary/10 text-primary`.
- empty — `[DERIVED]` single row "No matches" in `text-on-surface-variant`.
- loading — `[DERIVED]` rows of `.shimmer` blocks.
- focus / disabled / error — `[DERIVED]` keyboard nav highlights a row (see active); n/a otherwise.

### Underline input (booking)

Minimal field — bottom border only, used across booking forms.

`[OBSERVED]` label (L1942); input (L1943)

```html
<div class="group">
  <label class="block text-label-mono text-on-surface-variant mb-2 ml-1 font-body-sm">Full Name</label>
  <input class="w-full bg-transparent border-b border-border focus:border-primary focus:ring-0 text-body-lg font-body-lg text-primary placeholder:text-surface-variant transition-colors py-2 outline-none" placeholder="John Doe" type="text"/>
</div>
```

**States**
- default — `[OBSERVED]` (L1943) `border-b border-border`, value text `text-primary`.
- focus — `[OBSERVED]` (L1943) `focus:border-primary focus:ring-0`.
- empty — `[OBSERVED]` `placeholder:text-surface-variant`.
- hover — `[DERIVED]` `hover:border-outline-variant`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` overlay `.shimmer`.
- error — `[DERIVED]` `border-error focus:border-error` + helper `text-error`.

### Select

Native select styled as an underline input; options use the dim surface.

`[OBSERVED]` (L1952–1957)

```html
<div class="group">
  <label class="block text-label-mono text-on-surface-variant mb-2 ml-1 font-body-sm">Gender</label>
  <select class="w-full bg-transparent border-b border-border focus:border-primary focus:ring-0 text-body-md font-body-md text-primary transition-colors py-2 outline-none">
    <option class="bg-surface-dim">Select</option>
    <option class="bg-surface-dim">Male</option>
    <option class="bg-surface-dim">Female</option>
    <option class="bg-surface-dim">Other</option>
  </select>
</div>
```

**States**
- default — `[OBSERVED]` (L1952) underline style; options `bg-surface-dim` (L1953).
- focus — `[OBSERVED]` (L1952) `focus:border-primary focus:ring-0`.
- empty / unselected — `[OBSERVED]` first option "Select" (L1953) acts as placeholder.
- hover — `[DERIVED]` `hover:border-outline-variant`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading — `[DERIVED]` overlay `.shimmer`.
- error — `[DERIVED]` `border-error` + helper `text-error`.

### Toggle switch

Custom checkbox toggle (depends on `.toggle-checkbox` / `.toggle-label` CSS from [05-effects-motion](./05-effects-motion.md)).

`[OBSERVED]` (L923–926)

```html
<div class="relative inline-block w-12 mr-2 align-middle select-none transition duration-200 ease-in">
  <input checked class="toggle-checkbox absolute block w-6 h-6 rounded-full bg-surface-dim border-4 appearance-none cursor-pointer border-border transition-all duration-200 z-10" id="toggle" name="toggle" type="checkbox"/>
  <label class="toggle-label block overflow-hidden h-6 rounded-full bg-primary-container cursor-pointer" for="toggle"></label>
</div>
```

**States**
- off (default/unchecked) — `[OBSERVED]` (L924) knob `bg-surface-dim border-border`, track `bg-primary-container`.
- on (checked) — `[OBSERVED]` (CSS, 05) `.toggle-checkbox:checked` → knob `right:0; border-color:#adc6ff` (primary), track `.toggle-label` → `background-color:#4d8eff` (primary-container). Markup adds `checked`.
- focus — `[DERIVED]` `focus-visible:ring-2 focus-visible:ring-primary` on the input.
- disabled — `[DERIVED]` wrapper `opacity-50 pointer-events-none`.
- hover / active — `[DERIVED]` knob `hover:border-primary/60`.
- loading / empty / error — `[DERIVED]` n/a.

### Quick-filter chip / pill

Rounded toggle chip with leading icon; active vs inactive.

`[OBSERVED]` active (L2496); inactive (L2500); landing quick-filter active (L1246)

```html
<!-- Active -->
<button class="px-4 py-2 rounded-full border border-primary bg-primary/10 text-primary font-body-sm text-body-sm flex items-center gap-2 hover:bg-primary/20 transition-colors">
  <span class="material-symbols-outlined" style="font-size: 18px;">calendar_month</span> When: Oct
</button>
<!-- Inactive -->
<button class="px-4 py-2 rounded-full border border-border bg-surface text-text-secondary font-body-sm text-body-sm flex items-center gap-2 hover:bg-surface-hover hover:text-text-primary transition-colors">
  <span class="material-symbols-outlined" style="font-size: 18px;">flight_takeoff</span> From: JFK
</button>
```

**States**
- active — `[OBSERVED]` (L2496) `border-primary bg-primary/10 text-primary` (landing variant `bg-primary/10 border-primary/20 text-primary`, L1246).
- inactive (default) — `[OBSERVED]` (L2500) `border-border bg-surface text-text-secondary`.
- hover — `[OBSERVED]` active `hover:bg-primary/20` (L2496); inactive `hover:bg-surface-hover hover:text-text-primary` (L2500).
- focus — `[DERIVED]` `focus-visible:ring-1 focus-visible:ring-primary`.
- active (press) — `[DERIVED]` `active:scale-95`.
- disabled — `[DERIVED]` `opacity-50 pointer-events-none`.
- loading / empty / error — `[DERIVED]` n/a.

---

## Feedback

### Status banner

Inline strip at the top of a card communicating trip state.

`[OBSERVED]` confirmed (L169–177); completed (L225–229)

```html
<!-- Confirmed -->
<div class="bg-tertiary-container/10 border-b border-tertiary-container/20 px-4 py-2 flex justify-between items-center">
  <div class="flex items-center gap-2 text-tertiary">
    <span class="material-symbols-outlined text-sm" data-icon="check_circle">check_circle</span>
    <span class="font-label-mono text-label-mono uppercase">Confirmed</span>
  </div>
  <!-- Countdown -->
  <div class="font-label-mono text-label-mono text-primary flex items-center gap-2">
    <span class="material-symbols-outlined text-sm">schedule</span> 3 days to departure
  </div>
</div>
<!-- Completed -->
<div class="bg-surface-container/50 border-b border-border px-4 py-2 flex items-center gap-2 text-text-secondary">
  <span class="material-symbols-outlined text-sm" data-icon="history">history</span>
  <span class="font-label-mono text-label-mono uppercase">Completed</span>
</div>
```

**States**
- confirmed — `[OBSERVED]` (L169) `bg-tertiary-container/10` + `text-tertiary` + `check_circle`.
- countdown — `[OBSERVED]` (L174) `text-primary` + `schedule`.
- completed — `[OBSERVED]` (L225) `bg-surface-container/50` + `text-text-secondary` + `history`.
- error / cancelled — `[DERIVED]` `bg-error-container/10 border-error-container/20 text-error` + `cancel` glyph.
- loading — `[DERIVED]` `.shimmer` strip.
- empty — `[DERIVED]` omit the banner entirely.

### Badge

Tiny uppercase mono label for categorization.

`[OBSERVED]` Best (L1563); deal (L2540)

```html
<!-- Result badge (Best/Cheapest/Fastest) -->
<span class="px-2 py-0.5 rounded bg-primary/20 text-primary text-[10px] font-bold tracking-widest uppercase">Best</span>
<!-- Deal badge -->
<span class="bg-tertiary/20 text-tertiary border border-tertiary/30 px-2 py-1 rounded text-xs font-label-mono flex items-center gap-1">
  <span class="material-symbols-outlined" style="font-size: 14px;">notifications_active</span> Deal Alert
</span>
```

**States**
- Best — `[OBSERVED]` (L1563) `bg-primary/20 text-primary`.
- Cheapest — `[OBSERVED]` (L1604) `bg-tertiary/20 text-tertiary`.
- Fastest — `[OBSERVED]` (L1643) `bg-primary-container/20 text-primary`.
- deal — `[OBSERVED]` (L2540) `bg-tertiary/20 text-tertiary border border-tertiary/30`.
- error/warning — `[DERIVED]` `bg-error/20 text-error`.
- default/neutral — `[DERIVED]` `bg-surface-variant text-text-secondary`.
- hover / focus / active / disabled / loading / empty — `[DERIVED]` n/a (static label).

### Progress stepper

Horizontal multi-step indicator (booking flow).

`[OBSERVED]` (L1919–1936)

```html
<div class="flex items-center justify-between px-2">
  <!-- Active step -->
  <div class="flex flex-col gap-1 items-center">
    <div class="h-1 w-12 bg-primary rounded-full"></div>
    <span class="text-[10px] font-label-mono text-primary">Details</span>
  </div>
  <!-- Inactive step -->
  <div class="flex flex-col gap-1 items-center">
    <div class="h-1 w-12 bg-surface-variant rounded-full"></div>
    <span class="text-[10px] font-label-mono text-on-surface-variant">Seats</span>
  </div>
</div>
```

**States**
- active/current step — `[OBSERVED]` (L1921) bar `bg-primary`, label `text-primary`.
- inactive/upcoming step — `[OBSERVED]` (L1925) bar `bg-surface-variant`, label `text-on-surface-variant`.
- completed step — `[DERIVED]` bar `bg-tertiary` to distinguish done vs current. (The `.progress-step-active` utility — `width:24px; background:#adc6ff` — is the alternate dot/segment treatment from 05.)
- focus / hover / disabled / loading / empty / error — `[DERIVED]` n/a (display only).

### Progress / loyalty bar

Horizontal fill bar with a tertiary glow (loyalty, price position).

`[OBSERVED]` (L1280–1282)

```html
<div class="bg-surface-container-low rounded-full h-2 overflow-hidden border border-border">
  <div class="bg-tertiary h-full w-[70%]" style="box-shadow: 0 0 10px rgba(74, 225, 118, 0.4)"></div>
</div>
```

**States**
- default — `[OBSERVED]` (L1280) track `bg-surface-container-low border-border`, fill `bg-tertiary` with green glow (set `width` to the percentage).
- empty (0%) — `[DERIVED]` fill `w-0`.
- full (100%) — `[DERIVED]` fill `w-full`.
- indeterminate/loading — `[DERIVED]` overlay `.shimmer` on the track.
- error/over-budget — `[DERIVED]` fill `bg-error` + drop the glow.
- hover / focus / active / disabled — `[DERIVED]` n/a (display only).

### Skeleton loading (shimmer)

Placeholder blocks animated by the `.shimmer` keyframe (CSS from [05-effects-motion](./05-effects-motion.md)).

`[OBSERVED]` (L2626–2638)

```html
<div class="bg-surface border border-border rounded-xl overflow-hidden h-full flex flex-col opacity-60">
  <div class="h-32 bg-surface-variant shimmer"></div>
  <div class="p-5 flex-grow flex flex-col">
    <div class="flex justify-between items-start mb-4">
      <div class="w-full">
        <div class="h-6 w-1/2 bg-surface-variant shimmer rounded mb-2"></div>
        <div class="h-4 w-3/4 bg-surface-variant shimmer rounded"></div>
      </div>
    </div>
    <div class="mt-auto pt-4 border-t border-border flex justify-between items-end">
      <div class="h-8 w-24 bg-surface-variant shimmer rounded"></div>
      <div class="h-10 w-24 bg-surface-variant shimmer rounded-lg"></div>
    </div>
  </div>
</div>
```

**States**
- loading (default use) — `[OBSERVED]` (L2627) blocks `bg-surface-variant shimmer`, whole shell `opacity-60`.
- loaded — `[DERIVED]` remove `.shimmer` blocks; render the real component.
- empty — `[DERIVED]` swap for an empty-state panel rather than a perpetual skeleton.
- error — `[DERIVED]` swap for an error panel with retry.

> **Keyframe collision (flag):** the source had two `@keyframes shimmer` — a `background-position` one (page 1/4) and a `left`-based sweep one (`.shimmer-effect`, page 2, L414). Rename the sweep keyframe to **`shimmer-sweep`** to avoid the clash, as consolidated in [05-effects-motion](./05-effects-motion.md). Use `.shimmer` (background-position) for skeletons.

### AI working (ai-shimmer)

Animated gradient overlay marking an AI-processing surface (the search card "thinking").

`[OBSERVED]` (L1181) — full AI surfacing detailed in [09-ai-assistant](./09-ai-assistant.md).

```html
<div class="glass-panel p-6 rounded-2xl shadow-lg w-full ai-shimmer relative overflow-hidden group">
  <!-- AI-driven form / results -->
</div>
```

**States**
- working/active — `[OBSERVED]` (L1181) add `.ai-shimmer` (low-alpha `rgba(255,255,255,0.03)` gradient, 3s loop) to the surface.
- idle/done — `[DERIVED]` remove `ai-shimmer`.
- AI brand marker — `[OBSERVED]` (L2170/L2451/L2479) the `auto_awesome` glyph in `text-primary` denotes AI ownership.
- error (AI failure) — `[DERIVED]` drop `ai-shimmer`, show an error banner; see [09-ai-assistant](./09-ai-assistant.md).
- hover / focus / disabled / empty — `[DERIVED]` n/a (decorative overlay).

---

## Data Display

### Avatar (+ presence dot)

Circular user image with an optional presence indicator; offline users grayscale.

`[OBSERVED]` avatar + online dot (L595–597); away dot (L611–612); offline grayscale (L611)

```html
<!-- Online -->
<div class="relative">
  <img alt="Alex" class="w-10 h-10 rounded-full object-cover" src="…"/>
  <div class="absolute bottom-0 right-0 w-3 h-3 bg-tertiary rounded-full border-2 border-surface"></div>
</div>
<!-- Away (offline avatar grayscale + grey dot) -->
<div class="relative">
  <img alt="Sarah" class="w-10 h-10 rounded-full object-cover grayscale" src="…"/>
  <div class="absolute bottom-0 right-0 w-3 h-3 bg-secondary rounded-full border-2 border-surface"></div>
</div>
```

> Source uses `border-[#141418]` on the dot (L597); prefer the token `border-surface` (= `#141418`) — NEVER hardcode hex.

**States**
- online — `[OBSERVED]` (L597) presence dot `bg-tertiary`.
- away — `[OBSERVED]` (L612) presence dot `bg-secondary`.
- offline — `[OBSERVED]` (L611) image `grayscale`.
- no-image fallback — `[OBSERVED]` initials tile `bg-surface-container flex items-center justify-center font-label-mono text-text-secondary` (L539).
- hover / focus — `[DERIVED]` `hover:ring-2 hover:ring-primary/40` when interactive.
- loading — `[DERIVED]` `.shimmer` circle `w-10 h-10 rounded-full`.
- disabled / empty / error — `[DERIVED]` `opacity-50` / initials fallback / broken-image → initials fallback.

### Stacked avatar group

Overlapping avatars with a trailing overflow count.

`[OBSERVED]` (L536–540)

```html
<div class="flex -space-x-3">
  <img alt="Member" class="w-10 h-10 rounded-full border-2 border-surface object-cover" src="…"/>
  <img alt="Member" class="w-10 h-10 rounded-full border-2 border-surface object-cover" src="…"/>
  <div class="w-10 h-10 rounded-full border-2 border-surface bg-surface-container flex items-center justify-center font-label-mono text-label-mono text-text-secondary text-xs">+3</div>
</div>
```

**States**
- default — `[OBSERVED]` (L536) `-space-x-3` overlap, each `border-2 border-surface`.
- overflow — `[OBSERVED]` (L539) `+N` count tile in `bg-surface-container`.
- empty — `[DERIVED]` render nothing, or a single "Invite" placeholder tile.
- hover — `[DERIVED]` `hover:z-10 hover:ring-2 hover:ring-primary/40` on individual avatars.
- loading — `[DERIVED]` row of `.shimmer` circles.
- focus / active / disabled / error — `[DERIVED]` n/a.

### Flight-path row (codes / times / duration)

Origin → destination layout: airport codes, times, and a duration/stops connector.

`[OBSERVED]` trip-card variant (L196–214); result-card variant (L1567–1583)

```html
<div class="flex-1 flex items-center gap-6">
  <div class="text-center">
    <p class="font-label-mono text-label-mono text-text-primary">08:30 AM</p>
    <p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">JFK</p>
  </div>
  <div class="flex-1 flex flex-col items-center gap-2">
    <p class="text-[11px] font-label-mono text-on-surface-variant">6h 15m</p>
    <div class="w-full flex items-center">
      <div class="h-px bg-border flex-grow"></div>
      <span class="material-symbols-outlined text-primary mx-2 text-sm rotate-90">flight</span>
      <div class="h-px bg-border flex-grow"></div>
    </div>
    <p class="text-[11px] font-label-mono text-tertiary">Nonstop</p>
  </div>
  <div class="text-center">
    <p class="font-label-mono text-label-mono text-text-primary">11:45 AM</p>
    <p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">LAX</p>
  </div>
</div>
```

**States**
- default — `[OBSERVED]` (L1569) times `font-label-mono`, codes `text-[12px] uppercase tracking-tighter text-on-surface-variant`, `flight` glyph rotated 90°.
- nonstop — `[OBSERVED]` (L1577) label `text-tertiary` "Nonstop".
- with stops — `[OBSERVED]` (L1614–1617) connector becomes a 2px line with a stop dot, label `text-secondary` "1 stop (DFW)".
- completed/dimmed — `[OBSERVED]` (L243) wrap in `opacity-60`, connector `bg-border/50`, glyph `text-border`.
- loading — `[DERIVED]` swap times/codes for `.shimmer` blocks.
- empty / error — `[DERIVED]` n/a / show "Schedule unavailable" in `text-error`.

### Price display

Monospaced price typography with round-trip, strikethrough, and range variants.

`[OBSERVED]` price + round trip (L1587–1588); strikethrough old price (L2557); range (L2525–2527)

```html
<!-- Standard price with round-trip caption -->
<div class="text-right">
  <p class="font-price-display text-price-display text-text-primary">$297</p>
  <p class="text-[12px] text-on-surface-variant">Round trip</p>
</div>
<!-- Old price struck through above new price -->
<div>
  <span class="block font-body-sm text-body-sm text-text-secondary line-through mb-0.5">$450</span>
  <span class="font-price-display text-price-display text-2xl text-text-primary">$298</span>
</div>
<!-- Expected price range (tertiary) -->
<div class="bg-surface-container-low border border-border rounded px-2 py-1 font-price-display text-price-display text-sm text-tertiary">$180 - $347</div>
```

**States**
- default — `[OBSERVED]` (L1587) `font-price-display text-price-display text-text-primary` (mono, always — per [03-typography](./03-typography.md), JetBrains Mono carries all numbers/prices).
- round-trip caption — `[OBSERVED]` (L1588) `text-[12px] text-on-surface-variant`.
- discounted (strikethrough) — `[OBSERVED]` (L2557) old price `line-through text-text-secondary`, new price emphasized `text-2xl`.
- range — `[OBSERVED]` (L2525) `text-tertiary` inside a `bg-surface-container-low` chip.
- breakdown line item — `[OBSERVED]` (L1987) `text-primary` in the bottom sheet.
- loading — `[DERIVED]` `.shimmer` block `h-6 w-16 rounded`.
- empty — `[DERIVED]` show `—`.
- error/unavailable — `[DERIVED]` "N/A" in `text-on-surface-variant` or `text-error`.

---

See also: [02-color](./02-color.md) · [03-typography](./03-typography.md) · [04-layout-spacing](./04-layout-spacing.md) · [05-effects-motion](./05-effects-motion.md) · [06-iconography](./06-iconography.md) · [09-ai-assistant](./09-ai-assistant.md).

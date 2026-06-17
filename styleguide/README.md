# Soar — "Aero-Precision" Design System

The single source of truth for building and extending **Soar**, an AI-agent flight
assistant that helps users find and book cheap flights. This guide is written **for AI
agents**: every file is self-contained, copy-paste-ready (canonical Tailwind class
strings + exact token tables), and scoped to one topic so you can load only what you need.

> **Aesthetic in one line:** dark-first, glassmorphic, Material-3-derived "cockpit /
> command-center" UI — blue (`primary`) for interaction & AI, green (`tertiary`) for
> success & deals, monospaced (`JetBrains Mono`) for every number, price, and label.

---

## How to use this guide (agents start here)

1. **Need a value?** (color / type / spacing / radius) → load `02`, `03`, or `04`, or
   pull `tailwind.config.js` directly. **Never hardcode hex** — consume tokens via
   classes (`bg-surface`, `text-primary`, `border-border`, …).
2. **Building a UI element?** → `07-components.md` has a verified snippet + every state.
3. **Building a whole screen?** → `08-patterns.md` has the page recipe + component list.
4. **Working on the AI / copy?** → `09-ai-assistant.md` + `10-voice-tone.md`.
5. **Always check** `11-accessibility.md` before shipping interactive UI.

The raw source mockups (8 HTML pages) live at [`../styleguide.md`](../styleguide.md) and
are the read-only ground truth. `[OBSERVED]` items in this guide cite its line numbers.

### Legend

- **`[OBSERVED]`** — taken directly from the source mockups; carries a `styleguide.md`
  line reference (e.g. `(L167–222)`).
- **`[DERIVED]`** — token-consistent guidance inferred to fill gaps the mockups don't
  show (e.g. disabled/error states, the AI chat surface, accessibility). Not in the
  mockups; safe to adopt because it reuses the same tokens and components.

---

## Manifest

| File | Purpose | Load this when you are… |
|------|---------|-------------------------|
| [`01-overview.md`](./01-overview.md) | Brand, design tenets, AI identity, page inventory | Onboarding to the system / need the big picture |
| [`02-color.md`](./02-color.md) | All ~53 color tokens, roles, on-* pairings, alpha & gradients | Choosing any color |
| [`03-typography.md`](./03-typography.md) | Font families, 9-token type scale, usage, font loading | Setting any text style |
| [`04-layout-spacing.md`](./04-layout-spacing.md) | Spacing/radius tokens, breakpoint, grid, z-index, app skeleton | Laying out a page or sizing space |
| [`05-effects-motion.md`](./05-effects-motion.md) | Glass surfaces, shadows, blur, ambient glow, all custom CSS & animations | Adding glass, shadow, shimmer, or motion |
| [`06-iconography.md`](./06-iconography.md) | Material Symbols, FILL/wght axes, sizing, icon inventory | Placing an icon |
| [`07-components.md`](./07-components.md) | Component library: snippet + all states for ~37 components | Building any UI element |
| [`08-patterns.md`](./08-patterns.md) | App shell + 8 screen recipes mapped to source | Building a whole screen |
| [`09-ai-assistant.md`](./09-ai-assistant.md) | AI visual language + derived assistant/chat surface | Building AI-facing UI |
| [`10-voice-tone.md`](./10-voice-tone.md) | AI persona, copy lexicon, price formatting, microcopy | Writing any user-facing copy |
| [`11-accessibility.md`](./11-accessibility.md) | Contrast, focus, motion, hit targets, do/don't | Before shipping interactive UI |
| [`tailwind.config.js`](./tailwind.config.js) | Canonical Tailwind theme, extracted verbatim | Wiring up the build |

---

## 60-second cheatsheet

**The 6 token rules**

1. Canvas is `#0a0a0e` (one step darker than the `background` token `#131317`); set it on
   `body`. Surfaces climb the elevation ladder `surface-container-lowest → … → highest`.
2. `primary` (`#adc6ff`) = interaction & AI accent. `primary-container` (`#4d8eff`) =
   filled CTA. `tertiary` (`#4ae176`) = success / confirmed / deals. `error` (`#ffb4ab`) =
   destructive.
3. Always pair a surface with its `on-*` text (e.g. `bg-primary text-on-primary`,
   `bg-primary-container text-on-primary-container`).
4. Numbers, prices, codes, and labels are **mono** (`font-label-mono` / `font-price-display`).
5. Headlines are **Geist**, body is **Inter**. Responsive headline swap:
   `text-headline-lg-mobile md:text-headline-lg`.
6. One breakpoint: `md`. Mobile-first; mobile bottom nav (`md:hidden`) ↔ desktop top
   bar / sidebar (`hidden md:flex`).

**The must-know class strings**

```html
<!-- Glass surface (core building block) -->
<div class="glass-panel rounded-xl p-6">…</div>

<!-- Solid card -->
<div class="bg-surface border border-border rounded-xl shadow-[0_8px_32px_rgba(0,0,0,0.4)] hover:bg-surface-hover hover:-translate-y-0.5 transition-all duration-200">…</div>

<!-- Primary CTA -->
<button class="w-full bg-primary-container text-on-primary-container py-4 rounded-xl font-headline-md flex items-center justify-center gap-3 active:scale-[0.98] hover:brightness-110 transition-all">Search Flights</button>

<!-- Secondary / outline button -->
<button class="px-4 py-2 rounded-lg border border-border text-text-secondary hover:bg-surface-hover hover:text-text-primary font-label-mono active:scale-95 transition-all duration-200">Manage</button>

<!-- App shell chrome (fixed, glass, blurred) -->
<header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm h-16">…</header>

<!-- Pill / chip (active) -->
<button class="px-4 py-2 rounded-full border border-primary bg-primary/10 text-primary flex items-center gap-2">…</button>
```

The glass primitive itself (see [`05-effects-motion.md`](./05-effects-motion.md) for the full set):

```css
.glass-panel {
  background: rgba(20, 20, 24, 0.7);     /* = glass-bg */
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.08); /* = border */
}
```

---

## Source page map (`../styleguide.md`)

| # | Screen | Lines |
|---|--------|-------|
| 1 | My Trips | L1–284 |
| 2 | Friends & Groups | L286–689 |
| 3 | Settings | L691–983 |
| 4 | Landing / Search | L985–1327 |
| 5 | Flight Results | L1329–1717 |
| 6 | Flight Details & Booking | L1719–~2050 |
| 7 | Travel Footprint (tracker) | L2052–2316 |
| 8 | October Deals | L2318–2667 |

---

## Ground rules for agents

- **Consume tokens, never hardcode hex.** The only intentional raw value is the `#0a0a0e`
  body canvas. If the source mockups contain stray raw hex (a few do — flagged in `08`),
  replace them with the matching token.
- **Reuse components.** Prefer a recipe from `07` over inventing a new one; prefer a
  screen recipe from `08` over a bespoke layout.
- **Respect the OBSERVED/DERIVED split.** OBSERVED is canon. DERIVED is the recommended
  way to extend; keep it token-consistent.
- **Don't edit** [`../styleguide.md`](../styleguide.md) (source of truth) or this guide's
  token values without updating `tailwind.config.js` in lockstep.

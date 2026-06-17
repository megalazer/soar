# Soar — Aero-Precision Design System: Overview

> The entry point and map for Soar's "Aero-Precision" design system — what the product is, its design tenets, and where every rule lives.
>
> **Load this when…** you are starting a new screen or component and need the big-picture orientation, the page inventory, or a pointer to the right detail doc. Once oriented, jump to the specific sibling file for tokens and recipes.

---

## What Soar is

Soar is an AI-agent flight assistant: it helps users find and book cheap flights, surfacing smart routes, live deals, and trip management through a conversational, agent-driven experience. The product is **dark-first and premium** — a calm "cockpit / command-center" feel built on glass surfaces, blue/green accents, and monospaced data. The brand is anchored by the `flight_takeoff` glyph paired with the "Soar"/"SOAR" wordmark in primary blue **[OBSERVED]** (L127–128, L447–448, L2172), and the hero invites action with "Where t next?" **[OBSERVED]** (L1177–1178).

---

## Design tenets

- **Dark-first canvas.** The page `<body>` sits on **#0a0a0e**, a near-black that is intentionally *darker* than the `background` token (#131317); glass panels and surfaces float above it. Never assume a light mode. **[OBSERVED]** (body bg per context note; surfaces L167, L1181)
- **Glass over a quiet backdrop.** Primary surfaces are translucent glass (`glass-panel`: `rgba(20,20,24,0.7)` + `backdrop-blur`) layered over subtle atmospheric blobs (`bg-primary/5 blur-[120px]`), so depth comes from blur and elevation, not heavy borders. **[OBSERVED]** (L1181, L503; atmosphere per context)
- **Precision via monospaced data.** All numbers, prices, labels, codes, and timers use **JetBrains Mono** (`font-label-mono`, `font-price-display`) for a tabular, instrument-panel legibility — e.g. `$297`, `JFK → LAX`, boarding times. **[OBSERVED]** (L1511, price-display usage; font roles per context)
- **Restrained, purposeful motion.** Motion signals state, not decoration: `ai-shimmer` marks AI "working", skeleton `shimmer` marks loading, micro-interactions use `active:scale-95` / `hover:-translate-y-[2px]` with short 200ms easings. **[OBSERVED]** (L1181 `ai-shimmer`, L167 card hover, L219 button)
- **Semantic color split — blue vs green.** **Primary blue** (`#adc6ff` family) carries interaction and AI accenting; **tertiary green** (`#4ae176` family) is reserved for success and deals. The split is consistent and meaningful. **[OBSERVED]** (primary AI/brand L127, L1265; tertiary deals/success L169, L2540)
- **Material-3 token structure.** Color and type follow the M3 role system (`surface`, `surface-container-*`, `on-*`, `primary-container`, `tertiary-container`, fixed/dim variants), consumed through Tailwind tokens. **[DERIVED]**
- **Mobile-first, single `md` breakpoint.** Layouts start mobile and scale up at one `md` boundary (bottom nav → sidebar, mobile header → desktop header, responsive headline swap `text-headline-lg-mobile md:text-headline-lg`). **[OBSERVED]** (`md:hidden` bottom nav L2297; `hidden md:flex` sidebar L963)

---

## The Aero-Precision name & AI identity

"**Aero-Precision**" names the system's dual character: aviation warmth + instrument-grade precision. The AI agent is surfaced through three consistent signals:

- **The `auto_awesome` glyph** is the AI/brand mark, shown beside the "SOAR" wordmark on the tracker and deals chrome. **[OBSERVED]** (L2170, L2451, L2479)
- **The `ai-shimmer` state** — an animated gradient sweep applied to a card (e.g. the search form) — communicates "AI is working / thinking." **[OBSERVED]** (L1181)
- **Primary-blue accenting** ties every AI affordance to the interaction color, reinforced by copy like "Precision in every booking." / "Smart Routes" / "Our AI engine analyzes millions of flight paths…" **[OBSERVED]** (L1265–1267)

For AI surface patterns see [09-ai-assistant](./09-ai-assistant.md); for the brand voice and copy lexicon see [10-voice-tone](./10-voice-tone.md).

---

## Page inventory

The system is derived from 8 source mockups in `styleguide.md` (root, read-only). **[OBSERVED]** line ranges:

| # | Page | Purpose | Source lines |
|---|------|---------|--------------|
| 1 | My Trips | Trip list with status banners (confirmed / countdown / completed) | L1–284 |
| 2 | Friends & Groups | Social/contacts list, avatars, presence dots, group stacking | L286–689 |
| 3 | Settings | Settings list rows, toggles, section headings, destructive actions | L691–983 |
| 4 | Landing / Search | Hero, AI search card, quick-filters, bento feature cards | L985–1327 |
| 5 | Flight Results | Result cards with accent bars (Best / Cheapest / Fastest), badges | L1329–1717 |
| 6 | Booking | Stepper, underline inputs, bottom action sheet, boarding pass | L1719–~2050 |
| 7 | Travel Footprint (tracker) | Stat cards, progress bars, AI brand chrome | L2052–2316 |
| 8 | October Deals | Deal cards, pills/chips, deal badges, FAB | L2318–2667 |

---

## How this guide is organized

Each sibling doc is self-contained and copy-paste-ready. Start here, then route to the detail you need:

- [README](./README.md) — index, conventions recap, and how AI agents should consume the guide.
- [02-color](./02-color.md) — full color token table (M3 roles, surfaces, glass, alpha conventions).
- [03-typography](./03-typography.md) — type scale, font families (Geist / Inter / JetBrains Mono), usage pairs.
- [04-layout-spacing](./04-layout-spacing.md) — spacing units, radius, container, breakpoint, z-index, safe areas.
- [05-effects-motion](./05-effects-motion.md) — glass/shadow/blur, atmospheric blobs, all custom CSS & keyframes.
- [06-iconography](./06-iconography.md) — Material Symbols Outlined, variable axes, the icon set & semantics.
- [07-components](./07-components.md) — canonical component class strings (buttons, cards, inputs, nav, …).
- [08-patterns](./08-patterns.md) — composite layouts: chrome, page scaffolds, sheets, steppers.
- [09-ai-assistant](./09-ai-assistant.md) — AI surfaces: `auto_awesome`, `ai-shimmer`, working/thinking states.
- [10-voice-tone](./10-voice-tone.md) — brand voice, copy lexicon, price formatting.
- [11-accessibility](./11-accessibility.md) — contrast, focus, motion, touch-target guidance.
- [tailwind.config.js](./tailwind.config.js) — the canonical Tailwind token config (source of truth for class names).

---

## Conventions

**Provenance legend.** Every factual item in this guide is tagged:

- **[OBSERVED]** — literally present in the mockups, carrying a `styleguide.md` line reference (e.g. `(L167–222)`). Trust these as ground truth.
- **[DERIVED]** — token-consistent guidance inferred to fill gaps; not directly in the mockups. Treat as recommended-but-flexible. When in doubt, an item is marked **[DERIVED]**.

**Token rule (repeat everywhere).** Consume tokens via Tailwind classes (`bg-surface`, `text-primary`, `border-border`, `font-label-mono`, …); **NEVER hardcode hex.** The only intentional raw value is the `<body>` canvas **#0a0a0e**. All other values flow from [tailwind.config.js](./tailwind.config.js) and [02-color](./02-color.md); changing a token there should propagate everywhere with no per-file edits.

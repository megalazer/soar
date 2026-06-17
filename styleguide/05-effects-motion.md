# Effects & Motion

Glass surfaces, elevation, blur, atmosphere, and the full motion/animation system for the Soar **Aero-Precision** design language.

**Load this when…** you are styling a panel/card surface, adding shadows or backdrop blur, building the ambient background, wiring shimmer/loading states, or tuning press feedback and transitions.

> Consume tokens via Tailwind classes (`bg-surface`, `text-primary`, `bg-glass-bg`, …); **NEVER hardcode hex.** The raw CSS blocks below are the canonical source for the custom utility classes only — colors inside them mirror the design tokens defined in [02-color](./02-color.md).

---

## Glass surfaces

Three glass utilities. All share **`backdrop-filter: blur(12px)`** + a **1px `rgba(255,255,255,0.08)` border**. The difference is the fill and the interaction.

| Class | Fill | Use when… |
|---|---|---|
| `glass-panel` | `glass-bg` = `rgba(20,20,24,0.7)` (translucent) | **Core surface.** Default for chrome-adjacent panels, bottom sheets, bento/feature cards, stat cards — anywhere content behind should bleed through. |
| `glass-card` | `#141418` (= `surface`, solid) | **Solid variant.** Use when you want the glass border/blur aesthetic but content behind must NOT show through (e.g. dense card grids over busy backgrounds). |
| `glass-panel-hover` | hover → `surface-hover` `#1a1a20` | **Interactive add-on.** Compose with `glass-panel` on clickable panels for lift + border brighten on hover. |

`[OBSERVED]` glass-panel applied to cards/sheets at L503, L1553 (search/results glass cards).

```css
/* core surface — translucent, lets background through */
.glass-panel {
  background: rgba(20, 20, 24, 0.7);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.08);
}
```

```css
/* solid variant — same look, opaque fill */
.glass-card {
  background-color: #141418;
  border: 1px solid rgba(255, 255, 255, 0.08);
  backdrop-filter: blur(12px);
}
```

```css
/* interactive lift — compose with .glass-panel */
.glass-panel-hover:hover {
  background: #1a1a20;
  border-color: rgba(255, 255, 255, 0.12);
  transform: translateY(-2px);
  transition: all 200ms ease-out;
}
```

See [02-color → glass primitives](./02-color.md) for the `glass-bg`, `border`, and surface token definitions.

---

## Elevation & shadows

Aero-Precision elevation is expressed two ways: **token-based surface tinting** (the `surface-container-*` ladder) and **drop shadows** for floating chrome.

- **Surface elevation ladder** `[OBSERVED]`: higher elevation = lighter container token — `surface-container-lowest` (`#0e0e12`) → `surface-container-low` → `surface-container` → `surface-container-high` → `surface-container-highest` (`#353439`). Use these for stacked/nested surfaces instead of shadows. Full ladder in [02-color](./02-color.md).
- **Card shadow** `[OBSERVED]` `shadow-[0_8px_32px_rgba(0,0,0,0.4)]` — trip/flight result cards (L167).
- **FAB shadow** `[OBSERVED]` `shadow-[0_8px_32px_rgba(0,0,0,0.6)]` — stronger, for the floating action button (L2643).
- **Hover elevation** `[OBSERVED]` via `glass-panel-hover` (`translateY(-2px)` + border brighten) or card `hover:-translate-y-[2px]` (L167) / `hover:-translate-y-0.5` (deals, L2534).
- **Booking / tracker chrome** `[OBSERVED]` floating headers and panels also lean on the surface ladder + blur rather than heavy shadows (L1701 booking chrome, L2158 tracker chrome).

```html
<!-- card elevation -->
<div class="bg-surface border border-border rounded-xl shadow-[0_8px_32px_rgba(0,0,0,0.4)]">…</div>
<!-- FAB elevation -->
<button class="rounded-full shadow-[0_8px_32px_rgba(0,0,0,0.6)]">…</button>
```

---

## Backdrop blur

Two blur strengths for translucent chrome:

- **`backdrop-blur-md`** `[OBSERVED]` — standard chrome: top app bar, bottom nav, sidebar (L125 top app bar).
- **`backdrop-blur-xl`** `[OBSERVED]` — heavier blur for the tracker and deals page chrome over busy/atmospheric backgrounds (L2168 tracker, L2449 deals).

Pair blur with `bg-glass-bg` + `border-border` so the translucency reads as frosted glass, not flat transparency.

```html
<!-- standard chrome -->
<header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border">…</header>
<!-- heavier chrome (tracker/deals) -->
<header class="fixed top-0 w-full z-50 backdrop-blur-xl bg-glass-bg border-b border-border">…</header>
```

---

## Ambient & atmosphere

Two layered techniques create the "cockpit at night" depth. Both are **fixed, pointer-events-none, behind content** (`-z-10`).

1. **`.ambient-glow`** `[OBSERVED]` (L419) — a single fixed radial gradient bloom of primary blue at very low alpha.
2. **Atmospheric blur blobs** `[OBSERVED]` (L2004–2006) — large soft circles tinted `primary` and `tertiary` at `/5` alpha, heavily blurred.

```css
.ambient-glow {
  position: fixed;
  top: -20vh;
  left: -20vw;
  width: 140vw;
  height: 140vh;
  background: radial-gradient(circle at 50% 50%, rgba(77, 142, 255, 0.03) 0%, transparent 60%);
  z-index: -1;
  pointer-events: none;
}
```

```html
<!-- atmospheric blobs: fixed full-bleed, behind everything -->
<div class="fixed inset-0 -z-10 overflow-hidden pointer-events-none">
  <div class="absolute bg-primary/5 blur-[120px] rounded-full w-[40rem] h-[40rem]"></div>
  <div class="absolute bg-tertiary/5 blur-[100px] rounded-full w-[32rem] h-[32rem]"></div>
</div>
```

Keep alpha at `/5` and blur radii high (`blur-[120px]` / `blur-[100px]`) — the blobs are atmosphere, never focal. See alpha conventions in [02-color](./02-color.md).

---

## Motion & animations

The complete custom CSS for Aero-Precision, reproduced **verbatim**. Drop this into your global stylesheet (or `<style>` block). Color values mirror tokens in [02-color](./02-color.md) — do not edit them by hand.

> ⚠️ **Keyframe name collision (flagged):** the source page 2 defined **two different** `@keyframes` both named `shimmer` — one drives `background-position` (the AI/skeleton gradient sweep) and one drove a left-based sweep for `.shimmer-effect::after`. Two keyframes sharing a name is a collision; the later definition silently wins. **We rename the left-based sweep to `@keyframes shimmer-sweep`** (shown below) so both effects coexist. Always reference `shimmer-sweep` for the `.shimmer-effect` pseudo-element.

```css
/* ── Glass surfaces ───────────────────────────────────────────── */
.glass-panel {
  background: rgba(20, 20, 24, 0.7);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.08);
}
.glass-panel-hover:hover {
  background: #1a1a20;
  border-color: rgba(255, 255, 255, 0.12);
  transform: translateY(-2px);
  transition: all 200ms ease-out;
}
.glass-card {
  background-color: #141418;
  border: 1px solid rgba(255, 255, 255, 0.08);
  backdrop-filter: blur(12px);
}

/* ── Ambient atmosphere ───────────────────────────────────────── */
.ambient-glow {
  position: fixed;
  top: -20vh;
  left: -20vw;
  width: 140vw;
  height: 140vh;
  background: radial-gradient(circle at 50% 50%, rgba(77, 142, 255, 0.03) 0%, transparent 60%);
  z-index: -1;
  pointer-events: none;
}

/* ── AI "working / thinking" shimmer ──────────────────────────── */
.ai-shimmer {
  background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.03), transparent);
  background-size: 200% 100%;
  animation: shimmer 3s infinite linear;
}
@keyframes shimmer {
  0%   { background-position: 200% 0; }
  100% { background-position: -200% 0; }
}

/* ── Skeleton loading shimmer (shares background-position keyframe) ─ */
.shimmer {
  background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.05), transparent);
  background-size: 200% 100%;
  animation: shimmer 2s infinite linear;
}

/* ── Skeleton sweep variant (RENAMED from colliding `shimmer`) ──── */
.shimmer-effect {
  position: relative;
  overflow: hidden;
}
.shimmer-effect::after {
  content: '';
  position: absolute;
  top: 0;
  left: -100%;
  width: 50%;
  height: 100%;
  background: linear-gradient(to right, transparent, rgba(255, 255, 255, 0.05), transparent);
  transform: skewX(-20deg);
  animation: shimmer-sweep 2.5s infinite;
}
@keyframes shimmer-sweep {
  100% { left: 200%; }
}

/* ── SVG line draw (flight path) ──────────────────────────────── */
/* usage: stroke-dasharray:1000; stroke-dashoffset:1000; animation: dash 5s linear infinite; */
@keyframes dash {
  to { stroke-dashoffset: 0; }
}

/* ── Thin custom scrollbar ────────────────────────────────────── */
.custom-scrollbar::-webkit-scrollbar { width: 4px; }
.custom-scrollbar::-webkit-scrollbar-track { background: transparent; }
.custom-scrollbar::-webkit-scrollbar-thumb { background: rgba(255, 255, 255, 0.1); border-radius: 4px; }
.custom-scrollbar::-webkit-scrollbar-thumb:hover { background: rgba(255, 255, 255, 0.2); }

/* ── Toggle switch ────────────────────────────────────────────── */
.toggle-checkbox:checked { right: 0; border-color: #adc6ff; }
.toggle-checkbox:checked + .toggle-label { background-color: #4d8eff; }

/* ── Progress stepper active bar ──────────────────────────────── */
.progress-step-active { width: 24px; background: #adc6ff; transition: all 0.3s ease; }

/* ── Safe area (mobile home indicator) ────────────────────────── */
.safe-bottom,
.pb-safe { padding-bottom: env(safe-area-inset-bottom); }
```

---

## Semantics of shimmer

Two shimmer families with **distinct meanings** — keep them visually and semantically separate:

- **`ai-shimmer`** `[OBSERVED]` → **"the AI is working / thinking."** Lower-alpha (`rgba(255,255,255,0.03)`), slower (3s). Applied to the search card while the assistant reasons (search card L1181, L1026). This is a *status* marker, not a placeholder. See [09-ai-assistant](./09-ai-assistant.md).
- **`shimmer` / `shimmer-effect`** `[OBSERVED]` → **skeleton loading** (content not yet arrived). Higher-alpha (`rgba(255,255,255,0.05)`), faster (2s / 2.5s). Applied to deal/skeleton placeholders (deals L2625, L399).

Do not use `ai-shimmer` for skeletons or `shimmer` for AI status — the alpha/speed difference is the cue users learn.

---

## Transitions & press feedback

- **Transitions** `[OBSERVED]`: `transition-colors` for hover color changes; `transition-all duration-200` for compound (bg + border + transform) hover/lift. 200ms is the house duration.
- **Press scale** `[OBSERVED]`:
  - `active:scale-95` — default for most buttons/pills (small primary L219/L1590, secondary L218, destructive L933).
  - `active:scale-[0.98]` — large CTAs (L1238).
  - `active:scale-90` — bottom-nav items (more emphatic tap, L265+).
- **Press rotate** `[OBSERVED]`: `active:rotate-180` on the swap-origin/destination `swap_horiz` control (search form).

```html
<button class="… transition-all duration-200 active:scale-95">Search Flights</button>
<button class="w-full … active:scale-[0.98]">Continue to Seats</button>     <!-- large CTA -->
<button class="… active:scale-90">…</button>                                <!-- nav item -->
<button class="… active:rotate-180"><span class="material-symbols-outlined">swap_horiz</span></button>
```

---

## Reduced motion `[DERIVED]`

Respect `prefers-reduced-motion`. Disable looping/decorative animation (shimmers, ambient bloom, line-draw, slide/scale entrances) while preserving instantaneous state changes (color, opacity) so feedback is not lost.

```css
@media (prefers-reduced-motion: reduce) {
  .ai-shimmer,
  .shimmer,
  .shimmer-effect::after,
  .ambient-glow {
    animation: none !important;
  }
  /* keep press feedback subtle but non-zero, or remove entirely */
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
    scroll-behavior: auto !important;
  }
}
```

For loading states under reduced motion, fall back to a static dimmed surface (e.g. `bg-surface-container-low`) instead of an animated sweep. See [11-accessibility](./11-accessibility.md).

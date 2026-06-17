# Layout & Spacing — Aero-Precision

> The Soar spatial system: custom spacing tokens, the radius scale, the single-`md` responsive model, the fixed-chrome app skeleton, z-index ordering, grids, and safe-area handling.
>
> **Load this when…** you are building page structure — headers/footers, the content container, responsive chrome swaps, grids, stacking order, or mobile safe-area padding.

Consume tokens via Tailwind classes (`px-margin-mobile`, `max-w-container-max`, `rounded-xl`, …); **NEVER hardcode px paddings, widths, or radii.**

Related: [03-typography](./03-typography.md) · [05-effects-motion](./05-effects-motion.md) · [06-iconography](./06-iconography.md) · [07-components](./07-components.md) · [tailwind.config.js](./tailwind.config.js)

---

## Spacing tokens

`[OBSERVED]` Custom spacing scale (defined in [tailwind.config.js](./tailwind.config.js)):

| Token | Value | Class usage |
| --- | --- | --- |
| `stack-unit` | 4px | base rhythm unit (`gap-stack-unit`, `p-stack-unit`) |
| `margin-mobile` | 16px | mobile horizontal page padding (`px-margin-mobile`) |
| `gutter` | 24px | desktop horizontal page padding (`md:px-gutter`) |
| `container-max` | 1200px | max content width (`max-w-container-max`) |

Canonical content container — center, cap width, mobile-first horizontal padding then `md` gutter:

```html
<main class="w-full max-w-container-max mx-auto px-margin-mobile md:px-gutter">
```

`[OBSERVED]` (L152, L826, L2178)

---

## Border radius

`[OBSERVED]` Custom radius scale + observed Tailwind-default extras:

| Token / class | Value | Notes |
| --- | --- | --- |
| `rounded` (DEFAULT) | 0.25rem (4px) | — |
| `rounded-lg` | 0.5rem (8px) | — |
| `rounded-xl` | 0.75rem (12px) | — |
| `rounded-full` | 9999px | — |
| `rounded-md` | Tailwind default | seen on tab buttons (L160) |
| `rounded-2xl` | Tailwind default | bento feature cards (L1262) |
| `rounded-t-3xl` | Tailwind default | top corners of bottom action sheet (L1981) |

Which radius for which element: `[OBSERVED]`

| Element | Radius |
| --- | --- |
| Chips / pills | `rounded-full` |
| Avatars | `rounded-full` |
| Cards (solid + glass) | `rounded-xl` |
| Bento feature cards | `rounded-2xl` |
| Buttons (small / outline / large CTA) | `rounded-lg` (small/outline) · `rounded-xl` (large CTA) |
| Icon buttons | `rounded-full` (default) · `rounded-lg` (primary) |
| Segmented control container | `rounded-lg`; tab items `rounded-md` |
| Bottom action sheet | `rounded-t-3xl` |
| Inputs | `rounded-xl` (filled) · `rounded-lg` (friends search) |
| Badges | `rounded` |

---

## Breakpoints & responsive model

`[OBSERVED]` Single breakpoint convention: **`md` (Tailwind 768px), mobile-first.** Base classes target mobile; `md:` overrides target desktop. (`lg:` appears only inside grid column counts — see [Grids](#grids).)

**Chrome swap** — the navigation chrome flips entirely at `md`:

- Mobile bottom nav is hidden on desktop: `md:hidden fixed bottom-0 …` (L265, L655, L940, L1287, L1680, L2297, L2649)
- Desktop top bar uses `h-20` / `px-gutter`; desktop sidebar is `hidden md:flex` (L963)
- Page titles swap size via `text-headline-lg-mobile md:text-headline-lg` (L156) — see [03-typography](./03-typography.md)

---

## App layout skeleton

`[OBSERVED]` Fixed top app bar + scrollable centered main + fixed mobile bottom nav. The body must offset the fixed header (`pt-16` for the `h-16` bar, `pt-20` for the `h-20` desktop bar) and reserve space for the mobile bottom nav (`pb-24 md:pb-0`).

```html
<body class="bg-[#0a0a0e] text-on-background pt-16 pb-24 md:pb-0">
  <!-- Fixed top app bar (h-16; desktop variant h-20) -->
  <header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm flex items-center justify-between px-margin-mobile h-16 md:px-gutter md:h-20">
    <!-- brand / actions -->
  </header>

  <!-- Desktop sidebar nav (hidden on mobile) -->
  <nav class="hidden md:flex flex-col fixed left-0 top-16 bottom-0 w-24 bg-glass-bg border-r border-border items-center py-8 gap-8 z-40 backdrop-blur-md">
    <!-- nav icons -->
  </nav>

  <!-- Scrollable content -->
  <main class="flex-grow w-full max-w-container-max mx-auto px-margin-mobile md:px-gutter pt-8">
    <!-- page content -->
  </main>

  <!-- Fixed bottom nav (mobile only) -->
  <nav class="md:hidden fixed bottom-0 w-full z-50 backdrop-blur-md bg-glass-bg border-t border-border shadow-lg flex justify-around items-center px-4 py-2 pb-safe">
    <!-- nav items -->
  </nav>
</body>
```

> Page `<body>` background is **`#0a0a0e`** — darker than the `background`/`surface` tokens (see [02-color](./02-color.md)). Glassy chrome (`bg-glass-bg` + `backdrop-blur-md`) sits over it. `[OBSERVED]`

See [07-components](./07-components.md) for the full TopAppBar / BottomNav / sidebar class strings, and [05-effects-motion](./05-effects-motion.md) for the glass/blur effects.

---

## Z-index scale

`[OBSERVED]` Stacking order (top → bottom):

| Layer | Class | Used by |
| --- | --- | --- |
| Chrome | `z-50` | top app bar, mobile bottom nav |
| Sidebar / FAB | `z-40` | desktop sidebar (L963), FAB (L2643) |
| Dropdown | `z-20` | autocomplete dropdown (L1206) |
| Atmosphere | `-z-10` | ambient glow / blur blobs (`fixed inset-0 -z-10`) |

Note: the bottom action sheet overlay also rides at `z-50` (L1980).

---

## Grids

`[OBSERVED]` Layout containers per surface:

| Surface | Container |
| --- | --- |
| Flight results list | `space-y-4` (vertical stack, no grid) |
| Deals grid | `grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6` (L2532) |
| Friends & groups | 12-column `lg:grid-cols-12` (L499) |
| Stat cards (tracker) | `grid grid-cols-3 gap-4` (L2196) |

Use `gap-*` for grid/flex spacing (`gap-6` deals, `gap-4` stat cards); use `space-y-4` for simple vertical lists. `[OBSERVED]`

---

## Safe area

`[OBSERVED]` Mobile bottom chrome respects the device safe area via `pb-safe` / `.safe-bottom`:

```css
.safe-bottom, .pb-safe { padding-bottom: env(safe-area-inset-bottom); }
```

Apply `pb-safe` to the fixed mobile bottom nav and `safe-bottom` to the bottom action sheet so content clears the home indicator. Full custom-CSS catalogue lives in [05-effects-motion](./05-effects-motion.md).

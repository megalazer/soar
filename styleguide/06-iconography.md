# Iconography

The Material Symbols icon system for Soar **Aero-Precision** — loading, variable axes, sizing/color, brand glyphs, and the full icon inventory.

**Load this when…** you need to add an icon, set its active/filled state, size or color it, pick the brand/AI glyph, or look up which glyph maps to a given action.

> Consume tokens via Tailwind classes (`text-primary`, `text-on-surface-variant`, …); **NEVER hardcode hex.** Icon color inherits the element's text color.

---

## Material Symbols Outlined

The single icon set is **Material Symbols Outlined** (variable font). `[OBSERVED]`

Load (verbatim):

```html
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&display=swap" rel="stylesheet"/>
```

Base markup — the ligature text is the glyph name; `data-icon` mirrors it for tooling/testing: `[OBSERVED]`

```html
<span class="material-symbols-outlined" data-icon="search">search</span>
```

---

## Variable axes

Two axes are in play: `[OBSERVED]`

- **`FILL` 0 → 1** — `0` = outlined (default/inactive), `1` = filled. Toggle the **active/selected** state via inline style:

  ```html
  <!-- inactive (outlined) -->
  <span class="material-symbols-outlined">home</span>
  <!-- active / selected (filled) -->
  <span class="material-symbols-outlined" style="font-variation-settings:'FILL' 1;">home</span>
  ```

  Cited filled-active usages: L136, L271 (active nav item), L958 (settings/active), L2170 (tracker AI brand mark).

- **`wght` 100 → 700** — stroke weight. Default reads at normal UI weight; increase for emphasis or large display glyphs. Set via `font-variation-settings:'wght' 500;` (combinable with `FILL`).

```html
<span class="material-symbols-outlined" style="font-variation-settings:'FILL' 1,'wght' 600;">flight_takeoff</span>
```

---

## Sizing & color

- **Size** `[OBSERVED]` — drive the font size with Tailwind text utilities (`text-sm`, `text-xl`, `text-2xl`, `text-3xl`) or an inline `font-size`. The glyph scales with the font size; no width/height needed.
- **Color** `[OBSERVED]` — icons inherit `currentColor`, so set color with the usual text tokens: `text-primary`, `text-on-surface-variant`, `text-tertiary`, `text-error`, etc. NEVER hardcode hex.

```html
<!-- icon button: inherits on-surface-variant, hover surface -->
<button class="text-on-surface-variant hover:bg-surface-hover p-2 rounded-full transition-colors">
  <span class="material-symbols-outlined text-2xl">notifications</span>
</button>
<!-- primary-accent icon -->
<span class="material-symbols-outlined text-primary text-3xl">auto_awesome</span>
<!-- success/deal -->
<span class="material-symbols-outlined text-tertiary text-xl">check_circle</span>
```

---

## Brand & AI glyphs

- **`flight_takeoff`** `[OBSERVED]` — the **brand glyph** (Soar logo mark in chrome/headers).
- **`auto_awesome`** `[OBSERVED]` — the **AI marker** for Aero-Precision intelligence (tracker/deals brand mark L2170, L2451, L2479; pairs with the `ai-shimmer` "working" state).

Use `auto_awesome` consistently wherever the AI assistant speaks or acts — see [09-ai-assistant](./09-ai-assistant.md). Pair it with primary-blue accenting (`text-primary`).

```html
<span class="material-symbols-outlined text-primary">flight_takeoff</span>  <!-- brand -->
<span class="material-symbols-outlined text-primary">auto_awesome</span>    <!-- AI -->
```

---

## Icon inventory

Every glyph used across the mockups. `[OBSERVED]` (set: Material Symbols Outlined). Typical use is the dominant role seen; example refs are representative source lines in `styleguide.md`.

| Glyph | Typical use | Example ref |
|---|---|---|
| `search` | Search action / search field affordance | L146, L589 |
| `luggage` | Trips / baggage nav & section | L271 |
| `group` | Friends & groups nav | L286+ |
| `settings` | Settings nav / entry | L691+, L958 |
| `flight` | Generic flight / route marker | L1554+ |
| `flight_takeoff` | **Brand glyph**; departure | L125, L1262 |
| `flight_land` | Arrival | L1635+ |
| `swap_horiz` | Swap origin/destination (with `active:rotate-180`) | search form |
| `calendar_today` | Date single | L1185+ |
| `calendar_month` | Date range / month picker | L1185+ |
| `person` | Passenger / profile | L1185+ |
| `check_circle` | Confirmed / success status | L169–177 |
| `schedule` | Countdown / time-to-departure | L169–177 |
| `history` | Completed/past trips | L225 |
| `more_horiz` | Overflow / more actions | L146+ |
| `notifications` | Alerts (idle) | L146 |
| `notifications_active` | Alerts (active/unread) | chrome |
| `bolt` | Fast / deals speed | deals |
| `map` | Map view / route map | tracker |
| `logout` | Sign out | L933 |
| `dark_mode` | Theme toggle (settings) | L854+ |
| `public` | Region / global / language | L854+ |
| `airlines` | Airline filter / carrier | results |
| `rocket_launch` | Boost / upgrade / explore | landing |
| `location_on` | Place / destination pin | L1203+ |
| `timer` | Duration / fastest | results |
| `auto_awesome` | **AI marker** | L2170, L2451, L2479 |
| `close` | Dismiss / close sheet | L1980+ |

---

## Do / Don't `[DERIVED]`

**Do**
- Keep a **consistent fill state** per context: active/selected nav and tabs use `FILL 1`; everything else stays outlined (`FILL 0`).
- **Size to the text** — match icon `text-*` to the adjacent label's size so baselines align.
- Let color **inherit** from text tokens; flip the parent's `text-*` class for state, not the glyph.
- Use `flight_takeoff` only as the brand mark and `auto_awesome` only as the AI marker.

**Don't**
- Don't mix icon sets — Material Symbols Outlined only. No Font Awesome, no inline SVG icon packs.
- Don't hardcode hex on icons; don't use `fill="…"` overrides.
- Don't leave active nav outlined or inactive nav filled (breaks the FILL = selected convention).
- Don't set fixed `w-`/`h-` pixel boxes to "size" an icon — drive size via font size.

See [02-color](./02-color.md) for color tokens and [05-effects-motion](./05-effects-motion.md) for the `ai-shimmer` AI-working state that accompanies `auto_awesome`.

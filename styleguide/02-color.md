# 02 · Color

Canonical color reference for the **Aero-Precision** design system — every token, its value, its Tailwind classes, and when to use it.

**Load this when…** you need a color value, a `bg-/text-/border-` class, an `on-*` text pairing, an alpha convention, or a glass/gradient recipe.

> **Rule:** Consume tokens via Tailwind classes (`bg-surface`, `text-primary`, `border-border`, …); **NEVER hardcode hex**. The values below are defined once in [tailwind.config.js](./tailwind.config.js) — reference them, do not duplicate them. Glass, blur, shadow, and motion details live in [05-effects-motion](./05-effects-motion.md).

---

## Token tables

Tailwind exposes each token as a color, so every entry is usable as `bg-<token>`, `text-<token>`, `border-<token>`, `ring-<token>`, `fill-<token>`, etc. The "class examples" column shows the most common forms.

### Primary (brand blue / AI accent)

| Token | Value | Tailwind class examples | Role / when to use |
|---|---|---|---|
| `primary` | `#adc6ff` | `text-primary`, `bg-primary`, `border-primary` | Brand blue. Interactive accent, AI accent, primary text-on-dark for emphasis, active nav/icon color. |
| `on-primary` | `#002e6a` | `text-on-primary` | Foreground on a `bg-primary` fill (e.g. small primary button label). |
| `primary-container` | `#4d8eff` | `bg-primary-container` | Filled CTA background (large call-to-action). |
| `on-primary-container` | `#00285d` | `text-on-primary-container` | Foreground on `bg-primary-container` CTAs. |
| `primary-fixed` | `#d8e2ff` | `bg-primary-fixed`, `text-primary-fixed` | Fixed (tone-stable) bright primary surface. |
| `primary-fixed-dim` | `#adc6ff` | `bg-primary-fixed-dim` | Dimmer fixed primary surface (same value as `primary`). |
| `on-primary-fixed` | `#001a42` | `text-on-primary-fixed` | High-emphasis text on a fixed primary surface. |
| `on-primary-fixed-variant` | `#004395` | `text-on-primary-fixed-variant` | Lower-emphasis text on a fixed primary surface. |
| `inverse-primary` | `#005ac2` | `text-inverse-primary` | Primary accent used on inverted (light) surfaces. |

### Secondary (neutral grey)

| Token | Value | Tailwind class examples | Role / when to use |
|---|---|---|---|
| `secondary` | `#c8c5cb` | `text-secondary`, `bg-secondary` | Neutral grey accent; "away" presence dot. |
| `on-secondary` | `#303034` | `text-on-secondary` | Foreground on `bg-secondary`. |
| `secondary-container` | `#47464b` | `bg-secondary-container` | Neutral container fill. |
| `on-secondary-container` | `#b6b4ba` | `text-on-secondary-container` | Foreground on `bg-secondary-container`. |
| `secondary-fixed` | `#e4e1e7` | `bg-secondary-fixed` | Fixed bright neutral surface. |
| `secondary-fixed-dim` | `#c8c5cb` | `bg-secondary-fixed-dim` | Dimmer fixed neutral surface. |
| `on-secondary-fixed` | `#1b1b1f` | `text-on-secondary-fixed` | High-emphasis text on fixed neutral surface. |
| `on-secondary-fixed-variant` | `#47464b` | `text-on-secondary-fixed-variant` | Lower-emphasis text on fixed neutral surface. |

### Tertiary (success / deal green)

| Token | Value | Tailwind class examples | Role / when to use |
|---|---|---|---|
| `tertiary` | `#4ae176` | `text-tertiary`, `bg-tertiary`, `border-tertiary` | Success / confirmed / deals; "online" presence dot; progress fill. |
| `on-tertiary` | `#003915` | `text-on-tertiary` | Foreground on `bg-tertiary`. |
| `tertiary-container` | `#00a74b` | `bg-tertiary-container` | Success container (status banner tint base). |
| `on-tertiary-container` | `#003111` | `text-on-tertiary-container` | Foreground on `bg-tertiary-container`. |
| `tertiary-fixed` | `#6bff8f` | `bg-tertiary-fixed` | Fixed bright success surface. |
| `tertiary-fixed-dim` | `#4ae176` | `bg-tertiary-fixed-dim` | Dimmer fixed success surface (same value as `tertiary`). |
| `on-tertiary-fixed` | `#002109` | `text-on-tertiary-fixed` | High-emphasis text on fixed success surface. |
| `on-tertiary-fixed-variant` | `#005321` | `text-on-tertiary-fixed-variant` | Lower-emphasis text on fixed success surface. |

### Error

| Token | Value | Tailwind class examples | Role / when to use |
|---|---|---|---|
| `error` | `#ffb4ab` | `text-error`, `border-error` | Destructive text/icon (e.g. "Sign Out", delete). |
| `on-error` | `#690005` | `text-on-error` | Foreground on `bg-error`. |
| `error-container` | `#93000a` | `bg-error-container`, `border-error-container` | Destructive container / outline. |
| `on-error-container` | `#ffdad6` | `text-on-error-container` | Foreground on `bg-error-container`. |

### Background & Surfaces

| Token | Value | Tailwind class examples | Role / when to use |
|---|---|---|---|
| `background` | `#131317` | `bg-background` | App background token (note: page `<body>` is darker — see below). |
| `on-background` | `#e4e1e7` | `text-on-background` | Default text on `background`. |
| `surface` | `#141418` | `bg-surface` | Default card / surface fill. |
| `surface-dim` | `#131317` | `bg-surface-dim` | Dimmest surface; `<select>` option backgrounds. |
| `surface-bright` | `#39393d` | `bg-surface-bright` | Brightest surface; active segmented-control thumb. |
| `surface-container-lowest` | `#0e0e12` | `bg-surface-container-lowest` | Lowest elevation container. |
| `surface-container-low` | `#1b1b1f` | `bg-surface-container-low` | Low elevation; filled input wrappers, progress track. |
| `surface-container` | `#1f1f24` | `bg-surface-container` | Default container elevation; tab/segmented bg, icon tiles. |
| `surface-container-high` | `#2a292e` | `bg-surface-container-high` | High elevation; FAB, raised segmented control. |
| `surface-container-highest` | `#353439` | `bg-surface-container-highest` | Highest elevation; autocomplete dropdown. |
| `on-surface` | `#e4e1e7` | `text-on-surface` | Default body text on surfaces. |
| `on-surface-variant` | `#c2c6d6` | `text-on-surface-variant` | Secondary text/icons (labels, inactive nav). |
| `surface-variant` | `#353439` | `bg-surface-variant` | Variant surface; stepper inactive bar, grabber, active tab thumb. |
| `surface-tint` | `#adc6ff` | `text-surface-tint` | Elevation tint overlay color (same value as `primary`). |
| `surface-hover` | `#1a1a20` | `bg-surface-hover`, `hover:bg-surface-hover` | Hover fill for cards, rows, icon buttons. |
| `inverse-surface` | `#e4e1e7` | `bg-inverse-surface` | Inverted (light) surface for snackbars/contrast. |
| `inverse-on-surface` | `#303034` | `text-inverse-on-surface` | Text on `inverse-surface`. |

### Outline & Glass

| Token | Value | Tailwind class examples | Role / when to use |
|---|---|---|---|
| `outline` | `#8c909f` | `border-outline` | Standard outline / divider. |
| `outline-variant` | `#424754` | `border-outline-variant`, `hover:border-outline-variant` | Subtle outline; input hover border. |
| `border` | `rgba(255,255,255,0.08)` | `border-border` | Universal glass/card hairline border (1px). See [Glass primitives](#glass-primitives). |
| `glass-bg` | `rgba(20,20,24,0.7)` | `bg-glass-bg` | Translucent glass surface fill for chrome (header, nav, sidebar). See [05-effects-motion](./05-effects-motion.md). |

### Text aliases

| Token | Value | Tailwind class examples | Role / when to use |
|---|---|---|---|
| `text-primary` | `#ffffff` | `text-text-primary` | Pure-white high-emphasis text. |
| `text-secondary` | `rgba(255,255,255,0.60)` | `text-text-secondary` | 60% white secondary text (button labels, inactive tabs). |

> **Naming caution:** the *aliases* are `text-primary` / `text-secondary` (consumed as `text-text-primary` / `text-text-secondary`). Do not confuse them with the `primary` / `secondary` brand tokens above.

---

## The `#0a0a0e` vs `background` note

The page canvas is **`#0a0a0e`** — applied directly to `<body>`, and it is **darker** than the `background` token (`#131317`). This is intentional: the near-black body recedes so that translucent glass chrome and elevated surfaces visibly float above it.

- **[OBSERVED]** `body { background-color: #0a0a0e; }` at L110, L395, L800, L2156.
- **[DERIVED]** `#0a0a0e` is *not* a Tailwind token — it is the raw body backdrop only. For any in-app surface, use the surface ladder, not a hardcoded body color.

**Elevation ladder** (lowest → highest), each step lighter to read as "raised":

| Step | Token | Value |
|---|---|---|
| body canvas | *(raw)* | `#0a0a0e` |
| 0 | `surface-container-lowest` | `#0e0e12` |
| 1 | `surface-container-low` | `#1b1b1f` |
| 2 | `surface-container` | `#1f1f24` |
| 3 | `surface-container-high` | `#2a292e` |
| 4 | `surface-container-highest` | `#353439` |

**[DERIVED]** Pick elevation by component role: input wrappers/tracks → `low`; default containers/tabs/icon tiles → `surface-container`; FABs/raised controls → `high`; floating menus/dropdowns → `highest`. Glass chrome uses `glass-bg` instead (translucent, not a ladder step).

---

## Semantic usage

Containers and their fills **always** carry the matching `on-*` foreground. Pair them exactly:

| Surface | Foreground | Used for |
|---|---|---|
| `bg-primary` | `text-on-primary` | Small primary button **[OBSERVED]** L219, L1590 |
| `bg-primary-container` | `text-on-primary-container` | Large filled CTA **[OBSERVED]** L1238 |
| `bg-tertiary-container` | `text-on-tertiary-container` | Success container fills |
| `bg-secondary-container` | `text-on-secondary-container` | Neutral container fills |
| `bg-error-container` | `text-on-error-container` | Destructive container fills |
| `bg-surface` / `bg-surface-container*` | `text-on-surface`, `text-on-surface-variant` | Cards, rows, chrome |

**Role assignments** (**[OBSERVED]** unless noted):

- **`primary`** = interaction + AI accent: active nav (`text-primary bg-primary/10`, L265+), primary icon buttons (`text-primary hover:bg-primary/10`, L191), flight "Best" accent bar (`bg-primary`, L1554), countdown banner (`text-primary` + `schedule`, L174–176). AI is surfaced in primary blue (see [09-ai-assistant](./09-ai-assistant.md)).
- **`primary-container`** = filled CTA background: `bg-primary-container text-on-primary-container py-4 rounded-xl` (L1238).
- **`tertiary`** = success / confirmed / deals: confirmed banner icon+text `text-tertiary` (L170–172), deal badge `text-tertiary` (L2540), "Cheapest" accent bar `bg-tertiary` (L1596), progress fill `bg-tertiary` (L1281), online presence dot `bg-tertiary` (L595).
- **`secondary`** = neutral / muted state: "away" presence dot `bg-secondary` (L611). **[DERIVED]** general low-emphasis chrome.
- **`error`** = destructive: `text-error` with `border-error-container hover:bg-error-container/20` (L933).
- **`primary-container` accent bar** for "Fastest" flight (`bg-primary-container`, L1635).

> **[DERIVED]** Never put `text-on-surface` on a `primary-container` fill — contrast was tuned for `on-primary-container`. Always use the paired `on-*`.

---

## Alpha / opacity conventions

Tailwind alpha suffixes layered over the base tokens. Observed steps: **`/5 /10 /20 /30 /50 /60`**.

| Alpha | Typical use | Real example | Lines |
|---|---|---|---|
| `/5` | Atmospheric glow blobs | `bg-primary/5 blur-[120px] rounded-full`, `bg-tertiary/5 blur-[100px] rounded-full` | atmosphere layer **[OBSERVED]** |
| `/10` | Active chip/nav tint, hover wash, status banner | `bg-primary/10` active pill (L1246), active nav `bg-primary/10` (L265+), `hover:bg-primary/10` icon btn (L191), `bg-tertiary-container/10` status banner (L169) | **[OBSERVED]** |
| `/20` | Badges, banner borders, hover container | `bg-primary/20 text-primary` "Best" badge (L1563), `bg-tertiary/20 ... text-tertiary` deal badge (L2540), `border-tertiary-container/20` banner border (L169), `hover:bg-error-container/20` (L933), CTA shadow `shadow-primary-container/20` (L1238), landing chip `border-primary/20` (L1246) | **[OBSERVED]** |
| `/30` | Badge/section borders | `border-tertiary/30` deal badge border (L2540), section heading `border-primary/30` (L851) | **[OBSERVED]** |
| `/50` | Muted overlays / completed states | `bg-surface-container/50` completed banner (L225), image `opacity-50` (L2538) | **[OBSERVED]** |
| `/60` | (reserved muted text alpha) | `text-secondary` alias = `rgba(255,255,255,0.60)` | **[OBSERVED]** |

**[DERIVED]** Apply alpha to brand/state tokens for tints and borders; keep solid tokens for fills with paired `on-*` text. Use `/5` for ambient glows only (see [05-effects-motion](./05-effects-motion.md)).

---

## Glass primitives

Every glass surface in Aero-Precision is defined by exactly two values:

- **`border`** = `rgba(255,255,255,0.08)` — the 1px hairline (`border-border`).
- **`glass-bg`** = `rgba(20,20,24,0.7)` — the translucent fill (`bg-glass-bg`).

**[OBSERVED]** Chrome (header L125/L819/L1153/L1484/L1860, bottom nav L265+, sidebar L963) combines `bg-glass-bg border border-border` with `backdrop-blur-md`. The `.glass-panel` utility wraps the same two values plus `blur(12px)`.

The full glass/blur/shadow utility definitions (`.glass-panel`, `.glass-card`, `.glass-panel-hover`, blur scales, shadows) are consolidated in [05-effects-motion](./05-effects-motion.md). This doc owns only the two color values.

---

## Gradient recipes

All gradients build on tokens (no raw hex). **[OBSERVED]** lines cited:

- **Card / deal image fade:** `bg-gradient-to-t from-surface to-transparent` — fades the destination image into the card body (L2536).
- **Status banner tints:** flat translucent fills, not gradients — confirmed `bg-tertiary-container/10 border-b border-tertiary-container/20` (L169), countdown `text-primary` (L174), completed `bg-surface-container/50` (L225).
- **Ambient / atmospheric glow:** `.ambient-glow` radial `radial-gradient(circle at 50% 50%, rgba(77,142,255,0.03) 0%, transparent 60%)`, plus atmospheric blobs `bg-primary/5 blur-[120px]` + `bg-tertiary/5 blur-[100px]`. **[DERIVED]** treat as background atmosphere; full definitions and the `-z-10` layering rule live in [05-effects-motion](./05-effects-motion.md).

---

## Do / Don't

**[DERIVED]**

- **Do** consume tokens via Tailwind classes (`bg-surface`, `text-primary`, `border-border`). **Don't** hardcode hex/rgba in markup — change values once in [tailwind.config.js](./tailwind.config.js).
- **Do** pair every container with its `on-*` foreground (`bg-primary-container` → `text-on-primary-container`). **Don't** put `text-on-surface` on `primary-container`.
- **Do** use `primary` for interaction/AI accents and `tertiary` for success/deals. **Don't** use `tertiary` for neutral chrome or `primary` for success states.
- **Do** use the surface ladder for in-app elevation. **Don't** reuse the raw `#0a0a0e` body color on components — it isn't a token.
- **Do** use `error` for destructive intent only. **Don't** use it for warnings or emphasis.
- **Do** apply alpha (`/5 /10 /20 /30`) to brand/state tokens for tints and borders. **Don't** invent new alpha steps outside the observed set.
- **Do** build glass from `glass-bg` + `border`. **Don't** reach for opaque `surface` where translucency is expected on chrome.

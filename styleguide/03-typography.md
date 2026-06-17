# Typography — Aero-Precision

> The Soar type system: three families (Geist / Inter / JetBrains Mono), a 9-token scale, and the rules for pairing `font-*` + `text-*` classes.
>
> **Load this when…** you are rendering any text — headings, body copy, prices, airport codes, mono labels/eyebrows — or wiring up the Google Fonts `<link>` tags.

Consume tokens via Tailwind classes (`font-headline-lg`, `text-body-md`, …); **NEVER hardcode font-family, px sizes, or line-heights.**

Related: [02-color](./02-color.md) · [04-layout-spacing](./04-layout-spacing.md) · [06-iconography](./06-iconography.md) · [05-effects-motion](./05-effects-motion.md) · [tailwind.config.js](./tailwind.config.js)

---

## Font families

`[OBSERVED]` Three families, each with a fixed role:

| Family | Role | Tokens |
| --- | --- | --- |
| **Geist** | Display + all headlines | `display-lg`, `headline-lg`, `headline-lg-mobile`, `headline-md` |
| **Inter** | Body copy | `body-lg`, `body-md`, `body-sm` |
| **JetBrains Mono** | `label-mono` + `price-display` — **ALL numbers, prices, labels, codes, eyebrows** | `label-mono`, `price-display` |

Rule: anything numeric or "machine" (prices, durations, airport codes, timestamps, stepper labels, mono eyebrows) is JetBrains Mono. Prose is Inter. Titles are Geist. `[OBSERVED]`

---

## Type scale

Each token sets a `font-<token>` (family + weight + tracking) and a `text-<token>` (size + line-height). Always pair them — see [Usage rules](#usage-rules). `[OBSERVED]`

| Token | Classes | px / line-height | Weight | Letter-spacing | Font | When to use |
| --- | --- | --- | --- | --- | --- | --- |
| `display-lg` | `font-display-lg text-display-lg` | 48 / 56 | 700 | -0.04em | Geist | Hero/marketing display headline |
| `headline-lg` | `font-headline-lg text-headline-lg` | 32 / 40 | 600 | -0.02em | Geist | Desktop page title (`md:` of the responsive swap) |
| `headline-lg-mobile` | `font-headline-lg text-headline-lg-mobile` | 24 / 32 | 600 | -0.02em | Geist | Mobile page title (base of the responsive swap) |
| `headline-md` | `font-headline-md text-headline-md` | 24 / 32 | 600 | — | Geist | Section heading, large CTA label |
| `body-lg` | `font-body-lg text-body-lg` | 18 / 28 | 400 | — | Inter | Emphasised body / underline input text |
| `body-md` | `font-body-md text-body-md` | 16 / 24 | 400 | — | Inter | Default body copy |
| `body-sm` | `font-body-sm text-body-sm` | 14 / 20 | 400 | — | Inter | Secondary/caption body, dense tabs |
| `label-mono` | `font-label-mono text-label-mono` | 14 / 20 | 500 | 0.02em | JetBrains Mono | Buttons, nav labels, eyebrows, tags, codes |
| `price-display` | `font-price-display text-price-display` | 20 / 24 | 600 | — | JetBrains Mono | Prices, fares, headline numbers |

> Note: `headline-lg` and `headline-lg-mobile` share the `font-headline-lg` family/weight token and differ only in the `text-*` size token. `[OBSERVED]`

---

## Usage rules

- **Always pair `font-<token>` with `text-<token>`.** The `font-*` class carries family + weight + tracking; the `text-*` class carries size + line-height. Using one without the other yields the wrong family or the wrong metrics. `[OBSERVED]` (e.g. `font-body-md text-body-md text-text-secondary` L157)
- **Responsive headline swap** — page titles render mobile-first, then upgrade at `md`:

  ```html
  <h1 class="font-headline-lg text-headline-lg-mobile md:text-headline-lg">My Trips</h1>
  ```

  `[OBSERVED]` (L156, L829, L2181). The `font-headline-lg` token stays constant; only the size token swaps `text-headline-lg-mobile` → `md:text-headline-lg`.
- **Prices, airport codes, durations, timestamps, and labels are always mono.** Prices use `font-price-display text-price-display`; codes/labels use `font-label-mono`. Airport codes additionally use `text-[12px] uppercase tracking-tighter text-on-surface-variant`. `[OBSERVED]`
- **Mono eyebrows are uppercase + tracked.** Section eyebrows and kicker labels: `font-label-mono uppercase tracking-widest` (with `text-primary` or `text-tertiary` accent). `[OBSERVED]` (L851, L1262, L1264)
- **Badge text** is mono, tiny, and tracked: `text-[10px] font-bold tracking-widest uppercase` (Best badge L1563) / `text-xs font-label-mono` (deal badge L2540). `[OBSERVED]`
- Color comes from the color tokens (`text-text-primary`, `text-text-secondary`, `text-on-surface-variant`, accent `text-primary`/`text-tertiary`) — see [02-color](./02-color.md). Pair type + color tokens; never hardcode hex. `[DERIVED]`

---

## Font loading

Drop both `<link>` tags into `<head>` (verbatim). The first loads the three text families with the exact weights the scale needs; the second loads the Material Symbols variable icon font. `[OBSERVED]`

```html
<link href="https://fonts.googleapis.com/css2?family=Geist:wght@400;600;700&family=Inter:wght@400;500;600&family=JetBrains+Mono:wght@400;500;600&display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&display=swap" rel="stylesheet"/>
```

The Material Symbols link declares **variable axes** `wght` (100–700) and `FILL` (0–1); selected/active icons set `style="font-variation-settings:'FILL' 1;"`. Full icon usage in [06-iconography](./06-iconography.md). `[OBSERVED]`

---

## Do / Don't

`[DERIVED]`

**Do**
- Use the scale tokens; pair `font-*` + `text-*` every time.
- Route all numbers/prices/codes/labels through JetBrains Mono tokens.
- Use the `text-headline-lg-mobile md:text-headline-lg` swap for page titles.
- Uppercase + `tracking-widest` mono eyebrows; `tracking-tighter` airport codes.
- Take color from color tokens (see [02-color](./02-color.md)).

**Don't**
- Hardcode `font-family`, `font-size`, `line-height`, or hex colors.
- Set a `text-*` size without its matching `font-*` family token (or vice versa).
- Use Inter or Geist for prices, fares, durations, or codes — those are mono.
- Mix arbitrary `text-[Npx]` sizes when a scale token exists (arbitrary px is reserved for the documented exceptions: `text-[10px]` badge/stepper labels, `text-[12px]` airport codes).

# 11 · Accessibility

> Purpose: practical accessibility guardrails for building Soar on the Aero-Precision token set — contrast, focus, motion, hit targets, and text-on-glass.
> **Load this when…** choosing text/background pairs, adding interactive controls, animating, or placing text over glass/translucent surfaces.

> This file is **[DERIVED]** guidance applied over the observed token set. Observed anchors are cited; targets follow **WCAG 2.1 AA**.

> Rule (repeat everywhere): **Consume tokens via Tailwind classes (`bg-surface`, `text-primary`, …); NEVER hardcode hex.**

Related: [02-color](./02-color.md) · [05-effects-motion](./05-effects-motion.md) · [07-components](./07-components.md)

---

## Contrast

[DERIVED] Computed contrast ratios for the core text colors against the opaque dark surfaces (WCAG 2.1; AA normal text needs ≥ 4.5:1, large text ≥ 3:1). All values below are ratios.

| Text token | on `body` #0a0a0e | on `background` #131317 | on `surface` #141418 | on `surface-container-high` #2a292e |
| --- | --- | --- | --- | --- |
| `text-primary` #ffffff | 19.8 | 18.5 | 18.4 | 14.4 |
| `on-surface` / `on-background` #e4e1e7 | 15.3 | 14.3 | 14.2 | 11.2 |
| `on-surface-variant` #c2c6d6 | 11.6 | 10.9 | 10.8 | 8.5 |
| `primary` #adc6ff | 11.6 | 10.9 | 10.8 | 8.5 |
| `tertiary` #4ae176 | 11.6 | 10.9 | 10.8 | 8.5 |
| `error` #ffb4ab | 11.6 | 10.9 | 10.8 | 8.5 |

**Safe pairs** [DERIVED] — all pass AA (most pass AAA ≥ 7):
- `text-primary` and `on-surface` on **any** of `background` / `surface` / `surface-container*` — use freely for all body and heading text.
- `on-surface-variant` for secondary/label text on opaque surfaces (≥ 7.2 even on `surface-container-highest`).
- `primary`, `tertiary`, `error` as text on opaque dark surfaces (≥ 7.2 down to `surface-container-highest`) — safe for prices, badges, status labels.

**Caution / verify** [DERIVED]:
- `text-secondary` = `rgba(255,255,255,0.60)`: when composited over **opaque** dark surfaces it ranges ~5.6–7.3 (passes AA). But over **glass** (`glass-bg`/`glass-panel`, translucent over atmospheric blobs or imagery) the effective background is unknown — treat as **large-text only** there, or swap to `on-surface-variant`. See [Text on glass](#text-on-glass).
- Accent-on-accent fills (e.g. text over `bg-primary/10`): the translucent tint sits over a variable surface — verify in context, don't assume.

**Avoid** [DERIVED]:
- Body text in `text-secondary` over any glass surface without verifying the underlying composite.
- `outline` #8c909f or `outline-variant` #424754 as **text** colors — they are border tokens, not text-contrast-safe.

---

## Focus visibility

[OBSERVED] Focus styling in the mockups uses ring/border in primary:
- `focus:ring-1 focus:ring-primary focus:bg-surface-hover` on the friends search input (L589).
- `focus:border-primary focus:ring-0` on the booking underline input (L1943).

[DERIVED] **Focus standard for all interactive elements** (button, link, input, toggle, chip, nav item, FAB):
- Every focusable element MUST show a visible focus indicator — never `outline: none` without a replacement.
- Use a ring that does not rely on color alone for shape: `focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-surface`. The offset gives a visible gap on dark surfaces so the ring reads even where `primary` blends.
- Prefer `focus-visible:` over `focus:` so the ring shows for keyboard users without flashing on mouse click.
- Inputs that already set `focus:border-primary` (underline pattern) MUST keep a non-color cue — the border thickens/changes — and SHOULD add `focus-visible:ring-1 focus-visible:ring-primary` for clarity.
- Maintain a logical DOM/tab order; the fixed chrome (`z-50`) and FAB (`z-40`) must remain reachable and not trap focus.

```html
<button class="bg-primary text-on-primary px-4 py-2 rounded-lg font-label-mono active:scale-95
               hover:brightness-110 transition-all
               focus-visible:ring-2 focus-visible:ring-primary
               focus-visible:ring-offset-2 focus-visible:ring-offset-surface">Book</button>
```

---

## Motion

[DERIVED] Several identity animations run continuously and MUST respect `prefers-reduced-motion`: `ai-shimmer`, `.shimmer` / `.shimmer-effect` (`shimmer-sweep`), `.ambient-glow`, the `dash` SVG draw, and any entrance `animate-in`. See [05-effects-motion](./05-effects-motion.md) for definitions.

- Reduced motion MUST NOT remove information. Replace the `ai-shimmer` "thinking" animation with a **static** AI marker (`auto_awesome` + a static "Thinking…" label) so the state is still conveyed.
- Disable looping/decorative animation; keep instantaneous state changes.

```css
@media (prefers-reduced-motion: reduce) {
  .ai-shimmer, .shimmer, .shimmer-effect::after,
  .ambient-glow { animation: none !important; }
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
    scroll-behavior: auto !important;
  }
}
```

(Keep `active:scale-95` press feedback — it's sub-perceptible and tied to direct interaction; if honoring strictly, it collapses harmlessly under the rule above.)

---

## Hit targets

[DERIVED] Recommend a **minimum interactive size of 44×44px** (WCAG 2.5.5 / platform guidance). Several observed controls are below this:
- Bottom-nav items and desktop sidebar nav cells size to icon + tight padding ([OBSERVED] sidebar `w-24` rail L963; nav items use `px-3 py-1` / `px-4`). Ensure each *tappable* item fills ≥ 44px in both axes, not just the rail width.
- Icon buttons use `p-2` ([OBSERVED] L146) — a 24px glyph + `p-2` (8px) ≈ 40px. Bump to `p-3` (or add `min-w-11 min-h-11`) to clear 44px.

How to pad without changing layout:
- Add `min-w-11 min-h-11` (44px) and center content with `flex items-center justify-center`.
- For dense rows, keep the visual glyph small but expand the **clickable** area with padding or an invisible larger target (`p-3` / negative-margin hit area).

```html
<button class="text-on-surface-variant hover:bg-surface-hover p-3 rounded-full transition-colors
               min-w-11 min-h-11 flex items-center justify-center">
  <span class="material-symbols-outlined">notifications</span>
</button>
```

---

## Text on glass

[DERIVED] `glass-panel` / `glass-bg` are translucent (`rgba(20,20,24,0.7)`, `backdrop-blur(12px)`) and sit over the atmospheric blobs (`bg-primary/5 blur-[120px]`, `bg-tertiary/5`) and imagery. The effective background behind text is therefore **variable** — contrast cannot be guaranteed by the token alone.

- Use only high-contrast text tokens on glass: `text-primary` (#fff) and `on-surface` (#e4e1e7); both stay ≥ 11:1 against the glass base color.
- Treat `text-secondary` (`rgba(.6)`) on glass as **large-text only**; prefer `on-surface-variant` for small secondary text on glass.
- Prefer the **solid** `glass-card` (`#141418`, opaque) variant when a panel carries dense small text or critical numbers — it removes the translucency variable.
- Keep `backdrop-blur` (`backdrop-blur-md`/`xl`) on glass chrome so underlying motion/imagery doesn't reduce legibility.
- Never place body text directly over an un-blurred image; require a glass/solid layer between text and imagery.

---

## Do / Don't

[DERIVED]

**Do**
- Use token classes (`text-primary`, `bg-surface`) — never hardcode hex.
- Give every interactive element a visible `focus-visible` ring with offset.
- Convey state with **icon + label + color** together (e.g. `check_circle` + "Confirmed" + `text-tertiary`), per [07-components](./07-components.md) banners.
- Keep numbers monospaced and tabular so prices/times align ([10-voice-tone](./10-voice-tone.md), [03-typography](./03-typography.md)).
- Honor `prefers-reduced-motion` and provide a static equivalent for the AI "thinking" state.
- Expand small icon/nav targets to ≥ 44px.

**Don't**
- Don't hardcode hex values.
- Don't convey status, errors, or selection by **color alone**.
- Don't remove focus outlines (`outline: none`) without an equivalent visible indicator.
- Don't put small `text-secondary` body copy on glass without verifying the composite.
- Don't ship interactive targets under 44px.
- Don't break tab order with the fixed chrome/FAB overlays.

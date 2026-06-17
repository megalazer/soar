# 09 · AI Assistant

> Purpose: define the visual identity and a token-consistent **assistant/chat surface** for Soar's AI flight concierge.
> **Load this when…** building any conversational AI surface, "thinking"/streaming states, suggestion chips, or AI message bubbles.

> **Note — what is real vs. derived.** The mockups establish the AI *identity* (the `auto_awesome` brand glyph, the `ai-shimmer` "working" gradient, and primary-blue accenting) but **do not contain a chat or conversation surface**. Everything under [Assistant surface](#assistant-surface) and [States](#states) is **[DERIVED]** — composed strictly from existing tokens and the components in [07-components](./07-components.md). Do not introduce new tokens, colors, or radii.

> Rule (repeat everywhere): **Consume tokens via Tailwind classes (`bg-surface`, `text-primary`, …); NEVER hardcode hex.**

Related: [05-effects-motion](./05-effects-motion.md) · [07-components](./07-components.md) · [10-voice-tone](./10-voice-tone.md) · [06-iconography](./06-iconography.md)

---

## AI visual language

The AI is signalled through three consistent cues — reuse these and nothing else to mark "this is the AI".

- **`auto_awesome` glyph = the AI/brand mark.** [OBSERVED] Used as the Soar brand glyph in tracker/deals chrome — filled active form `style="font-variation-settings:'FILL' 1;"` (L2170), and as the inline brand glyph in primary blue (L2451, L2479). Color follows text color; render in `text-primary` for AI contexts.

  ```html
  <span class="material-symbols-outlined text-primary" data-icon="auto_awesome"
        style="font-variation-settings:'FILL' 1;">auto_awesome</span>
  ```

- **`ai-shimmer` = "AI is working / thinking".** [OBSERVED] The animated gradient overlay applied to the landing search card to signal active AI processing (`.ai-shimmer` defined L1026; applied to the search form card L1181). It is distinct from the skeleton `.shimmer` (loading content) — `ai-shimmer` means *the agent is reasoning*. See [05-effects-motion](./05-effects-motion.md) for the keyframes and the `shimmer` vs `shimmer-sweep` collision note.

- **Primary-blue accent = AI voice.** [OBSERVED] AI eyebrow/label copy is rendered in `text-primary` (e.g. "Smart Routes" eyebrow L1265). [DERIVED] All AI-authored UI (avatar, message accent, thinking state) leans on `primary` / `primary/10` / `primary/20`; reserve `tertiary` (green) for deals/success, not for AI identity.

---

## Assistant surface

[DERIVED] A chat surface assembled only from existing tokens and [07-components](./07-components.md). Mount it inside the standard container (`max-w-container-max mx-auto px-margin-mobile md:px-gutter`) with header offset `pt-16`.

### Message bubbles

[DERIVED] Two roles, visually separated by surface treatment (not by color alone):

- **AI bubble** — `glass-panel` surface + `auto_awesome` avatar in `primary`. The glass treatment ties the AI to the "command-center" chrome.
- **User bubble** — solid `bg-surface-container-high`, right-aligned, no avatar.

```html
<!-- AI message -->
<div class="flex gap-3 items-start">
  <div class="shrink-0 w-9 h-9 rounded-full bg-primary/10 border border-border flex items-center justify-center">
    <span class="material-symbols-outlined text-primary text-xl"
          style="font-variation-settings:'FILL' 1;">auto_awesome</span>
  </div>
  <div class="glass-panel rounded-xl rounded-tl-sm p-4 max-w-[80%] text-on-surface font-body-md text-body-md">
    Found 3 nonstop options under $300. Cheapest is <span class="font-price-display text-tertiary">$297</span>.
  </div>
</div>

<!-- User message -->
<div class="flex justify-end">
  <div class="bg-surface-container-high rounded-xl rounded-tr-sm p-4 max-w-[80%] text-text-primary font-body-md text-body-md">
    JFK to LON next Friday, nonstop only
  </div>
</div>
```

### Suggestion chips

[DERIVED] Reuse the pill/chip pattern from [07-components](./07-components.md) verbatim — render quick replies as inactive pills; selected as active.

```html
<div class="flex flex-wrap gap-2">
  <button class="px-4 py-2 rounded-full border flex items-center gap-2 transition-colors
                 border-border bg-surface text-text-secondary hover:bg-surface-hover hover:text-text-primary">
    <span class="font-label-mono text-label-mono">Cheapest</span>
  </button>
  <button class="px-4 py-2 rounded-full border flex items-center gap-2 transition-colors
                 border-primary bg-primary/10 text-primary">
    <span class="font-label-mono text-label-mono">Nonstop only</span>
  </button>
</div>
```

### Thinking state

[DERIVED] Use an `ai-shimmer` skeleton bubble in place of the AI message while the agent reasons (see [States](#states)).

### Result hand-off

[DERIVED] When the AI returns flights, render them as the canonical **flight result cards** from [07-components](./07-components.md) (accent bar: Best `bg-primary`, Cheapest `bg-tertiary`, Fastest `bg-primary-container`) inside the AI bubble's column — do not invent a chat-specific result format. Prices use `font-price-display text-price-display`; see [10-voice-tone](./10-voice-tone.md) for number formatting.

---

## States

[DERIVED] Six assistant states with class recipes. All built from existing tokens.

### Idle / empty
Prompt the user; no spinner. Eyebrow in AI primary.

```html
<div class="text-center py-12">
  <span class="material-symbols-outlined text-primary text-3xl"
        style="font-variation-settings:'FILL' 1;">auto_awesome</span>
  <p class="mt-3 font-label-mono text-label-mono text-primary uppercase tracking-widest">Aero-Precision</p>
  <p class="mt-2 text-text-secondary font-body-md text-body-md">Where to next? Ask for a route, date, or budget.</p>
</div>
```

### Thinking (AI reasoning)
`ai-shimmer` over a glass skeleton bubble. Reuse the AI avatar.

```html
<div class="flex gap-3 items-start">
  <div class="shrink-0 w-9 h-9 rounded-full bg-primary/10 border border-border flex items-center justify-center">
    <span class="material-symbols-outlined text-primary text-xl"
          style="font-variation-settings:'FILL' 1;">auto_awesome</span>
  </div>
  <div class="glass-panel rounded-xl rounded-tl-sm p-4 max-w-[80%] ai-shimmer relative overflow-hidden">
    <div class="h-3 w-40 rounded-full bg-surface-variant mb-2"></div>
    <div class="h-3 w-24 rounded-full bg-surface-variant"></div>
  </div>
</div>
```

### Streaming (tokens arriving)
Same bubble as a normal AI message; append a blinking caret. Use a cursor element, not text reflow.

```html
<div class="glass-panel rounded-xl rounded-tl-sm p-4 text-on-surface font-body-md text-body-md">
  Comparing 3 nonstop fares<span class="inline-block w-2 h-4 align-middle bg-primary ml-0.5 animate-pulse"></span>
</div>
```

### Result
Replace the thinking bubble with the answer text + handed-off flight result cards (see [Result hand-off](#result-hand-off)).

### Error
Use the error token family; do not rely on color alone — pair with an icon and a retry action.

```html
<div class="glass-panel rounded-xl rounded-tl-sm p-4 border border-error-container/40">
  <div class="flex items-center gap-2 text-error font-label-mono text-label-mono">
    <span class="material-symbols-outlined text-sm">close</span> Couldn't reach the fare engine.
  </div>
  <p class="mt-1 text-text-secondary font-body-sm text-body-sm">Check your connection and try again.</p>
  <button class="mt-3 px-4 py-2 rounded-lg border border-border text-text-secondary hover:bg-surface-hover
                 hover:text-text-primary transition-all duration-200 font-label-mono active:scale-95">Retry</button>
</div>
```

---

## Do / Don't

[DERIVED]

**Do**
- Use `auto_awesome` (filled, `text-primary`) as the only AI avatar/mark.
- Use `ai-shimmer` for *reasoning* and `.shimmer`/`.shimmer-effect` for *content loading* — they mean different things ([05-effects-motion](./05-effects-motion.md)).
- Hand off results as canonical flight result cards from [07-components](./07-components.md).
- Reuse pill chips from [07-components](./07-components.md) for suggestions.
- Keep AI voice consistent with [10-voice-tone](./10-voice-tone.md): lead with the answer/price.

**Don't**
- Don't invent a new chat color, radius, or bubble shadow — compose from tokens.
- Don't hardcode hex (`bg-primary`, not `#adc6ff`).
- Don't use `tertiary` green for AI identity (it means deals/success).
- Don't convey error/result state by color only — pair with icon + label.
- Don't animate the thinking state without honoring `prefers-reduced-motion` ([11-accessibility](./11-accessibility.md)).

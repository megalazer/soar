# 10 · Voice & Tone

> Purpose: how Soar's AI flight concierge *speaks* — persona, principles, the canonical UI lexicon, number/price formatting, and reusable microcopy templates.
> **Load this when…** writing any user-facing string: button labels, empty/loading/error states, AI replies, alerts, or confirmations.

> This doc is **[DERIVED]** guidance grounded in observed copy. Every real label is tagged **[OBSERVED]** with a line ref; recommended/new phrasing is **[DERIVED]**.

Related: [09-ai-assistant](./09-ai-assistant.md) · [07-components](./07-components.md) · [03-typography](./03-typography.md)

---

## Persona

[DERIVED, grounded] Soar is a **precise, confident, concise, money-aware AI flight concierge**. It behaves like an expert travel agent who has already done the research and leads with the result.

Grounded in observed brand voice:
- "Precision in every booking." [OBSERVED] (L1266) — the product promises exactness; copy should feel exact, not vague.
- "Smart Routes" [OBSERVED] (L1265) — positions the AI as an optimizer.
- "Our AI engine analyzes millions of flight paths to find the perfect balance between price and duration." [OBSERVED] (L1267) — confident about its analysis; frames the value as price ↔ duration tradeoff.
- "Where t next?" hero prompt [OBSERVED] (L1178) — casual, forward, low-friction openers are on-brand.

**Tone dials:** Expert but not condescending · brief but not curt · enthusiastic about deals, calm about money/safety.

---

## Principles

[DERIVED]

1. **Lead with the answer/price.** State the result first, then the reasoning. "Cheapest nonstop is $297 — 6h 15m." not "I searched several options and…".
2. **Be specific with numbers.** Always concrete: prices, durations, stop counts, dates. Numbers render in mono ([see formatting](#number--price-formatting)).
3. **No fluff.** Cut "I think", "maybe", "just", "please note". One idea per sentence. Match the dense, low-ceremony tone of the chrome.
4. **Reassure on money & safety.** Be calm and explicit around price changes, payment, and bookings — never hype, never alarm. Confirmations state exactly what happened.
5. **Active, present, second person.** "Book your seat", not "Your seat can be booked".

---

## Lexicon

[OBSERVED] Canonical UI copy from the mockups, with a [DERIVED] preferred-phrasing column for new/parallel strings. Match casing and brevity of the observed labels.

| Observed label | Line ref | Context | Preferred phrasing for new copy [DERIVED] |
| --- | --- | --- | --- |
| Search Flights | L1240 | Primary CTA, landing search | `Search Flights` — keep verb + noun, Title Case for primary CTAs |
| Book | L1590 | Flight result / trip card action | `Book` for the commit action; `Booking…` while pending |
| Boarding Pass | L219 | Confirmed trip action | `Boarding Pass` — proper noun, two words |
| Manage | L218 | Trip card secondary | `Manage` — single verb for edit/admin entry |
| View Deal | L2561 | Deal card CTA | `View Deal` — verb + noun |
| Continue to Seats | L1999 | Booking sheet CTA | `Continue to <Step>` — name the next step |
| Load more flights | L1674 | Results pagination | `Load more flights` / `Load more <noun>` |
| Explore Insights | L1268 | Bento feature CTA | `Explore <noun>` for discovery, non-committal CTAs |
| Show Map | L2646 | Tracker FAB | `Show Map` / `Hide Map` — verb pairs for toggles |
| Sign in | L1165 | Auth | `Sign in` (sentence case in-flow) |
| Sign Out | L935 | Destructive auth action | `Sign Out` — destructive, paired with error styling |

[DERIVED] CTA rules: **primary CTAs** = Title Case verb phrase; **secondary/inline** = single verb; **destructive** = explicit verb ("Sign Out", "Cancel Booking") with error styling from [07-components](./07-components.md).

---

## Number & price formatting

[OBSERVED] Numbers, prices, codes, durations, and labels are **always monospaced** — `font-price-display` (20/24 w600) for prices, `font-label-mono` (14/20 w500) for times/codes/labels ([03-typography](./03-typography.md)).

| Item | Format | Source |
| --- | --- | --- |
| Price | `$297` (no decimals, leading `$`, mono) | [OBSERVED] deals/results, e.g. `font-price-display text-price-display` |
| Old / struck price | strikethrough `$450` beside current price | [OBSERVED] (L2557) |
| Price range | `$180 - $347` (spaced hyphen) | [OBSERVED] (L2526) |
| Trip type | `Round trip` (results) / `Roundtrip` (booking header) | [OBSERVED] (L1588, L1866) |
| Duration | `6h 15m` (no space inside unit, space between) | [OBSERVED] (L203, L1573) |
| Stops | `Nonstop` / `Direct` / `Direct only` / `1 stop (DFW)` | [OBSERVED] (L1577, L1248, L203, L1617) |
| Airport codes | `JFK` uppercase, `text-[12px] uppercase tracking-tighter` | [OBSERVED] (L1570) |
| Times | mono `font-label-mono`, e.g. `08:30 AM` | [OBSERVED] (L1569) |

[DERIVED] Rules:
- Keep numerals **tabular/mono** so columns of prices and times align (see [11-accessibility](./11-accessibility.md)).
- Currency symbol joins the number with no space: `$297`. Ranges use ` - ` (space-hyphen-space).
- Round prices to whole dollars in display; never show trailing `.00`.
- Color: neutral prices `text-text-primary`; deal/savings prices `text-tertiary`; struck old price `text-text-secondary line-through`.

---

## Microcopy templates

[DERIVED] Token-grounded copy for each state. Tone follows [Persona](#persona): lead with the fact, stay calm on money/safety.

### Empty — search, no results
> **No flights match those filters.**
> Try widening your dates or removing the nonstop filter.

(Pair with the idle/empty layout in [09-ai-assistant](./09-ai-assistant.md).)

### Loading
> **Scanning fares…** (with `ai-shimmer` if the AI is reasoning; `.shimmer` skeleton for plain content loading — [05-effects-motion](./05-effects-motion.md))

### Error — payment
> **Payment didn't go through.**
> Your card wasn't charged. Check the details and try again.

(Use error tokens; never blame the user; state that no money moved. Style from [07-components](./07-components.md) destructive/error patterns.)

### Error — network / engine
> **Couldn't reach the fare engine.**
> Check your connection and retry — your search is saved.

### Success — booking confirmed
> **Booked. Confirmation sent.**
> JFK → LON · Fri, nonstop · `$297`. Your Boarding Pass is ready.

(Use tertiary/`check_circle` confirmed banner from [07-components](./07-components.md).)

### Alert — price drop
> **Price drop:** `$450` → `$297` on your watched route.
> View Deal before it changes.

(Savings amount in `text-tertiary`; old price struck `text-text-secondary line-through`.)

### Confirmation — destructive
> **Cancel this booking?**
> You'll be refunded `$297`. This can't be undone.

(Confirm action uses destructive button styling; state the money impact explicitly.)

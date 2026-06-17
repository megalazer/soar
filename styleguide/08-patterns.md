# 08 · Patterns — Screen Archetypes & Page Recipes

Screen-by-screen recipes for Soar's 8 mockup pages plus the shared app shell: layout skeleton, the ordered component list (linked to [07-components](./07-components.md)), responsive behavior, and source line ranges into `styleguide.md`.

**Load this when…** you are assembling a *whole screen* (not a single component) — laying out a page, deciding chrome, choosing the grid, or wiring the components in the right order. For one component in isolation, go to [07-components](./07-components.md); for the spacing/grid/z-index primitives these recipes depend on, see [04-layout-spacing](./04-layout-spacing.md).

> Rule (repeat everywhere): **Consume tokens via Tailwind classes (`bg-surface`, `text-primary`, …); NEVER hardcode hex.** The only hex you will see in the source — `#0a0a0e` body bg and a few inline `#141418`/`#3b82f6` slips — are documented as such; do not propagate them. Tag legend: **[OBSERVED]** = literally in the mockups (with `styleguide.md` line ref); **[DERIVED]** = token-consistent guidance inferred, not in the mockups.

---

## App shell

The shared frame every screen lives inside: a **fixed top app bar** (`z-50`), a **scrolling main** (offset under the header), and a **chrome swap** — a bottom tab bar on mobile, top-nav (and on Settings a left rail) on desktop. See [04-layout-spacing](./04-layout-spacing.md) for the z-index ladder, container, and safe-area tokens, and [07-components → App Chrome](./07-components.md#topappbar-mobile-h-16) for the chrome pieces.

### Skeleton

```
┌──────────────────────────────────────────────┐
│ TopAppBar  (fixed top-0 · z-50 · h-16/h-20)   │  ← backdrop-blur-md · bg-glass-bg · border-b
├──────────────────────────────────────────────┤
│                                                │
│  <main>  max-w-container-max mx-auto           │  ← pt-16/pt-20 to clear header,
│          px-margin-mobile md:px-gutter         │     pb-24 md:pb-0 to clear bottom nav
│          (page content: space-y-* / grid)      │
│                                                │
├──────────────────────────────────────────────┤
│ BottomNav (md:hidden · fixed bottom-0 · z-50) │  ← mobile only · pb-safe
└──────────────────────────────────────────────┘
   Desktop alt: nav lives inside the TopAppBar (or a
   fixed left sidebar `w-24` on Settings, z-40).
```

### Copy-paste shell [OBSERVED] (L123–283, canonical chrome strings)

```html
<body class="bg-background text-text-primary min-h-screen flex flex-col font-body-md antialiased pt-16 pb-24 md:pb-0">
  <!-- TopAppBar: fixed, glass, blurred -->
  <header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm flex items-center justify-between px-margin-mobile h-16">
    <div class="flex items-center gap-2">
      <span class="material-symbols-outlined text-primary text-2xl" data-icon="flight_takeoff">flight_takeoff</span>
      <span class="font-headline-lg-mobile text-headline-lg-mobile text-primary tracking-tighter">Soar</span>
    </div>
    <!-- Desktop nav (collapses on mobile) -->
    <nav class="hidden md:flex items-center gap-6 font-label-mono text-label-mono">
      <a class="text-on-surface-variant hover:bg-surface-hover transition-colors flex items-center gap-2 px-3 py-2 rounded-lg" href="#">
        <span class="material-symbols-outlined" data-icon="search">search</span> Search
      </a>
      <a class="text-primary border-b-2 border-primary flex items-center gap-2 px-3 py-2" href="#">
        <span class="material-symbols-outlined" data-icon="luggage" style="font-variation-settings: 'FILL' 1;">luggage</span> Trips
      </a>
    </nav>
    <!-- Mobile-only action -->
    <div class="md:hidden flex items-center">
      <button class="text-on-surface-variant hover:bg-surface-hover p-2 rounded-full transition-colors">
        <span class="material-symbols-outlined">notifications</span>
      </button>
    </div>
  </header>

  <!-- Scrolling canvas -->
  <main class="flex-grow w-full max-w-container-max mx-auto px-margin-mobile md:px-gutter pt-8">
    <!-- page content -->
  </main>

  <!-- BottomNav: mobile only -->
  <nav class="md:hidden fixed bottom-0 w-full z-50 backdrop-blur-md bg-glass-bg border-t border-border shadow-lg flex justify-around items-center px-4 py-2 pb-safe">
    <a class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-3 py-1 transition-all active:scale-90 w-16" href="#">
      <span class="material-symbols-outlined mb-1" data-icon="luggage" style="font-variation-settings: 'FILL' 1;">luggage</span>
      <span class="font-label-mono text-[10px]">Trips</span>
    </a>
    <!-- …other tabs: inactive = text-on-surface-variant hover:text-primary -->
  </nav>
</body>
```

### Responsive chrome-swap rules

- **Header height** [OBSERVED]: `h-16` is the default (My Trips L125, Settings L819, Results L1484, Booking L1860); desktop variants bump to `h-20` with `px-gutter` (Friends L455, Results main offset `pt-20` L1504). Match `pt-16`/`pt-20` on `<main>` to the header height.
- **Nav placement** [OBSERVED]: mobile hides desktop nav (`hidden md:flex`, L131) and shows a fixed `BottomNav` (`md:hidden`, L265); the active tab uses `text-primary bg-primary/10 rounded-xl px-3 py-1`, inactive `text-on-surface-variant hover:text-primary`, press `active:scale-90`, labels `font-label-mono text-[10px]` (L266–281). The active Material Symbol fills via `style="font-variation-settings: 'FILL' 1;"` (L271).
- **Desktop sidebar** [OBSERVED]: only Settings adds a fixed left rail `hidden md:flex flex-col fixed left-0 top-16 bottom-0 w-24 bg-glass-bg border-r border-border … z-40 backdrop-blur-md` (L963). Other pages keep nav inside the TopAppBar.
- **Body offsets** [OBSERVED]: `pt-16 pb-24 md:pb-0` (L123) — top padding clears the fixed header, bottom padding clears the mobile nav and is removed at `md` where the nav is gone.
- **Glass blur tier** [OBSERVED]: standard chrome uses `backdrop-blur-md` (L125); the tracker and deals chrome step up to `backdrop-blur-xl` (L2168, L2297, L2477, L2649). See [05-effects-motion](./05-effects-motion.md).
- **Body background** [OBSERVED]: several pages set `bg-[#0a0a0e]` on `<body>` (Friends L442, Settings L817), darker than the `background` token `#131317`. [DERIVED] Prefer `bg-background`; only reach for the deeper page bg when matching those mockups exactly — and even then via a token, never a raw hex in components.

---

## 1 · My Trips — `(L1–284)`

Trip management: a tabbed list of upcoming vs. past journeys, each rendered as a status-banner trip card.

### Layout
- TopAppBar (h-16) with desktop nav, mobile notifications button.
- Page header row: title + subtitle on the left, an Upcoming/Past **segmented control** on the right (`flex flex-col md:flex-row md:items-end justify-between`, L154).
- `space-y-6` stack of trip cards (L165).
- BottomNav (mobile).

```
[ My Trips · subtitle ]            [ Upcoming | Past ]   ← segmented control
─────────────────────────────────────────────────────
│ ▸ Status banner (Confirmed · 3 days to departure)  │
│   Airline · DL123 · date              [more_horiz] │   ← upcoming trip card
│   JFK 08:00  ✈ Direct·6h15m  LAX 11:15             │
│   ───────────────────────  [ Manage ] [Boarding Pass]
─────────────────────────────────────────────────────
│ ▸ Status banner (Completed)  · opacity-75          │   ← past trip card (muted)
```

### Components (in order)
1. [TopAppBar (mobile h-16)](./07-components.md#topappbar-mobile-h-16) — L125.
2. [Segmented control / tab group](./07-components.md#segmented-control--tab-group) — Upcoming/Past, `bg-surface-container rounded-lg p-1 border border-border`; active `bg-surface-bright text-text-primary shadow-sm` (L159–162).
3. [Trip card](./07-components.md#trip-card-upcoming--completed) (upcoming) with [Status banner](./07-components.md#status-banner) — confirmed `bg-tertiary-container/10 … text-tertiary` + `check_circle`; countdown `text-primary` + `schedule` (L167–222), embedding a [Flight-path row](./07-components.md#flight-path-row-codes--times--duration) (L196–215).
4. [Icon button](./07-components.md#icon-button) `more_horiz` (L191); [Secondary / outline button](./07-components.md#secondary--outline-button) "Manage" + [Primary button (small)](./07-components.md#primary-button-small) "Boarding Pass" (L218–219).
5. Trip card (past): completed banner `bg-surface-container/50 … text-text-secondary` + `history`, whole card `opacity-75 hover:opacity-100`, grayscale logo (L224–261).
6. [BottomNav (mobile)](./07-components.md#bottomnav-mobile) — L265.

### Responsive
- Header collapses from row (`md:flex-row md:items-end`) to stacked column; tab control goes `w-full` on mobile, `md:w-auto` on desktop (L159).
- Flight path uses `font-display-lg` airport codes on upcoming, downshifts to `font-headline-lg` on the muted past card (L198 vs L245).
- Tab switching is the empty/loading hinge — see [Composition rules](#composition-rules-derived).

---

## 2 · Friends & Groups — `(L286–689)`

Collaborative trip planning: active group trips on the left, a sticky scrollable friend-network panel on the right.

### Layout
- **Two** stacked TopAppBars [OBSERVED]: a `md:hidden` mobile bar (L445) and a `hidden md:flex` desktop bar (h-20, with avatar, L455).
- `.ambient-glow` fixed backdrop (L443).
- `main` is `space-y-8 md:space-y-12`, offset `pt-24 md:pt-32` (L485).
- Header section: "Bring Friends" + Invite Link button (L487–498).
- 12-column grid `grid grid-cols-1 lg:grid-cols-12 gap-8` (L499):
  - Left `lg:col-span-8 space-y-6`: join-group input card, then "Active Group Trips" `space-y-4` list (L501–576).
  - Right `lg:col-span-4`: sticky friend-network panel `sticky top-28 h-[calc(100vh-140px)]` with `custom-scrollbar` list (L578–651).

```
┌─────────────────────────── lg:grid-cols-12 ───────────────────────────┐
│ col-span-8                              │ col-span-4 (sticky top-28)    │
│ ┌ Join a Group [ #code … ] [ Join ] ┐ │ ┌ Network        [person_add]┐ │
│ │ Active Group Trips                 │ │ │ [ search friends… ]        │ │
│ │  ▸ glass-card trip (avatars, $)    │ │ │ ── custom-scrollbar ──     │ │
│ │  ▸ glass-card trip                 │ │ │  ◍ Alex   online (tertiary)│ │
│ └────────────────────────────────────┘ │ │  ◍ Sarah  away (secondary) │ │
│                                         │ │  J Jordan declined (error) │ │
│                                         │ └────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────────────┘
```

### Components (in order)
1. [TopAppBar (mobile)](./07-components.md#topappbar-mobile-h-16) (L445) + [TopAppBar (desktop h-20)](./07-components.md#topappbar-desktop-h-20) (L455).
2. Header + Invite Link button. **Note** [OBSERVED]: the Invite Link button hardcodes `bg-[#3b82f6]`/`text-[#ffffff]` (L493) — a token slip; [DERIVED] use `bg-primary-container text-on-primary-container` instead.
3. [Filled input](./07-components.md#filled-input-with-inner-label) "Join a Group" inside a [Glass card / panel](./07-components.md#glass-card--panel) (`glass-card rounded-xl`, L503–515) + [Secondary / outline button](./07-components.md#secondary--outline-button) "Join".
4. [Trip card](./07-components.md#trip-card-upcoming--completed) (group variant): `glass-card` with status pill (`bg-primary/10 border-primary/20` "Booking Open" / `bg-surface-container` "Finalizing Dates"), [Stacked avatar group](./07-components.md#stacked-avatar-group) `flex -space-x-3` (L536), [Price display](./07-components.md#price-display) (L524–574).
5. Sticky network [Glass card / panel](./07-components.md#glass-card--panel) (L579) holding a [Search input](./07-components.md#search-input-icon-prefix-focus-ring) `focus:ring-1 focus:ring-primary` (L589) and a `custom-scrollbar` friend list of [Avatar](./07-components.md#avatar--presence-dot)s with presence dots — online `bg-tertiary`, away `bg-secondary`, offline `grayscale`, declined `text-error` (L591–649).
6. [BottomNav (mobile)](./07-components.md#bottomnav-mobile) (L655).

### Responsive
- Grid is `grid-cols-1` on mobile → `lg:grid-cols-12` (8/4 split) on large screens [OBSERVED] — note this screen uses the **`lg`** breakpoint for the split, not `md` (L499). [DERIVED] The right panel stacks below the trips on small screens, dropping its `sticky` behavior.
- The network panel's `sticky top-28` + `h-[calc(100vh-140px)]` + `custom-scrollbar` is desktop-meaningful only; see [05-effects-motion](./05-effects-motion.md) for the scrollbar CSS.

---

## 3 · Settings — `(L691–983)`

Account & preferences: profile header, two grouped option lists, a toggle, and an isolated danger zone. The only screen with a desktop left sidebar.

### Layout
- TopAppBar (h-16, logo only, L819).
- `main` `space-y-8`, `py-8` (L826).
- Profile header card (avatar + name + tier + edit, L832–847).
- `grid grid-cols-1 md:grid-cols-2 gap-8` of two grouped sections: Account, Preferences (L848).
- Danger zone: top-bordered, centered Sign Out (L932–937).
- BottomNav (mobile) **+** fixed desktop left sidebar `aside` (L940, L963).

```
[ Settings ]
┌ Profile: avatar · Alex Mercer · Tier One · [edit] ┐
├──────────────── md:grid-cols-2 ───────────────────┤
│ ACCOUNT (section heading)   │ PREFERENCES          │
│ ┌ person  Personal Info  ▸┐ │ ┌ language  English ▸┐│
│ │ card    Payment        ▸│ │ │ payments  USD     ▸││
│ │ notif   Notifications  ▸│ │ │ dark_mode  [ ◉ ]  ││ ← toggle row
│ └─────────────────────────┘ │ └────────────────────┘│
└────────────────────────────────────────────────────┘
              [ ⎋ Sign Out ]  ← danger zone, centered
```

### Components (in order)
1. [TopAppBar (mobile h-16)](./07-components.md#topappbar-mobile-h-16) (L819).
2. Profile header: a [Card (solid surface)](./07-components.md#card-solid-surface) with an `w-20 h-20` bordered [Avatar](./07-components.md#avatar--presence-dot) + [Icon button](./07-components.md#icon-button) `edit` (L832–847).
3. [Settings list row + section heading](./07-components.md#settings-list-row--section-heading) — heading `font-label-mono … uppercase tracking-widest pl-2 border-l-2 border-primary/30` (L851); rows are buttons with `w-10 h-10 rounded-lg bg-surface-container` icon tiles, `group-hover:text-primary`, trailing `chevron_right` (L854–882).
4. [Toggle switch](./07-components.md#toggle-switch) — Dark Mode row, `toggle-checkbox`/`toggle-label`, checked knob `#adc6ff` / track `bg-primary-container` (L916–927).
5. [Destructive button](./07-components.md#destructive-button) "Sign Out" — `border border-error-container text-error hover:bg-error-container/20` + `logout` (L932–936).
6. [BottomNav (mobile)](./07-components.md#bottomnav-mobile) (L940) + [Desktop Sidebar Nav](./07-components.md#desktop-sidebar-nav) `aside` (L963).

### Responsive
- The two grouped lists are full-width stacked on mobile (`grid-cols-1`) → side-by-side at `md:grid-cols-2` (L848).
- Nav is the bottom tab bar on mobile and the fixed `w-24` left rail at `md+` (L940 ↔ L963); the rail's active item pins Settings to the bottom (`mt-auto`) with a left accent pseudo-element (L976–980).
- Title swaps `text-headline-lg-mobile md:text-headline-lg` (L829).

---

## 4 · Landing / Search — `(L985–1327)`

The hero entry point: a centered headline over a glass search card flagged as the AI surface (`ai-shimmer`), followed by quick-filter chips and bento marketing cards.

### Layout
- TopAppBar with inline desktop nav + "Sign in" (L1153).
- Hero `section` `min-h-[618px] flex flex-col items-center justify-center text-center` (L1174).
- Glass search card `glass-panel … ai-shimmer` holding a `grid lg:grid-cols-12` of From/To (col-span-5), Dates (col-span-4), Travelers (col-span-3), then full-width Search CTA (L1181–1242).
- Quick-filter chip row (L1245–1258).
- Bento section `grid md:grid-cols-3` — a `md:col-span-2` Smart Routes card + a loyalty-progress card (L1262–1284).
- BottomNav (mobile).

```
                 Where t next?            ← display-lg, centered
   ┌──────────── glass-panel · ai-shimmer ────────────┐
   │ [From ⊙ JFK] ⇄ [To ⊙ LAX] │ [Depart|Return] │ [👤]│ ← lg:grid-cols-12 (5/4/3)
   │ ───────────────────────────────────────────────── │
   │ [        Search Flights  (large CTA)            ]  │
   └────────────────────────────────────────────────────┘
        ( ⚡ Direct only ) ( 🧳 Carry-on ) ( 🔔 Alerts )   ← quick chips
   ┌──────── Smart Routes (col-span-2) ────┐ ┌ Loyalty ─┐
   │ Precision in every booking.           │ │ Tier One │
   │ [Explore Insights]      🚀            │ │ ▓▓▓▓░ 70%│
   └────────────────────────────────────────┘ └──────────┘
```

### Components (in order)
1. [TopAppBar (mobile h-16)](./07-components.md#topappbar-mobile-h-16) with desktop nav + Sign-in button (L1153–1169).
2. `font-display-lg` hero headline with `animate-in fade-in slide-in-from-bottom-4` (L1177).
3. [Glass card / panel](./07-components.md#glass-card--panel) search card flagged [AI working (ai-shimmer)](./07-components.md#ai-working-ai-shimmer) (L1181) — see [09-ai-assistant](./09-ai-assistant.md).
4. [Filled input](./07-components.md#filled-input-with-inner-label) From/To pair (`bg-surface-container-low rounded-xl border border-border p-3`, L1185) with the swap [Icon button](./07-components.md#icon-button) `active:rotate-180` (L1193) and an [Autocomplete dropdown](./07-components.md#autocomplete-dropdown) `group-focus-within/input:block` (L1203).
5. Dates + Travelers filled fields (L1212–1234).
6. [Large CTA button](./07-components.md#large-cta-button) "Search Flights" — `bg-primary-container text-on-primary-container py-4 rounded-xl font-headline-md` (L1238).
7. [Quick-filter chip / pill](./07-components.md#quick-filter-chip--pill) row — active `bg-primary/10 border-primary/20 text-primary` (L1246).
8. [Bento feature card](./07-components.md#bento-feature-card)s — eyebrow `font-label-mono uppercase tracking-widest text-primary`/`text-tertiary` (L1262–1278) + [Progress / loyalty bar](./07-components.md#progress--loyalty-bar) (L1280–1282).
9. [BottomNav (mobile)](./07-components.md#bottomnav-mobile) (L1287).

### Responsive
- Search card grid: `grid-cols-1` → `md:grid-cols-2` → `lg:grid-cols-12` (L1182); From/To wrapper is `flex-col md:flex-row` so the swap button repositions (`left-1/2 md:top-1/2`, L1184/L1193).
- Bento is one column on mobile → `md:grid-cols-3` with the feature card spanning two (L1262).
- The `ai-shimmer` overlay marks this card as the AI "thinking" surface; pair with restrained motion guidance in [05-effects-motion](./05-effects-motion.md).

---

## 5 · Flight Results — `(L1329–1717)`

The results feed: a collapsed search summary, a sticky filter/sort bar, and a list of accent-barred result cards ranked Best / Cheapest / Fastest.

### Layout
- TopAppBar (h-16) with desktop nav + avatar, mobile `menu` button (L1484).
- `main` offset `pt-20` (L1504).
- Collapsed search summary `glass-panel rounded-xl p-4` of chips + "Edit search" (L1506–1526).
- **Sticky** results-meta + filter bar `sticky top-20 z-40 … bg-[#131317]/80 backdrop-blur-sm` (L1528): count + scrollable filter pills + sort `<select>`.
- `space-y-4` list of flight result cards (L1551).
- "Load more flights" pagination (L1672).
- BottomNav (mobile).

```
[ JFK→LAX ] [ Jun 23–30 ] [ 1 Adult ]      Edit search ✎   ← collapsed summary (glass)
══════════ sticky top-20 ═══════════════════════════════════
124 flights found        (Stops)(Airlines)(Times) | Sort: ▾
─────────────────────────────────────────────────────────────
▎ Delta  [Best]   08:30 JFK ✈ 6h15m Nonstop LAX 11:45  $297 [Book]
▎ JetBlue[Cheapest]10:15 JFK —1 stop— LAX 04:30        $245 [Book]
▎ United [Fastest]07:00 JFK ✈ Nonstop  LAX 10:20       $315 [Book]
                    [ Load more flights ⌄ ]
  (▎ = left accent bar: primary / tertiary / primary-container)
```

### Components (in order)
1. [TopAppBar (desktop h-20)](./07-components.md#topappbar-desktop-h-20) pattern at `h-16` here (L1484).
2. Collapsed summary inside a [Glass card / panel](./07-components.md#glass-card--panel); chips are `bg-surface-container rounded-lg border border-border` with `font-label-mono` (L1509–1520).
3. Sticky filter bar: filter [Quick-filter chip / pill](./07-components.md#quick-filter-chip--pill) buttons (active `border-primary/30 bg-primary/10 text-primary`, L1535) + a [Select](./07-components.md#select) sort control with `bg-surface` options (L1541).
4. [Flight result card](./07-components.md#flight-result-card-best--cheapest--fastest) ×3 — left accent bar `absolute top-0 left-0 w-1 h-full`: Best `bg-primary` (L1554), Cheapest `bg-tertiary` (L1596), Fastest `bg-primary-container` (L1635); times `font-label-mono`, codes `text-[12px] uppercase tracking-tighter`, [Price display](./07-components.md#price-display), [Badge](./07-components.md#badge) (Best `bg-primary/20 text-primary`, L1563), [Primary button (small)](./07-components.md#primary-button-small) "Book".
5. [Secondary / outline button](./07-components.md#secondary--outline-button) (pill) "Load more flights" (L1673).
6. [BottomNav (mobile)](./07-components.md#bottomnav-mobile) (L1680).

### Responsive
- Each result card is `flex-col md:flex-row` — stacked airline/times/price on mobile, three-column with a `md:border-l` price rail on desktop (L1555/L1585).
- Filter bar is horizontally scrollable (`overflow-x-auto … custom-scrollbar`) on mobile; the `1 Adult` summary chip is `hidden sm:flex` (L1517, L1533).
- The sticky bar's `top-20` must equal the header offset; it draws its own `bg-[#131317]/80 backdrop-blur-sm` veil so cards scroll cleanly beneath. [DERIVED] Prefer a `bg-surface-dim/80` token over the raw hex.

---

## 6 · Booking — `(L1719–~2050)`

Single-passenger booking: a progress stepper, flight summary, underline-input form, and a persistent bottom action sheet showing the price breakdown.

### Layout
- TopAppBar with a `close` action (not a logo-link) + "Roundtrip" indicator (L1860–1869).
- `main` is the scroller: `flex-1 mt-16 pb-24 overflow-y-auto custom-scrollbar` (L1871).
- Flight summary glass card with a segment "map" strip + terminal/duration rows (L1873–1915).
- Booking form `space-y-6` (L1917): progress stepper, then Passenger Details + Contact Information glass panel of underline inputs.
- **Fixed bottom action sheet** `glass-panel rounded-t-3xl` price breakdown + CTA (L1980–2002).
- Atmospheric blur blobs `fixed inset-0 -z-10` (L2004–2006).

```
[✕] Soar                                   Roundtrip ⇄   ← header (close, not logo)
┌ Flight summary (glass): JFK→LAX  DL123·737      $297 ┐
│   [ JFK 08:00 ── ✈ ── LAX 11:30 ]  (segment strip)  │
│   Terminal T4→T5 · Duration 6h30m                    │
└──────────────────────────────────────────────────────┘
●──── Details ─ ○ Seats ─ ○ Bags ─ ○ Payment   ← progress stepper
┌ glass-panel ────────────────────────────────────────┐
│ Passenger Details                                    │
│ Full Name ______________________  (underline input)  │
│ [ DOB ____ ] [ Gender ▾ ]                            │
│ Contact Information · Email ____ · Phone ____         │
└──────────────────────────────────────────────────────┘
════════ fixed bottom sheet (rounded-t-3xl) ═══════════
  ▬ grabber
  Base Fare $240.00 · Taxes $57.00 · Total $297.00
  [           Continue to Seats           ]
```

### Components (in order)
1. [TopAppBar (mobile h-16)](./07-components.md#topappbar-mobile-h-16) variant: `close` [Icon button](./07-components.md#icon-button) replaces the logo-link (L1862).
2. Flight summary [Glass card / panel](./07-components.md#glass-card--panel) with [Price display](./07-components.md#price-display) (L1874–1915).
3. [Progress stepper](./07-components.md#progress-stepper) — 4 steps, active bar `bg-primary` + `text-primary`, inactive `bg-surface-variant` (L1918–1936).
4. [Underline input (booking)](./07-components.md#underline-input-booking) ×4 (`border-b border-border focus:border-primary`, labels `text-label-mono … font-body-sm`) + a [Select](./07-components.md#select) (Gender, options `bg-surface-dim`) inside a `glass-panel` (L1937–1976).
5. [Bottom action sheet](./07-components.md#bottom-action-sheet) — `glass-panel rounded-t-3xl p-6 safe-bottom`, grabber `w-12 h-1 bg-surface-variant`, breakdown rows with `font-price-display`, then [Large CTA button](./07-components.md#large-cta-button) "Continue to Seats" (`bg-primary text-on-primary py-4 rounded-xl font-headline-md`, L1980–2000).
6. Atmospheric blobs (`bg-primary/5 blur-[120px]`, `bg-tertiary/5 blur-[100px]`, L2004–2006) — see [05-effects-motion](./05-effects-motion.md).

### Responsive
- This is a mobile-first single-column flow; the only inner grid is DOB/Gender (`grid grid-cols-2 gap-4`, L1945).
- No BottomNav — the **fixed action sheet** owns the bottom region instead, and `<main>` (not `<body>`) is the scroll container (L1871), so the sheet stays pinned while the form scrolls. The CTA's loading state swaps to a spinning `progress_activity` glyph (L2022).
- [DERIVED] On wider viewports, center the form at a comfortable measure (`max-w` within the container) rather than letting underline fields stretch full `container-max`.

---

## 7 · Travel Footprint tracker — `(L2052–2316)`

A stats/achievements dashboard: a world-map panel, a 3-up stat row, achievements, and a recent-flights log. AI brand mark (`auto_awesome`) sits in the header.

### Layout
- TopAppBar `backdrop-blur-xl` with `auto_awesome` brand button, centered "SOAR", avatar (L2168–2176).
- `main` `flex flex-col gap-6 md:gap-8`, `pt-20` (L2178).
- Title block (L2180–2183).
- Map `section` `w-full h-64 md:h-96 rounded-xl glass-panel` with gradient fade + live-tracking pill (L2184–2194).
- Stats `grid grid-cols-3 gap-4 md:gap-6` of stat cards (L2196–2212).
- `grid md:grid-cols-12 gap-6`: Achievements `md:col-span-4` + Recently Visited `md:col-span-8` (L2214–2294).
- BottomNav (h-20, mobile).

```
[✦ auto_awesome]        SOAR          [avatar]   ← header (blur-xl)
Travel Footprint · subtitle
┌──────────────── glass map panel (h-64/h-96) ────────────────┐
│        world map · arcs        [ Live Tracking ]            │
└──────────────────────────────────────────────────────────────┘
[ 🌐 14 Countries ] [ 🏙 28 Cities ] [ ✈ 156k Miles ]  ← grid-cols-3 stat cards
┌ md:col-span-4 ─────────┐ ┌ md:col-span-8 ───────────────────┐
│ Achievements           │ │ Recently Visited      View All   │
│  ⬡ Global Nomad        │ │  ↓ Tokyo, Japan · Oct12–20  JAL  │
│  ⬡ Transatlantic Pro   │ │  ↓ London, UK   · Sep05–10  BA   │
└────────────────────────┘ │  ↓ Singapore    · Aug15–22  SIA  │
                           └───────────────────────────────────┘
```

### Components (in order)
1. [TopAppBar (mobile h-16)](./07-components.md#topappbar-mobile-h-16) `backdrop-blur-xl` variant; brand button uses the AI [glyph `auto_awesome`](./06-iconography.md) (L2168–2171) — see [09-ai-assistant](./09-ai-assistant.md).
2. Map [Glass card / panel](./07-components.md#glass-card--panel) `h-64 md:h-96` with gradient overlay + a status [Badge](./07-components.md#badge)-style "Live Tracking" pill (`bg-primary/10 border-primary/20`, L2191).
3. [Stat card](./07-components.md#stat-card) ×3 — `glass-panel … flex-col items-center text-center`, big number `font-price-display text-primary`, label `font-label-mono … uppercase` (L2197–2210).
4. Achievement rows: [Glass card / panel](./07-components.md#glass-card--panel) with `glass-panel-hover`, circular icon tile (tertiary/primary container tints), title+subtitle (L2218–2235) — see hover spec in [05-effects-motion](./05-effects-motion.md).
5. Recent-flights log rows: `glass-panel glass-panel-hover` list items with `flight_land` tile, destination + dates, right-aligned airline/airport `font-label-mono` (L2245–2291); section heading has a `text-primary` "View All" link button (L2241).
6. [BottomNav (mobile)](./07-components.md#bottomnav-mobile) `h-20 backdrop-blur-xl` (L2297).

### Responsive
- Stats stay `grid-cols-3` at all sizes (compact on mobile via `p-4 md:p-6`, `gap-4 md:gap-6`, L2196).
- Achievements/Recent split is single-column on mobile → `md:grid-cols-12` (4/8) on desktop (L2214).
- Map panel grows `h-64 → md:h-96` (L2185); title swaps `text-headline-lg-mobile md:text-headline-lg` (L2181).

---

## 8 · October Deals — `(L2318–2667)`

Deal discovery: pill filters, a segmented sort control with an expected-price-range badge, a responsive deal-card grid (including a shimmer skeleton), and a floating Map FAB.

### Layout
- Desktop header (with inline nav + avatar, ends L2475) **+** a `md:hidden` mobile fallback header with `auto_awesome` brand (L2477–2485).
- `main` offset `mt-20 md:mt-8` (L2486).
- Filter/sort `section`: title + pill filters row (L2488–2509), then a sort bar `bg-surface border border-border rounded-xl p-4` with a segmented control + price-range badge (L2510–2529).
- Deal grid `grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6` of deal cards + one shimmer skeleton (L2531–2641).
- Map **FAB** (L2643); BottomNav (h-20, mobile).

```
October Deals · subtitle          ( 📅 When:Oct )( ✈ From:JFK )( ⏱ Max 12h )
┌ sort bar ───────────────────────────────────────────────────────────────┐
│ [ Cheapest | Best | Fastest ]        Expected Price Range  [ $180–$347 ]  │
└───────────────────────────────────────────────────────────────────────────┘
┌ deal card ──────┐ ┌ deal card ──────┐ ┌ deal card ──────┐  ← lg:grid-cols-3
│ img + Deal Alert│ │ img + Great Price│ │ img            │
│ Reykjavik       │ │ Bogota          │ │ Lisbon          │
│ $450̶  $298 [View]│ │ $380̶  $185 [View]│ │ $520̶  $347 [View]│
└─────────────────┘ └─────────────────┘ └─────────────────┘
┌ shimmer skeleton card ┐                          ╭ 🗺 Show Map ╮ ← FAB
└────────────────────────┘                          ╰────────────╯
```

### Components (in order)
1. Desktop [TopAppBar (desktop h-20)](./07-components.md#topappbar-desktop-h-20) (ends L2475) + mobile [TopAppBar (mobile h-16)](./07-components.md#topappbar-mobile-h-16) `backdrop-blur-xl` with `auto_awesome` brand (L2477).
2. [Quick-filter chip / pill](./07-components.md#quick-filter-chip--pill) row — active `border-primary bg-primary/10 text-primary` (L2496), inactive `border-border bg-surface text-text-secondary` (L2500).
3. [Segmented control / tab group](./07-components.md#segmented-control--tab-group) Cheapest/Best/Fastest (`bg-surface-container-high rounded-lg p-1`, active `bg-surface-variant text-text-primary shadow-sm`, L2512) + an expected-price-range [Badge](./07-components.md#badge) (`bg-surface-container-low … font-price-display text-tertiary`, L2525).
4. [Deal card](./07-components.md#deal-card-image-header-strikethrough-price) ×3 — `bg-surface border border-border … hover:-translate-y-0.5`, image header with a status [Badge](./07-components.md#badge) ("Deal Alert" `bg-tertiary/20`, "Great Price" `bg-primary/20`), strikethrough old price + [Price display](./07-components.md#price-display) `text-2xl`, "View Deal" button (L2534–2624).
5. [Skeleton loading (shimmer)](./07-components.md#skeleton-loading-shimmer) deal card — `.shimmer` bars at `opacity-60` (L2626–2641); see [05-effects-motion](./05-effects-motion.md).
6. [FAB](./07-components.md#fab) "Show Map" — `fixed bottom-24 md:bottom-8 right-4 md:right-8 … shadow-[0_8px_32px_rgba(0,0,0,0.6)] z-40` (L2643).
7. [BottomNav (mobile)](./07-components.md#bottomnav-mobile) `h-20 backdrop-blur-xl` (L2649).

### Responsive
- Deal grid: `grid-cols-1` → `md:grid-cols-2` → `lg:grid-cols-3` (L2532); cards are `flex flex-col h-full` so footers align across uneven content.
- Sort bar is `flex-col md:flex-row`; the segmented control is `w-full md:w-auto` with `md:w-32` segments (L2511–2513).
- FAB hops above the mobile nav (`bottom-24`) and down to `md:bottom-8` where the nav disappears (L2643).

---

## Composition rules [DERIVED]

Token-consistent guidance for assembling any new screen from the patterns above. None of this is verbatim in the mockups; it generalizes the recurring structure.

### Spacing rhythm
- **Vertical stacks** use `space-y-6` for cards within a column (My Trips L165, Friends left column L501) and `space-y-4` for tighter sub-lists (Friends trips L522, Results L1551, Booking form L1917). Page-level section gaps step up to `space-y-8`/`gap-6 md:gap-8` (Settings L826, Friends L485, Tracker L2178).
- **Grids** use `gap-6` (Landing bento, Deals grid, Tracker) and `gap-8` for the wider Friends/Settings splits.
- Honor the container everywhere: `max-w-container-max mx-auto px-margin-mobile md:px-gutter`. See [04-layout-spacing](./04-layout-spacing.md).

### Glass vs. solid surfaces
- **Glass** (`glass-panel` / `glass-card`, [07 → Glass card / panel](./07-components.md#glass-card--panel)) for *chrome and floating/contextual surfaces*: top app bars, bottom nav, sidebar, search card, results summary/sticky bar, action sheet, map panel, stat/achievement cards, FAB. It signals "floating over the canvas."
- **Solid** (`bg-surface border border-border`, [07 → Card (solid surface)](./07-components.md#card-solid-surface)) for *content cards rooted in the page*: trip cards, settings list groups, deal cards, profile header.
- [05-effects-motion](./05-effects-motion.md) owns the exact CSS and the `glass-panel` vs `glass-card` (translucent vs solid `#141418`) distinction; never re-define them per screen.

### Sticky elements
- Sticky offset must equal the header height: Results filter bar `sticky top-20` (L1528) under an `h-16`+`pt-20` shell; Friends network panel `sticky top-28` (L579) under the `h-20` desktop bar.
- A sticky bar overlapping scrolling content needs its own translucent veil + blur (Results `…/80 backdrop-blur-sm`, L1528) so cards read cleanly beneath it.
- The fixed bottom regions — `BottomNav` (`z-50`), Booking action sheet (`z-50`), FAB (`z-40`) — follow the z-index ladder in [04-layout-spacing](./04-layout-spacing.md); reserve bottom padding (`pb-24 md:pb-0`, `safe-bottom`) so content never hides under them.

### Empty / loading variants
Each screen has an implied empty and loading state; build them from existing components and the copy templates in [10-voice-tone](./10-voice-tone.md).

| Screen | Loading | Empty |
| --- | --- | --- |
| My Trips | Trip-card-shaped [skeletons](./07-components.md#skeleton-loading-shimmer) in the `space-y-6` stack | Per-tab: no upcoming trips / no past trips — centered prompt + a search CTA |
| Friends & Groups | Skeleton trip cards + skeleton friend rows | No groups yet (join-code prompt) / empty network (invite prompt) |
| Settings | (rarely loads) — show last-known values | n/a |
| Landing / Search | Search card flagged [AI working (`ai-shimmer`)](./07-components.md#ai-working-ai-shimmer) while the agent works (L1181) | n/a (always actionable) |
| Flight Results | [`ai-shimmer`](./07-components.md#ai-working-ai-shimmer) summary + [skeleton](./07-components.md#skeleton-loading-shimmer) result cards; "Load more" → inline spinner | No flights match — relax-filters prompt |
| Booking | CTA → spinning `progress_activity` glyph (L2022) | n/a (single flow) |
| Tracker | Skeleton map + skeleton stat/log rows | No flights logged — first-trip prompt |
| October Deals | [Shimmer skeleton](./07-components.md#skeleton-loading-shimmer) deal card in the grid (L2626) | No deals for filters — broaden-filters prompt |

- **AI working vs skeleton** [DERIVED]: use `ai-shimmer` (the moving gradient overlay) when *the AI agent is actively computing a result* (search/results), and `shimmer`/`shimmer-effect` skeletons when *static content is merely fetching* (lists, cards). Do not mix them. See [05-effects-motion](./05-effects-motion.md) and [09-ai-assistant](./09-ai-assistant.md).
- **Error states** [DERIVED]: reuse the error tokens (`text-error`, `border-error-container`, `bg-error-container/20`) seen on the Settings destructive button (L933); keep copy aligned with [10-voice-tone](./10-voice-tone.md).

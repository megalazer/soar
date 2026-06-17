/**
 * Soar — "Aero-Precision" Design System
 * ------------------------------------------------------------------
 * Canonical Tailwind theme, extracted VERBATIM from the source mockups
 * (../styleguide.md). This token set is IDENTICAL across all 8 mockups —
 * it is the single source of truth for color, type, spacing and radius.
 *
 * App is dark-first; darkMode is class-based ("dark" on <html>).
 *
 * NOTES FOR AGENTS
 *  - The page <body> background is #0a0a0e — one step DARKER than the
 *    `background` token (#131317). Set it globally in CSS:
 *        body { background-color: #0a0a0e; color: #ffffff; }
 *  - Required Google Font <link>s live in 03-typography.md.
 *  - Custom CSS (.glass-panel, .ai-shimmer, keyframes, etc.) lives in
 *    05-effects-motion.md — it is NOT part of this config.
 *  - CONSUME these tokens via classes (bg-surface, text-primary, …).
 *    NEVER hardcode hex values in markup.
 *
 *  The CDN mockups inline this as `tailwind.config = { … }`. For a real
 *  build pipeline use the module export below.
 */
module.exports = {
  darkMode: "class",
  content: [
    // adjust to your app's template globs
    "./index.html",
    "./src/**/*.{html,js,ts,jsx,tsx,vue,svelte}",
  ],
  theme: {
    extend: {
      colors: {
        // ── Primary (brand blue / AI accent) ──────────────────────
        "primary": "#adc6ff",
        "on-primary": "#002e6a",
        "primary-container": "#4d8eff",
        "on-primary-container": "#00285d",
        "primary-fixed": "#d8e2ff",
        "primary-fixed-dim": "#adc6ff",
        "on-primary-fixed": "#001a42",
        "on-primary-fixed-variant": "#004395",
        "inverse-primary": "#005ac2",
        // ── Secondary (neutral grey) ──────────────────────────────
        "secondary": "#c8c5cb",
        "on-secondary": "#303034",
        "secondary-container": "#47464b",
        "on-secondary-container": "#b6b4ba",
        "secondary-fixed": "#e4e1e7",
        "secondary-fixed-dim": "#c8c5cb",
        "on-secondary-fixed": "#1b1b1f",
        "on-secondary-fixed-variant": "#47464b",
        // ── Tertiary (success / deal green) ───────────────────────
        "tertiary": "#4ae176",
        "on-tertiary": "#003915",
        "tertiary-container": "#00a74b",
        "on-tertiary-container": "#003111",
        "tertiary-fixed": "#6bff8f",
        "tertiary-fixed-dim": "#4ae176",
        "on-tertiary-fixed": "#002109",
        "on-tertiary-fixed-variant": "#005321",
        // ── Error ─────────────────────────────────────────────────
        "error": "#ffb4ab",
        "on-error": "#690005",
        "error-container": "#93000a",
        "on-error-container": "#ffdad6",
        // ── Background & Surfaces ─────────────────────────────────
        "background": "#131317",
        "on-background": "#e4e1e7",
        "surface": "#141418",
        "surface-dim": "#131317",
        "surface-bright": "#39393d",
        "surface-container-lowest": "#0e0e12",
        "surface-container-low": "#1b1b1f",
        "surface-container": "#1f1f24",
        "surface-container-high": "#2a292e",
        "surface-container-highest": "#353439",
        "on-surface": "#e4e1e7",
        "on-surface-variant": "#c2c6d6",
        "surface-variant": "#353439",
        "surface-tint": "#adc6ff",
        "surface-hover": "#1a1a20",
        "inverse-surface": "#e4e1e7",
        "inverse-on-surface": "#303034",
        // ── Outline & glass primitives ────────────────────────────
        "outline": "#8c909f",
        "outline-variant": "#424754",
        "border": "rgba(255, 255, 255, 0.08)",
        "glass-bg": "rgba(20, 20, 24, 0.7)",
        // ── Text (convenience aliases) ────────────────────────────
        "text-primary": "#ffffff",
        "text-secondary": "rgba(255, 255, 255, 0.60)",
      },
      borderRadius: {
        "DEFAULT": "0.25rem", // 4px
        "lg": "0.5rem",       // 8px
        "xl": "0.75rem",      // 12px
        "full": "9999px",
      },
      spacing: {
        "stack-unit": "4px",
        "margin-mobile": "16px",
        "gutter": "24px",
        "container-max": "1200px",
      },
      fontFamily: {
        "display-lg": ["Geist"],
        "headline-lg": ["Geist"],
        "headline-lg-mobile": ["Geist"],
        "headline-md": ["Geist"],
        "body-lg": ["Inter"],
        "body-md": ["Inter"],
        "body-sm": ["Inter"],
        "label-mono": ["JetBrains Mono"],
        "price-display": ["JetBrains Mono"],
      },
      fontSize: {
        "display-lg": ["48px", { lineHeight: "56px", letterSpacing: "-0.04em", fontWeight: "700" }],
        "headline-lg": ["32px", { lineHeight: "40px", letterSpacing: "-0.02em", fontWeight: "600" }],
        "headline-lg-mobile": ["24px", { lineHeight: "32px", letterSpacing: "-0.02em", fontWeight: "600" }],
        "headline-md": ["24px", { lineHeight: "32px", fontWeight: "600" }],
        "body-lg": ["18px", { lineHeight: "28px", fontWeight: "400" }],
        "body-md": ["16px", { lineHeight: "24px", fontWeight: "400" }],
        "body-sm": ["14px", { lineHeight: "20px", fontWeight: "400" }],
        "label-mono": ["14px", { lineHeight: "20px", letterSpacing: "0.02em", fontWeight: "500" }],
        "price-display": ["20px", { lineHeight: "24px", fontWeight: "600" }],
      },
    },
  },
  plugins: [
    // mockups load Tailwind CDN with: ?plugins=forms,container-queries
    require("@tailwindcss/forms"),
    require("@tailwindcss/container-queries"),
  ],
};

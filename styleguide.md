Style guide: <!DOCTYPE html>

<html class="dark" lang="en"><head>
<meta charset="utf-8"/>
<meta content="width=device-width, initial-scale=1.0" name="viewport"/>
<title>Soar - My Trips</title>
<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Geist:wght@400;600;700&amp;family=Inter:wght@400;500;600&amp;family=JetBrains+Mono:wght@400;500;600&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<script id="tailwind-config">
        tailwind.config = {
            darkMode: "class",
            theme: {
                extend: {
                    "colors": {
                        "on-surface-variant": "#c2c6d6",
                        "on-tertiary-fixed-variant": "#005321",
                        "inverse-on-surface": "#303034",
                        "primary-fixed": "#d8e2ff",
                        "on-primary": "#002e6a",
                        "error-container": "#93000a",
                        "secondary-container": "#47464b",
                        "on-error": "#690005",
                        "tertiary-fixed-dim": "#4ae176",
                        "inverse-surface": "#e4e1e7",
                        "on-error-container": "#ffdad6",
                        "text-primary": "#ffffff",
                        "on-tertiary-fixed": "#002109",
                        "on-tertiary": "#003915",
                        "surface-tint": "#adc6ff",
                        "surface-hover": "#1a1a20",
                        "on-secondary": "#303034",
                        "on-primary-fixed": "#001a42",
                        "surface": "#141418",
                        "on-primary-fixed-variant": "#004395",
                        "surface-container-lowest": "#0e0e12",
                        "surface-container-highest": "#353439",
                        "secondary-fixed-dim": "#c8c5cb",
                        "primary-fixed-dim": "#adc6ff",
                        "on-surface": "#e4e1e7",
                        "primary-container": "#4d8eff",
                        "surface-container": "#1f1f24",
                        "on-primary-container": "#00285d",
                        "surface-container-high": "#2a292e",
                        "surface-container-low": "#1b1b1f",
                        "primary": "#adc6ff",
                        "outline": "#8c909f",
                        "tertiary-container": "#00a74b",
                        "border": "rgba(255, 255, 255, 0.08)",
                        "secondary": "#c8c5cb",
                        "surface-bright": "#39393d",
                        "surface-dim": "#131317",
                        "on-secondary-fixed": "#1b1b1f",
                        "surface-variant": "#353439",
                        "on-background": "#e4e1e7",
                        "inverse-primary": "#005ac2",
                        "tertiary-fixed": "#6bff8f",
                        "glass-bg": "rgba(20, 20, 24, 0.7)",
                        "outline-variant": "#424754",
                        "on-tertiary-container": "#003111",
                        "on-secondary-container": "#b6b4ba",
                        "secondary-fixed": "#e4e1e7",
                        "text-secondary": "rgba(255, 255, 255, 0.60)",
                        "background": "#131317",
                        "error": "#ffb4ab",
                        "on-secondary-fixed-variant": "#47464b",
                        "tertiary": "#4ae176"
                    },
                    "borderRadius": {
                        "DEFAULT": "0.25rem",
                        "lg": "0.5rem",
                        "xl": "0.75rem",
                        "full": "9999px"
                    },
                    "spacing": {
                        "stack-unit": "4px",
                        "margin-mobile": "16px",
                        "gutter": "24px",
                        "container-max": "1200px"
                    },
                    "fontFamily": {
                        "body-md": ["Inter"],
                        "price-display": ["JetBrains Mono"],
                        "headline-md": ["Geist"],
                        "label-mono": ["JetBrains Mono"],
                        "headline-lg-mobile": ["Geist"],
                        "display-lg": ["Geist"],
                        "headline-lg": ["Geist"],
                        "body-sm": ["Inter"],
                        "body-lg": ["Inter"]
                    },
                    "fontSize": {
                        "body-md": ["16px", { "lineHeight": "24px", "fontWeight": "400" }],
                        "price-display": ["20px", { "lineHeight": "24px", "fontWeight": "600" }],
                        "headline-md": ["24px", { "lineHeight": "32px", "fontWeight": "600" }],
                        "label-mono": ["14px", { "lineHeight": "20px", "letterSpacing": "0.02em", "fontWeight": "500" }],
                        "headline-lg-mobile": ["24px", { "lineHeight": "32px", "letterSpacing": "-0.02em", "fontWeight": "600" }],
                        "display-lg": ["48px", { "lineHeight": "56px", "letterSpacing": "-0.04em", "fontWeight": "700" }],
                        "headline-lg": ["32px", { "lineHeight": "40px", "letterSpacing": "-0.02em", "fontWeight": "600" }],
                        "body-sm": ["14px", { "lineHeight": "20px", "fontWeight": "400" }],
                        "body-lg": ["18px", { "lineHeight": "28px", "fontWeight": "400" }]
                    }
                }
            }
        }
    </script>
<style>
        body {
            background-color: #0a0a0e;
            color: #ffffff;
        }
        .pb-safe {
            padding-bottom: env(safe-area-inset-bottom);
        }
    </style>
<style>
    body {
      min-height: max(884px, 100dvh);
    }
  </style>
  </head>
<body class="bg-background text-text-primary min-h-screen flex flex-col font-body-md antialiased pt-16 pb-24 md:pb-0">
<!-- TopAppBar -->
<header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm flex items-center justify-between px-margin-mobile h-16 w-full">
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary text-2xl" data-icon="flight_takeoff">flight_takeoff</span>
<span class="font-headline-lg-mobile text-headline-lg-mobile text-primary tracking-tighter">Soar</span>
</div>
<!-- Desktop Nav items -->
<nav class="hidden md:flex items-center gap-6 font-label-mono text-label-mono">
<a class="text-on-surface-variant hover:bg-surface-hover transition-colors duration-200 active:scale-95 transition-transform flex items-center gap-2 px-3 py-2 rounded-lg" href="#">
<span class="material-symbols-outlined" data-icon="search">search</span> Search
            </a>
<a class="text-primary border-b-2 border-primary active:scale-95 transition-transform flex items-center gap-2 px-3 py-2" href="#">
<span class="material-symbols-outlined" data-icon="luggage" style="font-variation-settings: 'FILL' 1;">luggage</span> Trips
            </a>
<a class="text-on-surface-variant hover:bg-surface-hover transition-colors duration-200 active:scale-95 transition-transform flex items-center gap-2 px-3 py-2 rounded-lg" href="#">
<span class="material-symbols-outlined" data-icon="group">group</span> Friends
            </a>
<a class="text-on-surface-variant hover:bg-surface-hover transition-colors duration-200 active:scale-95 transition-transform flex items-center gap-2 px-3 py-2 rounded-lg" href="#">
<span class="material-symbols-outlined" data-icon="settings">settings</span> Settings
            </a>
</nav>
<div class="md:hidden flex items-center">
<button class="text-on-surface-variant hover:bg-surface-hover p-2 rounded-full transition-colors duration-200">
<span class="material-symbols-outlined">notifications</span>
</button>
</div>
</header>
<!-- Main Canvas -->
<main class="flex-grow w-full max-w-container-max mx-auto px-margin-mobile md:px-gutter pt-8">
<!-- Header & Tabs -->
<div class="mb-8 flex flex-col md:flex-row md:items-end justify-between gap-4">
<div>
<h1 class="font-headline-lg text-headline-lg-mobile md:text-headline-lg mb-2">My Trips</h1>
<p class="font-body-md text-body-md text-text-secondary">Manage your upcoming flights and review past journeys.</p>
</div>
<div class="flex bg-surface-container rounded-lg p-1 border border-border w-full md:w-auto self-start">
<button class="flex-1 md:flex-none px-6 py-2 rounded-md bg-surface-bright text-text-primary shadow-sm font-label-mono text-label-mono transition-colors active:scale-95">Upcoming</button>
<button class="flex-1 md:flex-none px-6 py-2 rounded-md text-text-secondary hover:text-text-primary transition-colors font-label-mono text-label-mono active:scale-95">Past</button>
</div>
</div>
<!-- Trip Cards Container -->
<div class="space-y-6">
<!-- Upcoming Trip Card -->
<div class="bg-surface border border-border rounded-xl overflow-hidden relative group hover:bg-surface-hover transition-all duration-200 hover:-translate-y-[2px] shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
<!-- Status Banner -->
<div class="bg-tertiary-container/10 border-b border-tertiary-container/20 px-4 py-2 flex justify-between items-center">
<div class="flex items-center gap-2 text-tertiary">
<span class="material-symbols-outlined text-sm" data-icon="check_circle">check_circle</span>
<span class="font-label-mono text-label-mono uppercase">Confirmed</span>
</div>
<div class="font-label-mono text-label-mono text-primary flex items-center gap-2">
<span class="material-symbols-outlined text-sm">schedule</span>
                        3 days to departure
                    </div>
</div>
<div class="p-6">
<!-- Airline & Date -->
<div class="flex justify-between items-start mb-6">
<div class="flex items-center gap-3">
<div class="w-10 h-10 rounded-full bg-surface-container flex items-center justify-center border border-border">
<span class="material-symbols-outlined text-on-surface-variant">airlines</span>
</div>
<div>
<h3 class="font-headline-md text-headline-md">Delta Air Lines</h3>
<p class="font-label-mono text-label-mono text-text-secondary">DL123 • June 23, 2024</p>
</div>
</div>
<button class="text-primary hover:bg-primary/10 p-2 rounded-lg transition-colors border border-transparent hover:border-primary/20">
<span class="material-symbols-outlined">more_horiz</span>
</button>
</div>
<!-- Flight Path -->
<div class="flex items-center justify-between py-4 relative">
<div class="text-left w-1/3 z-10">
<div class="font-display-lg text-display-lg text-text-primary">JFK</div>
<div class="font-body-sm text-body-sm text-text-secondary">New York</div>
<div class="font-price-display text-price-display mt-1">08:00</div>
</div>
<div class="flex-grow flex flex-col items-center justify-center relative z-10 px-4">
<div class="text-text-secondary font-label-mono text-label-mono text-xs mb-1">Direct • 6h 15m</div>
<div class="w-full flex items-center">
<div class="h-px bg-border flex-grow"></div>
<span class="material-symbols-outlined text-primary mx-2 text-xl" style="transform: rotate(90deg);">flight</span>
<div class="h-px bg-border flex-grow"></div>
</div>
</div>
<div class="text-right w-1/3 z-10">
<div class="font-display-lg text-display-lg text-text-primary">LAX</div>
<div class="font-body-sm text-body-sm text-text-secondary">Los Angeles</div>
<div class="font-price-display text-price-display mt-1">11:15</div>
</div>
</div>
<!-- Actions -->
<div class="mt-6 pt-6 border-t border-border flex justify-end gap-3">
<button class="px-4 py-2 rounded-lg border border-border text-text-secondary hover:bg-surface-hover hover:text-text-primary transition-all duration-200 font-label-mono text-label-mono active:scale-95">Manage</button>
<button class="px-4 py-2 rounded-lg bg-primary text-on-primary hover:brightness-110 transition-all duration-200 font-label-mono text-label-mono font-bold active:scale-95">Boarding Pass</button>
</div>
</div>
</div>
<!-- Past Trip Card -->
<div class="bg-surface border border-border rounded-xl overflow-hidden relative group opacity-75 hover:opacity-100 transition-all duration-200">
<div class="bg-surface-container/50 border-b border-border px-4 py-2 flex justify-between items-center">
<div class="flex items-center gap-2 text-text-secondary">
<span class="material-symbols-outlined text-sm" data-icon="history">history</span>
<span class="font-label-mono text-label-mono uppercase">Completed</span>
</div>
</div>
<div class="p-6">
<div class="flex justify-between items-start mb-6">
<div class="flex items-center gap-3">
<div class="w-10 h-10 rounded-full bg-surface-container flex items-center justify-center border border-border grayscale opacity-50">
<span class="material-symbols-outlined text-on-surface-variant">airlines</span>
</div>
<div>
<h3 class="font-body-lg text-body-lg text-text-secondary">British Airways</h3>
<p class="font-label-mono text-label-mono text-text-secondary/60">BA172 • May 15, 2024</p>
</div>
</div>
</div>
<div class="flex items-center justify-between py-2 relative opacity-60">
<div class="text-left w-1/3">
<div class="font-headline-lg text-headline-lg text-text-secondary">LHR</div>
<div class="font-body-sm text-body-sm text-text-secondary/60">London</div>
</div>
<div class="flex-grow flex flex-col items-center justify-center relative px-4">
<div class="w-full flex items-center">
<div class="h-px bg-border/50 flex-grow"></div>
<span class="material-symbols-outlined text-border mx-2 text-sm" style="transform: rotate(90deg);">flight</span>
<div class="h-px bg-border/50 flex-grow"></div>
</div>
</div>
<div class="text-right w-1/3">
<div class="font-headline-lg text-headline-lg text-text-secondary">JFK</div>
<div class="font-body-sm text-body-sm text-text-secondary/60">New York</div>
</div>
</div>
</div>
</div>
</div>
</main>
<!-- BottomNavBar -->
<nav class="md:hidden fixed bottom-0 w-full z-50 backdrop-blur-md bg-glass-bg border-t border-border shadow-lg flex justify-around items-center px-4 py-2 w-full pb-safe">
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 w-16" href="#">
<span class="material-symbols-outlined mb-1" data-icon="search">search</span>
<span class="font-label-mono text-[10px]">Search</span>
</a>
<a class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-3 py-1 hover:text-primary transition-all active:scale-90 w-16" href="#">
<span class="material-symbols-outlined mb-1" data-icon="luggage" style="font-variation-settings: 'FILL' 1;">luggage</span>
<span class="font-label-mono text-[10px]">Trips</span>
</a>
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 w-16" href="#">
<span class="material-symbols-outlined mb-1" data-icon="group">group</span>
<span class="font-label-mono text-[10px]">Friends</span>
</a>
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 w-16" href="#">
<span class="material-symbols-outlined mb-1" data-icon="settings">settings</span>
<span class="font-label-mono text-[10px]">Settings</span>
</a>
</nav>
</body></html>

______________________________
<!DOCTYPE html>

<html class="dark" lang="en"><head>
<meta charset="utf-8"/>
<meta content="width=device-width, initial-scale=1.0" name="viewport"/>
<title>Soar - Friends &amp; Groups</title>
<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&amp;family=JetBrains+Mono:wght@500;600&amp;family=Geist:wght@600;700&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<script id="tailwind-config">
      tailwind.config = {
        darkMode: "class",
        theme: {
          extend: {
            "colors": {
                    "on-surface-variant": "#c2c6d6",
                    "on-tertiary-fixed-variant": "#005321",
                    "inverse-on-surface": "#303034",
                    "primary-fixed": "#d8e2ff",
                    "on-primary": "#002e6a",
                    "error-container": "#93000a",
                    "secondary-container": "#47464b",
                    "on-error": "#690005",
                    "tertiary-fixed-dim": "#4ae176",
                    "inverse-surface": "#e4e1e7",
                    "on-error-container": "#ffdad6",
                    "text-primary": "#ffffff",
                    "on-tertiary-fixed": "#002109",
                    "on-tertiary": "#003915",
                    "surface-tint": "#adc6ff",
                    "surface-hover": "#1a1a20",
                    "on-secondary": "#303034",
                    "on-primary-fixed": "#001a42",
                    "surface": "#141418",
                    "on-primary-fixed-variant": "#004395",
                    "surface-container-lowest": "#0e0e12",
                    "surface-container-highest": "#353439",
                    "secondary-fixed-dim": "#c8c5cb",
                    "primary-fixed-dim": "#adc6ff",
                    "on-surface": "#e4e1e7",
                    "primary-container": "#4d8eff",
                    "surface-container": "#1f1f24",
                    "on-primary-container": "#00285d",
                    "surface-container-high": "#2a292e",
                    "surface-container-low": "#1b1b1f",
                    "primary": "#adc6ff",
                    "outline": "#8c909f",
                    "tertiary-container": "#00a74b",
                    "border": "rgba(255, 255, 255, 0.08)",
                    "secondary": "#c8c5cb",
                    "surface-bright": "#39393d",
                    "surface-dim": "#131317",
                    "on-secondary-fixed": "#1b1b1f",
                    "surface-variant": "#353439",
                    "on-background": "#e4e1e7",
                    "inverse-primary": "#005ac2",
                    "tertiary-fixed": "#6bff8f",
                    "glass-bg": "rgba(20, 20, 24, 0.7)",
                    "outline-variant": "#424754",
                    "on-tertiary-container": "#003111",
                    "on-secondary-container": "#b6b4ba",
                    "secondary-fixed": "#e4e1e7",
                    "text-secondary": "rgba(255, 255, 255, 0.60)",
                    "background": "#131317",
                    "error": "#ffb4ab",
                    "on-secondary-fixed-variant": "#47464b",
                    "tertiary": "#4ae176"
            },
            "borderRadius": {
                    "DEFAULT": "0.25rem",
                    "lg": "0.5rem",
                    "xl": "0.75rem",
                    "full": "9999px"
            },
            "spacing": {
                    "stack-unit": "4px",
                    "margin-mobile": "16px",
                    "gutter": "24px",
                    "container-max": "1200px"
            },
            "fontFamily": {
                    "body-md": ["Inter"],
                    "price-display": ["JetBrains Mono"],
                    "headline-md": ["Geist"],
                    "label-mono": ["JetBrains Mono"],
                    "headline-lg-mobile": ["Geist"],
                    "display-lg": ["Geist"],
                    "headline-lg": ["Geist"],
                    "body-sm": ["Inter"],
                    "body-lg": ["Inter"]
            },
            "fontSize": {
                    "body-md": ["16px", {"lineHeight": "24px", "fontWeight": "400"}],
                    "price-display": ["20px", {"lineHeight": "24px", "fontWeight": "600"}],
                    "headline-md": ["24px", {"lineHeight": "32px", "fontWeight": "600"}],
                    "label-mono": ["14px", {"lineHeight": "20px", "letterSpacing": "0.02em", "fontWeight": "500"}],
                    "headline-lg-mobile": ["24px", {"lineHeight": "32px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                    "display-lg": ["48px", {"lineHeight": "56px", "letterSpacing": "-0.04em", "fontWeight": "700"}],
                    "headline-lg": ["32px", {"lineHeight": "40px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                    "body-sm": ["14px", {"lineHeight": "20px", "fontWeight": "400"}],
                    "body-lg": ["18px", {"lineHeight": "28px", "fontWeight": "400"}]
            }
          }
        }
      }
    </script>
<style>
        body {
            background-color: #0a0a0e;
            color: #ffffff;
            -webkit-font-smoothing: antialiased;
        }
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
            background: linear-gradient(to right, transparent, rgba(255,255,255,0.05), transparent);
            transform: skewX(-20deg);
            animation: shimmer 2.5s infinite;
        }
        @keyframes shimmer {
            100% { left: 200%; }
        }
        
        /* Ambient Background Glow */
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
        
        .glass-card {
            background-color: #141418;
            border: 1px solid rgba(255, 255, 255, 0.08);
            backdrop-filter: blur(12px);
        }
    </style>
<style>
    body {
      min-height: max(884px, 100dvh);
    }
  </style>
  </head>
<body class="bg-[#0a0a0e] text-text-primary min-h-screen pb-24 font-body-md text-body-md selection:bg-primary-container selection:text-text-primary">
<div class="ambient-glow"></div>
<!-- TopAppBar Mobile -->
<header class="md:hidden flex items-center justify-between px-margin-mobile h-16 w-full fixed top-0 z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm">
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary text-2xl" style="font-variation-settings: 'FILL' 1;">flight_takeoff</span>
<span class="font-headline-lg-mobile text-headline-lg-mobile text-primary tracking-tighter">Soar</span>
</div>
<button class="p-2 rounded-full hover:bg-surface-hover transition-colors duration-200 active:scale-95 text-text-primary">
<span class="material-symbols-outlined">notifications</span>
</button>
</header>
<!-- TopAppBar Desktop -->
<header class="hidden md:flex items-center justify-between px-gutter h-20 w-full fixed top-0 z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm">
<div class="flex items-center gap-8">
<div class="flex items-center gap-3">
<span class="material-symbols-outlined text-primary text-3xl" style="font-variation-settings: 'FILL' 1;">flight_takeoff</span>
<span class="font-headline-lg text-headline-lg text-primary tracking-tighter">Soar</span>
</div>
<nav class="flex items-center gap-6">
<a class="text-on-surface-variant hover:text-primary transition-colors font-body-md text-body-md flex items-center gap-2 px-3 py-2 rounded-lg hover:bg-surface-hover" href="#">
<span class="material-symbols-outlined text-lg">search</span> Search
                </a>
<a class="text-on-surface-variant hover:text-primary transition-colors font-body-md text-body-md flex items-center gap-2 px-3 py-2 rounded-lg hover:bg-surface-hover" href="#">
<span class="material-symbols-outlined text-lg">luggage</span> Trips
                </a>
<a class="text-primary font-body-md text-body-md flex items-center gap-2 px-3 py-2 rounded-lg bg-primary/10" href="#">
<span class="material-symbols-outlined text-lg" style="font-variation-settings: 'FILL' 1;">group</span> Friends
                </a>
<a class="text-on-surface-variant hover:text-primary transition-colors font-body-md text-body-md flex items-center gap-2 px-3 py-2 rounded-lg hover:bg-surface-hover" href="#">
<span class="material-symbols-outlined text-lg">settings</span> Settings
                </a>
</nav>
</div>
<div class="flex items-center gap-4">
<button class="w-10 h-10 rounded-full bg-surface border border-border flex items-center justify-center hover:bg-surface-hover transition-colors">
<span class="material-symbols-outlined text-on-surface-variant">notifications</span>
</button>
<div class="w-10 h-10 rounded-full bg-surface-container overflow-hidden border border-border">
<img alt="User Avatar" class="w-full h-full object-cover" data-alt="Close up portrait of a young professional woman in a modern office environment. High contrast lighting, aero-precision aesthetic, cool color temperature. She looks confident and calm. Shot with a shallow depth of field to isolate the subject against a softly blurred, sophisticated background." src="https://lh3.googleusercontent.com/aida-public/AB6AXuC0XDSOEZCBHHOMJ4e7h4rfDmeKmPG2rPgNzb7Kl1ECzzPKFQpZnv3z3KwF4ulRaEdWpAPikYiCcg2uy_wKn60XG5PtaAnNL-IrSWXkZwR7e7Px8LDEW81kf4fs0Y7keS-4wNoS9Y4BBVAIOKxYjqukE0fTpB3ImtU12DKbuWianZu-tZoAARWnaELERBHnGNg-JoDInd7XcPCgsMo5wk1GeN2SCTpYs3r7xuf-kHHmgCA56D99vr8Wz5FDGmxHMrfDYh8-vhKCnV4"/>
</div>
</div>
</header>
<main class="pt-24 md:pt-32 px-margin-mobile md:px-gutter max-w-container-max mx-auto space-y-8 md:space-y-12">
<!-- Header Section -->
<section class="flex flex-col md:flex-row md:items-end justify-between gap-6">
<div>
<h1 class="font-display-lg text-display-lg text-text-primary mb-2">Bring Friends</h1>
<p class="font-body-lg text-body-lg text-text-secondary">Plan flights together. Sync schedules instantly.</p>
</div>
<div class="flex gap-3">
<button class="flex items-center justify-center gap-2 bg-[#3b82f6] text-[#ffffff] px-6 py-3 rounded-lg font-body-md text-body-md hover:bg-[#2563eb] transition-colors duration-200 active:scale-95 shadow-[0_4px_14px_0_rgba(59,130,246,0.39)]">
<span class="material-symbols-outlined">share</span>
                    Invite Link
                </button>
</div>
</section>
<div class="grid grid-cols-1 lg:grid-cols-12 gap-8">
<!-- Left Column: Active Groups -->
<div class="lg:col-span-8 space-y-6">
<!-- Join Group Input -->
<div class="glass-card rounded-xl p-6 relative overflow-hidden group hover:border-primary/30 transition-colors duration-300">
<div class="absolute inset-0 bg-gradient-to-r from-primary/5 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300"></div>
<label class="block font-label-mono text-label-mono text-text-secondary mb-3 uppercase tracking-wider">Join a Group</label>
<div class="flex gap-3">
<div class="relative flex-1 group/input">
<span class="material-symbols-outlined absolute left-4 top-1/2 -translate-y-1/2 text-on-surface-variant z-10 transition-colors group-focus-within/input:text-primary">tag</span>
<input class="w-full bg-surface-container border-b border-border rounded-lg py-4 pl-12 pr-4 font-body-md text-body-md text-text-primary placeholder:text-on-surface-variant focus:outline-none focus:bg-glass-bg focus:border-primary focus:ring-1 focus:ring-primary transition-all backdrop-blur-md" placeholder="Enter Invite Code" type="text"/>
</div>
<button class="px-6 py-4 rounded-lg bg-surface border border-border text-text-primary font-body-md text-body-md hover:bg-surface-hover transition-colors active:scale-95 whitespace-nowrap">
                            Join
                        </button>
</div>
</div>
<!-- Active Trips Section -->
<div>
<h2 class="font-headline-md text-headline-md text-text-primary mb-6 flex items-center gap-3">
<span class="material-symbols-outlined text-primary">flight</span>
                        Active Group Trips
                    </h2>
<div class="space-y-4">
<!-- Trip Card 1 -->
<div class="glass-card rounded-xl p-6 hover:bg-surface-hover transition-all duration-200 hover:-translate-y-0.5 group cursor-pointer border border-border hover:border-primary/30">
<div class="flex justify-between items-start mb-4">
<div>
<h3 class="font-headline-md text-headline-md text-text-primary mb-1 group-hover:text-primary transition-colors">Tokyo Tech Summit</h3>
<p class="font-body-sm text-body-sm text-text-secondary">SFO → HND • Oct 12 - Oct 20</p>
</div>
<div class="bg-primary/10 border border-primary/20 px-3 py-1 rounded-full flex items-center gap-1.5">
<span class="w-2 h-2 rounded-full bg-tertiary animate-pulse"></span>
<span class="font-label-mono text-label-mono text-primary text-[12px]">Booking Open</span>
</div>
</div>
<div class="flex justify-between items-end mt-6">
<div class="flex -space-x-3">
<img alt="Member" class="w-10 h-10 rounded-full border-2 border-surface object-cover" data-alt="Portrait of a young woman looking directly at the camera, sleek modern aesthetic, cool lighting, aero-precision style context." src="https://lh3.googleusercontent.com/aida-public/AB6AXuBwltrYNA-yM6px6TCZRWIR4G0LGHsdY8ud3jJMfBDBf2_Ec6UmPYIKLdiMqh4-1J4g59EP6v1QNK9muuVY0IldQeGI0WEIb0s5RE49VXXyutNN49IBZYLjHub5Y_nH11DP4P9J6Szoii0NIUC3tGCDjfDZdWiXsgqb8wJACxO8HolJXPMwozN79mVMeKERNavLCzmOhTRmFipBpP5QzjaNVq8aigNR2xkeMBghAkdHvGzjEAZSenyECWLq1vPNCKZQ_01TIHnC4is"/>
<img alt="Member" class="w-10 h-10 rounded-full border-2 border-surface object-cover" data-alt="Portrait of a young man, serious expression, high tech environment lighting, aero-precision dark theme context." src="https://lh3.googleusercontent.com/aida-public/AB6AXuDPtCnLrG6Qyu_05D6zH2zrDe3wKcSi1B0KWyr0lKjH_CRyeM2dn7XPPgnj1n4fS-NH4rbNheKtnWp658XjAlUYikn3Wqk4l8_mECUzOWTeaW8iieA-sMYQjSJNWm8GXmiHpecXWy5UV9BeQagr9eu43LZa_lAHYUlvmB4tAhF4cXuf4NjLWbw_LHEsNs0w8UP2IsEmBa0rhZEX6uYNZY20ObGOJjDSvJoS9qfr9qL2FhZCSEZrLvnM9x1tk7Emx-OkuZeE37nGptA"/>
<div class="w-10 h-10 rounded-full border-2 border-surface bg-surface-container flex items-center justify-center font-label-mono text-label-mono text-text-secondary text-xs">
                                        +3
                                    </div>
</div>
<div class="text-right">
<p class="font-label-mono text-label-mono text-text-secondary mb-1">Current Lowest</p>
<p class="font-price-display text-price-display text-text-primary">$845</p>
</div>
</div>
</div>
<!-- Trip Card 2 -->
<div class="glass-card rounded-xl p-6 hover:bg-surface-hover transition-all duration-200 hover:-translate-y-0.5 group cursor-pointer border border-border">
<div class="flex justify-between items-start mb-4">
<div>
<h3 class="font-headline-md text-headline-md text-text-primary mb-1 group-hover:text-primary transition-colors">Berlin Winter Break</h3>
<p class="font-body-sm text-body-sm text-text-secondary">JFK → BER • Dec 15 - Jan 02</p>
</div>
<div class="bg-surface-container border border-border px-3 py-1 rounded-full flex items-center gap-1.5">
<span class="w-2 h-2 rounded-full bg-secondary"></span>
<span class="font-label-mono text-label-mono text-text-secondary text-[12px]">Finalizing Dates</span>
</div>
</div>
<div class="flex justify-between items-end mt-6">
<div class="flex -space-x-3">
<img alt="Member" class="w-10 h-10 rounded-full border-2 border-surface object-cover" data-alt="Portrait of a mature man with subtle lighting, clean modern professional look, aero-precision theme matching dark background." src="https://lh3.googleusercontent.com/aida-public/AB6AXuBNoJRuGdJ_naDKV7vGG6vvfSuHJKDhphzVn1yUIKiMLw-Q5cUc2jDa2orP0RSljbO415X8zXT7p6Pxkt97_mBPQ7gQwWuLgsqyGGpsc92N9JlnzIbI9rb7NiFtHuYSRubYTI0jqYq0_EiBkyYgs9mrmRfp8c-6b5qsdj0lpTN_sYTgrpG7BvZVAG8IrG0_0ch4Kp4lPKIrWAo_3WBny0iey1ILL40Tl6cO7IxgOvvbttp61S2sWBRIX_Q59oDuxX8I_Jdqf4imaIs"/>
<div class="w-10 h-10 rounded-full border-2 border-surface bg-surface-container flex items-center justify-center font-label-mono text-label-mono text-text-secondary text-xs">
                                        +1
                                    </div>
</div>
<div class="text-right">
<p class="font-label-mono text-label-mono text-text-secondary mb-1">Est. Price</p>
<p class="font-price-display text-price-display text-text-secondary">~$600</p>
</div>
</div>
</div>
</div>
</div>
</div>
<!-- Right Column: Friend Network -->
<div class="lg:col-span-4">
<div class="glass-card rounded-xl p-6 sticky top-28 h-[calc(100vh-140px)] flex flex-col">
<div class="flex justify-between items-center mb-6">
<h2 class="font-headline-md text-headline-md text-text-primary">Network</h2>
<button class="text-primary hover:text-primary-container transition-colors">
<span class="material-symbols-outlined text-xl">person_add</span>
</button>
</div>
<!-- Search Friends -->
<div class="relative mb-6">
<span class="material-symbols-outlined absolute left-3 top-1/2 -translate-y-1/2 text-on-surface-variant text-sm">search</span>
<input class="w-full bg-surface-container border-none rounded-lg py-2.5 pl-10 pr-4 font-body-sm text-body-sm text-text-primary placeholder:text-on-surface-variant focus:ring-1 focus:ring-primary focus:bg-surface-hover transition-colors" placeholder="Search friends..." type="text"/>
</div>
<div class="flex-1 overflow-y-auto pr-2 space-y-4 custom-scrollbar">
<!-- Friend List Items -->
<div class="flex items-center justify-between group">
<div class="flex items-center gap-3">
<div class="relative">
<img alt="Alex" class="w-10 h-10 rounded-full object-cover" data-alt="Female portrait, professional clean aesthetic, dark background, aero-precision vibe, cool lighting setup." src="https://lh3.googleusercontent.com/aida-public/AB6AXuCCqeCfxmUoV0Cza7y9zpfKyFFfaZjtRfYdzdbYku-mQBWyGXkSIgJ_RFN_LK0uPfjvbogDhakBHxjI30uCr5LBCGW62OuS27tvioQUEu1rRGn6VK9V2EmYsCKmWIsvviDbqRCJ-kcFw_PIIyvWj4mPrn3mhZ5E63hSgYzv_mxvzCe4vkx6BUyUM_nW2fWQ1wAWhD_LIBU1ksSitBYBhWC2kqThRVa1u8Yn__LKBOHensH1iOQg5loC8Y02vCqON5zFbk50vXOqsXs"/>
<div class="absolute bottom-0 right-0 w-3 h-3 bg-tertiary rounded-full border-2 border-[#141418]"></div>
</div>
<div>
<p class="font-body-md text-body-md text-text-primary">Alex</p>
<p class="font-body-sm text-body-sm text-tertiary">Joined (Tokyo)</p>
</div>
</div>
<button class="opacity-0 group-hover:opacity-100 transition-opacity p-2 text-on-surface-variant hover:text-primary">
<span class="material-symbols-outlined text-[20px]">chat</span>
</button>
</div>
<div class="flex items-center justify-between group">
<div class="flex items-center gap-3">
<div class="relative">
<img alt="Sarah" class="w-10 h-10 rounded-full object-cover grayscale" data-alt="Male portrait, subtle warm lighting against dark background, clean and modern visual style matching aero-precision." src="https://lh3.googleusercontent.com/aida-public/AB6AXuCxAfc0cIYMPdRsCl0PBMdZwhKe6_UYP7LRM80TZ9xEDXVdW-CIr9ILQEpKcrefp-tSHEAUCzE7FsiPyQjVKGIlxVq7nwIW_um1rnSdPvAWpGLeA7zwgoJ_3WQUD7_sxye9nxFl2GkMZfKqptwmp89K9cojdDuGi9EzI-T-uyjrR8yXCxFU0BSX_wLTBjZjpXzOdd2O7Osf7HJtH9AVS36fvaQVXJW0VPq3GR7JlXrj3_Xtj4bI20bUYmLuXzbtI6BV-rlqXusG1mI"/>
<div class="absolute bottom-0 right-0 w-3 h-3 bg-secondary rounded-full border-2 border-[#141418]"></div>
</div>
<div>
<p class="font-body-md text-body-md text-text-primary">Sarah</p>
<p class="font-body-sm text-body-sm text-text-secondary">Pending (Tokyo)</p>
</div>
</div>
<button class="opacity-0 group-hover:opacity-100 transition-opacity p-2 text-on-surface-variant hover:text-primary">
<span class="material-symbols-outlined text-[20px]">notifications_active</span>
</button>
</div>
<div class="flex items-center justify-between group opacity-60">
<div class="flex items-center gap-3">
<div class="w-10 h-10 rounded-full bg-surface-container flex items-center justify-center font-body-md text-body-md text-on-surface-variant">
                                    J
                                </div>
<div>
<p class="font-body-md text-body-md text-text-primary">Jordan</p>
<p class="font-body-sm text-body-sm text-error">Declined</p>
</div>
</div>
</div>
<div class="pt-4 mt-4 border-t border-border">
<p class="font-label-mono text-label-mono text-text-secondary mb-3 uppercase text-xs">Recent</p>
<div class="flex items-center justify-between group mt-3">
<div class="flex items-center gap-3">
<img alt="Mia" class="w-10 h-10 rounded-full object-cover" data-alt="Portrait of a young woman with a calm expression. Dark, sleek, high-tech aesthetic background. Soft, diffused lighting for a premium look." src="https://lh3.googleusercontent.com/aida-public/AB6AXuBN1_NcQ9wWRZs5tzU4PIE9LzXW6KjaffMaOw4gDYmKHJavmlbH5tYR1rq5a-6aB0G4ct_H2hKQGH960uLublF1v2-C0Hr_r0aXyvovM6K80s8uSkK9554bYzca-X476sxmhFajuxlXzQuB41uAtnNkpLu8RpZ8ZgGUlQwItL9nqV18L2J7YaW1BhmbzJ-vbifmMvig8-UyORCJujPulgsQMHBlSHF0ETMhrzuL6j4qTo4jnaUOeQ9LFOIGFODHKjSuhGNpzOYXAXg"/>
<div>
<p class="font-body-md text-body-md text-text-primary">Mia</p>
<p class="font-body-sm text-body-sm text-text-secondary">Offline</p>
</div>
</div>
<button class="border border-border text-text-secondary px-3 py-1 rounded-md text-xs hover:bg-surface-hover hover:text-primary transition-colors">
                                    Invite
                                </button>
</div>
</div>
</div>
</div>
</div>
</div>
</main>
<!-- BottomNavBar Mobile -->
<nav class="md:hidden flex justify-around items-center px-4 py-2 w-full pb-safe fixed bottom-0 z-50 backdrop-blur-md bg-glass-bg border-t border-border shadow-lg">
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 font-label-mono text-label-mono" href="#">
<span class="material-symbols-outlined mb-1">search</span>
            Search
        </a>
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 font-label-mono text-label-mono" href="#">
<span class="material-symbols-outlined mb-1">luggage</span>
            Trips
        </a>
<a class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-3 py-1 active:scale-90 transition-transform font-label-mono text-label-mono" href="#">
<span class="material-symbols-outlined mb-1" style="font-variation-settings: 'FILL' 1;">group</span>
            Friends
        </a>
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 font-label-mono text-label-mono" href="#">
<span class="material-symbols-outlined mb-1">settings</span>
            Settings
        </a>
</nav>
<style>
        /* Custom Scrollbar for Network list */
        .custom-scrollbar::-webkit-scrollbar {
            width: 4px;
        }
        .custom-scrollbar::-webkit-scrollbar-track {
            background: transparent;
        }
        .custom-scrollbar::-webkit-scrollbar-thumb {
            background: rgba(255,255,255,0.1);
            border-radius: 4px;
        }
        .custom-scrollbar::-webkit-scrollbar-thumb:hover {
            background: rgba(255,255,255,0.2);
        }
    </style>
</body></html>
____________________________________________________________
<!DOCTYPE html>

<html class="dark" lang="en"><head>
<meta charset="utf-8"/>
<meta content="width=device-width, initial-scale=1.0" name="viewport"/>
<title>Soar - Settings</title>
<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600&amp;family=JetBrains+Mono:wght@500;600&amp;family=Geist:wght@600;700&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<script id="tailwind-config">
        tailwind.config = {
            darkMode: "class",
            theme: {
                extend: {
                    colors: {
                        "on-surface-variant": "#c2c6d6",
                        "on-tertiary-fixed-variant": "#005321",
                        "inverse-on-surface": "#303034",
                        "primary-fixed": "#d8e2ff",
                        "on-primary": "#002e6a",
                        "error-container": "#93000a",
                        "secondary-container": "#47464b",
                        "on-error": "#690005",
                        "tertiary-fixed-dim": "#4ae176",
                        "inverse-surface": "#e4e1e7",
                        "on-error-container": "#ffdad6",
                        "text-primary": "#ffffff",
                        "on-tertiary-fixed": "#002109",
                        "on-tertiary": "#003915",
                        "surface-tint": "#adc6ff",
                        "surface-hover": "#1a1a20",
                        "on-secondary": "#303034",
                        "on-primary-fixed": "#001a42",
                        "surface": "#141418",
                        "on-primary-fixed-variant": "#004395",
                        "surface-container-lowest": "#0e0e12",
                        "surface-container-highest": "#353439",
                        "secondary-fixed-dim": "#c8c5cb",
                        "primary-fixed-dim": "#adc6ff",
                        "on-surface": "#e4e1e7",
                        "primary-container": "#4d8eff",
                        "surface-container": "#1f1f24",
                        "on-primary-container": "#00285d",
                        "surface-container-high": "#2a292e",
                        "surface-container-low": "#1b1b1f",
                        "primary": "#adc6ff",
                        "outline": "#8c909f",
                        "tertiary-container": "#00a74b",
                        "border": "rgba(255, 255, 255, 0.08)",
                        "secondary": "#c8c5cb",
                        "surface-bright": "#39393d",
                        "surface-dim": "#131317",
                        "on-secondary-fixed": "#1b1b1f",
                        "surface-variant": "#353439",
                        "on-background": "#e4e1e7",
                        "inverse-primary": "#005ac2",
                        "tertiary-fixed": "#6bff8f",
                        "glass-bg": "rgba(20, 20, 24, 0.7)",
                        "outline-variant": "#424754",
                        "on-tertiary-container": "#003111",
                        "on-secondary-container": "#b6b4ba",
                        "secondary-fixed": "#e4e1e7",
                        "text-secondary": "rgba(255, 255, 255, 0.60)",
                        "background": "#131317",
                        "error": "#ffb4ab",
                        "on-secondary-fixed-variant": "#47464b",
                        "tertiary": "#4ae176"
                    },
                    borderRadius: {
                        "DEFAULT": "0.25rem",
                        "lg": "0.5rem",
                        "xl": "0.75rem",
                        "full": "9999px"
                    },
                    spacing: {
                        "stack-unit": "4px",
                        "margin-mobile": "16px",
                        "gutter": "24px",
                        "container-max": "1200px"
                    },
                    fontFamily: {
                        "body-md": ["Inter"],
                        "price-display": ["JetBrains Mono"],
                        "headline-md": ["Geist"],
                        "label-mono": ["JetBrains Mono"],
                        "headline-lg-mobile": ["Geist"],
                        "display-lg": ["Geist"],
                        "headline-lg": ["Geist"],
                        "body-sm": ["Inter"],
                        "body-lg": ["Inter"]
                    },
                    fontSize: {
                        "body-md": ["16px", { lineHeight: "24px", fontWeight: "400" }],
                        "price-display": ["20px", { lineHeight: "24px", fontWeight: "600" }],
                        "headline-md": ["24px", { lineHeight: "32px", fontWeight: "600" }],
                        "label-mono": ["14px", { lineHeight: "20px", letterSpacing: "0.02em", fontWeight: "500" }],
                        "headline-lg-mobile": ["24px", { lineHeight: "32px", letterSpacing: "-0.02em", fontWeight: "600" }],
                        "display-lg": ["48px", { lineHeight: "56px", letterSpacing: "-0.04em", fontWeight: "700" }],
                        "headline-lg": ["32px", { lineHeight: "40px", letterSpacing: "-0.02em", fontWeight: "600" }],
                        "body-sm": ["14px", { lineHeight: "20px", fontWeight: "400" }],
                        "body-lg": ["18px", { lineHeight: "28px", fontWeight: "400" }]
                    }
                }
            }
        };
    </script>
<style>
        body {
            background-color: #0a0a0e;
        }
        
        .toggle-checkbox:checked {
            right: 0;
            border-color: #adc6ff;
        }
        .toggle-checkbox:checked + .toggle-label {
            background-color: #4d8eff;
        }
    </style>
<style>
    body {
      min-height: max(884px, 100dvh);
    }
  </style>
  </head>
<body class="text-on-surface bg-[#0a0a0e] font-body-md text-body-md antialiased pb-24 md:pb-0 pt-16">
<!-- TopAppBar -->
<header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg dark:bg-glass-bg border-b border-border shadow-sm flex items-center justify-between px-margin-mobile h-16 w-full">
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary dark:text-primary font-headline-lg-mobile text-headline-lg-mobile" data-icon="flight_takeoff">flight_takeoff</span>
<span class="font-headline-lg-mobile text-headline-lg-mobile text-primary tracking-tighter">Soar</span>
</div>
</header>
<!-- Main Content -->
<main class="max-w-container-max mx-auto px-margin-mobile md:px-gutter py-8 space-y-8">
<!-- Page Title -->
<div>
<h1 class="font-headline-lg text-headline-lg-mobile md:text-headline-lg text-text-primary">Settings</h1>
</div>
<!-- Profile Header -->
<section class="bg-surface border border-border rounded-xl p-6 flex items-center gap-6 shadow-[0_8px_32px_rgba(0,0,0,0.4)] transition-colors duration-200 hover:bg-surface-hover">
<div class="w-20 h-20 rounded-full overflow-hidden border-2 border-primary-container relative">
<img alt="User Avatar" class="w-full h-full object-cover" data-alt="A cinematic, high-contrast portrait of a stylish individual, head and shoulders framing, looking confidently forward. Shot with dramatic lighting that highlights facial features against a dark, moody background. The overall aesthetic is premium, sharp, and slightly futuristic, fitting a high-end application profile picture. Cool color grading with deep blacks." src="https://lh3.googleusercontent.com/aida-public/AB6AXuAbHdXr57NCc8g7JJXj1ZjS-Tu_qr-oIVJRbyq3ZIvP-_FcJmyRIQqV9KhQIl9oxD7OhANoQBlKwgP4Mfvt5StmHcU64Trt2W0b-LqmIwgXyTL26e_aeUXqlayWIAR8DqS6FqGhE4YNM9XdoOVRGJ8BPpUw7yO0vzYGfrXcQBByboSjvYpgRAhaaOwFCeran0lO81q8grwa1fteBI8lESNr8-SwuN5XbQiZ2fixn_-tL7Ye_I-bUQjVuyXKVUWmaYy62HL98zbbkyw"/>
</div>
<div>
<h2 class="font-headline-md text-headline-md text-text-primary">Alex Mercer</h2>
<div class="flex items-center gap-2 mt-1">
<span class="material-symbols-outlined text-tertiary-fixed-dim text-[16px]" data-icon="stars" style="font-variation-settings: 'FILL' 1;">stars</span>
<span class="font-label-mono text-label-mono text-tertiary-fixed-dim">Tier One Member</span>
</div>
<p class="font-body-sm text-body-sm text-text-secondary mt-1">alex.mercer@example.com</p>
</div>
<button class="ml-auto text-primary hover:text-primary-container transition-colors p-2 rounded-lg hover:bg-surface-hover">
<span class="material-symbols-outlined" data-icon="edit">edit</span>
</button>
</section>
<div class="grid grid-cols-1 md:grid-cols-2 gap-8">
<!-- Account Settings -->
<section class="space-y-4">
<h3 class="font-label-mono text-label-mono text-text-secondary uppercase tracking-widest pl-2 border-l-2 border-primary/30">Account</h3>
<div class="bg-surface border border-border rounded-xl overflow-hidden flex flex-col">
<!-- Item -->
<button class="flex items-center justify-between p-4 hover:bg-surface-hover transition-colors border-b border-border text-left group">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface-container flex items-center justify-center text-text-secondary group-hover:text-primary transition-colors">
<span class="material-symbols-outlined" data-icon="person">person</span>
</div>
<span class="font-body-lg text-body-lg text-on-surface">Personal Information</span>
</div>
<span class="material-symbols-outlined text-text-secondary" data-icon="chevron_right">chevron_right</span>
</button>
<!-- Item -->
<button class="flex items-center justify-between p-4 hover:bg-surface-hover transition-colors border-b border-border text-left group">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface-container flex items-center justify-center text-text-secondary group-hover:text-primary transition-colors">
<span class="material-symbols-outlined" data-icon="credit_card">credit_card</span>
</div>
<span class="font-body-lg text-body-lg text-on-surface">Payment Methods</span>
</div>
<span class="material-symbols-outlined text-text-secondary" data-icon="chevron_right">chevron_right</span>
</button>
<!-- Item -->
<button class="flex items-center justify-between p-4 hover:bg-surface-hover transition-colors text-left group">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface-container flex items-center justify-center text-text-secondary group-hover:text-primary transition-colors">
<span class="material-symbols-outlined" data-icon="notifications">notifications</span>
</div>
<span class="font-body-lg text-body-lg text-on-surface">Notifications</span>
</div>
<span class="material-symbols-outlined text-text-secondary" data-icon="chevron_right">chevron_right</span>
</button>
</div>
</section>
<!-- App Settings -->
<section class="space-y-4">
<h3 class="font-label-mono text-label-mono text-text-secondary uppercase tracking-widest pl-2 border-l-2 border-primary/30">Preferences</h3>
<div class="bg-surface border border-border rounded-xl overflow-hidden flex flex-col">
<!-- Item -->
<button class="flex items-center justify-between p-4 hover:bg-surface-hover transition-colors border-b border-border text-left group">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface-container flex items-center justify-center text-text-secondary group-hover:text-primary transition-colors">
<span class="material-symbols-outlined" data-icon="language">language</span>
</div>
<div>
<span class="font-body-lg text-body-lg text-on-surface block">Language</span>
<span class="font-body-sm text-body-sm text-text-secondary">English (US)</span>
</div>
</div>
<span class="material-symbols-outlined text-text-secondary" data-icon="chevron_right">chevron_right</span>
</button>
<!-- Item -->
<button class="flex items-center justify-between p-4 hover:bg-surface-hover transition-colors border-b border-border text-left group">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface-container flex items-center justify-center text-text-secondary group-hover:text-primary transition-colors">
<span class="material-symbols-outlined" data-icon="payments">payments</span>
</div>
<div>
<span class="font-body-lg text-body-lg text-on-surface block">Currency</span>
<span class="font-body-sm text-body-sm text-text-secondary">USD ($)</span>
</div>
</div>
<span class="material-symbols-outlined text-text-secondary" data-icon="chevron_right">chevron_right</span>
</button>
<!-- Toggle Item -->
<div class="flex items-center justify-between p-4 border-b border-border">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface-container flex items-center justify-center text-text-secondary">
<span class="material-symbols-outlined" data-icon="dark_mode">dark_mode</span>
</div>
<span class="font-body-lg text-body-lg text-on-surface">Dark Mode</span>
</div>
<div class="relative inline-block w-12 mr-2 align-middle select-none transition duration-200 ease-in">
<input checked="" class="toggle-checkbox absolute block w-6 h-6 rounded-full bg-surface-dim border-4 appearance-none cursor-pointer border-border transition-all duration-200 z-10" id="toggle" name="toggle" style="right: 0; border-color: #adc6ff; background-color: #1a1a20;" type="checkbox"/>
<label class="toggle-label block overflow-hidden h-6 rounded-full bg-primary-container cursor-pointer" for="toggle"></label>
</div>
</div>
</div>
</section>
</div>
<!-- Danger Zone / Sign Out -->
<section class="mt-12 pt-8 border-t border-border/50 flex justify-center pb-24">
<button class="flex items-center gap-2 px-6 py-3 rounded-lg border border-error-container text-error hover:bg-error-container/20 transition-colors duration-200 font-label-mono text-label-mono active:scale-95">
<span class="material-symbols-outlined" data-icon="logout">logout</span>
<span>Sign Out</span>
</button>
</section>
</main>
<!-- BottomNavBar (Mobile Only) -->
<nav class="md:hidden fixed bottom-0 w-full z-50 backdrop-blur-md bg-glass-bg dark:bg-glass-bg shadow-lg flex justify-around items-center px-4 py-2 w-full pb-safe">
<!-- Search (Inactive) -->
<button class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 w-16">
<span class="material-symbols-outlined mb-1" data-icon="search">search</span>
<span class="font-label-mono text-label-mono text-[10px]">Search</span>
</button>
<!-- Trips (Inactive) -->
<button class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 w-16">
<span class="material-symbols-outlined mb-1" data-icon="luggage">luggage</span>
<span class="font-label-mono text-label-mono text-[10px]">Trips</span>
</button>
<!-- Friends (Inactive) -->
<button class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90 w-16">
<span class="material-symbols-outlined mb-1" data-icon="group">group</span>
<span class="font-label-mono text-label-mono text-[10px]">Friends</span>
</button>
<!-- Settings (Active) -->
<button class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-3 py-1 hover:text-primary transition-all active:scale-90 w-16">
<span class="material-symbols-outlined mb-1" data-icon="settings" style="font-variation-settings: 'FILL' 1;">settings</span>
<span class="font-label-mono text-label-mono text-[10px]">Settings</span>
</button>
</nav>
<!-- Web Desktop Sidebar Nav (Visible md+) -->
<aside class="hidden md:flex flex-col fixed left-0 top-16 bottom-0 w-24 bg-glass-bg border-r border-border items-center py-8 gap-8 z-40 backdrop-blur-md">
<button class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all p-3 rounded-xl hover:bg-surface-hover group w-20">
<span class="material-symbols-outlined mb-1" data-icon="search">search</span>
<span class="font-label-mono text-[10px] uppercase tracking-wider opacity-0 group-hover:opacity-100 transition-opacity">Search</span>
</button>
<button class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all p-3 rounded-xl hover:bg-surface-hover group w-20">
<span class="material-symbols-outlined mb-1" data-icon="luggage">luggage</span>
<span class="font-label-mono text-[10px] uppercase tracking-wider opacity-0 group-hover:opacity-100 transition-opacity">Trips</span>
</button>
<button class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all p-3 rounded-xl hover:bg-surface-hover group w-20">
<span class="material-symbols-outlined mb-1" data-icon="group">group</span>
<span class="font-label-mono text-[10px] uppercase tracking-wider opacity-0 group-hover:opacity-100 transition-opacity">Friends</span>
</button>
<div class="mt-auto">
<button class="flex flex-col items-center justify-center text-primary bg-primary/10 p-3 rounded-xl w-20 relative before:content-[''] before:absolute before:-left-[1px] before:top-1/4 before:h-1/2 before:w-[3px] before:bg-primary before:rounded-r-full">
<span class="material-symbols-outlined mb-1" data-icon="settings" style="font-variation-settings: 'FILL' 1;">settings</span>
<span class="font-label-mono text-[10px] uppercase tracking-wider">Settings</span>
</button>
</div>
</aside>
</body></html>
__________________________________________________________________________
<!DOCTYPE html><html class="dark" lang="en" style=""><head>
<meta charset="utf-8">
<meta content="width=device-width, initial-scale=1.0" name="viewport">
<title>Soar | Fly with Precision</title>
<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600&amp;family=JetBrains+Mono:wght@500;600&amp;display=swap" rel="stylesheet">
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet">
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet">
<style>
        @font-face {
            font-family: 'Geist';
            src: url('https://cdn.jsdelivr.net/npm/geist@1.0.3/dist/fonts/geist-sans/Geist-Medium.woff2') format('woff2');
            font-weight: 500;
        }
        @font-face {
            font-family: 'Geist';
            src: url('https://cdn.jsdelivr.net/npm/geist@1.0.3/dist/fonts/geist-sans/Geist-Bold.woff2') format('woff2');
            font-weight: 700;
        }
        @font-face {
            font-family: 'Geist';
            src: url('https://cdn.jsdelivr.net/npm/geist@1.0.3/dist/fonts/geist-sans/Geist-Black.woff2') format('woff2');
            font-weight: 900;
        }

        body {
            background-color: #131317;
            color: #e4e1e7;
            overflow-x: hidden;
        }

        .glass-panel {
            background: rgba(20, 20, 24, 0.7);
            backdrop-filter: blur(12px);
            border: 1px solid rgba(255, 255, 255, 0.08);
        }

        .material-symbols-outlined {
            font-variation-settings: 'FILL' 0, 'wght' 400, 'GRAD' 0, 'opsz' 24;
        }

        .ai-shimmer {
            background: linear-gradient(90deg, transparent, rgba(255,255,255,0.03), transparent);
            background-size: 200% 100%;
            animation: shimmer 3s infinite linear;
        }

        @keyframes shimmer {
            0% { background-position: 200% 0; }
            100% { background-position: -200% 0; }
        }

        .plane-path {
            stroke-dasharray: 1000;
            stroke-dashoffset: 1000;
            animation: dash 5s linear infinite;
        }

        @keyframes dash {
            to { stroke-dashoffset: 0; }
        }
    </style>
<script id="tailwind-config">
        tailwind.config = {
          darkMode: "class",
          theme: {
            extend: {
              "colors": {
                      "secondary-fixed": "#e4e1e7",
                      "surface-container": "#1f1f24",
                      "secondary": "#c8c5cb",
                      "on-tertiary-fixed-variant": "#005321",
                      "glass-bg": "rgba(20, 20, 24, 0.7)",
                      "on-tertiary": "#003915",
                      "inverse-on-surface": "#303034",
                      "text-primary": "#ffffff",
                      "on-primary-fixed-variant": "#004395",
                      "outline": "#8c909f",
                      "on-error-container": "#ffdad6",
                      "surface-variant": "#353439",
                      "inverse-primary": "#005ac2",
                      "border": "rgba(255, 255, 255, 0.08)",
                      "surface-container-low": "#1b1b1f",
                      "error": "#ffb4ab",
                      "tertiary": "#4ae176",
                      "on-primary-fixed": "#001a42",
                      "tertiary-fixed-dim": "#4ae176",
                      "on-secondary": "#303034",
                      "primary-fixed": "#d8e2ff",
                      "surface-bright": "#39393d",
                      "surface-dim": "#131317",
                      "on-tertiary-container": "#003111",
                      "surface-container-lowest": "#0e0e12",
                      "tertiary-fixed": "#6bff8f",
                      "surface-container-high": "#2a292e",
                      "on-tertiary-fixed": "#002109",
                      "on-surface": "#e4e1e7",
                      "on-background": "#e4e1e7",
                      "on-surface-variant": "#c2c6d6",
                      "on-secondary-container": "#b6b4ba",
                      "surface-tint": "#adc6ff",
                      "on-error": "#690005",
                      "surface-container-highest": "#353439",
                      "primary-fixed-dim": "#adc6ff",
                      "error-container": "#93000a",
                      "inverse-surface": "#e4e1e7",
                      "on-secondary-fixed-variant": "#47464b",
                      "surface-hover": "#1a1a20",
                      "on-primary-container": "#00285d",
                      "on-primary": "#002e6a",
                      "background": "#131317",
                      "text-secondary": "rgba(255, 255, 255, 0.60)",
                      "on-secondary-fixed": "#1b1b1f",
                      "surface": "#141418",
                      "tertiary-container": "#00a74b",
                      "outline-variant": "#424754",
                      "secondary-fixed-dim": "#c8c5cb",
                      "primary": "#adc6ff",
                      "secondary-container": "#47464b",
                      "primary-container": "#4d8eff"
              },
              "borderRadius": {
                      "DEFAULT": "0.25rem",
                      "lg": "0.5rem",
                      "xl": "0.75rem",
                      "2xl": "1rem",
                      "full": "9999px"
              },
              "spacing": {
                      "gutter": "24px",
                      "margin-mobile": "16px",
                      "stack-unit": "4px",
                      "container-max": "1200px"
              },
              "fontFamily": {
                      "body-md": ["Inter"],
                      "price-display": ["JetBrains Mono"],
                      "headline-md": ["Geist"],
                      "display-lg": ["Geist"],
                      "label-mono": ["JetBrains Mono"],
                      "body-sm": ["Inter"],
                      "headline-lg-mobile": ["Geist"],
                      "body-lg": ["Inter"],
                      "headline-lg": ["Geist"]
              },
              "fontSize": {
                      "body-md": ["16px", {"lineHeight": "24px", "fontWeight": "400"}],
                      "price-display": ["20px", {"lineHeight": "24px", "fontWeight": "600"}],
                      "headline-md": ["24px", {"lineHeight": "32px", "fontWeight": "600"}],
                      "display-lg": ["48px", {"lineHeight": "56px", "letterSpacing": "-0.04em", "fontWeight": "700"}],
                      "label-mono": ["14px", {"lineHeight": "20px", "letterSpacing": "0.02em", "fontWeight": "500"}],
                      "body-sm": ["14px", {"lineHeight": "20px", "fontWeight": "400"}],
                      "headline-lg-mobile": ["24px", {"lineHeight": "32px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                      "body-lg": ["18px", {"lineHeight": "28px", "fontWeight": "400"}],
                      "headline-lg": ["32px", {"lineHeight": "40px", "letterSpacing": "-0.02em", "fontWeight": "600"}]
              }
            },
          },
        }
    </script>
<style>
    body {
      min-height: max(884px, 100dvh);
    }
  </style>
</head>
<body class="font-body-md text-on-background selection:bg-primary/30">
<!-- TopAppBar -->
<header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm">
<div class="flex items-center justify-between px-margin-mobile md:px-gutter h-16 w-full max-w-container-max mx-auto">
<div class="flex items-center gap-2 text-primary">
<span class="material-symbols-outlined text-3xl">flight_takeoff</span>
<span class="font-headline-lg-mobile text-headline-lg-mobile tracking-tighter">Soar</span>
</div>
<div class="hidden md:flex items-center gap-8">
<nav class="flex gap-6">
<a class="text-primary font-label-mono text-label-mono hover:bg-surface-hover px-3 py-2 rounded-lg transition-colors" href="#">Search</a>
<a class="text-on-surface-variant font-label-mono text-label-mono hover:bg-surface-hover px-3 py-2 rounded-lg transition-colors" href="#">Trips</a>
<a class="text-on-surface-variant font-label-mono text-label-mono hover:bg-surface-hover px-3 py-2 rounded-lg transition-colors" href="#">Friends</a>
</nav>
<button class="bg-surface-variant text-on-surface px-6 py-2 rounded-lg font-label-mono text-label-mono active:scale-95 transition-transform hover:bg-surface-hover border border-border">Sign in</button>
</div>
<div class="md:hidden">
<button class="bg-surface-variant text-on-surface px-4 py-1.5 rounded-lg font-label-mono text-label-mono active:scale-95 transition-transform border border-border">Sign in</button>
</div>
</div>
</header>
<main class="pt-16 pb-24 md:pb-0">
<!-- Hero Section with Animation -->
<section class="relative min-h-[618px] flex flex-col items-center justify-center px-margin-mobile text-center overflow-hidden">

<div class="z-10 w-full max-w-3xl">
<h1 class="font-display-lg text-display-lg text-text-primary mb-8 animate-in fade-in slide-in-from-bottom-4 duration-1000">
                    Where t next?
                </h1>
<!-- Search Form Card -->
<div class="glass-panel p-6 rounded-2xl shadow-lg w-full text-left ai-shimmer relative overflow-hidden group">
<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-12 gap-4">
<!-- From/To -->
<div class="lg:col-span-5 relative flex flex-col md:flex-row gap-2">
<div class="flex-1 bg-surface-container-low rounded-xl border border-border p-3 hover:border-outline-variant transition-colors group/input">
<label class="block text-xs font-label-mono text-on-surface-variant mb-1">From</label>
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary text-xl">location_on</span>
<input class="bg-transparent border-none p-0 text-body-md font-body-md focus:ring-0 w-full" type="text" value="JFK - New York">
</div>
</div>
<!-- Swap Button -->
<button class="absolute left-1/2 md:top-1/2 -translate-x-1/2 -translate-y-1/2 z-10 bg-surface-container-high border border-border p-2 rounded-full text-on-surface active:rotate-180 transition-transform duration-300">
<span class="material-symbols-outlined block">swap_horiz</span>
</button>
<div class="flex-1 bg-surface-container-low rounded-xl border border-border p-3 hover:border-outline-variant transition-colors group/input">
<label class="block text-xs font-label-mono text-on-surface-variant mb-1">To</label>
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary text-xl">flight_land</span>
<input class="bg-transparent border-none p-0 text-body-md font-body-md focus:ring-0 w-full" type="text" value="LAX - Los Angeles">
</div>
<!-- Dropdown Suggestion Prototype -->
<div class="hidden group-focus-within/input:block absolute top-full left-0 right-0 mt-2 bg-surface-container-highest border border-border rounded-xl shadow-2xl z-20 py-2">
<div class="px-4 py-2 hover:bg-surface-hover cursor-pointer flex items-center gap-3">
<span class="material-symbols-outlined text-tertiary">public</span>
<span class="font-body-md">🌎 Explore everywhere</span>
</div>
</div>
</div>
</div>
<!-- Dates -->
<div class="lg:col-span-4 bg-surface-container-low rounded-xl border border-border p-3 hover:border-outline-variant transition-colors cursor-pointer flex">
<div class="flex-1 border-r border-border/50">
<label class="block text-xs font-label-mono text-on-surface-variant mb-1">Departure</label>
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary text-xl">calendar_today</span>
<span class="text-body-md">Mon, Jun 23</span>
</div>
</div>
<div class="flex-1 pl-4">
<label class="block text-xs font-label-mono text-on-surface-variant mb-1">Return</label>
<div class="flex items-center gap-2 text-on-surface-variant">
<span class="text-body-md">Add return</span>
</div>
</div>
</div>
<!-- Passengers/Cabin -->
<div class="lg:col-span-3 bg-surface-container-low rounded-xl border border-border p-3 hover:border-outline-variant transition-colors cursor-pointer">
<label class="block text-xs font-label-mono text-on-surface-variant mb-1">Travelers</label>
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary text-xl">person</span>
<span class="text-body-md">1 passenger · Economy</span>
</div>
</div>
</div>
<!-- Search Button -->
<div class="mt-6">
<button class="w-full bg-primary-container text-on-primary-container py-4 rounded-xl font-headline-md text-headline-md flex items-center justify-center gap-3 active:scale-[0.98] transition-all hover:brightness-110 shadow-lg shadow-primary-container/20">
<span class="material-symbols-outlined text-2xl" data-icon="search">search</span>
                            Search Flights
                        </button>
</div>
</div>
<!-- Chips for quick filters -->
<div class="flex flex-wrap justify-center gap-3 mt-8 animate-in fade-in slide-in-from-bottom-8 duration-1000 delay-300">
<div class="bg-primary/10 border border-primary/20 px-4 py-2 rounded-full flex items-center gap-2 cursor-pointer hover:bg-primary/20 transition-colors">
<span class="material-symbols-outlined text-primary text-sm">bolt</span>
<span class="text-sm font-label-mono text-primary">Direct only</span>
</div>
<div class="bg-surface-container border border-border px-4 py-2 rounded-full flex items-center gap-2 cursor-pointer hover:bg-surface-hover transition-colors">
<span class="material-symbols-outlined text-on-surface-variant text-sm">luggage</span>
<span class="text-sm font-label-mono text-on-surface-variant">Carry-on included</span>
</div>
<div class="bg-surface-container border border-border px-4 py-2 rounded-full flex items-center gap-2 cursor-pointer hover:bg-surface-hover transition-colors">
<span class="material-symbols-outlined text-on-surface-variant text-sm">notifications_active</span>
<span class="text-sm font-label-mono text-on-surface-variant">Price alerts</span>
</div>
</div>
</div>
</section>
<!-- Aesthetic Content: Bento Features -->
<section class="max-w-container-max mx-auto px-margin-mobile md:px-gutter mt-12 grid grid-cols-1 md:grid-cols-3 gap-6">
<div class="md:col-span-2 glass-panel p-8 rounded-2xl relative overflow-hidden group">
<div class="relative z-10 max-w-sm">
<span class="text-primary font-label-mono text-label-mono uppercase tracking-widest block mb-4">Smart Routes</span>
<h2 class="font-headline-lg text-headline-lg mb-4 text-text-primary">Precision in every booking.</h2>
<p class="text-text-secondary font-body-md mb-6">Our AI engine analyzes millions of flight paths to find the perfect balance between price and duration.</p>
<button class="border border-border bg-surface-variant px-6 py-2 rounded-lg font-label-mono text-label-mono hover:bg-surface-hover transition-all">Explore Insights</button>
</div>
<div class="absolute -right-12 -bottom-12 w-64 h-64 opacity-20 group-hover:opacity-40 transition-opacity">
<span class="material-symbols-outlined text-[12rem] text-primary" style="font-variation-settings: 'FILL' 1;">rocket_launch</span>
</div>
</div>
<div class="glass-panel p-8 rounded-2xl flex flex-col justify-between">
<div>
<span class="text-tertiary font-label-mono text-label-mono uppercase tracking-widest block mb-4">Loyalty</span>
<h2 class="font-headline-lg text-headline-lg mb-2 text-text-primary">Tier One</h2>
<p class="text-text-secondary font-body-sm">You're 2,400 points away from Gold status. Unlock lounge access worldwide.</p>
</div>
<div class="mt-6 bg-surface-container-low rounded-full h-2 overflow-hidden border border-border">
<div class="bg-tertiary h-full w-[70%]" style="box-shadow: 0 0 10px rgba(74, 225, 118, 0.4)"></div>
</div>
</div>
</section>
</main>
<!-- BottomNavBar (Mobile Only) -->
<nav class="md:hidden fixed bottom-0 w-full z-50 backdrop-blur-md bg-glass-bg border-t border-border flex justify-around items-center px-4 py-2 pb-safe">
<a class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-3 py-1 transition-all active:scale-90" href="#">
<span class="material-symbols-outlined">search</span>
<span class="font-label-mono text-[10px]">Search</span>
</a>
<a class="flex flex-col items-center justify-center text-on-surface-variant transition-all hover:text-primary active:scale-90" href="#">
<span class="material-symbols-outlined">luggage</span>
<span class="font-label-mono text-[10px]">Trips</span>
</a>
<a class="flex flex-col items-center justify-center text-on-surface-variant transition-all hover:text-primary active:scale-90" href="#">
<span class="material-symbols-outlined">group</span>
<span class="font-label-mono text-[10px]">Friends</span>
</a>
<a class="flex flex-col items-center justify-center text-on-surface-variant transition-all hover:text-primary active:scale-90" href="#">
<span class="material-symbols-outlined">settings</span>
<span class="font-label-mono text-[10px]">Settings</span>
</a>
</nav>
<script>
        // Simple Micro-interactions
        document.querySelectorAll('button, a').forEach(el => {
            el.addEventListener('mouseenter', () => {
                // Subtle hover logic if needed via JS
            });
        });

        // Form Focus Effects
        const inputs = document.querySelectorAll('input');
        inputs.forEach(input => {
            input.addEventListener('focus', () => {
                input.closest('.group/input')?.classList.add('border-primary');
            });
            input.addEventListener('blur', () => {
                input.closest('.group/input')?.classList.remove('border-primary');
            });
        });
    </script>


</body></html>

__________________________________________


<!DOCTYPE html><html class="dark" lang="en" style=""><head>
<meta charset="utf-8">
<meta content="width=device-width, initial-scale=1.0" name="viewport">
<title>Soar | Flight Search Results</title>
<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600&amp;family=JetBrains+Mono:wght@500;600&amp;family=Geist:wght@600;700;800&amp;display=swap" rel="stylesheet">
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet">
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet">
<script id="tailwind-config">
        tailwind.config = {
            darkMode: "class",
            theme: {
                extend: {
                    "colors": {
                        "secondary-fixed": "#e4e1e7",
                        "surface-container": "#1f1f24",
                        "secondary": "#c8c5cb",
                        "on-tertiary-fixed-variant": "#005321",
                        "glass-bg": "rgba(20, 20, 24, 0.7)",
                        "on-tertiary": "#003915",
                        "inverse-on-surface": "#303034",
                        "text-primary": "#ffffff",
                        "on-primary-fixed-variant": "#004395",
                        "outline": "#8c909f",
                        "on-error-container": "#ffdad6",
                        "surface-variant": "#353439",
                        "inverse-primary": "#005ac2",
                        "border": "rgba(255, 255, 255, 0.08)",
                        "surface-container-low": "#1b1b1f",
                        "error": "#ffb4ab",
                        "tertiary": "#4ae176",
                        "on-primary-fixed": "#001a42",
                        "tertiary-fixed-dim": "#4ae176",
                        "on-secondary": "#303034",
                        "primary-fixed": "#d8e2ff",
                        "surface-bright": "#39393d",
                        "surface-dim": "#131317",
                        "on-tertiary-container": "#003111",
                        "surface-container-lowest": "#0e0e12",
                        "tertiary-fixed": "#6bff8f",
                        "surface-container-high": "#2a292e",
                        "on-tertiary-fixed": "#002109",
                        "on-surface": "#e4e1e7",
                        "on-background": "#e4e1e7",
                        "on-surface-variant": "#c2c6d6",
                        "on-secondary-container": "#b6b4ba",
                        "surface-tint": "#adc6ff",
                        "on-error": "#690005",
                        "surface-container-highest": "#353439",
                        "primary-fixed-dim": "#adc6ff",
                        "error-container": "#93000a",
                        "inverse-surface": "#e4e1e7",
                        "on-secondary-fixed-variant": "#47464b",
                        "surface-hover": "#1a1a20",
                        "on-primary-container": "#00285d",
                        "on-primary": "#002e6a",
                        "background": "#131317",
                        "text-secondary": "rgba(255, 255, 255, 0.60)",
                        "on-secondary-fixed": "#1b1b1f",
                        "surface": "#141418",
                        "tertiary-container": "#00a74b",
                        "outline-variant": "#424754",
                        "secondary-fixed-dim": "#c8c5cb",
                        "primary": "#adc6ff",
                        "secondary-container": "#47464b",
                        "primary-container": "#4d8eff"
                    },
                    "borderRadius": {
                        "DEFAULT": "0.25rem",
                        "lg": "0.5rem",
                        "xl": "0.75rem",
                        "full": "9999px"
                    },
                    "spacing": {
                        "gutter": "24px",
                        "margin-mobile": "16px",
                        "stack-unit": "4px",
                        "container-max": "1200px"
                    },
                    "fontFamily": {
                        "body-md": ["Inter"],
                        "price-display": ["JetBrains Mono"],
                        "headline-md": ["Geist"],
                        "display-lg": ["Geist"],
                        "label-mono": ["JetBrains Mono"],
                        "body-sm": ["Inter"],
                        "headline-lg-mobile": ["Geist"],
                        "body-lg": ["Inter"],
                        "headline-lg": ["Geist"]
                    },
                    "fontSize": {
                        "body-md": ["16px", {"lineHeight": "24px", "fontWeight": "400"}],
                        "price-display": ["20px", {"lineHeight": "24px", "fontWeight": "600"}],
                        "headline-md": ["24px", {"lineHeight": "32px", "fontWeight": "600"}],
                        "display-lg": ["48px", {"lineHeight": "56px", "letterSpacing": "-0.04em", "fontWeight": "700"}],
                        "label-mono": ["14px", {"lineHeight": "20px", "letterSpacing": "0.02em", "fontWeight": "500"}],
                        "body-sm": ["14px", {"lineHeight": "20px", "fontWeight": "400"}],
                        "headline-lg-mobile": ["24px", {"lineHeight": "32px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                        "body-lg": ["18px", {"lineHeight": "28px", "fontWeight": "400"}],
                        "headline-lg": ["32px", {"lineHeight": "40px", "letterSpacing": "-0.02em", "fontWeight": "600"}]
                    }
                },
            },
        }
    </script>
<style>
        body {
            background-color: #131317;
            color: #e4e1e7;
            -webkit-font-smoothing: antialiased;
        }
        .glass-panel {
            background: rgba(20, 20, 24, 0.7);
            backdrop-filter: blur(12px);
            border: 1px solid rgba(255, 255, 255, 0.08);
        }
        .flight-path-arc {
            position: relative;
            height: 2px;
            background: rgba(255, 255, 255, 0.1);
            border-radius: 999px;
            width: 100%;
        }
        .flight-path-arc::after {
            content: '';
            position: absolute;
            left: 0;
            top: 0;
            height: 100%;
            width: 40%;
            background: #adc6ff;
            border-radius: 999px;
            box-shadow: 0 0 12px rgba(173, 198, 255, 0.4);
        }
        .custom-scrollbar::-webkit-scrollbar {
            width: 4px;
        }
        .custom-scrollbar::-webkit-scrollbar-track {
            background: transparent;
        }
        .custom-scrollbar::-webkit-scrollbar-thumb {
            background: rgba(255, 255, 255, 0.1);
            border-radius: 10px;
        }
    </style>
<style>
    body {
      min-height: max(884px, 100dvh);
    }
  </style>
  </head>
<body class="font-body-md text-body-md overflow-x-hidden">
<!-- Top Navigation (Shell) -->
<header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm flex items-center justify-between px-margin-mobile md:px-gutter h-16">
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary" style="font-variation-settings: 'FILL' 1;">flight_takeoff</span>
<span class="font-headline-lg-mobile text-headline-lg-mobile text-primary tracking-tighter font-display-lg">Soar</span>
</div>
<div class="hidden md:flex items-center gap-8">
<nav class="flex items-center gap-6">
<a class="text-primary font-label-mono text-label-mono" href="#">Search</a>
<a class="text-on-surface-variant hover:text-primary transition-colors font-label-mono text-label-mono" href="#">Trips</a>
<a class="text-on-surface-variant hover:text-primary transition-colors font-label-mono text-label-mono" href="#">Friends</a>
<a class="text-on-surface-variant hover:text-primary transition-colors font-label-mono text-label-mono" href="#">Settings</a>
</nav>
<div class="w-8 h-8 rounded-full overflow-hidden border border-border">
<img alt="Profile" class="w-full h-full object-cover" src="https://lh3.googleusercontent.com/aida-public/AB6AXuD1gBAvllcTi4Oi3W-07FKCFEmTzd733uAdlaNi216KN5ZhaTdlDRCwgpW5r5UBi8bBMOtRXS17nojH-JB9f-tVnOsXye734iLRtfvpMKbsCXyKgOJvsvAHBRA8-XMDcMTXS97yejkdbzHdk7KxovW3-YVF7V-0tgg7NzE4emHWbQ_Ks71u7RGojD8HRj5C80AYfqwLYpWRcogv8C6WYx6IFRvOigS9Lotf9cqjff8QQhkbANQUXK-OWlwpyLk1N0P5OWsVwo1oUdU">
</div>
</div>
<button class="md:hidden text-on-surface">
<span class="material-symbols-outlined">menu</span>
</button>
</header>
<main class="pt-20 pb-24 md:pb-8 max-w-container-max mx-auto px-margin-mobile md:px-gutter">
<!-- Collapsed Search Summary -->
<section class="mb-6">
<div class="glass-panel rounded-xl p-4 flex flex-col md:flex-row md:items-center justify-between gap-4">
<div class="flex items-center gap-4">
<div class="flex items-center gap-2 px-3 py-1.5 bg-surface-container rounded-lg border border-border">
<span class="material-symbols-outlined text-primary text-sm">flight_takeoff</span>
<span class="font-label-mono text-label-mono">JFK → LAX</span>
</div>
<div class="flex items-center gap-2 px-3 py-1.5 bg-surface-container rounded-lg border border-border">
<span class="material-symbols-outlined text-on-surface-variant text-sm">calendar_today</span>
<span class="font-label-mono text-label-mono">Jun 23 - Jun 30</span>
</div>
<div class="hidden sm:flex items-center gap-2 px-3 py-1.5 bg-surface-container rounded-lg border border-border">
<span class="material-symbols-outlined text-on-surface-variant text-sm">person</span>
<span class="font-label-mono text-label-mono">1 Adult</span>
</div>
</div>
<button class="text-primary font-label-mono text-label-mono flex items-center gap-1 hover:underline">
                    Edit search <span class="material-symbols-outlined text-xs">edit</span>
</button>
</div>
</section>
<!-- Results Meta & Filter Bar -->
<section class="sticky top-20 z-40 py-2 mb-8 bg-[#131317]/80 backdrop-blur-sm">
<div class="flex flex-col md:flex-row md:items-center justify-between gap-4">
<div class="flex items-center gap-2">
<span class="font-headline-md text-headline-md">124 flights found</span>
</div>
<div class="flex items-center gap-2 overflow-x-auto pb-2 md:pb-0 custom-scrollbar">
<div class="flex items-center gap-2 pr-4 border-r border-border h-8">
<button class="px-4 h-8 rounded-full border border-primary/30 bg-primary/10 text-primary font-label-mono text-label-mono whitespace-nowrap">Stops</button>
<button class="px-4 h-8 rounded-full border border-border hover:bg-surface-hover text-on-surface-variant font-label-mono text-label-mono whitespace-nowrap">Airlines</button>
<button class="px-4 h-8 rounded-full border border-border hover:bg-surface-hover text-on-surface-variant font-label-mono text-label-mono whitespace-nowrap">Times</button>
</div>
<div class="flex items-center gap-2 pl-2">
<span class="text-on-surface-variant font-label-mono text-label-mono whitespace-nowrap">Sort:</span>
<select class="bg-transparent border-none text-primary font-label-mono text-label-mono focus:ring-0 cursor-pointer">
<option class="bg-surface">Best</option>
<option class="bg-surface">Cheapest</option>
<option class="bg-surface">Fastest</option>
</select>
</div>
</div>
</div>
</section>
<!-- Flight Cards List -->
<div class="space-y-4">
<!-- Card 1: Best -->
<div class="glass-panel rounded-xl overflow-hidden hover:bg-surface-hover transition-all duration-200 group relative">
<div class="absolute top-0 left-0 w-1 h-full bg-primary"></div>
<div class="p-5 md:p-6 flex flex-col md:flex-row items-center gap-6">
<!-- Airline & Info -->
<div class="flex items-center gap-4 w-full md:w-1/4">
<div class="w-12 h-12 rounded-lg bg-white flex items-center justify-center p-2">
<img alt="Delta Airlines" class="w-full object-contain" data-alt="Minimalist Delta Airlines logo on a clean white background with subtle rounded corners and professional high-end digital branding feel for a premium travel application." src="https://lh3.googleusercontent.com/aida-public/AB6AXuAguDGLjaCIYdOoRcwV9bXh-sqqHgZ2-J7L48swsT7LzGogG5JLOeEfrvrCMb5wB2TI1Ug5_hK-bRCqfy6vNVttxYRtlb9R-GQhz4kvHgQmfEuxuTislCKzafNumlgMquAc2NUy5F8TXbEM2rRqT26NUyH9fHvvgG0NRqz7B4dsR6Mg7irXUYihkcP3zgeGoCimcaYsx1g-yP5EXxikP-UbjkPqBE29GFDjI8s_CpUCBa4dhUvIGKJ2MVetSvYFOM4h6TNdPMEhfQw">
</div>
<div>
<p class="font-headline-md text-headline-md text-text-primary">Delta</p>
<span class="px-2 py-0.5 rounded bg-primary/20 text-primary text-[10px] font-bold tracking-widest uppercase">Best</span>
</div>
</div>
<!-- Times & Path -->
<div class="flex-1 w-full md:px-8 flex items-center gap-6">
<div class="text-center">
<p class="font-label-mono text-label-mono text-text-primary">08:30 AM</p>
<p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">JFK</p>
</div>
<div class="flex-1 flex flex-col items-center gap-2">
<p class="text-[11px] font-label-mono text-on-surface-variant">6h 15m</p>
<div class="flight-path-arc w-full flex items-center justify-center">
<span class="material-symbols-outlined text-primary text-sm absolute -top-[7px] right-[60%] rotate-90">flight</span>
</div>
<p class="text-[11px] font-label-mono text-tertiary">Nonstop</p>
</div>
<div class="text-center">
<p class="font-label-mono text-label-mono text-text-primary">11:45 AM</p>
<p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">LAX</p>
</div>
</div>
<!-- Price & Action -->
<div class="w-full md:w-1/4 flex flex-row md:flex-col items-center md:items-end justify-between md:justify-center gap-4 md:border-l border-border md:pl-6">
<div class="text-right">
<p class="font-price-display text-price-display text-text-primary">$297</p>
<p class="text-[12px] text-on-surface-variant">Round trip</p>
</div>
<button class="bg-primary text-on-primary-container font-label-mono text-label-mono px-6 py-2.5 rounded-lg active:scale-95 transition-transform">Book</button>
</div>
</div>
</div>
<!-- Card 2: Cheapest -->
<div class="glass-panel rounded-xl overflow-hidden hover:bg-surface-hover transition-all duration-200 group relative" style="box-shadow: none;">
<div class="absolute top-0 left-0 w-1 h-full bg-tertiary"></div>
<div class="p-5 md:p-6 flex flex-col md:flex-row items-center gap-6">
<div class="flex items-center gap-4 w-full md:w-1/4">
<div class="w-12 h-12 rounded-lg bg-white flex items-center justify-center p-2">
<img alt="JetBlue" class="w-full object-contain" data-alt="Vectorized JetBlue airline logo with its signature blue color palette and modern travel branding, presented on a minimalist white backdrop for a clean professional airline booking interface." src="https://lh3.googleusercontent.com/aida-public/AB6AXuDt0kThYboIsnL0KSzgO3kuHsIybl3leZPFftMvC22BvqWJd9xIGIrNh9xSfmoB0r8_4ALDujChXYfLJfsXEGIs-ntbf3OLhqaDDQLK0H5-ZOBJKmmyk2Gk05Nz9VLtAyo9kfwaQTYFud7Np1S_JXT0Cqc_DMxrjPVCjyIvt3cu4JB_u8aasTDVpUMk5VA8ScFYk2yxcELF8FZ2Lcwf1FAqDURyomUYPhpWHoKYZpuP9JrtcxXup6z9uXksibL6fBLn0OIl8k_3Kao">
</div>
<div>
<p class="font-headline-md text-headline-md text-text-primary">JetBlue</p>
<span class="px-2 py-0.5 rounded bg-tertiary/20 text-tertiary text-[10px] font-bold tracking-widest uppercase">Cheapest</span>
</div>
</div>
<div class="flex-1 w-full md:px-8 flex items-center gap-6">
<div class="text-center">
<p class="font-label-mono text-label-mono text-text-primary">10:15 AM</p>
<p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">JFK</p>
</div>
<div class="flex-1 flex flex-col items-center gap-2">
<p class="text-[11px] font-label-mono text-on-surface-variant">8h 15m</p>
<div class="h-[2px] w-full bg-border relative rounded-full">
<div class="absolute left-1/2 -translate-x-1/2 -top-[3px] w-2 h-2 rounded-full border-2 border-surface bg-on-surface-variant"></div>
</div>
<p class="text-[11px] font-label-mono text-secondary">1 stop (DFW)</p>
</div>
<div class="text-center">
<p class="font-label-mono text-label-mono text-text-primary">04:30 PM</p>
<p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">LAX</p>
</div>
</div>
<div class="w-full md:w-1/4 flex flex-row md:flex-col items-center md:items-end justify-between md:justify-center gap-4 md:border-l border-border md:pl-6">
<div class="text-right">
<p class="font-price-display text-price-display text-text-primary">$245</p>
<p class="text-[12px] text-on-surface-variant">Round trip</p>
</div>
<button class="bg-surface-variant text-text-primary border border-border font-label-mono text-label-mono px-6 py-2.5 rounded-lg active:scale-95 transition-transform hover:bg-on-secondary-fixed-variant" style="opacity: 0;">Book</button>
</div>
</div>
</div>
<!-- Card 3: Fastest -->
<div class="glass-panel rounded-xl overflow-hidden hover:bg-surface-hover transition-all duration-200 group relative" style="box-shadow: none;">
<div class="absolute top-0 left-0 w-1 h-full bg-primary-container"></div>
<div class="p-5 md:p-6 flex flex-col md:flex-row items-center gap-6">
<div class="flex items-center gap-4 w-full md:w-1/4">
<div class="w-12 h-12 rounded-lg bg-white flex items-center justify-center p-2">
<img alt="United" class="w-full object-contain" data-alt="Classic United Airlines logo featuring its globe icon in deep blue, rendered on a professional white card background with sharp details and premium finish for a high-performance travel search experience." src="https://lh3.googleusercontent.com/aida-public/AB6AXuCWeuO2mGBnYbrn1YMzC1L1ERhdqhsMpTqggjsR64R9xj1hd9DEpKrQBHX0t55CsLfw6hhNpfRqGv7xMqJnbz7NN4cn44ei4CuLZMNnZBc3vDbGRl0DACtktV_U8VP1MEOdSwZXMqq-DxlMU8SdeyW_d_T85vLTgLNCieMv0uW2DnA6wWpXlfXzmQRUzPGx52C4EhYunF9dfmqEyoWnwf0zkUXQY51JopCxEI3-iHSKdmk3paM7fdix0xSdZ6C1ClcgCA1O9jCP_es">
</div>
<div>
<p class="font-headline-md text-headline-md text-text-primary">United</p>
<span class="px-2 py-0.5 rounded bg-primary-container/20 text-primary text-[10px] font-bold tracking-widest uppercase">Fastest</span>
</div>
</div>
<div class="flex-1 w-full md:px-8 flex items-center gap-6">
<div class="text-center">
<p class="font-label-mono text-label-mono text-text-primary">07:00 AM</p>
<p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">JFK</p>
</div>
<div class="flex-1 flex flex-col items-center gap-2">
<p class="text-[11px] font-label-mono text-on-surface-variant">6h 20m</p>
<div class="flight-path-arc w-full opacity-50"></div>
<p class="text-[11px] font-label-mono text-tertiary">Nonstop</p>
</div>
<div class="text-center">
<p class="font-label-mono text-label-mono text-text-primary">10:20 AM</p>
<p class="text-[12px] text-on-surface-variant uppercase tracking-tighter">LAX</p>
</div>
</div>
<div class="w-full md:w-1/4 flex flex-row md:flex-col items-center md:items-end justify-between md:justify-center gap-4 md:border-l border-border md:pl-6">
<div class="text-right">
<p class="font-price-display text-price-display text-text-primary">$315</p>
<p class="text-[12px] text-on-surface-variant">Round trip</p>
</div>
<button class="bg-surface-variant text-text-primary border border-border font-label-mono text-label-mono px-6 py-2.5 rounded-lg active:scale-95 transition-transform hover:bg-on-secondary-fixed-variant">Book</button>
</div>
</div>
</div>
</div>
<!-- Pagination / Load More -->
<div class="mt-12 flex justify-center">
<button class="flex items-center gap-2 px-8 py-3 rounded-full border border-border hover:bg-surface-hover text-on-surface-variant font-label-mono text-label-mono transition-all">
                Load more flights
                <span class="material-symbols-outlined text-sm">expand_more</span>
</button>
</div>
</main>
<!-- Bottom Navigation Shell (Mobile) -->
<nav class="md:hidden fixed bottom-0 w-full z-50 backdrop-blur-md bg-glass-bg border-t border-border flex justify-around items-center px-4 py-2 pb-safe shadow-lg">
<!-- Search Active -->
<a class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-3 py-1 transition-transform active:scale-90" href="#">
<span class="material-symbols-outlined" style="font-variation-settings: 'FILL' 1;">search</span>
<span class="font-label-mono text-[10px] mt-0.5">Search</span>
</a>
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90" href="#">
<span class="material-symbols-outlined">luggage</span>
<span class="font-label-mono text-[10px] mt-0.5">Trips</span>
</a>
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90" href="#">
<span class="material-symbols-outlined">group</span>
<span class="font-label-mono text-[10px] mt-0.5">Friends</span>
</a>
<a class="flex flex-col items-center justify-center text-on-surface-variant hover:text-primary transition-all active:scale-90" href="#">
<span class="material-symbols-outlined">settings</span>
<span class="font-label-mono text-[10px] mt-0.5">Settings</span>
</a>
</nav>
<script>
        // Micro-interactions for hover states
        document.querySelectorAll('.glass-panel').forEach(panel => {
            panel.addEventListener('mouseenter', () => {
                panel.style.boxShadow = '0 8px 32px rgba(0, 0, 0, 0.4)';
            });
            panel.addEventListener('mouseleave', () => {
                panel.style.boxShadow = 'none';
            });
        });
    </script>


</body></html>

______________________
<!DOCTYPE html>

<html class="dark" lang="en"><head>
<meta charset="utf-8"/>
<meta content="width=device-width, initial-scale=1.0, viewport-fit=cover" name="viewport"/>
<title>Soar - Flight Details &amp; Booking</title>
<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600&amp;family=JetBrains+Mono:wght@500;600&amp;family=Geist:wght@600;700;800&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<style>
        body {
            background-color: #131317;
            color: #e4e1e7;
            -webkit-tap-highlight-color: transparent;
        }
        .glass-panel {
            background: rgba(20, 20, 24, 0.7);
            backdrop-filter: blur(12px);
            border: 1px solid rgba(255, 255, 255, 0.08);
        }
        .safe-bottom {
            padding-bottom: env(safe-area-inset-bottom);
        }
        .progress-step-active {
            width: 24px;
            background: #adc6ff;
            transition: all 0.3s ease;
        }
        .custom-scrollbar::-webkit-scrollbar {
            width: 4px;
        }
        .custom-scrollbar::-webkit-scrollbar-track {
            background: transparent;
        }
        .custom-scrollbar::-webkit-scrollbar-thumb {
            background: rgba(255, 255, 255, 0.1);
            border-radius: 10px;
        }
    </style>
<script id="tailwind-config">
        tailwind.config = {
          darkMode: "class",
          theme: {
            extend: {
              "colors": {
                      "secondary-fixed": "#e4e1e7",
                      "surface-container": "#1f1f24",
                      "secondary": "#c8c5cb",
                      "on-tertiary-fixed-variant": "#005321",
                      "glass-bg": "rgba(20, 20, 24, 0.7)",
                      "on-tertiary": "#003915",
                      "inverse-on-surface": "#303034",
                      "text-primary": "#ffffff",
                      "on-primary-fixed-variant": "#004395",
                      "outline": "#8c909f",
                      "on-error-container": "#ffdad6",
                      "surface-variant": "#353439",
                      "inverse-primary": "#005ac2",
                      "border": "rgba(255, 255, 255, 0.08)",
                      "surface-container-low": "#1b1b1f",
                      "error": "#ffb4ab",
                      "tertiary": "#4ae176",
                      "on-primary-fixed": "#001a42",
                      "tertiary-fixed-dim": "#4ae176",
                      "on-secondary": "#303034",
                      "primary-fixed": "#d8e2ff",
                      "surface-bright": "#39393d",
                      "surface-dim": "#131317",
                      "on-tertiary-container": "#003111",
                      "surface-container-lowest": "#0e0e12",
                      "tertiary-fixed": "#6bff8f",
                      "surface-container-high": "#2a292e",
                      "on-tertiary-fixed": "#002109",
                      "on-surface": "#e4e1e7",
                      "on-background": "#e4e1e7",
                      "on-surface-variant": "#c2c6d6",
                      "on-secondary-container": "#b6b4ba",
                      "surface-tint": "#adc6ff",
                      "on-error": "#690005",
                      "surface-container-highest": "#353439",
                      "primary-fixed-dim": "#adc6ff",
                      "error-container": "#93000a",
                      "inverse-surface": "#e4e1e7",
                      "on-secondary-fixed-variant": "#47464b",
                      "surface-hover": "#1a1a20",
                      "on-primary-container": "#00285d",
                      "on-primary": "#002e6a",
                      "background": "#131317",
                      "text-secondary": "rgba(255, 255, 255, 0.60)",
                      "on-secondary-fixed": "#1b1b1f",
                      "surface": "#141418",
                      "tertiary-container": "#00a74b",
                      "outline-variant": "#424754",
                      "secondary-fixed-dim": "#c8c5cb",
                      "primary": "#adc6ff",
                      "secondary-container": "#47464b",
                      "primary-container": "#4d8eff"
              },
              "borderRadius": {
                      "DEFAULT": "0.25rem",
                      "lg": "0.5rem",
                      "xl": "0.75rem",
                      "full": "9999px"
              },
              "spacing": {
                      "gutter": "24px",
                      "margin-mobile": "16px",
                      "stack-unit": "4px",
                      "container-max": "1200px"
              },
              "fontFamily": {
                      "body-md": ["Inter"],
                      "price-display": ["JetBrains Mono"],
                      "headline-md": ["Geist"],
                      "display-lg": ["Geist"],
                      "label-mono": ["JetBrains Mono"],
                      "body-sm": ["Inter"],
                      "headline-lg-mobile": ["Geist"],
                      "body-lg": ["Inter"],
                      "headline-lg": ["Geist"]
              },
              "fontSize": {
                      "body-md": ["16px", {"lineHeight": "24px", "fontWeight": "400"}],
                      "price-display": ["20px", {"lineHeight": "24px", "fontWeight": "600"}],
                      "headline-md": ["24px", {"lineHeight": "32px", "fontWeight": "600"}],
                      "display-lg": ["48px", {"lineHeight": "56px", "letterSpacing": "-0.04em", "fontWeight": "700"}],
                      "label-mono": ["14px", {"lineHeight": "20px", "letterSpacing": "0.02em", "fontWeight": "500"}],
                      "body-sm": ["14px", {"lineHeight": "20px", "fontWeight": "400"}],
                      "headline-lg-mobile": ["24px", {"lineHeight": "32px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                      "body-lg": ["18px", {"lineHeight": "28px", "fontWeight": "400"}],
                      "headline-lg": ["32px", {"lineHeight": "40px", "letterSpacing": "-0.02em", "fontWeight": "600"}]
              }
            },
          },
        }
    </script>
<style>
    body {
      min-height: max(884px, 100dvh);
    }
  </style>
</head>
<body class="font-body-md overflow-hidden bg-background h-screen flex flex-col">
<!-- Top Navigation Header -->
<header class="fixed top-0 w-full z-50 backdrop-blur-md bg-glass-bg border-b border-border shadow-sm flex items-center justify-between px-margin-mobile h-16">
<div class="flex items-center gap-4">
<button class="material-symbols-outlined text-primary active:scale-95 transition-transform" data-icon="close" onclick="closeSheet()">close</button>
<h1 class="font-headline-lg-mobile text-headline-lg-mobile text-primary tracking-tighter">Soar</h1>
</div>
<div class="flex items-center gap-2">
<span class="font-label-mono text-label-mono text-on-surface-variant">Roundtrip</span>
<span class="material-symbols-outlined text-on-surface-variant" data-icon="sync_alt">sync_alt</span>
</div>
</header>
<!-- Main Canvas Area (Scrollable) -->
<main class="flex-1 mt-16 pb-24 overflow-y-auto custom-scrollbar">
<!-- Flight Summary Backdrop -->
<section class="p-margin-mobile">
<div class="glass-panel rounded-xl p-4 mb-6">
<div class="flex justify-between items-center mb-4">
<div class="flex items-center gap-3">
<div class="w-10 h-10 rounded-full bg-primary/10 flex items-center justify-center">
<span class="material-symbols-outlined text-primary" data-icon="flight_takeoff">flight_takeoff</span>
</div>
<div>
<p class="font-headline-md text-headline-md text-primary">JFK → LAX</p>
<p class="font-body-sm text-body-sm text-on-surface-variant">DL123 • Boeing 737</p>
</div>
</div>
<p class="font-price-display text-price-display text-primary">$297</p>
</div>
<!-- Flight Segment Map Animation Area -->
<div class="relative h-40 w-full rounded-lg overflow-hidden bg-surface-container mb-4">
<div class="absolute inset-0 flex items-center justify-between px-8">
<div class="text-center z-10">
<p class="font-label-mono text-label-mono text-primary">JFK</p>
<p class="font-body-sm text-body-sm text-on-surface-variant">08:00 AM</p>
</div>
<div class="flex-1 mx-4 relative">
<div class="h-px bg-border w-full relative">
<span class="material-symbols-outlined absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 text-primary rotate-90" data-icon="flight">flight</span>
</div>
</div>
<div class="text-center z-10">
<p class="font-label-mono text-label-mono text-primary">LAX</p>
<p class="font-body-sm text-body-sm text-on-surface-variant">11:30 AM</p>
</div>
</div>
</div>
<div class="space-y-3">
<div class="flex justify-between border-b border-border/50 pb-2">
<span class="text-on-surface-variant text-body-sm font-body-sm">Terminal</span>
<span class="text-primary text-body-sm font-body-sm">T4 → T5</span>
</div>
<div class="flex justify-between border-b border-border/50 pb-2">
<span class="text-on-surface-variant text-body-sm font-body-sm">Flight Duration</span>
<span class="text-primary text-body-sm font-body-sm">6h 30m</span>
</div>
</div>
</div>
<!-- Booking Form Section -->
<div class="space-y-6" id="bookingSection">
<!-- Progress Indicator -->
<div class="flex items-center justify-between px-2">
<div class="flex flex-col gap-1 items-center">
<div class="h-1 w-12 bg-primary rounded-full"></div>
<span class="text-[10px] font-label-mono text-primary">Details</span>
</div>
<div class="flex flex-col gap-1 items-center">
<div class="h-1 w-12 bg-surface-variant rounded-full"></div>
<span class="text-[10px] font-label-mono text-on-surface-variant">Seats</span>
</div>
<div class="flex flex-col gap-1 items-center">
<div class="h-1 w-12 bg-surface-variant rounded-full"></div>
<span class="text-[10px] font-label-mono text-on-surface-variant">Bags</span>
</div>
<div class="flex flex-col gap-1 items-center">
<div class="h-1 w-12 bg-surface-variant rounded-full"></div>
<span class="text-[10px] font-label-mono text-on-surface-variant">Payment</span>
</div>
</div>
<div class="glass-panel rounded-xl p-6 space-y-8">
<h2 class="font-headline-md text-headline-md text-primary">Passenger Details</h2>
<div class="space-y-6">
<!-- Name Field -->
<div class="group">
<label class="block text-label-mono text-on-surface-variant mb-2 ml-1 font-body-sm">Full Name</label>
<input class="w-full bg-transparent border-b border-border focus:border-primary focus:ring-0 text-body-lg font-body-lg text-primary placeholder:text-surface-variant transition-colors py-2 outline-none font-body-md" placeholder="John Doe" type="text"/>
</div>
<div class="grid grid-cols-2 gap-4">
<div class="group">
<label class="block text-label-mono text-on-surface-variant mb-2 ml-1 font-body-sm">Date of Birth</label>
<input class="w-full bg-transparent border-b border-border focus:border-primary focus:ring-0 text-body-md font-body-md text-primary transition-colors py-2 outline-none appearance-none" type="date"/>
</div>
<div class="group">
<label class="block text-label-mono text-on-surface-variant mb-2 ml-1 font-body-sm">Gender</label>
<select class="w-full bg-transparent border-b border-border focus:border-primary focus:ring-0 text-body-md font-body-md text-primary transition-colors py-2 outline-none">
<option class="bg-surface-dim">Select</option>
<option class="bg-surface-dim">Male</option>
<option class="bg-surface-dim">Female</option>
<option class="bg-surface-dim">Other</option>
</select>
</div>
</div>
<div class="group">
<label class="block text-label-mono text-on-surface-variant mb-2 ml-1 font-body-sm">Frequent Flyer #</label>
<input class="w-full bg-transparent border-b border-border focus:border-primary focus:ring-0 text-body-lg font-body-lg text-primary placeholder:text-surface-variant transition-colors py-2 outline-none font-body-md" placeholder="Optional" type="text"/>
</div>
</div>
<div class="pt-4 space-y-6 border-t border-border/30">
<h2 class="font-headline-md text-headline-md text-primary">Contact Information</h2>
<div class="group">
<label class="block text-label-mono text-on-surface-variant mb-2 ml-1 font-body-sm">Email Address</label>
<input class="w-full bg-transparent border-b border-border focus:border-primary focus:ring-0 text-body-lg font-body-lg text-primary placeholder:text-surface-variant transition-colors py-2 outline-none font-body-md" placeholder="john.doe@sky.com" type="email"/>
</div>
<div class="group">
<label class="block text-label-mono text-on-surface-variant mb-2 ml-1 font-body-sm">Phone Number</label>
<input class="w-full bg-transparent border-b border-border focus:border-primary focus:ring-0 text-body-lg font-body-lg text-primary placeholder:text-surface-variant transition-colors py-2 outline-none font-body-md" placeholder="+1 (555) 000-0000" type="tel"/>
</div>
</div>
</div>
</div>
</section>
</main>
<!-- Bottom Action Sheet (Contextual) -->
<div class="fixed bottom-0 w-full z-50 transform translate-y-0 transition-transform duration-500 ease-in-out" id="priceSheet">
<div class="glass-panel rounded-t-3xl p-6 safe-bottom shadow-lg">
<div class="w-12 h-1 bg-surface-variant rounded-full mx-auto mb-6"></div>
<div class="space-y-4 mb-8">
<div class="flex justify-between items-center">
<span class="font-body-md text-body-md text-on-surface-variant">Base Fare</span>
<span class="font-price-display text-price-display text-primary">$240.00</span>
</div>
<div class="flex justify-between items-center">
<span class="font-body-md text-body-md text-on-surface-variant">Taxes &amp; Fees</span>
<span class="font-price-display text-price-display text-primary">$57.00</span>
</div>
<div class="flex justify-between items-center pt-4 border-t border-border">
<span class="font-headline-md text-headline-md text-primary">Total Price</span>
<span class="font-headline-md text-headline-md text-primary">$297.00</span>
</div>
</div>
<button class="w-full py-4 bg-primary text-on-primary font-headline-md text-headline-md rounded-xl active:scale-95 transition-all shadow-lg shadow-primary/20" onclick="proceedToSeats()">
                Continue to Seats
            </button>
</div>
</div>
<!-- Background Atmospheric Effect -->
<div class="fixed inset-0 pointer-events-none -z-10">
<div class="absolute top-0 right-0 w-[500px] h-[500px] bg-primary/5 blur-[120px] rounded-full"></div>
<div class="absolute bottom-0 left-0 w-[300px] h-[300px] bg-tertiary/5 blur-[100px] rounded-full"></div>
</div>
<script>
        function closeSheet() {
            // Animation logic for closing
            const sheet = document.getElementById('priceSheet');
            sheet.classList.add('translate-y-full');
            setTimeout(() => {
                // Logic to go back
                console.log('Navigating back...');
            }, 300);
        }

        function proceedToSeats() {
            // Trigger visual feedback
            const btn = event.currentTarget;
            btn.innerHTML = '<span class="material-symbols-outlined animate-spin" data-icon="progress_activity">progress_activity</span>';
            
            setTimeout(() => {
                alert('Moving to Seat Selection...');
                btn.innerHTML = 'Continue to Seats';
            }, 1000);
        }

        // Handle scroll behavior for the sheet
        let lastScrollTop = 0;
        const mainCanvas = document.querySelector('main');
        const priceSheet = document.getElementById('priceSheet');

        mainCanvas.addEventListener('scroll', () => {
            let st = mainCanvas.scrollTop;
            if (st > lastScrollTop) {
                // Scrolling down - could hide micro-elements if needed
            } else {
                // Scrolling up
            }
            lastScrollTop = st;
        });
    </script>
</body></html>

__________
<!DOCTYPE html>

<html class="dark" lang="en"><head>
<meta charset="utf-8"/>
<meta content="width=device-width, initial-scale=1.0" name="viewport"/>
<title>SOAR - 'Been' Tracker</title>
<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Geist:wght@400;600;700&amp;family=Inter:wght@400;500&amp;family=JetBrains+Mono:wght@500;600&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<script id="tailwind-config">
        tailwind.config = {
            darkMode: "class",
            theme: {
                extend: {
                    "colors": {
                        "outline": "#8c909f",
                        "on-error-container": "#ffdad6",
                        "on-primary-fixed-variant": "#004395",
                        "surface-container-low": "#1b1b1f",
                        "border": "rgba(255, 255, 255, 0.08)",
                        "surface-variant": "#353439",
                        "inverse-primary": "#005ac2",
                        "secondary": "#c8c5cb",
                        "surface-container": "#1f1f24",
                        "secondary-fixed": "#e4e1e7",
                        "text-primary": "#ffffff",
                        "on-tertiary": "#003915",
                        "inverse-on-surface": "#303034",
                        "on-tertiary-fixed-variant": "#005321",
                        "glass-bg": "rgba(20, 20, 24, 0.7)",
                        "surface-bright": "#39393d",
                        "primary-fixed": "#d8e2ff",
                        "on-secondary": "#303034",
                        "surface-dim": "#131317",
                        "error": "#ffb4ab",
                        "tertiary-fixed-dim": "#4ae176",
                        "on-primary-fixed": "#001a42",
                        "tertiary": "#4ae176",
                        "surface-tint": "#adc6ff",
                        "on-secondary-container": "#b6b4ba",
                        "on-surface-variant": "#c2c6d6",
                        "inverse-surface": "#e4e1e7",
                        "error-container": "#93000a",
                        "primary-fixed-dim": "#adc6ff",
                        "surface-container-highest": "#353439",
                        "on-error": "#690005",
                        "on-tertiary-container": "#003111",
                        "on-background": "#e4e1e7",
                        "on-surface": "#e4e1e7",
                        "on-tertiary-fixed": "#002109",
                        "surface-container-high": "#2a292e",
                        "tertiary-fixed": "#6bff8f",
                        "surface-container-lowest": "#0e0e12",
                        "primary": "#adc6ff",
                        "secondary-fixed-dim": "#c8c5cb",
                        "primary-container": "#4d8eff",
                        "secondary-container": "#47464b",
                        "on-secondary-fixed": "#1b1b1f",
                        "text-secondary": "rgba(255, 255, 255, 0.60)",
                        "background": "#131317",
                        "on-primary-container": "#00285d",
                        "on-primary": "#002e6a",
                        "surface-hover": "#1a1a20",
                        "on-secondary-fixed-variant": "#47464b",
                        "outline-variant": "#424754",
                        "tertiary-container": "#00a74b",
                        "surface": "#141418"
                    },
                    "borderRadius": {
                        "DEFAULT": "0.25rem",
                        "lg": "0.5rem",
                        "xl": "0.75rem",
                        "full": "9999px"
                    },
                    "spacing": {
                        "gutter": "24px",
                        "stack-unit": "4px",
                        "margin-mobile": "16px",
                        "container-max": "1200px"
                    },
                    "fontFamily": {
                        "body-lg": ["Inter"],
                        "headline-lg": ["Geist"],
                        "body-md": ["Inter"],
                        "body-sm": ["Inter"],
                        "headline-lg-mobile": ["Geist"],
                        "price-display": ["JetBrains Mono"],
                        "headline-md": ["Geist"],
                        "display-lg": ["Geist"],
                        "label-mono": ["JetBrains Mono"]
                    },
                    "fontSize": {
                        "body-lg": ["18px", {"lineHeight": "28px", "fontWeight": "400"}],
                        "headline-lg": ["32px", {"lineHeight": "40px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                        "body-md": ["16px", {"lineHeight": "24px", "fontWeight": "400"}],
                        "body-sm": ["14px", {"lineHeight": "20px", "fontWeight": "400"}],
                        "headline-lg-mobile": ["24px", {"lineHeight": "32px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                        "price-display": ["20px", {"lineHeight": "24px", "fontWeight": "600"}],
                        "headline-md": ["24px", {"lineHeight": "32px", "fontWeight": "600"}],
                        "display-lg": ["48px", {"lineHeight": "56px", "letterSpacing": "-0.04em", "fontWeight": "700"}],
                        "label-mono": ["14px", {"lineHeight": "20px", "letterSpacing": "0.02em", "fontWeight": "500"}]
                    }
                }
            }
        }
    </script>
<style>
        body { background-color: #0a0a0e; color: #ffffff; }
        .glass-panel { background: rgba(20, 20, 24, 0.7); backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px); border: 1px solid rgba(255, 255, 255, 0.08); }
        .glass-panel-hover:hover { background: #1a1a20; border-color: rgba(255, 255, 255, 0.12); transform: translateY(-2px); transition: all 200ms ease-out; }
    </style>
<style>
    body {
      min-height: max(884px, 100dvh);
    }
  </style>
  </head>
<body class="antialiased min-h-screen flex flex-col font-body-md text-body-md pb-24 md:pb-0">
<!-- TopAppBar -->
<header class="fixed top-0 w-full z-50 backdrop-blur-xl border-b border-white/10 shadow-sm bg-glass-bg flex justify-between items-center px-gutter h-16 w-full">
<button class="text-primary hover:bg-surface-hover transition-colors duration-200 active:scale-95 p-2 rounded-full flex items-center justify-center">
<span class="material-symbols-outlined" style="font-variation-settings: 'FILL' 1;">auto_awesome</span>
</button>
<h1 class="font-headline-md text-headline-md font-bold tracking-tighter text-primary">SOAR</h1>
<button class="text-on-surface-variant hover:bg-surface-hover transition-colors duration-200 active:scale-95 p-1 rounded-full overflow-hidden border border-white/10">
<img alt="User profile avatar" class="w-8 h-8 rounded-full object-cover" data-alt="A professional headshot of a frequent traveler in a modern airport lounge. Soft, natural lighting. Dark, Aero-Precision aesthetic." src="https://lh3.googleusercontent.com/aida-public/AB6AXuB3_ikQU0r7e-WOcdV6IvK-UycxcnIUYTyS2F8_jQWS559LtfGZmVgXUGZhdCY0rqKX07LAyojS9O2i7Ojbbb2ju6q1EVOy36wu8bSYfVz79cqnEFNDtqiPnzD99F2EjgujIhn2pw3yd-PNbFjo5ei73DgOA07DpiG4Bx1_IltAgwYHhAjT2v2ZPig4ugj_aRffkEt5PqXA6fJ51LEnBFIGQsuAhDdyMgaQGPeOrkWCmrYVDdg_HJKn2aUt3dpjjgbWntUIJq8oyWg"/>
</button>
</header>
<!-- Main Content -->
<main class="flex-grow pt-20 px-margin-mobile md:px-gutter max-w-container-max mx-auto w-full flex flex-col gap-6 md:gap-8 mt-4">
<!-- Header & Title -->
<div class="flex flex-col gap-1">
<h2 class="font-headline-lg-mobile text-headline-lg-mobile md:font-headline-lg md:text-headline-lg text-text-primary">Travel Footprint</h2>
<p class="font-body-md text-body-md text-text-secondary">Your global journey tracked with precision.</p>
</div>
<!-- Map Section -->
<section class="w-full h-64 md:h-96 rounded-xl glass-panel overflow-hidden relative shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
<img alt="World Map with flight routes" class="w-full h-full object-cover opacity-60 mix-blend-luminosity" data-alt="A stylized, highly detailed dark mode world map with glowing coral and primary blue flight route arcs. The map evokes a high-tech command center or 'cockpit' aesthetic, characteristic of the Aero-Precision design system. Shallow depth of field, dramatic contrast, and subtle neon highlights." data-location="World" src="https://lh3.googleusercontent.com/aida-public/AB6AXuDFzWmNTvQusbu8P3jNsab8_olS_iCJDVpnCL5BriaF4aR70eWloRPd5C33roV9S6jsdHhRcHFMeWrc-N_GYhDoIpd930g_surjDFOZqvvsPpsDrMn2MADqWT5qMu3qck11jVdV4m3TERXo44YMCDvHMcLZk2RGPxSyuVcB5RgOOf3aG4ZQtyXCp1tUzYN5YdOJIc4Eu9CU5s4lFpv0UyDvaeQB5jZfa1OzOywNHEhpSc_7n6FHuGVEOfB71fFC2PZI7buGhL1A7_4"/>
<div class="absolute inset-0 bg-gradient-to-t from-background via-transparent to-transparent"></div>
<!-- Overlay Stats on Map -->
<div class="absolute bottom-4 left-4 right-4 flex justify-between items-end">
<div class="flex gap-2">
<span class="px-3 py-1 rounded-full bg-primary/10 border border-primary/20 text-primary font-label-mono text-label-mono text-xs backdrop-blur-md">Live Tracking</span>
</div>
</div>
</section>
<!-- Key Statistics -->
<section class="grid grid-cols-3 gap-4 md:gap-6">
<div class="glass-panel p-4 md:p-6 rounded-xl flex flex-col items-center justify-center text-center gap-2">
<span class="material-symbols-outlined text-outline mb-1">public</span>
<div class="font-price-display text-price-display text-primary">14</div>
<div class="font-label-mono text-label-mono text-xs text-text-secondary uppercase">Countries</div>
</div>
<div class="glass-panel p-4 md:p-6 rounded-xl flex flex-col items-center justify-center text-center gap-2">
<span class="material-symbols-outlined text-outline mb-1">location_city</span>
<div class="font-price-display text-price-display text-primary">28</div>
<div class="font-label-mono text-label-mono text-xs text-text-secondary uppercase">Cities</div>
</div>
<div class="glass-panel p-4 md:p-6 rounded-xl flex flex-col items-center justify-center text-center gap-2">
<span class="material-symbols-outlined text-outline mb-1">flight</span>
<div class="font-price-display text-price-display text-primary">156k</div>
<div class="font-label-mono text-label-mono text-xs text-text-secondary uppercase">Miles</div>
</div>
</section>
<!-- Achievements & Recent Flights Layout -->
<div class="grid grid-cols-1 md:grid-cols-12 gap-6 pb-8">
<!-- Achievements -->
<section class="md:col-span-4 flex flex-col gap-4">
<h3 class="font-body-lg text-body-lg text-text-primary">Achievements</h3>
<div class="glass-panel glass-panel-hover p-4 rounded-xl flex items-center gap-4 cursor-pointer">
<div class="w-12 h-12 rounded-full bg-tertiary-container/20 flex items-center justify-center border border-tertiary-container/30">
<span class="material-symbols-outlined text-tertiary">workspace_premium</span>
</div>
<div>
<h4 class="font-body-md text-body-md text-text-primary font-medium">Global Nomad</h4>
<p class="font-body-sm text-body-sm text-text-secondary">Gold Tier Status</p>
</div>
</div>
<div class="glass-panel glass-panel-hover p-4 rounded-xl flex items-center gap-4 cursor-pointer">
<div class="w-12 h-12 rounded-full bg-primary-container/20 flex items-center justify-center border border-primary-container/30">
<span class="material-symbols-outlined text-primary">flight_takeoff</span>
</div>
<div>
<h4 class="font-body-md text-body-md text-text-primary font-medium">Transatlantic Pro</h4>
<p class="font-body-sm text-body-sm text-text-secondary">10+ Ocean Crossings</p>
</div>
</div>
</section>
<!-- Recently Visited -->
<section class="md:col-span-8 flex flex-col gap-4">
<h3 class="font-body-lg text-body-lg text-text-primary flex justify-between items-center">
                    Recently Visited
                    <button class="font-label-mono text-label-mono text-xs text-primary hover:text-primary-fixed-dim transition-colors">View All</button>
</h3>
<div class="flex flex-col gap-3">
<!-- Flight Log Item -->
<div class="glass-panel glass-panel-hover p-4 rounded-xl flex items-center justify-between cursor-pointer">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface flex items-center justify-center border border-white/5">
<span class="material-symbols-outlined text-text-primary text-sm">flight_land</span>
</div>
<div>
<h4 class="font-body-md text-body-md text-text-primary">Tokyo, Japan</h4>
<p class="font-body-sm text-body-sm text-text-secondary">Oct 12 - Oct 20</p>
</div>
</div>
<div class="text-right">
<div class="font-label-mono text-label-mono text-text-secondary text-xs">JAL</div>
<div class="font-label-mono text-label-mono text-text-secondary text-xs mt-1">NRT</div>
</div>
</div>
<!-- Flight Log Item -->
<div class="glass-panel glass-panel-hover p-4 rounded-xl flex items-center justify-between cursor-pointer">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface flex items-center justify-center border border-white/5">
<span class="material-symbols-outlined text-text-primary text-sm">flight_land</span>
</div>
<div>
<h4 class="font-body-md text-body-md text-text-primary">London, UK</h4>
<p class="font-body-sm text-body-sm text-text-secondary">Sep 05 - Sep 10</p>
</div>
</div>
<div class="text-right">
<div class="font-label-mono text-label-mono text-text-secondary text-xs">BA</div>
<div class="font-label-mono text-label-mono text-text-secondary text-xs mt-1">LHR</div>
</div>
</div>
<!-- Flight Log Item -->
<div class="glass-panel glass-panel-hover p-4 rounded-xl flex items-center justify-between cursor-pointer">
<div class="flex items-center gap-4">
<div class="w-10 h-10 rounded-lg bg-surface flex items-center justify-center border border-white/5">
<span class="material-symbols-outlined text-text-primary text-sm">flight_land</span>
</div>
<div>
<h4 class="font-body-md text-body-md text-text-primary">Singapore</h4>
<p class="font-body-sm text-body-sm text-text-secondary">Aug 15 - Aug 22</p>
</div>
</div>
<div class="text-right">
<div class="font-label-mono text-label-mono text-text-secondary text-xs">SIA</div>
<div class="font-label-mono text-label-mono text-text-secondary text-xs mt-1">SIN</div>
</div>
</div>
</div>
</section>
</div>
</main>
<!-- BottomNavBar (Mobile Only) -->
<nav class="md:hidden fixed bottom-0 w-full z-50 pb-safe backdrop-blur-xl border-t border-white/10 shadow-lg bg-glass-bg flex justify-around items-center h-20 px-4">
<a class="flex flex-col items-center justify-center text-outline hover:text-primary-fixed-dim transition-all active:scale-90 duration-200" href="#">
<span class="material-symbols-outlined">search</span>
<span class="font-label-mono text-label-mono text-[10px] mt-1">Search</span>
</a>
<a class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-4 py-1 hover:text-primary-fixed-dim transition-all active:scale-90 duration-200" href="#">
<span class="material-symbols-outlined" style="font-variation-settings: 'FILL' 1;">flight_takeoff</span>
<span class="font-label-mono text-label-mono text-[10px] mt-1">Trips</span>
</a>
<a class="flex flex-col items-center justify-center text-outline hover:text-primary-fixed-dim transition-all active:scale-90 duration-200" href="#">
<span class="material-symbols-outlined">group</span>
<span class="font-label-mono text-label-mono text-[10px] mt-1">Friends</span>
</a>
<a class="flex flex-col items-center justify-center text-outline hover:text-primary-fixed-dim transition-all active:scale-90 duration-200" href="#">
<span class="material-symbols-outlined">settings</span>
<span class="font-label-mono text-label-mono text-[10px] mt-1">Settings</span>
</a>
</nav>
</body></html>

__________________________________________

<!DOCTYPE html>

<html class="dark" lang="en"><head>
<meta charset="utf-8"/>
<meta content="width=device-width, initial-scale=1.0" name="viewport"/>
<title>SOAR - October Deals</title>
<script src="https://cdn.tailwindcss.com?plugins=forms,container-queries"></script>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Geist:wght@400;600;700&amp;family=Inter:wght@400;500;600&amp;family=JetBrains+Mono:wght@500;600&amp;display=swap" rel="stylesheet"/>
<link href="https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined:wght,FILL@100..700,0..1&amp;display=swap" rel="stylesheet"/>
<script id="tailwind-config">
      tailwind.config = {
        darkMode: "class",
        theme: {
          extend: {
            "colors": {
                    "outline": "#8c909f",
                    "on-error-container": "#ffdad6",
                    "on-primary-fixed-variant": "#004395",
                    "surface-container-low": "#1b1b1f",
                    "border": "rgba(255, 255, 255, 0.08)",
                    "surface-variant": "#353439",
                    "inverse-primary": "#005ac2",
                    "secondary": "#c8c5cb",
                    "surface-container": "#1f1f24",
                    "secondary-fixed": "#e4e1e7",
                    "text-primary": "#ffffff",
                    "on-tertiary": "#003915",
                    "inverse-on-surface": "#303034",
                    "on-tertiary-fixed-variant": "#005321",
                    "glass-bg": "rgba(20, 20, 24, 0.7)",
                    "surface-bright": "#39393d",
                    "primary-fixed": "#d8e2ff",
                    "on-secondary": "#303034",
                    "surface-dim": "#131317",
                    "error": "#ffb4ab",
                    "tertiary-fixed-dim": "#4ae176",
                    "on-primary-fixed": "#001a42",
                    "tertiary": "#4ae176",
                    "surface-tint": "#adc6ff",
                    "on-secondary-container": "#b6b4ba",
                    "on-surface-variant": "#c2c6d6",
                    "inverse-surface": "#e4e1e7",
                    "error-container": "#93000a",
                    "primary-fixed-dim": "#adc6ff",
                    "surface-container-highest": "#353439",
                    "on-error": "#690005",
                    "on-tertiary-container": "#003111",
                    "on-background": "#e4e1e7",
                    "on-surface": "#e4e1e7",
                    "on-tertiary-fixed": "#002109",
                    "surface-container-high": "#2a292e",
                    "tertiary-fixed": "#6bff8f",
                    "surface-container-lowest": "#0e0e12",
                    "primary": "#adc6ff",
                    "secondary-fixed-dim": "#c8c5cb",
                    "primary-container": "#4d8eff",
                    "secondary-container": "#47464b",
                    "on-secondary-fixed": "#1b1b1f",
                    "text-secondary": "rgba(255, 255, 255, 0.60)",
                    "background": "#131317",
                    "on-primary-container": "#00285d",
                    "on-primary": "#002e6a",
                    "surface-hover": "#1a1a20",
                    "on-secondary-fixed-variant": "#47464b",
                    "outline-variant": "#424754",
                    "tertiary-container": "#00a74b",
                    "surface": "#141418"
            },
            "borderRadius": {
                    "DEFAULT": "0.25rem",
                    "lg": "0.5rem",
                    "xl": "0.75rem",
                    "full": "9999px"
            },
            "spacing": {
                    "gutter": "24px",
                    "stack-unit": "4px",
                    "margin-mobile": "16px",
                    "container-max": "1200px"
            },
            "fontFamily": {
                    "body-lg": ["Inter"],
                    "headline-lg": ["Geist"],
                    "body-md": ["Inter"],
                    "body-sm": ["Inter"],
                    "headline-lg-mobile": ["Geist"],
                    "price-display": ["JetBrains Mono"],
                    "headline-md": ["Geist"],
                    "display-lg": ["Geist"],
                    "label-mono": ["JetBrains Mono"]
            },
            "fontSize": {
                    "body-lg": ["18px", {"lineHeight": "28px", "fontWeight": "400"}],
                    "headline-lg": ["32px", {"lineHeight": "40px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                    "body-md": ["16px", {"lineHeight": "24px", "fontWeight": "400"}],
                    "body-sm": ["14px", {"lineHeight": "20px", "fontWeight": "400"}],
                    "headline-lg-mobile": ["24px", {"lineHeight": "32px", "letterSpacing": "-0.02em", "fontWeight": "600"}],
                    "price-display": ["20px", {"lineHeight": "24px", "fontWeight": "600"}],
                    "headline-md": ["24px", {"lineHeight": "32px", "fontWeight": "600"}],
                    "display-lg": ["48px", {"lineHeight": "56px", "letterSpacing": "-0.04em", "fontWeight": "700"}],
                    "label-mono": ["14px", {"lineHeight": "20px", "letterSpacing": "0.02em", "fontWeight": "500"}]
            }
          }
        }
      }
    </script>
<style>
        body {
            background-color: #0a0a0e;
            color: #ffffff;
        }
        .shimmer {
            background: linear-gradient(90deg, transparent, rgba(255,255,255,0.05), transparent);
            background-size: 200% 100%;
            animation: shimmer 2s infinite linear;
        }
        @keyframes shimmer {
            0% { background-position: -200% 0; }
            100% { background-position: 200% 0; }
        }
    </style>
<style>
    body {
      min-height: max(884px, 100dvh);
    }
  </style>
  </head>
<body class="antialiased min-h-screen flex flex-col pt-16 pb-20 md:pb-0">
<!-- TopAppBar -->
<header class="fixed top-0 w-full z-50 bg-glass-bg backdrop-blur-xl border-b border-white/10 shadow-sm flex justify-between items-center px-gutter h-16 w-full hidden md:flex">
<div class="flex items-center gap-4">
<span class="material-symbols-outlined text-primary text-2xl">auto_awesome</span>
<span class="font-headline-md text-headline-md font-bold tracking-tighter text-primary">SOAR</span>
</div>
<nav class="flex gap-8">
<a class="text-primary hover:bg-surface-hover transition-colors duration-200 active:scale-95 transition-transform flex flex-col items-center justify-center" href="#">
<span class="material-symbols-outlined mb-1">search</span>
<span class="font-label-mono text-label-mono text-xs">Search</span>
</a>
<a class="text-on-surface-variant hover:bg-surface-hover transition-colors duration-200 active:scale-95 transition-transform flex flex-col items-center justify-center" href="#">
<span class="material-symbols-outlined mb-1">flight_takeoff</span>
<span class="font-label-mono text-label-mono text-xs">Trips</span>
</a>
<a class="text-on-surface-variant hover:bg-surface-hover transition-colors duration-200 active:scale-95 transition-transform flex flex-col items-center justify-center" href="#">
<span class="material-symbols-outlined mb-1">group</span>
<span class="font-label-mono text-label-mono text-xs">Friends</span>
</a>
<a class="text-on-surface-variant hover:bg-surface-hover transition-colors duration-200 active:scale-95 transition-transform flex flex-col items-center justify-center" href="#">
<span class="material-symbols-outlined mb-1">settings</span>
<span class="font-label-mono text-label-mono text-xs">Settings</span>
</a>
</nav>
<div class="w-8 h-8 rounded-full bg-surface-container-high border border-border overflow-hidden">
<img alt="User Avatar" class="w-full h-full object-cover" data-alt="A close up portrait photo of a user avatar in a modern minimalist tech setting, subtly lit with a dark futuristic Aero-Precision aesthetic, deep blacks, subtle blue lighting." src="https://lh3.googleusercontent.com/aida-public/AB6AXuAOvNIYx9iE9EvBaHvBkl9RZWp2lKFZFlgQJQFVX2FibR78DwX3nf7jMHBsdZUd_ssuirxsZx5X9EpN9sNLZHO9_nqsC4pFjiqmiv188Vm5NIOIaeuSRCQ_H53WwyZuLUaVeTp3ygFQt_-E9NqDmWar-Q0xSYcZzvznxBqb11LxpOPMJZt2HYWGFpJfIs7292MY6ZWHBYGsGib9q73qdkG-pp0oxMTyXa5GKYUIP_fr1rI6HgU2Cu3Lvm8itT-2NlFctt_86_OLl6c"/>
</div>
</header>
<!-- Mobile Top Header (Fallback) -->
<header class="md:hidden fixed top-0 w-full z-50 bg-glass-bg backdrop-blur-xl border-b border-white/10 shadow-sm flex justify-between items-center px-4 h-16">
<div class="flex items-center gap-2">
<span class="material-symbols-outlined text-primary">auto_awesome</span>
<span class="font-headline-md text-headline-md font-bold tracking-tighter text-primary">SOAR</span>
</div>
<div class="w-8 h-8 rounded-full bg-surface-container-high border border-border overflow-hidden">
<img alt="User Avatar" class="w-full h-full object-cover" data-alt="A close up portrait photo of a user avatar in a modern minimalist tech setting, subtly lit with a dark futuristic Aero-Precision aesthetic, deep blacks, subtle blue lighting." src="https://lh3.googleusercontent.com/aida-public/AB6AXuCDbMZAmkpK6TGtqHPfG1hIu49pQLY7KcQSjFnPRSDzy-IMyEWOabA0nvpkHBZeqysD_RBi6PqwtXcN0I9UC6iaMSRkV92S-dcq03tJFSQl-CgikTfPhTp0oYlwWXFh166gKBV0iDhWf8harTme2WPq-pC4vh35UuI2PM8v58QIDD4RSq7dA2laZUPqiQAYN_UMq_hgkdtqHxpRf_OrQiKpxwaeV1MTaPVxNDeREgi6tsdDjhaquLz708-i4MWya7-UJZJutH7N1E4"/>
</div>
</header>
<main class="flex-grow w-full max-w-container-max mx-auto px-4 md:px-gutter mt-20 md:mt-8">
<!-- Search Context & Filters -->
<section class="mb-8">
<div class="flex flex-col md:flex-row md:items-center justify-between gap-4 mb-6">
<div>
<h1 class="font-headline-lg-mobile text-headline-lg-mobile md:font-headline-lg md:text-headline-lg text-text-primary mb-2">October Deals</h1>
<p class="font-body-sm text-body-sm text-text-secondary">Explore flexible dates from your home airport.</p>
</div>
<!-- Pill Filters -->
<div class="flex flex-wrap gap-2">
<button class="px-4 py-2 rounded-full border border-primary bg-primary/10 text-primary font-body-sm text-body-sm flex items-center gap-2 hover:bg-primary/20 transition-colors">
<span class="material-symbols-outlined" style="font-size: 18px;">calendar_month</span>
                        When: Oct
                    </button>
<button class="px-4 py-2 rounded-full border border-border bg-surface text-text-secondary font-body-sm text-body-sm flex items-center gap-2 hover:bg-surface-hover hover:text-text-primary transition-colors">
<span class="material-symbols-outlined" style="font-size: 18px;">flight_takeoff</span>
                        From: JFK
                    </button>
<button class="px-4 py-2 rounded-full border border-border bg-surface text-text-secondary font-body-sm text-body-sm flex items-center gap-2 hover:bg-surface-hover hover:text-text-primary transition-colors">
<span class="material-symbols-outlined" style="font-size: 18px;">timer</span>
                        Max 12h
                    </button>
</div>
</div>
<!-- Sorting & Price Trend -->
<div class="bg-surface border border-border rounded-xl p-4 flex flex-col md:flex-row items-center justify-between gap-4">
<div class="flex bg-surface-container-high rounded-lg p-1 w-full md:w-auto">
<button class="flex-1 md:w-32 py-1.5 px-3 rounded-md bg-surface-variant text-text-primary font-body-sm text-body-sm shadow-sm transition-all text-center">
                        Cheapest
                    </button>
<button class="flex-1 md:w-32 py-1.5 px-3 rounded-md text-text-secondary hover:text-text-primary font-body-sm text-body-sm transition-all text-center">
                        Best
                    </button>
<button class="flex-1 md:w-32 py-1.5 px-3 rounded-md text-text-secondary hover:text-text-primary font-body-sm text-body-sm transition-all text-center">
                        Fastest
                    </button>
</div>
<div class="flex items-center gap-3 text-right w-full md:w-auto justify-end">
<span class="font-body-sm text-body-sm text-text-secondary">Expected Price Range</span>
<div class="bg-surface-container-low border border-border rounded px-2 py-1 font-price-display text-price-display text-sm text-tertiary">
                        $180 - $347
                    </div>
</div>
</div>
</section>
<!-- Deal Cards Grid -->
<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6 mb-12">
<!-- Card 1 -->
<div class="group bg-surface border border-border rounded-xl overflow-hidden hover:bg-surface-hover hover:-translate-y-0.5 transition-all duration-200 cursor-pointer flex flex-col h-full shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
<div class="h-32 bg-surface-container-highest relative overflow-hidden">
<div class="absolute inset-0 bg-gradient-to-t from-surface to-transparent z-10"></div>
<!-- Placeholder for destination image -->
<div class="absolute inset-0 bg-surface-variant opacity-50"></div>
<div class="absolute top-3 right-3 z-20">
<span class="bg-tertiary/20 text-tertiary border border-tertiary/30 px-2 py-1 rounded text-xs font-label-mono flex items-center gap-1">
<span class="material-symbols-outlined" style="font-size: 14px;">notifications_active</span> Deal Alert
                        </span>
</div>
</div>
<div class="p-5 flex-grow flex flex-col">
<div class="flex justify-between items-start mb-4">
<div>
<h3 class="font-headline-md text-headline-md text-text-primary">Reykjavik</h3>
<p class="font-body-sm text-body-sm text-text-secondary">Oct 12 - Oct 19 • Nonstop</p>
</div>
<div class="w-8 h-8 rounded bg-surface-container-high border border-border flex items-center justify-center">
<span class="material-symbols-outlined text-primary" style="font-size: 20px;">airlines</span>
</div>
</div>
<div class="mt-auto pt-4 border-t border-border flex justify-between items-end">
<div>
<span class="block font-body-sm text-body-sm text-text-secondary line-through mb-0.5">$450</span>
<span class="font-price-display text-price-display text-2xl text-text-primary">$298</span>
</div>
<button class="bg-primary/10 hover:bg-primary/20 text-primary border border-primary/20 px-4 py-2 rounded-lg font-body-sm text-body-sm transition-colors">
                            View Deal
                        </button>
</div>
</div>
</div>
<!-- Card 2 -->
<div class="group bg-surface border border-border rounded-xl overflow-hidden hover:bg-surface-hover hover:-translate-y-0.5 transition-all duration-200 cursor-pointer flex flex-col h-full shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
<div class="h-32 bg-surface-container-highest relative overflow-hidden">
<div class="absolute inset-0 bg-gradient-to-t from-surface to-transparent z-10"></div>
<div class="absolute inset-0 bg-surface-variant opacity-50"></div>
<div class="absolute top-3 right-3 z-20">
<span class="bg-primary/20 text-primary border border-primary/30 px-2 py-1 rounded text-xs font-label-mono flex items-center gap-1">
<span class="material-symbols-outlined" style="font-size: 14px;">trending_down</span> Great Price
                        </span>
</div>
</div>
<div class="p-5 flex-grow flex flex-col">
<div class="flex justify-between items-start mb-4">
<div>
<h3 class="font-headline-md text-headline-md text-text-primary">Bogota</h3>
<p class="font-body-sm text-body-sm text-text-secondary">Oct 05 - Oct 12 • 1 Stop</p>
</div>
<div class="w-8 h-8 rounded bg-surface-container-high border border-border flex items-center justify-center">
<span class="material-symbols-outlined text-primary" style="font-size: 20px;">airlines</span>
</div>
</div>
<div class="mt-auto pt-4 border-t border-border flex justify-between items-end">
<div>
<span class="block font-body-sm text-body-sm text-text-secondary line-through mb-0.5">$380</span>
<span class="font-price-display text-price-display text-2xl text-text-primary">$185</span>
</div>
<button class="bg-primary/10 hover:bg-primary/20 text-primary border border-primary/20 px-4 py-2 rounded-lg font-body-sm text-body-sm transition-colors">
                            View Deal
                        </button>
</div>
</div>
</div>
<!-- Card 3 -->
<div class="group bg-surface border border-border rounded-xl overflow-hidden hover:bg-surface-hover hover:-translate-y-0.5 transition-all duration-200 cursor-pointer flex flex-col h-full shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
<div class="h-32 bg-surface-container-highest relative overflow-hidden">
<div class="absolute inset-0 bg-gradient-to-t from-surface to-transparent z-10"></div>
<div class="absolute inset-0 bg-surface-variant opacity-50"></div>
</div>
<div class="p-5 flex-grow flex flex-col">
<div class="flex justify-between items-start mb-4">
<div>
<h3 class="font-headline-md text-headline-md text-text-primary">Lisbon</h3>
<p class="font-body-sm text-body-sm text-text-secondary">Oct 20 - Oct 28 • Nonstop</p>
</div>
<div class="w-8 h-8 rounded bg-surface-container-high border border-border flex items-center justify-center">
<span class="material-symbols-outlined text-primary" style="font-size: 20px;">airlines</span>
</div>
</div>
<div class="mt-auto pt-4 border-t border-border flex justify-between items-end">
<div>
<span class="block font-body-sm text-body-sm text-text-secondary line-through mb-0.5">$520</span>
<span class="font-price-display text-price-display text-2xl text-text-primary">$347</span>
</div>
<button class="bg-primary/10 hover:bg-primary/20 text-primary border border-primary/20 px-4 py-2 rounded-lg font-body-sm text-body-sm transition-colors">
                            View Deal
                        </button>
</div>
</div>
</div>
<!-- Shimmer Loading Card -->
<div class="bg-surface border border-border rounded-xl overflow-hidden h-full flex flex-col opacity-60">
<div class="h-32 bg-surface-variant shimmer"></div>
<div class="p-5 flex-grow flex flex-col">
<div class="flex justify-between items-start mb-4">
<div class="w-full">
<div class="h-6 w-1/2 bg-surface-variant shimmer rounded mb-2"></div>
<div class="h-4 w-3/4 bg-surface-variant shimmer rounded"></div>
</div>
</div>
<div class="mt-auto pt-4 border-t border-border flex justify-between items-end">
<div class="h-8 w-24 bg-surface-variant shimmer rounded"></div>
<div class="h-10 w-24 bg-surface-variant shimmer rounded-lg"></div>
</div>
</div>
</div>
</div>
</main>
<!-- Map FAB -->
<button class="fixed bottom-24 md:bottom-8 right-4 md:right-8 bg-surface-container-high border border-border text-primary rounded-full px-4 py-3 flex items-center gap-2 shadow-[0_8px_32px_rgba(0,0,0,0.6)] hover:bg-surface-hover transition-all z-40 backdrop-blur-md">
<span class="material-symbols-outlined">map</span>
<span class="font-label-mono text-label-mono">Show Map</span>
</button>
<!-- BottomNavBar -->
<nav class="md:hidden bg-glass-bg text-primary font-label-mono text-label-mono fixed bottom-0 w-full z-50 pb-safe backdrop-blur-xl border-t border-white/10 shadow-lg flex justify-around items-center h-20 px-4 w-full">
<a class="flex flex-col items-center justify-center text-primary bg-primary/10 rounded-xl px-4 py-1 hover:text-primary-fixed-dim transition-all active:scale-90 transition-transform duration-200" href="#">
<span class="material-symbols-outlined mb-1">search</span>
<span>Search</span>
</a>
<a class="flex flex-col items-center justify-center text-outline hover:text-primary-fixed-dim transition-all active:scale-90 transition-transform duration-200" href="#">
<span class="material-symbols-outlined mb-1">flight_takeoff</span>
<span>Trips</span>
</a>
<a class="flex flex-col items-center justify-center text-outline hover:text-primary-fixed-dim transition-all active:scale-90 transition-transform duration-200" href="#">
<span class="material-symbols-outlined mb-1">group</span>
<span>Friends</span>
</a>
<a class="flex flex-col items-center justify-center text-outline hover:text-primary-fixed-dim transition-all active:scale-90 transition-transform duration-200" href="#">
<span class="material-symbols-outlined mb-1">settings</span>
<span>Settings</span>
</a>
</nav>
</body></html>
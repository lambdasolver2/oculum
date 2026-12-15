> **Implementation note (Rust + Rune rewrite, 2026-12-15).** The current UI implements the four
> modes, 3-column layout (232 px left / flexible stage / 288 px right, min window 940×640), camera
> pills, instrument sliders, searchable/filterable anatomy list and visibility toggles, perimetry
> cards + first-person compositor, dossier, optics lab, guided tour overlay, toasts and help modal.
> Responsive drawers below 1024 px, a clickable case TOC scroll-to-section, and a full accessibility
> audit were **not** implemented in the Rust port; see
> [docs/03-plan/02-limitations.md](../03-plan/02-limitations.md). The descriptive visual language and
> flow below remain the design intent.

# UI / UX specification

## 1. Visual direction

"Dark clinical observatory": deep ink/obsidian background (#05070c → #0a0f18 gradients),
warm parchment/ivory typography, medical-teal & amber accents, thin hairline borders,
glass panels with restrained blur, monospaced micro-labels (tracking wide), serif display
title for brand/case headings. Cinematic 3D canvas is the hero; UI floats as compact
instrument panels. No emoji-heavy chrome; fine line icons (inline SVG).

Colours:
- bg: #05070c / panel rgba(13,18,27,0.78) / border rgba(255,255,255,0.09)
- ink: #eef2f6, muted #93a0b0, faint #5f6b7a
- accent teal: #4fd1c5 / cyan #67e8f9; amber #f6b45b; iris gold #e3a14d
- evidence tiers: case #f6b45b, plausible #67e8f9, speculative #c4a1ff, comparator #94a3b8,
  reference #4fd1c5
- danger red: #ff6b6b (red flags)

Typography: display `"Cormorant Garamond", "Iowan Old Style", "Palatino Linotype", Georgia,
serif`; body `system-ui, "Segoe UI", Roboto, sans-serif`; mono `"JetBrains Mono",
"SFMono-Regular", ui-monospace, monospace`. No external font loads (offline).

## 2. Layout

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ TopBar: OCULUM ◉ | modes [Atlas | Vision Lab | Case | Optics] | quality ▾     │
│         [Ray-traced ○] samples chip | disclaimer chip             (44–52px)  │
├────────────────┬──────────────────────────────────────────────┬──────────────┤
│ Left Panel     │                                              │ Right Panel  │
│ (260px)        │            MAIN STAGE                        │ (320px)      │
│ · search       │  - Atlas: 3D canvas + labels + HUD overlays  │ contextual:  │
│ · systems tree │    camera preset chips, cutaway/explode      │ structure    │
│ · anatomy list │    sliders, animation controls               │ info or      │
│ · (Vision)     │  - Vision Lab: scene view + perimetry maps   │ scenario     │
│   legend       │  - Case: dossier reader                      │ details +    │
│ · (Optics)     │  - Optics: ray diagram canvas + readouts     │ timeline     │
│   presets      │                                              │ + mini field │
├────────────────┴──────────────────────────────────────────────┴──────────────┤
│ Bottom bar: Guided tour steps ▸ | scenario select chips | play/time scrubber │
└──────────────────────────────────────────────────────────────────────────────┘
```

Collapsible side panels; on narrow screens panels become drawers toggled by buttons.
Header height 52px; footer 64–84px.

## 3. Modes

### 3.1 Atlas (default)
- Center 3D canvas fills stage; floating bottom-left camera preset pills (Home, Anterior,
  Lateral, Cutaway, Fundus, Optic nerve, Orbit, Pathway) + toggles (Labels, Auto-rotate,
  Isolate).
- Bottom-center "instrument strip" sliders: Cutaway, Explode, Light (pupil), Accommodation,
  Flow. Compact labels with values.
- Top-left stage HUD: scenario badge + title + "Ray-traced" status if active; bottom-right
  performance/toast chip.
- Scenario overlay HUD legend (when scenario != healthy / baseline): colour dots for
  lesion, spasm, immune, viral, bacterial, energy.
- Left: Anatomy explorer — search input; systems list with eye toggles and counts; structure
  rows (dimmed/hidden state). Selecting scrolls center/right.
- Right: tabs/info stack — selected structure card (name, system chip, description,
  dimensions, clinical relevance, scenario tags) OR default "About this eye" summary;
  below, Scenario card: title, evidence badge, mechanism text, timing controls, caveat,
  "next tests", buttons "Show in Vision Lab", "Read case".
- Clicking a label or mesh selects; hover highlights + tooltip; click empty clears.

### 3.2 Vision Lab
- Stage splits: left large "What the patient sees" panel (canvas ~520px square with scene
  selector tabs: Amsler, Reading, Night street, Snellen; eye toggle OD/OS/Both; FOV select;
  toggles for grid/legend). Right side: two perimetry map cards (OD / OS, or single
  binocular) each with loss % + scotoma count + legend; below metrics and scenario time
  slider/play, plus short mechanism caption.
- Perimetry map card shows: circular/polar plot, normal field boundary, axis labels
  (T/N/S/I and numbers), blind spot marker, soft scotomas, shimmer glow, crosshair,
  badge "illustrative model — not perimetry".
- Scene panel footer caption: "Composite from the same field engine as the perimetry map".
- Left panel switches to scenario/legend/controls or hides to give room (keep responsive).

### 3.3 Case Dossier
- Reader layout in stage: hero title + disclaimer banner; snapshot chips (age/sex/onset/
  worse eye/course); vertical timeline with expandable cards; hypothesis matrix grid
  (filter by evidence tier; each card: title, badge, fit/gaps/tests, "View scenario" link);
  red-flags alert panel; open-questions checklist. Left panel lists sections as TOC with
  scroll-spy; right panel can show "About the model" or hide. Footer tour still accessible?
  Footer hides in case mode or shows section progress.

### 3.4 Optics & Light
- Stage: left canvas ray diagram (dark background, eye cross-section schematic: cornea,
  aqueous, lens, vitreous, retina, rays coloured by wavelength, focus point, labels in mm,
  retina line moves with axial length); right/bottom controls: axial length slider
  (21–27 mm), accommodation (0–1, with age-based amplitude readout), pupil (2–8 mm), presets
  Emmetrope / Myope / Hyperope, plus readout cards: refraction (D), focus depth, blur circle,
  estimated Snellen/logMAR, total power; blur preview canvas of Snellen letters (Gaussian
  blur via CSS/canvas) maybe reuse mini panel.
- Left panel: preset list + "How to read this".

## 4. Guided tour

Bottom bar in Atlas/Vision modes: chips/back/next + Play. Steps (~9):
1. "A 24 mm universe" — Home view, healthy.
2. "The optical path" — Cutaway/lateral, light slider, healthy.
3. "Retina & its blood supply" — Fundus camera, scenario baseline (2026).
4. "Ten years of dead pixels" — baseline, Vision Lab hint / year scrub 2014→2026.
5. "When an artery spasms" — scenario vasospasm, episode play 0–10 min.
6. "The shimmering border" — migraine aura, homonymous aura mode.
7. "The half-vision morning" — migraine aura vs TIA toggle, pathway camera.
8. "VZV, immunity & the suspect list" — VZV → Susac → immune → mitochondrial quick steps.
9. "What the eye sees" — Vision Lab night street + Amsler, tour ends.
Each step contains `title`, `body`, `mode`, `scenarioId`, optional `cameraPreset`,
`scenarioT`, `auraMode`, `year`. Selecting step applies state; Play auto-advances every 9 s.

## 5. Interactions & shortcuts

- `1–4`: modes; `Space`: play/pause episode (when not typing in input); `R`: toggle ray
  tracing; `L`: labels; `C`: cutaway preset toggle; `E`: explode toggle (0/0.6); `?`: help
  sheet with shortcuts + disclaimers; `Esc`: close overlays/clear selection.
- All buttons have `aria-label`/tooltips; focus rings visible; slider inputs use native
  `range` styled with values; tabs use `role=tablist`.
- Toasts bottom-right, auto-dismiss 6 s, dismiss button.
- Respect `prefers-reduced-motion`: disable auto-rotate/shimmer animation? at least reduce
  non-essential motion; provide manual controls.

## 6. Copy guidelines

- Always distinguish "documented", "reported by patient", "illustrative model",
  "hypothesis/speculative", "comparator".
- Never say "this is what the patient has"; say "one possible mechanism", "model output".
- Keep medical terms explained inline in plain language; tooltips/glossary.
- Every medical panel footer: "Educational visualization — not a diagnosis. Do not use for
  medical decisions."
- Show the red-flag emergency box in Case mode and a persistent top-bar disclaimer chip
  opening limitations.

## 7. Boot / error / loading states

- Boot splash: brand + animated subtle progress (real staged progress: loading data →
  building anatomy → compiling shaders → ready) rendered over dark background.
- Fatal boot error: card with message (Cause.pretty abridged) + Reload button; no stuck
  spinner.
- Ray tracing error/unsupported: toast + status chip "Ray tracing unavailable → Cinematic";
  no crash.

## 8. Responsive

- ≥1280px: 3 columns as above. 1024–1280: left 230, right 290. <1024: side panels as
  slide-over drawers, stage full width; bottom instrument strip horizontally scrollable.
  Touch: OrbitControls touch support (one-finger rotate, two-finger zoom/pan); sliders
  native.

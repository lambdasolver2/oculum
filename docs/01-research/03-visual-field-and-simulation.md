# Visual fields, scotomas and simulation model — reference

## 1. Normal monocular visual field

Approximate clinical limits for a healthy adult (Goldmann III4e / kinetic perimetry):

| Direction | Extent (degrees from fixation) |
|---|---|
| Temporal | ~100° (up to 110°) |
| Nasal | ~60° |
| Superior | ~55–60° |
| Inferior | ~70–75° |

- **Physiological blind spot** (optic nerve head, no photoreceptors): ~12–17° temporal,
  ~1.5° below horizontal, roughly 5.5° wide × 7.5° tall. OD centre (+15°, −1.5°),
  OS centre (−15°, −1.5°). Its *size* is enlarged ~5–6× relative to the optic disc due to
  cortical magnification differences.
- Temporal crescent (beyond 60° nasally to 100° temporally) is seen by one eye only; the
  binocular field is roughly 120° wide and includes it unpaired.
- Binocular field: overlap of nasal 60° of each eye; defects in one eye are partly masked by
  the other eye except in the monocular temporal crescent and for dense/central defects
  (stereo degradation). We model binocular visibility per visual-field coordinate as
  `max(T_OD, T_OS)` (plus additive, clipped shimmer) — a simple, transparent approximation.

## 2. Retina ↔ visual field mapping

- Retinal image is inverted (superior ↔ inferior) and reversed (temporal ↔ nasal).
- Use fundus mm from fovea: visual eccentricity degrees `≈ (mm / 17.0) × (180/π)` ≈ 3.37°/mm
  (posterior nodal distance ~17 mm). 1 mm of retina ≈ 3.4° of visual angle near the pole;
  cortical magnification changes this in the periphery, not modelled.
- A **retinal lesion** at temporal retina (OD) → nasal field defect in OD. At superior
  retina → inferior field defect. Therefore a **focal scotoma** can be specified either in
  retinal mm (`fundusToField`) or directly in field degrees.
- Retinal nerve-fibre bundle / artery territory defects follow an **arcuate** course from
  the blind spot toward the horizontal raphe (nasal step, arcuate scotoma, altitudinal
  defect); branch retinal artery occlusion produces a sector/altitudinal wedge crossing the
  horizontal meridian? (BRAO respects the horizontal raphe due to nerve-fibre anatomy; it
  does not respect the vertical meridian, unlike chiasmal/post-chiasmal lesions). We build
  wedge sectors accordingly.

## 3. Defect vocabulary (what our engine supports)

| Primitive | Visual experience | Typical cause in app |
|---|---|---|
| `scotoma` (disc/ellipse, soft edge) | negative defect: grey/black "dead pixel" or blind patch | microinfarct/RPE-photoreceptor loss (case baseline), immune patch, metabolic |
| `blindspot` | fixed physiological blind spot | optic nerve head (every eye, OD +15°/OS −15°) |
| `sector` (wedge from origin or apex) | altitudinal/sector loss respecting horizontal raphe | BRAO / Susac, retinal artery occlusion |
| `hemifield` (optionally curved/sparing) | homonymous half-field loss (same side in both eyes) | migraine aura / post-chiasmal lesion / TIA comparator |
| `central` (ring/disc around fixation) | central/cecocentral scotoma (cecocentral = optic-nerve/LHON pattern); perifoveal ring (MIDD maculopathy) | optic neuropathy, macular disease, mitochondrial |
| `ring` / `arc` | ring scotoma / arcuate scotoma | retina pigmentosa comparator, glaucoma arcuate |
| `aura` (dynamic crescent/zigzag) | **positive** shimmering, sparkling, expanding zigzag border with negative core | migraine aura (cortical spreading depression); visual snow/flash variants |
| `shimmer` (perilesional) | scintillation/flash on blink around scotoma | vasospasm, migraine, photopsia |
| `haze` (diffuse veil/floaters) | cloudiness, floaters, loss of contrast | vitritis, endophthalmitis, VZV retinitis comparator |
| `distortion` (metamorphopsia) | wavy grid/straight lines bent | macular oedema comparator (Amsler) |

Soft edges: transmission `T = 1 − depth × smoothstep(r+feather, r, d)` (or cosine falloff)
so defects feel organic rather than hard holes. A dead scotoma can be `depth 1` (black),
`0.7` (dark grey) etc.

## 4. Temporal dynamics

- **Transient vasospasm episode (duration 10 min in the app):**
  phase `u = t/600s`; 0–0.08 onset (aura border appears, shimmer increases), 0.08–0.5 peak
  scotoma with shimmering rim, 0.5–0.8 fading, 0.8–1.0 resolved. A "permanent defect"
  probability toggle leaves one small scotoma after resolution. Episode time scrubber
  0–10 min with play at realistic 1 s = 1 min? (Let play map 1 real second = 30 episode
  seconds so it is watchable; show clock.)
- **Scintillating aura march:** positive zigzag border expands from near fixation toward the
  periphery; a constant ~3 mm/min cortical speed becomes an accelerating field border through
  cortical magnification (E(t) = (E0 + 0.75)·e^{t·v/17.3} − 0.75); core behind border becomes a
  negative scotoma that recovers from fixation outward. Homonymous (same side in OD and OS); for the
  waking half-field event (duration and degree of recovery unknown; records unavailable) we include
  a 0–40 min view plus a sudden dense comparator with no shimmer (transient = TIA, persistent = stroke).
- **Cumulative 10-year timeline:** 2014→2026 slider adds permanent spots progressively
  (seeded list with dates: 3 early 2014–2017, 4 mid 2018–2023, new larger spot mid-2025,
  2026 enlargement, etc.). Display estimated central-30° loss % over time; OD worse.
- **Determinism:** all random placement uses a seeded PRNG (LCG) in `@oculum/vision`;
  frame output depends only on `(scenarioId, eye, t, seed)` — no `Math.random()`.
- **Shimmer:** time-dependent deterministic function `0.5 + 0.5·sin(2π f t + φ)` plus
  hashed pseudo-noise for sparkle; rendered as bright warm-white/coloured overlay in both
  perimetry and scene views. "Camera flash" = brief global/region flash + afterimage on
  blink, optional toggle.

## 5. Perimetry rendering

- Square canvas, coordinate range x ∈ [−100°, +100°], y ∈ [−90°, +90°] (aspect 1:1 in
  degrees, field boundary drawn per eye). Polar grid at 10° (minor), 30°, 60°, 90° rings,
  horizontal/vertical meridians, tick labels.
- Style: dark obsidian background, visible field filled in warm parchment/cream (or teal),
  defects in near-black with soft feather, shimmer as amber/white halo, physiological blind
  spot outlined and labelled; crosshair at fixation; OD/OS labels; temporal/nasal markers.
- Perimetry view samples `transmission(eye, x, y, t)` on a pixel grid and maps through an
  aesthetic colormap: visible = warm off-white; partial = dusty rose/amber; scotoma =
  near-black; positive shimmer adds gold-white.
- Separate "field loss" %: area-weighted fraction of the central 30° circle with
  `T < 0.5`, excluding the physiological blind spot area from denominator? Simpler:
  weighted integral over normal field mask (excluding blind spot) where `(1−T)`; report
  both `central30LossPct` and `fullFieldLossPct`. Values are model estimates, not
  perimetry.

## 6. "What the patient sees" scene compositing

- A 512–640 px procedural scene is drawn once to an offscreen canvas per scene type:
  **Amsler grid** (white/grey grid + red fixation dot), **reading card** (serif paragraph
  text on warm paper), **night street** (dark blue city, lamp glows, neon sign, car lights,
  rain sheen), **Snellen chart** (lines of letters, 20/200→20/20).
- View maps pixels to visual angle: scene half-width covers ~45° horizontal (so the central
  30° circle occupies ~1/3 of width? choose 55° for a natural ~110° phone-like view but
  defects at 15° blind spot visible; we can make FOV slider 30°/60°/90°). Default 60°
  half-width (120° across) lets temporal crescent & blind spot appear. For performance,
  composite at 480×480 and scale up with CSS.
- Per pixel: compute `(T, glow)` via field engine; radial natural-field mask makes corners
  black (human field is not a rectangle); scene color multiplied by `T`, plus additive glow
  from positive phenomena; for OD/OS apply eye-specific blind spot and defects; binocular
  uses fused field. Optional low-pass blur from optical defocus (canvas filter or box blur)
  and peripheral acuity falloff in Vision Lab settings (not central to the case).
- Clicking/scrubbing updates fields live; the perimetry maps and scene views share one
  `VisualFieldService.evaluate(...)` program.

## 7. Honest limits

- This is **not** a perimetry simulator calibrated to a display; it does not model
  luminance, contrast sensitivity, reaction time, fixation losses, or cortical magnification
  rigorously. Field extents are schematic. Scotoma positions/sizes are illustrative and
  calibrated only loosely to the narrative, not measured from this patient.
- The case has no raw visual fields, OCT, OCT-A, FAF, ERG or genetic data; the app must
  present every field as "illustrative model". The 7% right-eye estimate is subjective and
  is labelled as such.
- Binocular summation, binocular rivalry, suppression and cortical filling-in are simplified.
- Positive phenomena (shimmer, aura) are aesthetic approximations, not photometric models.

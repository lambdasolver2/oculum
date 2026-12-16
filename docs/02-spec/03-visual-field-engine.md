# Visual-field engine specification (`@oculum/vision`)

## 1. Responsibilities

Pure, DOM-free, deterministic module (usable in Bun tests and browser) that answers:
- What does each eye see at field coordinate `(x°, y°)` at time `t` for scenario `S`?
- What are the perimetry fields and model loss metrics?
- What does the composite scene view look like given a transmission/glow field?

## 2. Types

```ts
type Eye = "OD" | "OS" | "OU" // OU = binocular
type Vec2 = { readonly x: number; readonly y: number } // degrees; x right, y up

type FieldSample = {
  readonly transmission: number // 0..1, 1 = fully seen
  readonly glow: number        // >=0 additive positive phenomenon (shimmer/flash), ~0..2
  readonly distortion: number  // 0..1 metamorphopsia amount (grid wobble)
  readonly inField: boolean    // inside normal monocular field boundary
}

type Scotoma = {
  readonly id: string
  readonly center: Vec2
  readonly rx: number; readonly ry: number
  readonly rotationDeg?: number
  readonly depth: number        // 0..1
  readonly feather: number      // degrees
  readonly appearYear?: number  // for year timelines
  readonly growYear?: number
  readonly growTo?: number
  readonly shimmer?: number     // 0..1 perilesional shimmer amplitude
  readonly kind?: "dead" | "ischemic" | "atrophic" | "inflammatory"
}
```

Defect primitives: `disc/ellipse` scotoma, `blindSpot(eye)`, `sector(apex, startDeg, endDeg,
radius, depth, feather)`, `hemifield(side, depth, feather, sparingMaculaDeg?)`,
`ring(center, rInner, rOuter, depth)`, `haze(density)`, `aura({mode, t, side})` dynamic.
Scenario program returns a list of active primitives for `(eye, t)` plus `glow` fields.

## 3. Core evaluation

`evaluateField(model, eye, x, y, tSec)`:
1. If `eye = OU`, evaluate OD and OS at same `(x,y,t)` and fuse: `T = max(T_OD, T_OS)`,
   `glow = min(2, glow_OD + glow_OS)`, `distortion = max(...)`, `inField = OD || OS`.
2. Determine `inField` from normal limit radial boundary per eye:
   temporal 100°, nasal 60°, superior 58°, inferior 72° (smooth angular interpolation
   between cardinal extents, e.g. superellipse interpolation or piecewise cosine blend).
3. Start `T = 1`, multiply each negative primitive's transmission:
   `T *= 1 − depth * smoothEdge(distance, r, feather)`.
   Blind spot: small vertical ellipse at (±15°, −1.5°), rx≈2.6°, ry≈3.6°, feather 0.5°,
   depth 1.0 (OD +15, OS −15); always present in healthy eyes.
4. Positive primitives add `glow`, e.g. aura zigzag border: distance to expanding ring
   segment/arc; `glow += amplitude * exp(-(d/width)^2) * (0.6 + 0.4 sparkle(angle,t))` plus
   negative core behind it; flash: broad gaussian × temporal envelope.
5. `haze`: multiply `T` by `1 − density*0.55` and add slight desaturation later.
6. Clamp `T ∈ [0,1]`, `glow ∈ [0,2]`.
7. Outside normal field: UI masks; engine returns `inField:false` and T may be 0 for scene
   compositing (natural black periphery).

### Smooth edge

`q = clamp((d − r) / feather, 0, 1)`, `shape = 1 − q*q*(3−2*q)`; transmission factor
`1 − depth * shape`. Ellipse distance: `sqrt((x'/rx)^2+(y'/ry)^2)` scaled to `d` units or
use normalized radius with feather in normalized units.

### Aura (migraine) model

- Time `t` minutes 0–40. Start near fixation on the affected hemifield; border radius
  `E(t) = (E0 + E2)·exp(v·t / K) − E2` (cortical speed v ≈ 3 mm/min, cortical magnification
  M(E) = K/(E + E2) with K = 17.3 mm, E2 = 0.75°, E0 ≈ 3°) capped at the field edge, so the
  border accelerates and (via a √-scaled band width) widens outward; the negative core is the
  band between the front and the trailing edge E(t − 8 min); center of
  expansion slightly nasal-superior of fixation (typical aura). Affected side: homonymous
  (e.g. right visual field in both eyes = left occipital cortex).
- Positive border: zigzag radial modulation `r_border(θ) = r(t) * (1 + 0.03·zig(θ, t))`
  with high-frequency zigzag `sin(θ·k + phase)`; glow band width ~1.2–2°; amplitude envelope
  ramps up over first 3 min and persists while marching; a ~2° wide band.
- Negative core: everything inside border (toward fixation) for the affected side with
  depth ramping to 0.95 (grey/black), feather ~1.5° at border; vertical meridian sharp
  cut-off (homonymous respects x=0).
- "TIA/stroke" mode: no glow; dense homonymous hemianopia `x>0` (or `<0`) with testable
  macular sparing toggle, feather 1°, persistent.
- "Vasospasm" model: local monocular scotoma (disc radius 2.5–4°) + shimmer band on rim
  (`glow = amp(t)·exp(−(d−r)²/w²)·sparkle`) + early flash burst; temporal envelope
  `amp(t)` rises 0–45s, peaks 45–300s, decays to 0 by 480s; residual dot after 480s if
  `leavesPermanent`.

### Determinism / seeded spots

`makeBaselineSpots(eye, year)` uses LCG seed (OD 0xV1C70R? numeric; OS different) and a
fixed list of polar positions/radii/years (hand-placed via seeded generation but checked to
avoid overlap/fixation/blind spot). Store as data in `@oculum/vision` `baseline.ts`.
Total OD spots = 10 + mid-2025 + 2026 (counted within 10? narrative: ~10 accumulated over 10
years plus new larger spot mid-2025 and another 2026 area → model 10 baseline spots dated
2014–2023 + 2025 spot + 2026 enlargement = 12 lesions; UI states "~10 base + 2 newer
enlargements"). OS: 6 smaller lesions (asymmetric, right worse).

## 4. Sampling & metrics

- `sampleField(model, eye, t, gridW, gridH)`: typed arrays `transmission`, `glow`, `inField`
  for canvas rendering; range x ∈ [−100,100], y ∈ [−90,90].
- `fieldMetrics(model, eye, t)`: Monte-Carlo-free deterministic integration on a 181×181
  grid over central 30° and full field: exclude blind spot/outside field from denominator;
  `central30LossPct = 100 * Σ(1−T)·w / Σw`; `fullFieldLossPct`; `scotomaAreaDeg2`; number of
  lesions visible. For year timeline only lesions with `appearYear ≤ year`.
- `retinalToField(u,v)` & `fieldToRetinal(x,y)` conversions for 3D overlays (posterior pole
  approximation, mm ↔ degrees with k = 3.37°/mm; sign inversion).
- `naturalLimit(eye, angleRad)` extents helper shared with UI drawing.

## 5. Scene compositing (browser, `@oculum/app`)

`composeScene(sceneImageData, field, eye, options)`:
per pixel `(px,py)`:
- map to degrees using `(px − cx) * (maxDeg / (size/2))`, y flipped;
- if outside natural field circle/limit or `T`≈0 → black;
- scene rgb multiplied by `T`; add `glow` as warm white/gold added light (screen blend);
- optional distortion: sample scene at displaced offset proportional to `distortion` &
  local wave; optional blur radius;
- alpha 1; vignette falloff at field edge.
For performance, sample at 420×420 and cache static field arrays per (scenario, eye, time
bucket); animation loop only recomputes when t changes (play at ~10–15 fps redraw is enough,
or 30 fps with 360×360). Use `requestAnimationFrame` gated by dirty flags in Effect loop.

## 6. API surface (Effect service + pure functions)

```ts
// pure
evaluateField(model: FieldModel, eye: Eye, x: number, y: number, tSec: number): FieldSample
sampleField(model, eye, tSec, w, h): FieldGrid
fieldMetrics(model, eye, tSec): FieldMetrics
naturalLimitDeg(eye, angleRad): number
retinalToField(uMm, vMm): Vec2
fieldToRetinal(xDeg, yDeg): Vec2

// Effect service
class VisualFieldService extends Context.Tag("@oculum/vision/VisualFieldService")<...>() {
  // evaluate model for scenario via ScenarioService? No: accepts FieldModel from caller.
  readonly renderPerimetry: (model, eye, tSec, size) => Effect<ImageData-like> // or app-side
  readonly metrics: (model, eye, tSec) => Effect<FieldMetrics>
}
```

`@oculum/pathology`'s `ScenarioService` composes these: `fieldModel(scenarioId, opts)` →
Effect<FieldModel>; `evaluateAt(scenarioId, eye, tSec)` → Effect<ScenarioFrame> with
field + overlay state + copy. Typed errors: `UnknownScenario`, `InvalidTime`,
`SchemaValidationError`.

## 7. Tests

- natural limits cardinal extents; blind spot location OD +15/OS −15; outside field.
- retinal↔field inversion round trip; superior retina → inferior field.
- scotoma transmission at center/edge/outside; depth 1 center = 0; feather monotonic.
- baseline year accumulation monotonic (loss non-decreasing 2014→2026); OD worse than OS;
  OD central-30° loss within 5–9% at 2026; spots never on fixation/blind spot.
- vasospasm time: peak loss > baseline at 3 min; resolved shimmer/defect mostly gone at 10
  min except permanent dot; deterministic same t.
- migraine aura: respects vertical meridian (x>0 scotoma only for right-side), shimmer rim
  positive, grows with t; TIA mode no glow and dense hemifield.
- binocular fusion ≥ each monocular transmission.
- metrics finite, 0 ≤ loss ≤ 100.

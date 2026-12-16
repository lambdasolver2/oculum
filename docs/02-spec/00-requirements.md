> **Implementation note (Rust + Rune rewrite, 2026-12-15).** Requirements were written before the
> first implementation. The current Rust/Rune app satisfies the core modes and clinical framing, with
> deliberate differences recorded in [05-architecture.md](05-architecture.md),
> [07-testing-verification.md](07-testing-verification.md) and
> [docs/03-plan/02-limitations.md](../03-plan/02-limitations.md): Atlas ray mode is a heavier
> real-time SDF mode rather than progressive path tracing; picking uses projected anchors; some
> catalog structures are shading/annotation effects; responsive drawers and full a11y audit are
> future work; automated browser tests are not present.

# Requirements

## 1. Product goal

Let a curious non-clinician (the patient, a student, a doctor) **see and navigate** the
anatomy of the eye in the browser, understand how its parts and blood/nerves/muscles work,
and interactively explore how vascular, immune, infectious, metabolic and neurological
processes could produce the symptoms in this case — with a shared simulation that shows
both the **anatomy/mechanism** and **what the person would see**.

## 2. Functional requirements

### F1 — 3D atlas (procedural, anatomical scale)
- F1.1 All geometry generated in code at runtime (no GLB/OBJ/Blender assets); 1 scene unit = 1 mm.
- F1.2 Structures: sclera, corneoscleral limbus, cornea, tear film, anterior chamber,
  iris, pupil, lens, ciliary body + processes, zonules, aqueous, vitreous, retina, macula/
  fovea, RPE/choroid, optic disc, optic nerve, retinal arteries/veins + central vessels,
  posterior ciliary arteries, vortex veins, episcleral/conjunctival vessels, extraocular
  rectus muscles, schematic visual pathway (chiasm → tract → LGN → radiations → V1).
- F1.3 Orbit/pan/zoom with damping; camera presets: Anterior, Lateral, Cutaway (sagittal),
  Fundus/Retina, Optic Nerve, Orbit, Visual Pathway, Fit.
- F1.4 Cutaway slider (X clipping plane) and Explode slider (0–100%) with per-structure offsets.
- F1.5 System visibility toggles; isolate/dim on selection; search by name/id; hover/click picking.
- F1.6 Leader-line labels overlay (default ~12 key labels, toggleable), anchored in 3D, with
  collision-friendly offsets; clicking a label selects the structure.
- F1.7 Structure info panel: description, system, dimensions, clinical relevance, scenarios
  that target it.
- F1.8 Live animations: heartbeat/flow pulses along vessels (deterministic), pupil light
  reflex (light slider), accommodation (near/far slider), gaze saccade (optional automatic),
  blink/flash (optional), scenario-specific overlays.

### F2 — Pathology scenarios
- F2.1 At least 9 selectable scenarios (baseline case, vasospasm, microinfarct, migraine aura
  vs TIA, VZV, Susac/BRAO, immune post-infectious, mitochondrial, bacterial/viral comparator).
- F2.2 Each scenario: id, title, mechanism summary, evidence tier (case / plausible / speculative /
  comparator), affected anatomy ids, per-eye field defect program, 3D overlay descriptors,
  time-model (duration, labels, phase), caveats/red flags, and suggested next tests.
- F2.3 Selecting a scenario updates the 3D overlays, anatomy highlight, visual field maps and
  scene simulation. A time slider scrubs the scenario's episode (or 2014–2026 accumulation).
- F2.4 Guided chapters/tour linking camera presets, scenarios and concise narration.

### F3 — Visual field simulator
- F3.1 Perimetry-style maps for OD, OS and binocular; polar grid; normal field boundary;
  physiological blind spot; legend.
- F3.2 Shared field engine with primitives: scotoma, blind spot, sector, hemifield, central/
  ring/arc, dynamic scrambling aura (positive zigzag + negative core), shimmer, haze.
- F3.3 "What the patient sees" scene viewport: procedural Amsler grid / reading card / night street /
  Snellen chart, optional FOV, blur, with per-pixel field compositing (black pixels for
  scotomas, shimmer for positive phenomena, peripheral field mask, eye selector).
- F3.4 Episode timeline with play/pause and speed for transient scenarios; year slider
  2014→2026 for baseline accumulation; metrics for central 30° and full-field model loss;
  explicit "illustrative, not measured perimetry" labelling.
- F3.5 Deterministic: same scenario/eye/time ⇒ same field on every reload/browser.

### F4 — Case dossier
- F4.1 Structured case data: snapshot, timeline, symptoms, investigations, exposures, COVID,
  VZV meningitis, Oct 2026 event, hypothesis matrix (fit/gaps/tests), red flags, open questions.
- F4.2 Search/filter hypotheses by evidence tier; linked scenario buttons; clear disclaimers.
- F4.3 All clinical content validated by Effect Schema at load; missing raw data flagged.

### F5 — Optics mode
- F5.1 Exact 2D Snell ray trace through 4 spherical surfaces (cornea anterior/posterior, lens
  anterior/posterior) to a retina plane; adjustable axial length, accommodation, pupil.
- F5.2 Reduced-eye refraction/blur/acuity readout; myopia/hyperopia/emmetropia presets;
  ray diagram with surfaces, rays, focus, retina, legend.
- F5.3 Pure functions tested numerically.

### F6 — Rendering & performance
- F6.1 Cinematic PBR WebGL view by default: procedural textures, HDR studio environment,
  transmissive cornea, clearcoat/iridescence, custom procedural iris shader, soft shadows,
  bloom/tone map/grade/CA/grain/SMAA.
- F6.2 Optional path-traced view (`WebGLPathTracer`) with progressive samples, sample count,
  toggle off at any time, auto performance warning/fallback, graceful degradation if WebGL2
  path tracing init fails. Cutaway/clipping suspended in ray-traced mode with a notice.
- F6.3 Quality presets (Performance / Balanced / Cinematic) controlling DPR, post FX, shadow
  resolution. Pause 3D when hidden (Vision/Case modes).
- F6.4 No external/third-party network requests; fonts system/local. The only runtime request
  after boot is a same-origin poll of `version.json` (update banner); no personal data is sent.

### F7 — Shell & UX
- F7.1 Modes: Atlas, Vision Lab, Case Dossier, Optics, with top nav and keyboard shortcuts.
- F7.2 Guided tour steps; status/toasts for fallback and errors; responsive down to 1024px
  (desktop-first for WebGL); accessible labels/buttons/focus states; reduced-motion respect.
- F7.3 Loading/boot error screen with actionable message; no silent failures.

## 3. Non-functional requirements

- **TypeScript strict** everywhere; `noUnusedLocals`, `noUnusedParameters`, `noImplicitReturns`.
- **Effect-TS** for services, schemas, state store, actions, scenario/field programs, boot
  layer composition, scoped view lifecycle and frame scheduling. Domain packages do not
  import `three` or DOM; rendering lives in `@oculum/view`/`@oculum/app`.
- **Determinism**: seeded PRNG for anatomy texture/vessel generation, scotoma placement,
  particles, field shimmer; no `Math.random()` in domain/rendering decisions.
- **Performance**: interactive ≥30 fps raster on integrated GPU at Balanced; scene init < 3 s;
  field map redraw ≤ 8 ms (at 96×96 grid or cached); no unbounded memory growth; disposal
  of GPU resources on mode teardown.
- **Tests**: pure domain tests via `bun test`; typecheck clean; build succeeds; browser
  verification via screenshot inspection with no console errors.
- **Safety**: persistent educational disclaimer + emergency red flags; no diagnosis claims.

## 4. Acceptance criteria

1. `bun run typecheck`, `bun run test`, `bun run build` all pass from a clean install.
2. Opening the app shows the eye in a realistic studio lighting environment within ~2 s;
   orbiting reveals layered anatomy; cutaway shows retina/lens/optic nerve; explode separates
   layers; toggling labels shows leader-line labels; clicking a structure opens info.
3. Selecting each scenario changes 3D overlay, field maps and scene simulation; scrubbing
   episode time visibly changes defects; OD/OS/binocular toggle works; Amsler/night/reading
   scene show black scotomas and shimmer consistent with perimetry maps.
4. Ray-traced toggle renders progressive path-traced frames (or shows a clear notice if
   unsupported) and toggling back restores interactive rendering immediately; performance
   hint appears if slow.
5. Case Dossier shows timeline, hypothesis matrix with evidence tiers, red flags, questions.
6. Optics mode traces rays and responds to axial length/accommodation.
7. No console errors; no external network requests after load (same-origin `version.json` update
   polling only); disclaimers visible.

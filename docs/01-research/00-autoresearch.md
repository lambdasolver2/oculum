# Autoresearch — prior art and borrowable techniques

Research date: 2026-12-15. Question: has anyone already solved (a) an ultra-realistic
in-browser 3D eye, (b) ray-traced-like browser rendering, (c) visual-field / scotoma
simulation, and (d) Effect-TS + Three.js application architecture? What should we reuse or
avoid?

## 1. Open-source 3D eye atlases

### `maruakshay/eye-anatomy` — closest feature match (JS, Vite, React, Three.js, ~170 KB)
<https://github.com/maruakshay/eye-anatomy>

- **Runtime procedural geometry with real millimetre dimensions.** No GLB download. A single
  `dimensions.js` defines sclera 11.8 mm, cornea 7.8 mm / 11.5 mm semi-diameter, cornea
  thickness 0.52 mm, choroid 11.35 mm, retina 11.05 mm, macula 2.75 mm, disc 0.85 mm at 15°
  nasal, lens radii 10/6 mm with 4.75 mm semi-diameter, anterior chamber 3.0 mm, vitreous
  10.85 mm, muscle radius 1.15 mm, orbit apex −24 mm. Geometry is built from spherical bands
  and lathes in local +Y then rotated to +Z.
- **Procedural canvas textures** for sclera (episcleral vessels, limbal redness), iris
  (radial striations, collarette, crypts, limbal ring), choroid and macula.
- **Five generated vascular systems**: retinal arcades authored in *fundus coordinates*
  (mm of arc from fovea, temporal positive, superior positive), central retinal vessels,
  posterior ciliary, vortex veins, episcleral plexus. Calibres exaggerated ~1.8× for
  visibility.
- **Visual pathway scene** with lesion sites and corresponding field defects; optics
  reduced-eye model (principal plane 1.6 mm behind apex, n=1.336, 43 D cornea + 16.64 D lens,
  Hofstetter accommodation, blur circle, Snellen estimate).
- **Relevant to us:** dimension set and fundus↔3D projection are sound; confirms procedural
  geometry can look anatomical without asset pipelines. It is React + Tailwind and mostly
  standard materials; no Effect-TS, no path tracing, no patient-case simulation.
- **We borrow:** published dimensions (facts), coordinate conventions, idea of fundus-space
  vessel authoring, reduced-eye formulas re-derived and tested. **We write our own
  TypeScript modules, shaders, materials and Effect services; no code copied.**

### `jaskirat1616/eye-atlas` (TypeScript, React, Three.js)
<https://github.com/jaskirat1616/eye-atlas>

- Real BodyParts3D + Visible Human meshes (~39 MB), searchable system tree, isolate/focus,
  exploded-view slider 0–5, sagittal/coronal **display clipping planes**, camera presets
  (anterior, lateral, superior, inferior, orbital apex, sagittal cut), attribution manifest.
- **Borrow:** clipping-plane UX semantics and explode staging; system-first catalog design
  with FMA-like ids. **Avoid:** tethering to large third-party mesh licenses and opaque
  binary assets; our app is entirely procedural and works offline from source.
- BodyParts3D source license (CC BY-SA 2.1 JP / Z-Anatomy CC BY-SA 4.0) means any external
  mesh would add attribution/share-alike complexity. Procedural geometry avoids this.

### `organui/eye-3d` (TypeScript, Bun, R3F, 3.9 MB GLB, MIT)
<https://github.com/organui/eye-3d>

- Minimal 21-structure right-eye explorer with a bundled GLB, hash/source verification and
  Playwright checks; R3F selected emphasis. Good example of Bun-first tooling and small,
  testable catalog adapters.

### `saaeiddev/Eye` (<https://saaeiddev.github.io/Eye>)
- Marketing site for an interactive eye with exploded/cutaway view. Confirms user
  expectations (rotate, zoom, isolate, exploded, cutaway) but is not reusable source.

### Z-Anatomy / BodyParts3D (from the referenced X post)
- Z-Anatomy is a Blender application template built from BodyParts3D, licensed CC BY-SA 4.0.
  Great offline atlas; wrong tool for a browser-only, no-asset-pipeline build. TotalSegmentator
  and 3D Slicer are for real patient scans; **no scan files exist in this case**, so they are
  out of scope and are documented as "what would produce a patient-specific model".

## 2. Eye shaders, refraction & realistic eye rendering

- **`dgreenheck/spooky-eyeball`** (<https://github.com/dgreenheck/spooky-eyeball>): single
  custom sphere shader — procedural iris via polar FBM, limbus/vein noise, environment cube
  sampling, Fresnel redness. Useful proof that a single shader can produce an organic iris,
  but no anatomical layers.
- **`brianonbased-dev/HoloScript` EyeRenderer.tsx**: two-layer eye — sclera/iris inner sphere +
  cornea refraction outer sphere, **IOR 1.376 for cornea** (not 1.5), wet-layer micro-roughness,
  micro-saccades, iris parallax via depth offset. Confirms IOR and layering strategy.
- **`gokayfem/first-song/shaders/eye.glsl`**: high-end procedural iris: radial fibre noise,
  collarette, pupil ruff, limbal darkening, cornea reflection; demonstrates polar-coordinate
  fbm + ridge functions.
- **MGG, "Modelling the eye I: The cornea"** (<https://mgg.contact/blog/webgl-eye-01-cornea>):
  aspheric cornea sag formula with conic constant `Q ≈ −0.26`
  `z(r) = c r² / (1 + sqrt(1 − (1+Q)c²r²))`, biconic astigmatism, corneal layer anatomy,
  tear-film thin-film interference, and a "hyperrealistic finish": `MeshPhysicalMaterial`
  with transmission, dispersion, clearcoat, iridescence (80–420 nm), synthetic studio
  environment. **Directly informs our cornea material and shape.**
- **ThreeSource "Iris"** (<https://threesource.dev/effects/eye-iris>): procedural iris, real
  refractive glass cornea, cursor-as-light, pupils constrict from light, exploded layers with
  tracking labels. Confirms the "living eye + cursor light" interaction is compelling.

**Our approach:** procedural aspheric cornea (real conic sag), refractive
`MeshPhysicalMaterial` (transmission 1.0, IOR 1.376, dispersion, iridescence, wet clearcoat)
over a custom polar iris shader rendered through the cornea; layered sclera/choroid/retina
with canvas textures; fundus-projected vessel tubes; studio HDR built procedurally and
prefiltered with `PMREMGenerator`; ACES tone mapping + post chain.

## 3. Visual-field, scotoma and impairment simulators

- **OpenPerimetry** (<https://github.com/openperimetry/openperimetry>, TypeScript,
  Apache-2.0): browser Goldmann kinetic / static threshold / ring perimetry, calibration,
  isopters, **vision simulator that visualises what the user sees through their recorded
  field**, OVFX export. **Borrow:** perimetry map vocabulary (isopter area, scotoma, blind
  spot, reliability), the "simulate through the recorded field" concept, and the strong
  non-medical-device disclaimer. Its full self-test workflow (reaction time, blind-spot
  fixation monitoring, PDF) is out of scope.
- **`andyed/scrutinizer2025`** (MIT): real-time foveal/peripheral acuity + crowding vision
  simulator in WebGL/WebGPU. Borrow: falloff of acuity with eccentricity, deterministic
  seeded rendering.
- **`petejonze/OpenVisSim`** (Unity/OpenGL): data-driven sight-loss shaders (AMD, glaucoma,
  diabetic retinopathy). Deprecated in favour of VARID, Unity-only → not directly reusable,
  but validates per-eye post-process defect layers.
- **`UniStuttgart-VISUS/visual-system-simulator`** (Rust, Apache-2.0): physically based
  simulation of lens/retina, cataract, myopia, nyctalopia, color blindness, macular
  degeneration gaps. Borrow: optical scattering/defocus models conceptually.
- **`isayasMatter/ScotomaSimulator`** (Unity C#, MIT): per-eye scotoma shader with radius,
  feathering, movement and colour. Borrow: feathered soft edges rather than binary holes.
- **Visual Snow Syndrome simulator / OVS spec** (<https://visualsim.org>, OVS_SPEC.md):
  structured phenotype, persistent vs episodic visual phenomena. Borrow: separate transient
  positive phenomena (shimmer/flashes) from persistent negative defects.
- **Open Perimetry Interface (OPI)** (<https://github.com/turpinandrew/OPI>): R package
  standardising perimetry algorithms. Not browser; useful terminology only.
- **`theblind.spot`** educational simulator (47+ conditions, browser) — demonstrates demand
  for condition presets; closed/educational, not a source repo we could reuse.

**Key domain facts collected (see `03-visual-field-and-simulation.md`):**
normal monocular field ≈ 100° temporal, 60° nasal, 60° superior, 70° inferior; physiological
blind spot ≈ 12–17° temporal, ~1.5° below horizontal (~5.5° × 7.5°); visual field is inverted
and reversed relative to the retina; fixed scotomas from retinal lesions are small, soft-edged
"dead pixels"; migraine aura is a *positive* scintillating zigzag border that starts near
fixation and accelerates outward (constant ~3 mm/min across V1, scaled by cortical magnification)
over ~20–30 min (ICHD-3: 5–60 min), homonymous, respecting the vertical meridian; retinal
vasospasm/amaurosis fugax causes transient monocular negative/positive phenomena lasting
minutes; Susac syndrome causes branch retinal artery occlusions (altitudinal/sectorial
monocular scotomas), hearing loss/tinnitus, encephalopathy.

## 4. In-browser "ray-traced like" rendering

- **`gkjohnson/three-gpu-pathtracer`** (<https://github.com/gkjohnson/three-gpu-pathtracer>,
  MIT, ~2.2k★): GPU path tracing for three.js on top of `three-mesh-bvh`. Version **0.0.28**
  exposes `WebGLPathTracer` (WebGL2; `three >= 0.187`, `three-mesh-bvh >= 0.9.17`, no React
  peer dependency) with progressive samples, bounces/transmissive bounces, render scaling,
  environment map support and `setScene`/`renderSample`/`reset`/`dispose` API. Later 0.0.29+
  moves to a WebGPU + R3F stack (React peer) — we avoid that because our app is pure TS/Effect
  and needs an instant fallback.
- **`erichlof/THREE.js-PathTracing-Renderer`**: older WebGL shader path tracer with primitive
  scenes; less suitable for a complex multi-mesh anatomical scene than BVH path tracing.
- **Three.js post stack:** `EffectComposer`, `RenderPass`, `UnrealBloomPass`, `OutputPass`,
  `GTAOPass`/`SSAOPass`, `SMAAPass`, `RoomEnvironment`. Custom studio environment can be
  prefiltered with `PMREMGenerator` for cheap HDR image-based lighting.
- **Decision:** two-tier renderer.
  1. **Cinematic raster (default, interactive):** PBR + real-time transmission/refraction +
     HDR environment + bloom/DOF-free clarity + filmic tone curve + subtle grade.
  2. **Ray-traced (optional):** `three-gpu-pathtracer@0.0.28` `WebGLPathTracer` on the same
     scene (opaque PBR materials + emissive lights; transmission handled conservatively).
     Toggle off instantly; throughput monitor auto-suggests/does fallback if too slow.

## 5. Effect-TS + Three.js prior art

- **`takeokunn/ts-minecraft`** (<https://github.com/takeokunn/ts-minecraft>, TypeScript,
  Three.js, **Effect-TS**): browser voxel game structured as layered Effect services
  (`Effect.gen`, `Layer`, `Context.Tag`, `Scope`, `Cause`), rendering infrastructure isolated
  from domain packages, a `bootProgram` + session program, deterministic game loop pacing,
  GTAO/SMAA/bloom/DOF post pipeline. **Borrow:** one-way package boundaries, service tags
  per capability, scoped renderer acquisition, `Cause.pretty` error presentation, frame-loop
  as a service rather than ad-hoc `requestAnimationFrame` sprinkled through domain code.
- Effect docs: `Effect`, `Layer`, `Context`, `Schema`, `Ref`, `SubscriptionRef`, `PubSub`,
  `Stream`, `Fiber`, `Schedule`, `Scope`, `Data.TaggedError`, `ManagedRuntime`.

**Our architecture:** pure domain packages export Effect services and schema-validated data;
the browser app builds one runtime layer graph, a `SubscriptionRef<AppState>` store, action
programs (`Effect`), and a scoped `ViewportService` wrapping Three.js. The render loop runs
as an Effect fiber driven by `Effect.async`/`Clock` frames, not as unmanaged callbacks.

## 6. What nobody had solved for this exact brief

1. A **case-specific** anatomy + mechanism + visual-field simulator where the same models
   drive 3D lesions, perimetry and first-person scene rendering.
2. Evidence-tiered differential of this complex history (vasospasm/retinal migraine, Susac /
   CD8 endotheliopathy, VZV, post-infectious immune, mitochondrial, migraine aura vs TIA)
   with explicit uncertainty.
3. Fully **Effect-TS**-orchestrated browser 3D app with an optional path-traced mode.

Those are the novel pieces of OCULUM.

## 7. Blood language (anomalyco) — checked 2026-12-15

- <https://github.com/anomalyco/blood> (MIT, ~1.9k★): "A safe systems programming language
  with zero `unsafe`, typed effects, value semantics, and a self-hosting compiler."
  The site (blood-lang.org, checked 2026-12-15) states the compiler and docs "arrive next
  week"; the repository currently contains only README/LICENSE/SECURITY/issue templates.
  Five prebuilt native CLI tools (`bgrep`, `bfd`, `bdu`, `bjq`, `bawk`) are distributed via
  install scripts/Homebrew; the site mentions native and WASM output in its marketing copy.
- The referenced post (<https://x.com/iamdavidhill/status/2132612539468955715>) shows a
  generative blood typeface "written in blood, compiled to webassembly, rendered with
  webGPU", but no public compiler, docs, stdlib, browser/WASM toolchain, install path or
  sample source exists yet to reproduce this.
- **Decision:** writing Blood that compiles to the browser is **not possible today**
  (no released compiler/WASM target docs to test against). We remain TypeScript +
  Effect-TS + Three.js. We keep the visual-field kernel and particle/flow helpers pure and
  deterministic behind a small interface so a Blood/WASM module could replace them later
  without touching the app shell. See ADR-010 in `docs/03-plan/01-decisions.md`.

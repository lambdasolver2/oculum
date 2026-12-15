# Anatomy model specification

## 1. Coordinate system and scale

- World: right-handed, 1 unit = 1 mm, optical axis +Z (anterior), +Y superior, +X temporal
  for the right eye. Apex of cornea at about z = +12.4 mm; centre of globe near origin with
  sclera radius 11.8 mm; optic nerve leaves near the posterior pole, 15° nasal (−X) and
  slightly superior.
- Geometry is authored in a local "anterior = +Y" frame for lathes/spheres and baked by
  rotating +Y → +Z; lathes map profile points `[rho, axial]`.
- Derived constants (not hand-tuned twice): limbus angle `asin(5.75 / 11.8)`, corneal sagitta
  `R(1−cosθ)`, corneal centre, lens anterior/posterior heights via spherical caps, axial
  length from corneal apex to retina.

## 2. Structure catalog (`packages/core/src/anatomy.ts`)

Each structure: `id`, `name`, `system`, `layerRank`, `color`, `description`, `dimensions`
(string), `clinical`, `tags`, `labelPriority`, `scenarioTags`, `anchor` (mm, for labels).
Systems: `fibrous` (sclera, cornea, limbus), `vascular` (choroid, retinal vessels, ciliary/
vortex/episcleral vessels), `uvea` (iris, ciliary body), `optical` (tear film, aqueous,
lens, vitreous, pupil), `neural` (retina, macula, fovea, RPE, optic disc, optic nerve,
visual pathway), `muscles`.

Core catalog (ids are used by scenarios and UI):
`sclera`, `cornea`, `tear-film`, `limbus`, `anterior-chamber`, `iris`, `pupil`, `lens`,
`ciliary-body`, `zonules`, `aqueous`, `vitreous`, `retina`, `macula`, `fovea`, `rpe`,
`choroid`, `optic-disc`, `optic-nerve`, `retinal-arteries`, `retinal-veins`,
`central-retinal-vessels`, `posterior-ciliary-arteries`, `vortex-veins`,
`episcleral-vessels`, `extraocular-muscles`, `visual-pathway`, `v1`.

## 3. Procedural geometry (`packages/view/src/anatomy/`)

| Module | Builds |
|---|---|
| `dimensions.ts` | Derived constants from `@oculum/core` |
| `textures.ts` | Deterministic canvas textures: sclera (fine mottling + episcleral vessels), choroid (mottled vascular), retina fundus (pale orange-pink with macula, foveal avascular zone, optic disc, vessel painted detail as backup), muscle fibre striation/bump, optic nerve texture, iris is shader-based (no texture) |
| `materials.ts` | PBR material factory: transmissive cornea (ior 1.376, dispersion, clearcoat, iridescence, thickness, roughness 0.02), tear film, sclera (sheen/clearcoat subtle), choroid (roughness), retina (emissive-ish subtle warm), lens (transmission 0.92, ior 1.42, tint), ciliary (reddish-brown), muscle (sheen 0.6, striated normal/bump), nerve (pale off-white, clearcoat mucus), vessels (artery bright red, vein deep violet-blue with emissive pulse) |
| `iris.ts` | Polar iris disc geometry + custom GLSL shader: pupil aperture uniform, radial fibre field (multi-frequency polar fbm/ridges), collarette, crypts/dark lacunae, limbal dark ring, warm hazel-brown colours, radial lighting/contrast; supports pupil radius animation 1.0–4.0 mm and subtle contraction jitter |
| `cornea.ts` | Aspheric conic cap mesh using Q=-0.26 sag formula, double-sided/back surface, transmissive material + tear film highlight shell (slightly larger, thin film iridescence) |
| `globe.ts` | Sclera band, choroid shell, retina shell, vitreous volume, aqueous volume, lens biconvex lathe, ciliary ring + 72 processes, zonule line fibres |
| `vasculature.ts` | Fundus-projected retinal arcade curves (superior/inferior temporal/nasal) generated deterministically with branches, tube meshes; central retinal artery/vein inside optic nerve; posterior ciliary branches around disc; 4–6 vortex veins piercing sclera; flow particles along curves |
| `opticNerve.ts` | Curved nerve trunk from disc to posterior, dural sheath + core, central vessels, slight tortuosity; anchors pathway |
| `muscles.ts` | Four rectus muscle ribbons from orbital apex to scleral insertions (superior/inferior/medial/lateral), plus superior/inferior oblique hints; striated material; gentle contraction animation |
| `pathway.ts` | Schematic neural pathway: chiasm, optic tracts, LGNs, optic radiations, occipital cortex patch mesh; positioned behind globe when pathway overlay active; lesion/aura wave overlay hooks |
| `overlays.ts` | Scenario overlay group: retinal lesion patches (instanced discs on retina with emissive rim), vessel spasm markers/constriction bands, drifting virions (instanced icosahedra), immune cells, bacteria (rod/duplet shapes), energy/metabolic glow; aura wave on cortex; vitreous haze sprites; updated per frame from scenario + time |
| `environment.ts` | Procedural HDR studio environment (equirect float texture: dark ambient, key softbox, cool rim strip, warm bounce, subtle gradients) via PMREMGenerator; scene lights (hemi, key directional with shadow, rim, fill); optional ground disc/vignette |
| `index.ts` | Scene controller: build structure map, group hierarchy, explode offsets, visibility, clipping plane, selection/hover, camera presets/transitions, label anchors projection, resize, quality, render frame, ray-traced controller wrapper |

Geometry budget: total < 250k triangles; textures 1024–2048 for sclera/fundus, 512–1024 for
others, generated once at startup (cached in module). Use `mergeGeometries`/instancing where
practical (zonules lines, processes, particles, immune cells).

## 4. Cutaway, explode, selection, visibility

- **Cutaway**: one global clipping plane `x = cut` (normal −X, constant = cut), slider
  14 mm (off) → −2 mm (hemisection). Applies to all structure materials; vessel lines/labels
  follow. Rasters only; path-traced mode displays a notice and ignores clipping.
- **Explode**: `explode ∈ [0,1]`; each structure group has an `explode` vector (mm) and
  target position = home + direction × explode × magnitude (cornea/tear/iris/lens forward +Z;
  retina/choroid/sclera slight radial scaling/outward via per-group offsets; vessels follow
  retina group; optic nerve −Z; muscles radially outward; pathway backward). Smoothing is
  instant when scrubbed; UI shows value.
- **Selection/hover**: raycaster on pickable meshes (`userData.structureId` included);
  hover sets emissive/outline-like highlight (material emissive boost or overlay duplicate
  backface); selection in store drives right panel and isolate/dim mode. Clicking empty
  space clears. `isolate` keeps selected system at full opacity, dims others to 0.15.
- **Visibility**: per-system and per-structure boolean; hidden structures hide their labels.
- **Labels**: anchors projected each frame to screen; SVG lines + HTML chips. Default set
  (12–16): Cornea, Tear film, Iris, Pupil, Lens, Ciliary body, Zonules, Sclera, Choroid,
  Retina, Macula/Fovea, Optic disc, Optic nerve, Retinal vessels, Vitreous, Extraocular
  muscle. Selected structure gets a highlighted label. Hide labels behind camera/off-screen
  and when label toggle off.

## 5. Camera presets (target in mm, position, fov)

| Preset | Target | Position | Notes |
|---|---|---|---|
| `home` / `anterior` | (0, 0, 2) | (22, 10, 44) | 3/4 front hero view |
| `lateral` | (0, 0, 1) | (52, 4, 8) | profile, layers |
| `cutaway` | (0, 0, 1) | (0, 6, 46) + cut 0.5 mm | front view into section |
| `fundus` | (0, 0, 0) | inside near pupil (0, 0, 18) looking back? use (0.5, 1.5, -0.5) target on retina | camera inside vitreous looking at posterior pole |
| `optic-nerve` | (−2, 0.5, −10) | (20, 8, −28) | posterior-oblique |
| `orbit` | (0, 0, −2) | (48, 22, 40) | wide, muscles |
| `pathway` | (0, 0, −70) | (110, 70, −30) | zoomed out showing chiasm→cortex |

Camera transitions lerp position/target over ~0.7 s with ease-out; user drag cancels.
OrbitControls with damping, min distance 3 mm, max 400 mm, right-drag pan.

## 6. Anatomy animation (global sliders)

- **Light / pupil**: 0–100% light → pupil diameter 7.5 → 2.0 mm smooth (log-ish), iris fibres
  compress, lens glare subtle.
- **Accommodation**: 0–1 → lens anterior/posterior surfaces scale slightly thicker/curved
  (mesh scale/vertex morph via two prebuilt shapes or scale z), ciliary ring constricts
  slightly, zonules brighten.
- **Flow**: pulse intensity 0–1; particles travel along artery/vein curves; vessel emissive
  pulses with heartbeat ~1 Hz (60 bpm) + capillary blush.
- **Gaze**: auto micro-saccades / user gaze toggle; rotate globe group ± up to 12° with
  muscles subtly stretching; only when enabled (not needed for anatomical study).
- **Haze**: vitreous opacity slider (scenario-driven or manual) for vitritis comparator.

## 7. Rendering states

`Preparing → Ready(raster) ⇄ RayTracing(samples, sampleRate) → Fallback/Unsupported`.
Post stack in raster: RenderPass → UnrealBloomPass (low strength, high threshold) →
custom CinemaPass (vignette, subtle chromatic aberration, film grain, slight split-tone,
no heavy blur) → OutputPass (ACES + sRGB) or SMAA. Optional GTAO at Cinematic on capable
GPUs. Real-time transmissive cornea uses `transmissionResolutionScale` 0.75–1.0.

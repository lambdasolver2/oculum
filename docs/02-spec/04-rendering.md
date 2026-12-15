> **Implementation update — Rust + Rune rewrite (2026-12-15).** The pipeline below (Three.js PBR,
> PMREM environment, EffectComposer bloom/ACES, and `three-gpu-pathtracer`) was the original
> TypeScript design and is **superseded**. Current implementation: one procedural WGSL SDF eye shader
> run through Rune's `ElementShader` on WebGPU (analytic wet-cornea refraction/reflection, cutaway
> box subtraction, exploded anterior segment, dedicated in-vitreous fundus camera, pathway mode,
> scenario-modulated fundus, SDF AO and soft shadows in heavy mode); CPU-rasterized perimetry maps,
> scene art, optics diagrams and blur previews in `oculum`; a small WGSL compositor for first-person
> scenes. The **Ray-traced** toggle is now a heavier real-time SDF mode (more steps, AO, soft shadow,
> glossy reflection) — NOT progressive Monte-Carlo path tracing and no accumulation buffer. It can
> be switched off any time (`R`/top bar) and never auto-enables. See
> [05-architecture.md](05-architecture.md) and [docs/05-benchmarks/00-benchmarks.md](../05-benchmarks/00-benchmarks.md).

# Rendering & ray-traced mode specification

## 1. Goals

"Ultra-realistic, cinematic, ray-traced-like" **in the browser**, interactive by default,
with **ray tracing optional and switchable off** when too slow. No Blender, no external
models, no external textures.

## 2. Two-tier renderer

### Tier A — Cinematic raster (default, interactive)

**Renderer:** `THREE.WebGLRenderer({ antialias:false, powerPreference:"high-performance" })`,
WebGL2, `logarithmicDepthBuffer:false`, pixel ratio capped by quality (Performance 1,
Balanced min(dpr,1.75), Cinematic min(dpr,2)). Local clipping enabled for cutaway.
`renderer.toneMapping = ACESFilmicToneMapping`, exposure ~1.0–1.15, sRGB output.
Transmission render target resolution scale 0.75 (Balanced) / 1.0 (Cinematic).

**Environment:** custom procedural studio HDR constructed in code — an equirectangular
`DataTexture` (float/half-float, 1024×512) with dark navy/charcoal dome, large soft warm key
softbox upper-left-front, cool cyan-white rim strip behind-right, small warm amber bounce
low, thin bright strip for corneal streak highlights, gradient horizon. Prefiltered with
`PMREMGenerator.fromEquirectangular` → `scene.environment` (intensity 0.9–1.3). Plus
practical lights: hemisphere (subtle), key directional (warm, casts shadow, 2048 map on
Balanced/Cinematic), cool rim directional, low amber point/spot for vitreous depth. A soft
radial gradient backdrop plane or renderer clear colour `#05070c`; optional large dark
ground disc with subtle reflection/roughness to anchor shadows; floating dust motes? no
(keep clinical).

**Materials & shaders:**
- **Cornea:** custom aspheric cap geometry (Q = −0.26) + `MeshPhysicalMaterial`:
  `transmission: 1, ior: 1.376, thickness: 0.55, roughness: 0.025, metalness: 0,
  clearcoat: 1, clearcoatRoughness: 0.015, iridescence: 0.35, iridescenceIOR: 1.3,
  iridescenceThicknessRange: [120, 420], attenuationColor: #cfe9ff, attenuationDistance: 6,
  envMapIntensity: 1.5, specularIntensity: 1, side: FrontSide, transparent: true?` (transmission
  handles blend; depthWrite false to avoid sorting artefacts over iris/lens). Add tear film
  shell with clearcoat/iridescence lower opacity to simulate wet meniscus.
- **Iris:** custom `ShaderMaterial` on a circular polar mesh (radius ~5.9 mm, slightly
  concave behind limbus): uniforms `uPupilRadius`, `uIrisOuter`, `uTime`, colours
  (inner amber #9a5a22, mid hazel #6e3f1c, outer dark brown #2a160b, collarette #c98a4a,
  limbal #120a06). Fragment: polar coords (`r` from pupil edge to limbus, `θ`), radial
  fibres (`sin(θ·k + noise)` multi-frequency), FBM in `(θ, r)` for crypts, collarette ring at
  ~35% of iris width, dark limbal band, pupil ruff dark edge, contractile furrows, lighting
  shading from radial normal + front light + subtle caustic shimmer; discard inside pupil
  radius. Rendered *before* cornea so transmission refracts it. Material is `DoubleSide`,
  no depthWrite issues.
- **Lens:** lathe biconvex, `MeshPhysicalMaterial` transmission 0.94, ior 1.42, thickness
  3.5, roughness 0.06, color #f3ead8, attenuationColor #e9dcc2, attenuationDistance 4,
  clearcoat 0.6, opacity 0.9; visible in cutaway/exploded; subtle texture/bump of lens
  fibres.
- **Sclera:** `MeshPhysicalMaterial` with 2048×1024 canvas texture (warm off-white gradient,
  collagen mottling, limbal pinkness, branching episcleral vessels concentrated anteriorly),
  roughness map/bump from same texture; clearcoat 0.35, sheen 0.4, sheenColor pinkish,
  roughness 0.42, envMapIntensity 0.8. Shell geometry with limbus cut angle.
- **Choroid:** dark red-brown canvas texture (mottled vasculature, vortex vein ampullae),
  roughness 0.55, subtle emissive red 0.02; only visible in cutaway/explode.
- **Retina:** inner shell with 2048×1024 fundus canvas texture (pale orange/salmon with
  subtle mottling, darker macula lutea, foveal reflex/avascular zone, optic disc pale pink
  with cup shading, darker peripheral ora serrata, painted vessel silhouettes as backup);
  roughness 0.5, clearcoat 0.25 (wet ILM), emissive slight warm 0.03; `side: BackSide`
  (viewed from inside vitreous) plus a subtle outer/backside material for cutaway? Build
  two render layers or `DoubleSide`.
- **Ciliary body:** lathe band + processes (radial ridges/instanced small cones/torus),
  reddish-brown PBR with procedural bump; 72 zonule fibres as `LineSegments`/thin tubes
  semi-transparent white.
- **Vessels:** TubeGeometry along curves; arteries #d43a2a, veins #5a2e6e (or deep blue-red),
  roughness 0.35, clearcoat 0.4, slight emissive pulse uniform/animation; exaggerated
  calibre (~1.8×); flow particles: small additive sprites/points moving along selected
  curves deterministically, count controlled by quality.
- **Muscles:** custom ribbon geometry (elliptical flattened tube along curve) with striated
  canvas normal/bump map, color #b4514d / #c46a60, sheen 0.6, clearcoat 0.35, roughness
  0.5; gentle contraction scale animation.
- **Optic nerve:** custom curve tube; dural sheath pale cream-pink clearcoat, inner core
  slightly darker with longitudinal texture; central retinal vessels inside.
- **Visual pathway:** simplified tubes for nerves/tracts + ellipsoids for LGN + cortex mesh
  (folded plane/parametric hemisphere patch, pinkish-tan PBR) toggled/zoomed for pathway
  preset and migraine overlay.
- **Vitreous:** very subtle transparent sphere/shell (or none in default; faint bluish
  fresnel), haze overlay sprites when scenario needs.
- **Additional polish:** `ContactShadows`-like soft blob via ground shadow; tiny eye
  floaters? Only pathology overlay; dust-free clinical.

**Post-processing (raster):** `EffectComposer` with HDR half-float render target:
1. `RenderPass`
2. `UnrealBloomPass` (strength 0.22–0.38, radius 0.5, threshold 0.82) — highlight glints
   on cornea, emissive overlays, lens flare feel.
3. Optional `GTAOPass`/`SSAOPass` only on Cinematic + capable GPU (can skip if unstable).
4. Custom `CinemaPass` `ShaderPass`: vignette (soft, radial 0.25–0.45), subtle chromatic
   aberration (radial, 0.0015), film grain (temporal deterministic seed from time if
   playing; static otherwise), slight contrast/split-tone lift (shadows cool, highlights
   warm), optional sharpen — all measured so it looks filmic not noisy.
5. `OutputPass` (ACES filmic + sRGB + dithering) and `SMAAPass` at the end (SMAA applied on
   LDR output; order: composer render → SMAA or use `SMAAPass` inside chain). Actually use
   `EffectComposer` + RenderPass + UnrealBloomPass + ShaderPass(Cinema) + OutputPass, and
   `renderer.antialias` via composer multisampling; add `SMAAPass` before Output preferable
   in linear? Simpler: use `SMAAPass` after OutputPass in the chain.

**Quality presets:**

| Setting | Performance | Balanced (default) | Cinematic |
|---|---|---|---|
| DPR cap | 1.0 | 1.75 | 2.0 |
| Shadows | off / 1024 | 2048 PCFSoft | 2048 PCFSoft |
| Bloom | low/off | on | on |
| GTAO | off | off | on (if available) |
| Transmission scale | 0.5 | 0.75 | 1.0 |
| Muscle/zonule detail | low | med | high |

**Adaptive performance:** rolling frame time in render loop; if average > 45 ms for 2 s in
raster, show a non-intrusive toast suggesting Performance quality / disabling ray tracing;
never silently drop quality (unless user clicks).

### Tier B — Ray-traced (optional, progressive)

- Dependency: `three-gpu-pathtracer@0.0.28` (`WebGLPathTracer`, WebGL2) + `three-mesh-bvh`
  (peer). Imported lazily via dynamic `import()` only when user enables ray tracing, so the
  default bundle stays small and startup instant.
- **Same scene, raster-safe conversion:** path tracer supports MeshStandard/Physical
  materials, lights, environment map (needs equirect texture for environment sampling:
  keep the procedural equirect `DataTexture` available). On enable:
  - create `WebGLPathTracer(renderer)`
  - configure `renderScale` (Performance 0.5, Balanced 0.75, Cinematic 1.0), `bounces: 4`,
    `transmissiveBounces: 4`, `filterGlossyFactor: 0.5`, `samples` unlimited/progressive,
    `minSamples` 1, `renderToCanvas: true`, `rasterizeScene: false`
  - `await setSceneAsync(scene, camera, { onProgress })`
  - each animation frame if camera/scene dirty → reset & setScene again (debounced while
    dragging: only restart on `controls.end`, pause accumulation during drag), else call
    `renderSample()`; draw to canvas via `renderToCanvasCallback` default or call
    `renderer.render`? Verify API: `WebGLPathTracer` has `setScene`, `renderSample`,
    `reset`, `pausePathTracing`, `enablePathTracing`, `renderToCanvas`. We'll verify at
    build time and use documented flow.
  - overlay HUD shows sample count and samples/sec.
- **Limitations handled:**
  - Cutaway clipping planes are not supported in path tracing → on enable, force/notify
    "Cutaway is paused while ray tracing; raster shows section"; optionally restore cut
    slider visually disabled. Explode/visibility still work (rebuild scene on change).
  - ShaderMaterial iris (custom GLSL) is not understood by path tracer → when enabling,
    swap iris material to a solid-tinted `MeshPhysicalMaterial` fallback (the library's
    texture atlas proved unreliable with canvas textures in 0.0.28, so the ray scene uses
    plain tints); swap back on disable.
  - **Final implemented ray-safe scene:** ray mode hides `cornea`, `lens`, `tear-film`,
    vitreous ghost, limbus, zonules, flow particles, ground and overlays; tints sclera /
    retina / choroid / optic nerve / muscles / iris fallback with representative albedo
    colours (maps removed); keeps pupil disc, ciliary body, RPE, macula/fovea/disc patches,
    vessels, optic nerve, muscles and sclera; boosts lights/environment modestly; uses a
    custom fullscreen ACES display pass with bilinear upsample of the float target.
    Patched `three-gpu-pathtracer@0.0.28`: disabled the unused `material.matte` early-out
    which discarded ordinary MeshStandard/MeshPhysical materials on this stack.
  - Path tracing is static/accumulating: animations pause while tracing; camera orbit
    resets accumulation via `setCamera`; scene/selection/quality changes rebuild lazily.
    Good for a "beauty shot".
- **Performance guard / disable:**
  - `RayTraceController` measures `samplesPerSecond`. If after ~4 s s/sec < 1.2 or frame
    accumulation stalls (watchdog) on Balanced/Cinematic, show toast: "Ray tracing is slow
    on this GPU — switch back to Cinematic?" with button; never block UI.
  - Toggle off at any time: dispose path tracer/BVH lazily, re-enable raster renderer, render
    next frame immediately. No reload.
  - If WebGL2 missing, dynamic import fails, `setSceneAsync` rejects, or context lost:
    catch typed error → fall back to raster, show clear notice; app remains usable.
- **Quality UX:** top-bar switch "Ray-traced" with a tooltip explaining progressive mode,
  sample counter chip, and "Off (interactive)" state. Keyboard `R` toggles.

## 3. Procedural environments/textures details

- All canvas textures seeded deterministic (`rng(seed)` LCG in `packages/view/src/rng.ts`).
- Textures created once, `colorSpace = SRGBColorSpace` for color maps; bump/roughness maps
  linear; anisotropy 8.
- Studio environment equirect generated into `Uint16Array`/`Float32Array` RGBA; check
  Three.js support for `DataTexture` with `HalfFloatType`/`FloatType` and PMREM; fallback to
  canvas LDR equirect (with bright white softboxes) if float env has issues. Use
  `EquirectangularReflectionMapping`.
- Keep number of draw calls modest: merge static geometry per material where easy;
  instanced meshes for zonules? (lines are cheap), ciliary processes, particles, immune
  cells, retinal patches. Target < 150 draw calls.

## 4. Performance budget

- Startup: geometry+textures < 600 ms on desktop; first raster frame < 300 ms; steady 30–60
  fps at Balanced on integrated GPU (Intel Iris Xe class).
- Field perimetry canvas: render grid 160×144 to offscreen ImageData, scale to canvas with
  smoothing; recompute only on state/time change, not every frame if static; during episode
  playback throttle to 15–20 fps.
- Scene simulation canvas: 400×400 internal, field eval 160k pixels × simple primitives at
  15–20 fps while playing; static frame cached.
- Ray tracing: progressive, any sample rate acceptable, never blocks interactions; auto
  hint under 1.2 samples/s; can always disable.

## 5. Browser verification plan

- Run Vite dev server, browse with real Chrome (WebGL2 + WebGPU available), screenshot
  Atlas default, cutaway, explode, selected structure, each mode; check console for errors;
  toggle ray tracing and verify canvas changes / controls work / fallback message; measure
  field update responsiveness manually via scripted Playwright-like evaluation if needed.

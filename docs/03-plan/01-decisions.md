# Architecture & product decisions (ADRs)

## ADR-001 — Package manager/runtime: Bun workspaces, Vite dev server
Bun 1.4.5 is available and matches the reference workspace. Domain tests run with `bun test`.
Vite 8 builds the browser app. `typecheck` is `tsc --noEmit` strict.

## ADR-002 — Effect-TS version: `effect@3.22.6` (3.x stable API)
Effect 4.x is latest (`4.2.1`) but API churn is high; 3.22.6 is the mature previous line with
well-known `Schema`, `SubscriptionRef`, `Layer.scoped`, `Context.Tag` APIs. Used across
domain services, schemas, store, actions, boot program and loops.

## ADR-003 — No React; TypeScript + DOM + Three.js only
User asked "only TypeScript". UI is imperative DOM with small typed helpers, styled CSS.
Effect `SubscriptionRef` streams drive UI updates; avoids React/R3F dependency and keeps
the app in one language/pattern. Three.js is used imperatively inside a scoped Effect
service.

## ADR-004 — Fully procedural anatomy (no external meshes/assets)
No Blender, no GLB downloads, no external textures/fonts. Geometry is generated from
millimetre dimensions in `@oculum/core`; textures are deterministic canvases; the HDR
environment is generated in code. This keeps the app self-contained/offline and avoids
third-party anatomy license obligations (BodyParts3D/Z-Anatomy CC BY-SA would require
attribution/share-alike). Z-Anatomy/TotalSegmentator/Slicer are documented as real-scan
sources for a future patient-specific pipeline, out of scope.

## ADR-005 — Visual-field engine as pure deterministic kernel
All defects are mathematical primitives in `@oculum/vision`; perimetry maps, scene
compositing, 3D retinal patches and metrics consume the same model. Seeded PRNG only.
Not a calibrated perimetry device; UI labels it "illustrative".

## ADR-006 — Two-tier rendering: Cinematic PBR default, optional path tracing
Default WebGL PBR gives interactive 30–60 fps and full features (transmission cornea,
custom iris shader, clipping, overlays). Ray tracing is opt-in via
`three-gpu-pathtracer@0.0.28` `WebGLPathTracer` (WebGL2, no React peer requirement).
Rationale: path tracing is beautiful but expensive and static; user explicitly wants it
disable-able. On enable: lazy import, BVH scene build (sync `setScene`), progressive samples
(1×1 tiles), custom ACES display pass; cutaway/overlays are paused (raster-only) with a
notice. Implemented ray-safe scene: cornea/lens/tear/zonules/flow/ground hidden, canvas maps
replaced by representative albedo tints, iris fallback tinted solid, lights/env mildly
boosted. A bun patch (`patches/three-gpu-pathtracer@0.0.28.patch`) disables the unused
`matte` early-out that discarded every surface on this stack. Throughput monitor: warning
toast + one-click "Turn ray tracing off" if average < 1.5 samples/s after 7 s. On failure:
clear notice + automatic fallback to raster. 0.0.29+ requires React/R3F, so 0.0.28 is pinned.

## ADR-007 — Case data is narrative + evidence tiers, not diagnosis
All clinical copy distinguishes documented/patient-reported/inference/speculation/comparator.
Prominent disclaimers and emergency red flags. Hypothesis matrix includes fit, gaps and
discriminating tests. No diagnostic claims.

## ADR-008 — Vision Lab scene is procedural 2D canvas, not a second WebGL scene
Pixel-accurate compositing of transmission/glow fields is simpler and faster in 2D
`ImageData` at 360–420 px; avoids a second renderer and extra GPU cost; guarantees field
maps and scene view agree. Scene patterns: Amsler grid, reading card, night street, Snellen.

## ADR-009 — State via one `SubscriptionRef<AppState>` + pure actions
Single source of truth; view and UI both subscribe. Transient values (FPS, ray sample
counts) throttled into state or local refs to avoid render feedback loops. Playback is an
Effect fiber updating scenarioT on interval; stale fibers interrupted on scenario/mode
change.

## ADR-010 — Blood language: not adopted yet (toolchain unavailable)
Checked 2026-12-15: anomalyco/blood repository contains only README/LICENSE/SECURITY/issue
templates; site says compiler/docs "arrive next week"; only prebuilt native CLI tools
(bgrep/bfd/bdu/bjq/bawk) are installable. The X post's WASM+WebGPU typeface demo has no
public compiler/toolchain/source to reproduce. Per user instruction ("only if possible else
TypeScript with Three.js"), we implement in TypeScript/Effect/Three.js. Pure field/particle
kernels are isolated so a Blood/WASM module could be swapped in later if/when the compiler
ships.

## ADR-011 — Deterministic timeline & seeded baseline lesions
Baseline lesions are authored as a fixed seeded table with `appearYear` so 2014–2026 loss is
monotonic and reproducible across reloads/engines; OD calibrated ~6–8% central-30° model
loss vs subjective ~7%, OS milder. Caveat displayed.

## ADR-012 — Quality presets + adaptive toast, never silent degradation
Performance/Balanced/Cinematic control DPR, shadows, bloom, transmission scale, AO. Slow
frames trigger a suggestion toast; user chooses. Ray tracing throughput guard similarly
suggests disabling rather than surprising the user.


---

## ADR-013 — Rewrite fully in Rust with Rune; remove TypeScript (2026-12-15)

Status: **accepted; supersedes ADR-001, ADR-002, ADR-003, ADR-009, ADR-012** for implementation.

After the Effect-TS + Three.js prototype and its independent review, the user requested a
different plan: program the whole app in **Rune** exactly like `anomalyco/opencode-rune` and run it
in the browser as WebAssembly, fully in Rust with no TypeScript. The implementation now uses Rune
(pinned git rev), a thin `apps/web` wasm-bindgen cdylib, Rune's `scripts/web-build.sh` pipeline, a
single `AppState` with plain Rust actions/poll/on_key, and custom WGSL/CPU rendering. Rust was
chosen over keeping a TS UI because Rune replaces the DOM/React/Three layer and compiles to wasm
with WebGPU. The earlier Bun/Effect/Three packages, tests, bun lockfile, patches and Vite config
were removed from the repository after backing up the domain logic in the new Rust crates.

## ADR-014 — All features in Rust: pure domain crates + Rune UI + WGSL/CPU raster

Status: accepted.

- Domain code (`oculum-core`, `oculum-optics`, `oculum-vision`) is zero-dependency pure safe Rust so
  it is deterministic, natively testable, and compiles unchanged to wasm.
- UI is Rune elements in `crates/oculum` (`view` returns three-column panels, overlays and modals).
- 3D eye is a procedural SDF raymarcher in WGSL (`eye.wgsl`) with no meshes/assets; labels/picking
  use projected anchors and Rune chips.
- Perimetry maps, scene art, optics diagram and blur preview are rasterized in Rust to `Pixels`.
- First-person scenes are a tiny WGSL compositor over a CPU-sampled field texture.
- Files like `scripts/web.sh` are build shell glue, `scripts/web-build.sh` is Rune's own pipeline;
  there is no TypeScript/JavaScript source in the repo (only build-generated wasm-bindgen JS and
  the custom boot shell `apps/web/index.html`).

## ADR-015 — Ajika for fast iteration, native-only

Status: accepted with limitation.

The user asked to use `rust-glancer/ajika` for fast iteration. Ajika 0.2.1 (git pinned
`90233b35…`) is integrated in `crates/oculum-ajika` with typed inputs/queries over the domain crates
and a persistent `.ajika-cache` database (`frame`, `optics`, `suite`, `bench` commands; cached
query wall time ≈0.2 ms; repeat run executes 0 queries). It was tested for wasm first:
`ajika_storage` fails to compile for `wasm32-unknown-unknown` because
`transaction/mod.rs` unconditionally calls Unix `FileExt::read_exact_at`. Patching upstream storage
was out of scope, so Ajika is intentionally a native dev/iteration tool, not a browser dependency.
Within the browser app, Rune `Pixels` caches and dirty flags avoid recomputing unchanged work.

## ADR-016 — Ray-traced mode as heavier real-time SDF mode, disclosed

Status: accepted.

The WGSL terrain cannot use `three-gpu-pathtracer`; implementing true progressive path tracing
needs multi-pass accumulation and was not available through a single `ElementShader`. The toggle now
switches to more march steps, SDF ambient occlusion, 8-step soft shadow and extra glossy studio
reflection. UI copy, README, help and docs explicitly call it a heavier real-time mode, not a
progressive path tracer; the toast explains cost and offers disable; it never auto-enables.

## ADR-017 — Rust static server and custom boot page

Status: accepted.

Python's `http.server` produced intermittent `ERR_CONTENT_LENGTH_MISMATCH` on large wasm in
testing; Bun-based server was replaced to keep the repo TypeScript-free. `crates/oculum-serve` is a
zero-dependency Rust HTTP/1.1 server with `application/wasm` MIME and Content-Length; `apps/web/index.html`
is a custom boot shell (OCULUM brand, loading status, readable error panel, first-frame fade) that
replaces the auto-generated Rune page and loads `./app.js` + `./app_bg.wasm`. Build output keeps
the generated `.js`/`.wasm` artifacts; `.d.ts` artifacts are deleted by `scripts/web.sh`.

## Earlier ADRs (historical)

ADR-001 (Bun/Vite), ADR-002 (Effect 3.22.6), ADR-003 (no React; TS+DOM+Three), ADR-009
(SubscriptionRef store), ADR-010 (Blood not adopted), ADR-012 (quality presets/adaptive toast) described
the first TypeScript implementation and are retained for history. ADR-004 (procedural, no external
assets), ADR-005 (pure deterministic field kernel), ADR-006 (two-tier rendering, optional disable-able
ray mode — now real-time heavy SDF mode), ADR-007 (case as narrative + evidence tiers), ADR-008
(procedural 2D scene, not a second WebGL scene — now CPU scene textures + WGSL compositor) and
ADR-011 (deterministic timeline/seeded baseline) still hold in spirit and were carried into Rust.


## Late-day decisions (2026-12-15)

- **ADR-018 — Flat light CAD visual system over dark technical viewports.** Following the SpaceX
  workspace reference, chrome switches to white/near-white flat panels, thin borders, square corners,
  compact Inter type and one engineering blue accent; 3D/raster viewports stay dark. Panels float
  over the stage with collapsible header strips, and all geometry is computed from measured root
  size (`Metrics`) rather than fixed columns.
- **ADR-019 — Focus presets for guts, blood supply and nerves.** The Anatomy Browser exposes four
  curated visibility/camera presets (All anatomy, Guts · Cutaway, Blood supply, Nerves · V1);
  all 29 structures remain individually toggleable. Short ciliary nerves were added as a distinct
  neural structure rather than overloading the optic nerve.
- **ADR-020 — Decision tree and flash simulation as separate tabs.** Differential reasoning and
  flash pathophysiology get dedicated modes (`Decision`, `Flashes`) backed by pure-Rust teaching
  data and a CPU-rasterized animated circuit/field; neither replaces the deterministic field engine
  in Vision Lab, they explain mechanisms and route through tests/questions.
- **ADR-021 — Public GitHub Pages as `lambda-solver2`.** Repository is published publicly as
  `lambdasolver2/lambda-solver2` with GitHub Actions Pages build (native tests → wasm size build →
  artifact upload → deploy). Boot shell retries aborted module/wasm fetches; in-app 3D loading uses
  `cx.shader_status` with an animated indeterminate bar. Patient name is removed repo-wide.

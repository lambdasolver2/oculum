# Architecture — Rust + Rune + WebGPU on wasm32

Status: **current implementation** (rewritten from the earlier Effect-TS + Three.js design on
2026-12-15). Sections describing Bun/Effect/Three packages in git history are superseded.

## 1. Workspace layout

Use a short domain name for each Rust module. A single-file feature such as `optics.rs`
can grow into a module with children without moving its entry point. For example:

- `body.rs` owns the whole-body scene; `body/` contains `gpu.rs`, `model.wgsl`, `muscles.rs`, `phone.rs` and `tree.rs`.
- `eye.rs` owns camera and shader parameters; `eye/` contains the view, MRI, tiled renderer and shaders.
- `cells.rs` owns retinal biology and flow; `cells/view.rs` presents it and `cells/model.wgsl` renders it.
- `oculum-core/src/case.rs` exposes the case model and loads its data from `case/data.rs`.

Use the folder to supply context rather than repeating the domain in child filenames.

```
apps/web                 cdylib oculum-web (wasm-bindgen start → oculum::start) + custom index.html
crates/oculum-core       pure Rust: Systems/Structures catalog (6 systems, 28 structures), dimensions, CaseDossier
crates/oculum-optics     pure Rust: ReducedEyeInput/evaluate_reduced_eye, TraceOptions/trace_fan (vector Snell)
crates/oculum-vision     pure Rust: FieldModel/FieldSample, baseline lesion tables, 9 scenarios,
                         compute_scenario_frame, perimetry sampling, metrics, overlay descriptors
crates/oculum            Rune app: state/actions, poll/on_key, views (atlas/vision/case/optics),
                         theme helpers, WGSL shaders (eye/model.wgsl, vision.wgsl), CPU rasterizers,
                         Rune ElementShader uniform packing and camera/label projection
crates/oculum-ajika      native-only Ajika inputs/queries + CLI over the domain crates (incremental cache)
crates/oculum-serve      tiny zero-dependency Rust HTTP static server for apps/web/dist
scripts/web-build.sh     Rune upstream web pipeline (cargo wasm32 + wasm-bindgen + optional wasm-opt + staging)
scripts/web.sh           dev / build / serve wrapper around web-build.sh + custom index copy + oculum-serve
vendor/{wgpu,wgpu-hal,naga,parley_engine}   Rune's vendored patched engine crates (applied via [patch.crates-io])
```

Dependency direction is one-way: `apps/web → oculum → {oculum-core, oculum-optics, oculum-vision}`;
`oculum-ajika` and `oculum-serve` are side tools; domain crates know nothing about Rune, DOM or GPU.

## 2. Rune app model

- **Entry**: `apps/web/src/lib.rs` exports `#[wasm_bindgen(start)] start()` → `oculum::start()`,
  mirroring opencode-rune's thin `apps/web` wrapper.
- **Spec**: `AppSpec { title, size: (1280, 860), min_size: Some((940, 640)), init: AppState::new,
  view, fonts: &[], families: ("Inter", "ui-monospace"), poll: Some(poll), on_key: Some(on_key) }`.
- **State** (`crates/oculum/src/state.rs`): one `AppState` with mode, atlas camera/explode/cutaway/
  visibility/orbit, scenario clock/aura/eye/playback speed, vision eye/scene/FOV, optics axial
  length/accommodation/light, case filter, tour state, help/toasts, and derived caches.
  Actions are methods on `AppState`; views are pure `fn(&AppState, &mut Cx<AppState>) -> (El, El, El)`
  returning left panel, stage and right panel for the active mode.
- **Caches**: `AppState.caches` (`raster::Caches`) owns Rune `Pixels` handles for perimetry maps,
  four 320×320 base scene art canvases, the 112×112 scene-field texture, the optics ray diagram,
  blur preview and a 440×300 Snellen base. Actions mark `vision_dirty`/`optics_dirty`; `poll`
  recomputes only when the active mode needs them and records timing marks under wasm.
- **Polling**: `poll(s, t, tx)` advances `scenario_playing` at 10 Hz ticks (wrapping by scenario
  time model, multiplied by `play_mult`), advances `tour_playing` every 10 s using clamped dt,
  increments auto-rotate yaw with `tx.wake_after(Duration::ZERO)`, expires toasts, and refreshes
  dirty vision/optics caches. If the mode is Atlas, scenario changes do not recompute Vision
  caches; switching to Vision marks dirty and `poll` refreshes before the view commits.
- **Keys**: `on_key` handles `1–4` modes, Space play/pause, `R` ray mode, `L` labels, `C` cutaway
  toggle, `E` explode toggle, `?` help, Esc (close help → deselect → exit tour). Text input focus
  suppresses shortcuts via `tx.text_focused()`.
- **Overlays**: root stack = topbar + 3-column main (left 232 px / flexible stage / right 288 px) +
  footer. Toasts, tour card and help modal are absolutely positioned siblings computed from
  `cx.layout_size("app-root")`. Help modal is a fixed-height scrollable card with footer close.

## 3. Rendering pipeline

### 3.1 Atlas — WGSL SDF eye (`crates/oculum/src/eye/model.wgsl`)
- Uniform block packed in `eye.rs` (28 f32 slots): aspect, time, camera yaw/pitch/dist/
  target, FOV scale, view mode (0 orbit, 1 fundus, 2 pathway), cutaway, explode, pupil radius,
  accommodation, flow, selected/hovered ids, ray-mode, quality, system mask, two 14-bit structure
  visibility masks, isolate, scenario id, scenario t, scenario eye, scenario overlay envelope,
  aura/TIA flag (slot 27).
- Camera presets: Home, Anterior, Lateral, Cutaway, Fundus (inside vitreous, free yaw/pitch clamped),
  Optic nerve, Orbit, Pathway. Explode adds `+27 mm` distance and `+7.5 mm` target Z so peeled
  anterior segments stay framed; orbit drag adjusts yaw/pitch offsets.
- Scene `oc_map(p)`: SG/ellipsoid/capsule/torus unions for sclera (11.38–11.86 mm shell with
  limbus cone opening), cut-away choroid/RPE/retina shells (only when cutaway/explode or sclera
  hidden, otherwise occluded), limbus torus, four vortex vein double-capsules, posterior ciliary
  artery capsules, six extraocular muscle capsules, ciliary ring with 72 angular ripples, zonular
  cone, biconvex lens ellipsoid, iris slab with animated pupil radius, optic nerve capsule, and
  (only in pathway mode) chiasm/tracts/LGN/radiations/V1 ellipsoids.
- Cutaway: a box in upper-temporal-anterior quadrant (`x>-0.6, y>-0.6, z>mix(13.4,-5.5,cutaway)`)
  is subtracted from each SDF via `oc_cut` (a no-op when cutaway < 0.0005).
- Explode offsets anterior groups along +Z: ciliary 2.2, zonules 3.2, lens 4.6, iris 8.5, analytic
  cornea/tear 15 mm (all scaled by explode).
- Wet cornea: an analytic sphere cap (R 7.8 mm centred at z = 5.03 + offset) refracts the primary ray
  into the eye (`eta = 1/1.376`), and contributes a Fresnel reflection layer using `oc_studio_env`
  plus two sharp light lobes; tear film adds a cyan edge sheen. In cutaway/explode the same cap is
  cut with the quadrant box and the baseline Fresnel increases so the floating cap reads as glass.
- Ray marching: 42 (Performance) / 56 (Balanced) / 72 (Cinematic) steps; ray mode adds 24 steps,
  SDF AO (2 taps), 8-step soft shadow and extra glossy reflection. Normal via 4-tap tetrahedron.
- Shading: procedural iris (radial fibres, crypts, collarette, root/limbus darkening), sclera with
  limbal blush and procedural episcleral vessels, retina/choroid/RPE palette, optic nerve sheath
  striation, muscle striation, V1 sulci/calcarine, pathway flow pulse, selection/hover rim accents.
- Lens seen through an intact pupil is darkened by projecting the hit onto the iris plane and testing
  the pupil hole, so the pupil reads dark while a cut/exploded lens shows its amber fibres.
- **Fundus mode**: camera at (0,0,3) inside the globe, hits the interior sphere radius 10.94 mm;
  `oc_retina_color` draws orange fundus reflex with mottling, choroidal bands, dark macula, fovea
  with light reflex, arcade/nasal vessels (`oc_vessels` polar + segment SDFs) and optic disc rim/cup
  with converging trunks, plus scenario-specific modulation (VZV whitening/dots, infectious veil,
  immune specks/photopsia, mitochondrial central dimming, vasospasm pale patch/rim, Susac cuffing).
- **Pathway mode**: wide orbit camera showing globe, optic nerve, chiasm/tracts/LGN/radiations and
  V1; migraine-aura scenario drives a cortical wave ring/negative scotoma on V1.
- **Selection**: SDF hits get teal (selected) or gold (hovered) rim accents; fundus draws concentric
  target rings around selected fovea/macula/disc/retina. Labels in orbit/pathway modes are DOM-free
  Rune chips projected with the same camera math, greedy non-overlap spacing, facing filter, HUD
  avoidance and selected/hovered priority; clicks on the shader pick the nearest visible projected
  anchor (approximate picking, not exact ray/SDF click).

### 3.2 Vision Lab compositor (`vision.wgsl` + `raster.rs`)
- Base scenes (Amsler, reading card, night street, Snellen) are rasterized once into 320×320 RGBA
  `Pixels` using a procedural 5×7 bitmap font, deterministic hash grain, neon glow and gradients.
- The field map is sampled on CPU at 112×112 over the chosen half-FOV into RGBA (transmission,
  glow/3, distortion, in-field) and bound as texture 1.
- `vision.wgsl` samples the selected base texture (texture 0) with distortion UV offset, multiplies
  by transmission/in-field, and adds warm additive glow (`(1.0, 0.83, 0.48) * min(1.7, glow*3) * 0.95`).
- Perimetry maps: 96×86 CPU field grid bilinearly upscaled into 320×288 RGBA with radial grid rings
  and 30° spokes, dashed amber blind-spot ellipse, fixation crosshair/dot, vignette and bitmap labels
  (SUPERIOR/INFERIOR/NASAL/TEMPORAL corrected for OD vs OS, degree ticks, eye tag, blind spot label).

### 3.3 Optics
- `oculum-optics::trace_fan` computes 17 rays through four spherical surfaces (2 cornea, 2 lens).
- CPU raster diagram (900×380) draws mm grid, dashed axis, filled cornea/lens cross-sections,
  surface arcs, rays (edges gold / inner cyan), focus marker, retinal blur bracket, labels and a
  colour-coded verdict (`EMMETROPIC` / `MYOPIC` / `HYPEROPIC`).
- Blur preview: 440×300 base Snellen chart blurred by two separable sliding-window box passes with
  radius from `blur_arcmin * 0.42`; vignette + border.

### 3.4 Rune theme
Dark clinical palette constants in `theme.rs` are linear `Color { r, g, b, a }` values (precomputed
from sRGB hex because `Color::srgb` is not const). Shared widgets: `txt`, `para`, `flex_para`
(row-safe wrapping paragraph), `bullet`, `badge`, `chip`, `pill`, `button`, `slider` (drag, wheel
steps, keyboard step, a11y range value, pointer-handled track), `card`, `panel_head`.

## 4. Web build pipeline

- `rust-toolchain.toml` (1.99.1, wasm32 target, clippy/rustfmt) and `.cargo/config.toml`
  (`git-fetch-with-cli`, wasm `getrandom_backend="wasm_js"`, `+simd128`, 2 MiB shadow stack).
- `Cargo.toml` pins `rune` to git rev `ebb7f1ed090048f6df9c74b5cbfdab7a657c76b1` and mirrors Rune's
  `[patch.crates-io]` using vendored `wgpu`, `wgpu-hal`, `naga`, `parley_engine` (without these,
  Rune's text shaper fails against crates.io `parley_engine`: missing `trim_thread_caches`,
  `with_ascii_font_hint`, `total_retained_bytes`).
- `scripts/web-build.sh` (copied from Rune) selects `oculum-web` cdylib, builds
  `wasm32-unknown-unknown` with the dev (`web-dev`, deps opt-level 1) or release profile (`--size`:
  opt-level z, fat LTO, codegen-units 1, panic abort, strip, optional `wasm-opt -Oz`), runs
  `wasm-bindgen --target web --out-name app`, stages snippets, hashes/stamps assets, and writes
  the folder atomically.
- `scripts/web.sh` runs Rune's script, copies `apps/web/index.html` over the generated page, and
  removes `.d.ts` artifacts. `scripts/web.sh serve` runs the compiled `oculum-serve` Rust server.

## 5. Ajika dev cache

`crates/oculum-ajika` is a native binary using `ajika 0.2.1` (git pinned). Inputs:
`VisionInput { scenario, t_milli, aura, scen_eye, eye, fov }` and
`OpticsInput { axial_micro_mm, accommodation_permille, light_permille }`. Queries:
`scenario_info` (reads scenario id / clock), `frame_report` (depends on scenario_info + fields,
computes `frame_for_scenario` + per-eye/binocular metrics), `compact_metrics` (consumer of
`frame_report`) and `optics_report`. The database opens persistently at
`.ajika-cache/oculum-ajika` under a schema tag `oculum-ajika-v1`; CLI commands are `frame`,
`optics`, `suite`, `bench` (plus `--memory`). Upstream Ajika 0.2.1 cannot compile on wasm
(`ajika_storage` calls Unix `FileExt::read_exact_at` without cfg), so the cache is native-only.

## 6. Testing strategy

See [07-testing-verification.md](07-testing-verification.md). Domain crates are pure Rust and tested
natively (24 tests). The Rune UI/shader is verified in the real browser (WebGPU) because the
workspace is designed for `wasm32` first; native Rune runtime tests are not part of the current
build. Rasterizers and pure helpers are compiled into the wasm bundle and were exercised through
browser screenshots.


## Late-day UI/feature addendum

- Modes (display/hotkey order): **Atlas (1), Vision Lab (2), Differential (3), Flashes (4), Case (5),
  Optics (6)**. `Mode::ALL` drives the top bar; `on_key` maps 1–6.
- New crates/modules: `oculum-core/src/ddx.rs` (pure data + tests for 7 mechanistic domains, 3
  pattern lanes, 4 flash mechanisms); `crates/oculum/src/ddx.rs` (decision tree view);
  `crates/oculum/src/flashes.rs` (animated flash simulation); `raster.rs` adds
  `render_flash_circuit` and `render_flash_view` plus cache fields `flash_circuit`/`flash_view`.
- `theme.rs` now owns the flat CAD palette, `Metrics` responsive layout helper, `flat_panel`,
  `panel_rail`, `section_card`, panel strips, × close buttons, rectangular controls and sliders.
  Views return floating side panels + a centre element; `view()` builds `main-stack` as a full-size
  centre with sibling overlays.
- Eye shader uniform block is now **30 f32 slots**: existing 0–27 plus 28 = affected hemifield side,
  29 = visibility bits for structures ≥28 (bit 0 = short ciliary nerves). `oc_shader` packs
  visibility masks lo (0–13), hi (14–27), extra (28+).
- Anatomy catalog: 6 systems, **29 structures** (`short-ciliary-nerves` appended; ID order matches
  `STRUCTURE_IDS`). Shader geometry IDs 0–28; `anchor_for` includes the new structure.
- Atlas interaction: zoom multiplier in `AppState` (0.45–2.6) applied by `camera_cfg` as a dolly
  (orbit/pathway) or FOV scale (fundus), shared by shader, label projection and picking. Wheel and
  magnify handlers live on `atlas-host`; added to `camera_cfg` signature.
- Loading: `apps/web/index.html` boot card with progress steps and retry/ArrayBuffer fallback;
  `atlas_stage` reads `cx.shader_status(&ShaderSpec::new(EYE_WGSL))` to show/hide the animated
  loading overlay; `poll` wakes frames briefly after boot.
- Flash simulation state: `flash_mech`, `flash_t`, `flash_playing`, `flash_dirty`; `poll` advances
  phase and re-rasterizes while `Mode::Flashes`; `set_mode(Flashes)` refreshes immediately.
- Publishing: `.github/workflows/pages.yml` runs native tests, `scripts/web.sh build`, uploads
  `apps/web/dist` and deploys via `actions/deploy-pages@v4`; `.github/RELEASE.md` records the gate.

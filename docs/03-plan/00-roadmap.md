# Roadmap

Order of implementation. Status updated as work proceeds (2026-12-15).

## Phase 0 — Docs (done)
- [x] Autoresearch (GitHub/web): eye atlases, procedural eye shaders, perimetry/vision sims,
      path tracing, Effect-TS + Three.js, Blood language check.
- [x] Anatomy & optics notes, case analysis + hypothesis matrix, visual-field model notes.
- [x] Requirements, anatomy/scenario/field/rendering/architecture/UI/testing specs.
- [x] Roadmap, ADRs, limitations.

## Phase 1 — Workspace + domain packages
- [x] Root config (`package.json`, workspaces, tsconfig, Vite app config), install deps
      (`effect@3.22.6`, `three@0.187`, `three-gpu-pathtracer@0.0.28`, `three-mesh-bvh`,
      `@types/three`, `vite`, `typescript`, `@types/bun`).
- [x] `@oculum/core`: dimensions, structures catalog (schema-validated),
      `AnatomyService`, retinal↔field mapping helpers.
- [x] `@oculum/optics`: reduced eye, 2D exact ray tracer, blur/acuity, `OpticsService`.
- [x] `@oculum/case`: dossier data/schema, hypotheses, timeline, red flags,
      open questions, `CaseService`.
- [x] `@oculum/vision`: field engine (primitives, baseline seeded lesions, vasospasm,
      aura/TIA, sector/hemifield/ring/haze), metrics, sampling, `VisualFieldService`.
- [x] `@oculum/pathology`: scenario catalog, frame/overlay programs, `ScenarioService`.
- [x] Tests for all domain packages (`bun test packages`) + typecheck.

## Phase 2 — Three.js view (`@oculum/view`)
- [x] Studio HDR environment (procedural equirect + PMREM), lights, backdrop.
- [x] Procedural geometry: globe layers, aspheric cornea, iris shader, lens, ciliary body,
      zonules, vitreous/aqueous, optic nerve, muscles, visual pathway.
- [x] Procedural textures/materials: sclera, choroid, retina fundus, muscle striation,
      nerve, vessel; transmissive cornea; iris shader; flow particles.
- [x] Interactions: camera presets, controls, explode, cutaway clipping, visibility,
      selection/hover, isolate, labels projection, anatomy animations (pupil, accommodation,
      flow, gaze).
- [x] Scenario overlays: retinal patches, vessel spasm, viral/immune/bacterial/energy
      particles, cortical wave, vitreous haze.
- [x] Post-processing (bloom, cinema pass, SMAA, tone map) + quality presets.
- [x] Optional GPU path tracer (`WebGLPathTracer`) with progressive samples, ray-safe
      tinted scene, ACES display pass, bun patch fixing matte early-out, lazy import, error
      fallback, throughput guard + disable toast.
- [x] Viewport lifecycle + stats + picking API.

## Phase 3 — App shell (`@oculum/app`)
- [x] Effect runtime (`AppStore` SubscriptionRef, services/layers, actions, boot program,
      render loop fiber, playback fiber, toasts, error card).
- [x] HTML/CSS shell: top bar, mode tabs, left/right panels, bottom tour/scenario bar,
      responsive drawers.
- [x] Atlas mode UI (library tree/search, info panel, camera pills, sliders, HUD).
- [x] Vision Lab: perimetry renderer (OD/OS/OU), scene compositor (Amsler/Reading/Night/
      Snellen with field pixels, glow, peripheral mask), metrics, time/year playback, legend.
- [x] Case Dossier reader (timeline, hypothesis matrix + filters, red flags, open questions).
- [x] Optics mode (ray diagram canvas, controls, readouts, presets, blur preview).
- [x] Guided tour (steps applying snapshot, play/next/prev).
- [x] Loading/error states, help overlay, keyboard shortcuts, disclaimers.

## Phase 4 — Verification & polish
- [x] `bun run typecheck`, `bun run test` (37 pass), `bun run build` clean.
- [x] Browser run + screenshots for Atlas/cutaway/explode, Vision Lab scenarios, Case,
      Optics, ray-traced mode; fix visual/functional issues found.
- [x] Final README status + limitations + docs consistency check.


---

## Phase 5 — Rust + Rune + wasm rewrite (done 2026-12-15; supersedes Phases 0–4 as built)

- [x] Clone/read `anomalyco/opencode-rune` and `anomalyco/rune`; install rustup 1.99.1 + wasm32 target and wasm-bindgen-cli 0.2.130.
- [x] Workspace: `apps/web` + `oculum-core` / `oculum-optics` / `oculum-vision` / `oculum` / `oculum-ajika` / `oculum-serve`; vendor Rune's patched wgpu/wgpu-hal/naga/parley_engine and copy Rune `scripts/web-build.sh`.
- [x] Verify minimal Rune + ElementShader (WebGPU) in real browser, then port dimensions, 28-structure catalog, full case dossier, optics, field engine, baseline lesions and 9 scenarios to pure Rust with tests.
- [x] WGSL SDF eye: shells, iris/pupil, lens, ciliary/zonules/limbus, vortex/ciliary vessels, muscles, optic nerve, pathway/V1, cutaway, explode, selection accents, analytic wet cornea, fundus camera, scenario modulation.
- [x] Rune UI: four modes, 3-column layout, topbar/footer, sliders, scenario list, perimetry cards + compositor, case dossier with filters, optics lab, guided tour, toasts, help modal, keyboard shortcuts.
- [x] CPU rasterizers for perimetry, scene art, optics diagram, blur preview; bitmap font.
- [x] Ajika native incremental cache crate + CLI (frame/optics/suite/bench), persistent redb cache.
- [x] Remove all TypeScript packages/tooling; custom boot page; Rust static server; release size build.
- [x] Docs updated: architecture, rendering note, decisions (ADR-013…017), testing, limitations, plus reviewer report, benchmarks, journal.
- [ ] Future: progressive path-traced accumulation pass; exact SDF picking; automated browser tests; true responsive drawers; full independent re-review follow-ups (see reviewer report).

# OCULUM — Eye Atlas, Differential & Visual-Field Lab

> **Educational visualization, not a medical device and not a diagnosis.**
> The case is a patient narrative used as a design brief and is referred to only as **the patient**.
> Nothing here replaces an ophthalmologist, neuro-ophthalmologist, formal perimetry, OCT/OCT-A,
> MRI, ERG or genetic testing. See [docs/03-plan/02-limitations.md](docs/03-plan/02-limitations.md).

**Live site (GitHub Pages):** <https://lambdasolver2.github.io/lambda-solver2/>  
**Repository:** <https://github.com/lambdasolver2/lambda-solver2>

OCULUM is a **fully Rust** browser app built with **[Rune](https://github.com/anomalyco/rune)** — the
GPU-rendered Rust UI framework used by
[anomalyco/opencode-rune](https://github.com/anomalyco/opencode-rune/tree/dev) — compiled to
**WebAssembly + WebGPU** and served as a static bundle. There is **no TypeScript source**, no React,
no JavaScript UI, no Blender and no external 3D assets or network requests at runtime. Anatomy,
optics, visual fields, differential decision-tree content, flash pathophysiology, pathology
scenarios and the case dossier are pure Rust; the UI is Rune views plus custom WGSL shaders and CPU
rasterizers; a native **Ajika** query cache accelerates scenario/optics iteration on the host.

## What it does

| Mode | What you get |
|---|---|
| **Atlas** | Procedural 24 mm right eye drawn by one WGSL signed-distance-field ray marcher through Rune's `ElementShader` (WebGPU). 29 structures across 6 systems: sclera, cornea, tear film, limbus, anterior chamber, aqueous, iris, pupil, lens, ciliary body, zonules, vitreous, retina, macula, fovea, RPE, choroid, optic disc, optic nerve, short ciliary nerves, retinal arteries/veins, central retinal vessels, posterior ciliary arteries, vortex veins, episcleral/conjunctival vessels, extraocular muscles, visual pathway and V1. **Focus presets** open the inside of the eye (cutaway), the blood supply and the nerves/pathway in one click. Orbit drag, **scroll / pinch / +− zoom**, click-to-inspect, 8 camera presets (incl. Fundus and Pathway), world-space cutaway, exploded anterior segment, light/pupil, accommodation and flow sliders, optional heavier ray-traced SDF mode. |
| **Vision Lab** | Per-eye perimetry-style maps (OD + OS) and a first-person scene compositor (Amsler grid, reading card, night street, Snellen chart) sharing one deterministic Rust field engine. Eye OD/OS/OU, field of view 15/30/60/90°, 9 scenarios, episode playback, aura vs TIA/stroke comparator, **aura hemifield side selector**, vasospasm affected-eye switch, central-30°/full-field metrics and positive-glow metrics. |
| **Differential** | Interactive **visual decision tree**: three simple questions (one eye vs both eyes on the same side, timing, positive shimmer vs negative dark/grey) highlight one of three pattern lanes, then link to seven mechanistic areas — **autoimmune, blood & vascular, virus, cancer-associated antibody, bacteria, genetics, cortical & mechanical**. Each area has a visual card, mechanism explainer, examples, simple questions to ask, discriminating tests, fit with this patient's three threads and caveats. |
| **Flashes** | Animated **flash-pathophysiology simulation**: retinal vasospasm (the patient's shimmer episodes), cortical spreading depression (aura comparator), vitreoretinal traction and occipital TIA/stroke. A live circuit diagram traces the eye → optic nerve → chiasm → LGN → optic radiation → V1 pathway with phase-dependent changes; a second panel shows the OD/OS visual-field perception; five step cards explain trigger → retina → pathway → cortex → perception. |
| **Case** | Structured dossier: snapshot chips, timeline, symptom clusters, investigations with evidence status, 12 evidence-tiered hypotheses with fit/gaps/discriminating tests (filterable), exposure analysis, VZV analysis, the Oct 2026 half-vision event, red flags and open questions. H7 (TIA/stroke) opens the persistent TIA comparator. |
| **Optics** | Exact 2D meridional ray trace through four spherical refracting surfaces (vector Snell's law) with axial-length, accommodation and pupil-light controls; reduced-eye refraction, blur circle, acuity and the 9.5 D accommodation mapping; rendered ray diagram, live readouts and blur preview. |

The patient's narrative has three distinct threads that no single simple diagnosis explains:

1. Daily 5–10 minute **monocular shimmering / bright spots** (OD worse) — episodic, one eye, positive.
2. Ten years of **fixed monocular "dead pixels"** accumulating stepwise — persistent, one eye, negative.
3. **10 Oct 2026**: sudden persistent **homonymous hemianopia** — both eyes, same side, negative, no shimmer.

The Differential and Flashes tabs make the reasoning visible: stroke/TIA and retinal vasospasm are
red-flag mechanisms, migraine aura (cortical spreading depression) is an important comparator and
potential red herring, and autoimmune, viral, cancer-associated antibody, bacterial and genetic
branches each explain only parts of the story. Every branch is labelled as educational reasoning,
not a diagnosis.

## Design language

The UI follows the professional flat CAD/simulation workspace of the SpaceX reference project in
this workspace (`/workspaces/typescript-node/spacex`): white flat panels with docked header strips
and a thin 1 px frame, cool-grey rules, square 2–3 px corners, compact Inter typography, a single
engineering blue accent (`#0696d7`), dense tabular readouts, and floating left/right panels over a
dark technical viewport with collapsible headers. The responsive layout is computed from the real
root size every frame: panel widths adapt at 1200 px and 1000 px breakpoints, panels collapse to
rails, and the Atlas toolbar, sliders, scene cards, snapshot grids and hypothesis filters reflow
instead of clipping. See [docs/01-research/refs](docs/01-research/refs) for the public anatomy
reference images (16 photos/diagrams/histology images including eye, iris macro, fundus, orbit/muscles, optic pathway, stomach wall, intestinal villi, GI layout and nerve structure) and the [material recipe notes](docs/01-research/refs/MATERIALS.md) that map them to procedural albedo/roughness/specular choices (documentation only, not shipped at runtime).

### Loading experience

There are two loading stages, both visible and animated:

1. `apps/web/index.html` boots a flat CAD-style startup card with a real progress bar and step labels
   (module → wasm → WebGPU), with retries for both module import and wasm instantiation.
2. Inside the app, while the WebGPU eye shader pipeline compiles, the Atlas stage shows an animated
   **"Compiling 3D eye"** overlay with a moving progress bar. It uses Rune's `cx.shader_status`
   read so the view wakes and clears automatically when the pipeline becomes ready (or reports a
   failure message if WebGPU compilation fails).

## Architecture (all Rust)

```
apps/web                 thin wasm32 cdylib entry + custom light-CAD boot shell with progress bar
crates/oculum-core       anatomy catalog (6 systems, 29 structures), dimensions, case dossier,
                         differential decision tree + flash-mechanism teaching data, tests
crates/oculum-optics     reduced-eye model + exact 2D Snell ray tracer
crates/oculum-vision     deterministic field engine, baseline lesions, 9 scenarios, metrics, overlays
crates/oculum            Rune app: state/actions, six views, flat theme, WGSL eye shader, compositor,
                         CPU rasterizers (perimetry, scenes, optics, flash simulation)
crates/oculum-ajika      native Ajika incremental query cache for fast scenario/optics iteration
crates/oculum-serve      zero-dependency Rust static server (correct application/wasm MIME)
scripts/web-build.sh     Rune's upstream web pipeline (pinned Rune rev)
scripts/web.sh           dev / build / serve wrapper
vendor/                  Rune's vendored patched wgpu, wgpu-hal, naga, parley_engine crates
.github/workflows/pages.yml  test → build → upload → deploy to GitHub Pages
```

- **Rune revision** is pinned to `ebb7f1ed090048f6df9c74b5cbfdab7a657c76b1` in `Cargo.toml`; the web
  pipeline is Rune's own `scripts/web-build.sh` (`cargo build --target wasm32-unknown-unknown`,
  `wasm-bindgen`, optional `wasm-opt -Oz`), matching `anomalyco/opencode-rune`.
- **Domain crates are pure safe Rust** (`#![forbid(unsafe_code)]`) with no Rune/DOM/GPU dependency,
  so they compile and are tested natively and to wasm unchanged.
- **State** is a single `AppState` in `crates/oculum/src/state.rs`; views are pure functions of it;
  handlers mutate it; `poll` advances playback, the flash simulation, auto-rotate, tour and derived
  caches; `on_key` handles shortcuts (keys 1–6 switch modes).
- **Rendering**: Atlas uses one `ElementShader` (WGSL) for SDF raymarching, analytic wet-cornea
  refraction/reflection, limbal transition, iris stroma/collarette/crypts, scleral vessel network,
  curved extraocular muscles and fundus shading. Vision's first-person scene is a small WGSL
  compositor sampling procedural scene textures through a CPU-sampled field texture; perimetry maps,
  scene art, optics diagrams, blur previews and the Flashes circuit/visual-field simulation are
  rasterized to RGBA `Pixels` in Rust.
- **Ajika** is a native dev tool (`crates/oculum-ajika`): upstream Ajika 0.2.1 does not compile for
  `wasm32-unknown-unknown` (unconditional POSIX `FileExt::read_exact_at` in `ajika_storage`). See
  ADR-015 in [docs/03-plan/01-decisions.md](docs/03-plan/01-decisions.md).

## Quick start

Requirements: rustup toolchain **1.99.1** with target `wasm32-unknown-unknown`,
`wasm-bindgen` CLI **0.2.130** (`cargo install wasm-bindgen-cli --version 0.2.130 --locked`),
Python 3.11+, and optionally `wasm-opt` (Binaryen) on `PATH` for the smallest release bundle.

```bash
export PATH="$HOME/.cargo/bin:$PATH"

# Native tests (26 tests: core 6, optics 7, vision 6 unit + 7 integration)
cargo test -p oculum-core -p oculum-optics -p oculum-vision
cargo run --release -p oculum-vision --example bench
cargo run --release -p oculum-ajika -- --memory suite

# Browser app (Rust -> wasm -> static folder)
scripts/web.sh dev              # fast wasm build into apps/web/dist
scripts/web.sh build            # size-optimized release build (opt-level z, fat LTO, wasm-opt -Oz if installed)
scripts/web.sh serve 5199       # Rust static server (correct application/wasm MIME)
# open http://localhost:5199/ in a WebGPU-capable browser (Chrome/Edge; localhost is a secure context)
```

`scripts/web.sh` wraps Rune's `scripts/web-build.sh`; it prints raw/gzip wasm sizes. The generated
default page is replaced by `apps/web/index.html`, the custom boot shell.

### GitHub Pages deployment

`.github/workflows/pages.yml` runs on every push to `main` (and on manual dispatch):

1. setup Rust stable + `wasm32-unknown-unknown`
2. install `wasm-bindgen-cli` 0.2.130
3. run the native domain tests
4. `scripts/web.sh build` (release size bundle into `apps/web/dist`)
5. upload the static folder with `actions/upload-pages-artifact@v3` and deploy with
   `actions/deploy-pages@v4`

All URLs in the built bundle are relative, so it works under `https://<user>.github.io/lambda-solver2/`.

### Ajika incremental cache (fast iteration)

```bash
cargo run -p oculum-ajika -- frame baseline 2026      # frame + metrics + caption
cargo run -p oculum-ajika -- frame baseline 2018      # edits clock input, reuses static metadata
cargo run -p oculum-ajika -- frame migraine-aura 1080 tia OU
cargo run -p oculum-ajika -- optics 25.3 0 0.68
cargo run -p oculum-ajika -- suite                    # every scenario at its default clock
cargo run -p oculum-ajika -- bench                    # clock-edit burst + cached revisit
```

Persistent cache lives in `.ajika-cache/oculum-ajika/` (redb-backed, gitignored). Repeat runs execute
0 queries (cached query wall ≈0.2 ms); pass `--memory` for an in-memory database.

## Verification

- **26 native Rust tests** pass (`oculum-core` 6 incl. anatomy catalog + differential/flash data,
  `oculum-optics` 7, `oculum-vision` 6 unit + 7 integration). They cover dimensions, 29-structure
  catalog/search, dossier invariants, reduced-eye optics, Snell tracing, field geometry, blind spot,
  baseline 2014→2026 monotonic accumulation and calibration (OD **7.66%**, OS **2.61%** central 30°
  in 2026), binocular fusion, vasospasm/aura/TIA dynamics, all 9 scenarios and overlay invariants.
- **Independent review** found no P0 blockers; P1/P2 fixes and remaining open items are recorded in
  [docs/04-review/00-reviewer-report.md](docs/04-review/00-reviewer-report.md).
- **Browser checks** (Chromium/WebGPU, 1018×875, 940×640 and 1280×860): flat CAD layout, collapsible
  panels, responsive camera/instrument bars, 3D loading progress overlay, focus presets
  (All / Inside / Blood supply / Nerves), zoom buttons + wheel + Fit, picking with zoom, Compare the
  new Differential tree branches, Flashes simulation animation and mechanism switching, Vision Lab
  (baseline 2026 metrics), Case dossier, Optics (emmetrope → myope) and help modal.
- **Release bundle** (latest): `app_bg.wasm` **16,367,923 bytes raw / 5,948,791 bytes gzip**;
  `app.js` 162,073 bytes; dist ≈17 MiB. Exact measurements and caveats are in
  [docs/05-benchmarks/00-benchmarks.md](docs/05-benchmarks/00-benchmarks.md); the browser harness
  throttles `requestAnimationFrame`, so no hardware FPS claim is made.

## Ray-traced mode (honest description)

The top-bar **Ray-traced** toggle (key `R`) is optional and never enables itself. It switches the
procedural eye shader to a heavier real-time mode: more march steps, SDF ambient occlusion, soft
shadows toward the key light and extra glossy environment reflection. It is **not** a progressive
Monte-Carlo path tracer or accumulation buffer; the earlier Three.js path-tracer experiment was
removed in the Rust rewrite. Labels, cutaway and explode remain usable; a toast explains the cost
and offers one-click disable. The app does not measure GPU throughput or auto-disable.

## Documentation

Start at [docs/README.md](docs/README.md). Key documents:

- [Review — independent reviewer notes, dispositions & open items](docs/04-review/00-reviewer-report.md)
- [Benchmarks — environment, domain micro-benchmarks, Ajika, bundle sizes, browser checks](docs/05-benchmarks/00-benchmarks.md)
- [Journal — 2026-12-15 build log, bugs, pivots, UI redesign](docs/06-journal/2026-12-15.md)
- [Architecture — Rust workspace, Rune views, shaders, wasm pipeline](docs/02-spec/05-architecture.md)
- [Testing & verification](docs/02-spec/07-testing-verification.md)
- [Rendering — SDF eye shader, fundus camera, ray-traced mode](docs/02-spec/04-rendering.md)
- [Decisions (ADRs)](docs/03-plan/01-decisions.md)
- [Limitations, safety & honest claims](docs/03-plan/02-limitations.md)
- [Anatomy reference images & licenses](docs/01-research/refs/README.md)
- Research & specifications written before implementation: [docs/01-research](docs/01-research), [docs/02-spec](docs/02-spec), [docs/03-plan](docs/03-plan)

## License / credits

- Rune and its vendored crates (`vendor/`) are from [anomalyco/rune](https://github.com/anomalyco/rune)
  (MIT); the web build pipeline (`scripts/web-build.sh`) is Rune's.
- Ajika is from [rust-glancer/ajika](https://github.com/rust-glancer/ajika) (MIT/Apache-2.0), used
  only in the native dev crate.
- Reference anatomy images in `docs/01-research/refs/` retain their original licenses (public
  domain NEI/NIH; CC BY-SA for photo/diagram references) and are documentation-only.
- Clinical content and anatomy are schematic, public-level teaching material — see limitations.

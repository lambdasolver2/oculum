# OCULUM — Human Anatomy Atlas

> **Educational visualization, not a medical device and not a diagnosis.**
> The case is a patient narrative used as a design brief and is referred to only as **the patient**.
> Nothing here replaces an ophthalmologist, neuro-ophthalmologist, formal perimetry, OCT/OCT-A,
> MRI, ERG or genetic testing. See [docs/03-plan/02-limitations.md](docs/03-plan/02-limitations.md).

**Live site (GitHub Pages):** <https://lambdasolver2.github.io/oculum/>  
**Repository:** <https://github.com/lambdasolver2/oculum>

OCULUM is a **fully Rust** browser app built with **[Rune](https://github.com/anomalyco/rune)** — the
GPU-rendered Rust UI framework used by
[anomalyco/opencode-rune](https://github.com/anomalyco/opencode-rune/tree/dev) — compiled to
**WebAssembly + WebGPU** and served as a static bundle. There is **no TypeScript source**, no React,
no JavaScript UI and no runtime conversion tools. Apart from loading its own static files, the
page makes one kind of runtime request: it polls the same-origin `version.json` so it can offer an
update banner (no personal data is sent). Anatomy, optics, visual fields, the clinical reasoning
library, differential decision-tree content, flash pathophysiology, pathology scenarios and the case
dossier are pure Rust; the UI is Rune views plus custom WGSL shaders and CPU
rasterizers; a native **Ajika** query cache accelerates scenario/optics iteration on the host.

## What it does

The default workspace is a whole-body atlas. Choose a system or open **Layers** to combine
systems. Type a structure name or FMA identifier to isolate a mesh or anatomical group. Hover
to identify, click to inspect, drag to rotate, Shift-drag to pan and scroll to zoom. **Slice view**
clips geometry in three planes. Shift-drag for precision or use 0.1 mm increments.
Choose **Eye** in the system picker for the 3D and 2D eye, connected orbital anatomy,
cellular retina, clinical tools and seven narrated patient-case simulations.
**Eye → Orbital MRI** provides T1 population templates and 3D reconstructions of the
nine labelled tissues from [MR-Eye](https://doi.org/10.5281/zenodo.13325371).

| Navigation | What to try |
|---|---|
| Skeleton → Bones by region → Spine | Explore 26 bones against translucent context. Change Layers scope, inspect L3, reveal landmarks or isolate a bone. |
| Add | Search the right panel and use + to add a structure. Hide, isolate or remove additions while keeping the original scene. |
| Compare | Choose two structures on the model or search either slot. The camera frames the pair in gold and cyan. Distance estimates use model bounds. |
| Imaging | [13 CT crops](apps/web/anatomy/volumes/README.md), [11 radiographs](apps/web/anatomy/radiograph/README.md), [brain, abdominal and hip MRI](apps/web/anatomy/scans/README.md), an [Open Knee(s) teaching specimen](apps/web/anatomy/exams/README.md), and six [Visible Human cryosections](apps/web/anatomy/sections/README.md). The studies are independent, not a registered patient series. The knee specimen is not a diagnosis of normality. |
| Library | Search meshes and FMA concepts, follow their relationships and open the model. |
| Other → Quiz / Plates | Follow anatomy lessons, practise identification and review errors, or explore 17 numbered plates. |
| Other → Voxel anatomy | Explore, slice and excavate six [labelled voxel models](apps/web/anatomy/voxels/README.md) generated from atlas geometry. |
| Other → Dissection | Search 48 [historical illustrations](apps/web/anatomy/archive/README.md) from Gray’s Anatomy. |
| Other → Illustrated sections | Explore 40 original animated diagrams with selectable labels. These explanatory illustrations are separate from the 3D meshes. |
| Offline | After the skeleton appears, OCULUM prepares Eye and caches the remaining anatomy and imaging files in the background. Use Offline to see progress, cancel or retry. Browser storage and a service worker are required. External collections require a connection. |

The default detail atlas uses [Z-Anatomy via Easy Anat](apps/web/anatomy/detail/DETAIL.md)
under CC BY-SA 4.0: 2,828 meshes and 841 attachment patches plus
[231 supplemental meshes](apps/web/anatomy/extras/README.md) for dermatomes, peripheral
sensory territories, female pelvic anatomy, hearing and renal pelves. **Muscles → Movements**
contains 35 illustrative motions in eight categories. **Detailed replay** prepares a
bounded set of colour and picking frames for the current camera before playback.
**Live** trades resolution for immediate interaction. The joint model is approximate.
The FMA reference geometry is **BodyParts3D 4.0**, © The Database Center for Life Science,
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), via the web-optimised human-atlas
distribution. See [attribution and transformations](apps/web/anatomy/ATTRIBUTION.md).
The 2,234 meshes are grouped into 15 independently fetched layers, with 3,432 FMA concepts.
They depict one adult male reference, not all variants or all anatomical structures.
The [reference and coverage notes](docs/easyanat/README.md) distinguish OCULUM's tools
from the public Easy Anat interface studied during design.

| Mode | What you get |
|---|---|
| **Atlas — Eye scale** | Procedural 24 mm right eye and **37 structures across six systems**, including the bony orbit, lacrimal gland, levator, ophthalmic veins, chiasm, optic tract, LGN and optic radiation. Use the 3D slicer or 2D sections, choose Realistic, Textbook or Engraving, or open Pathologies for narrated scenarios. Focus presets show the cutaway, blood supply, fundus and bilateral pathway to V1. |
| **Atlas — Cells scale** | The retina at cellular scale: rods and cones with their inner-segment mitochondria, RPE, Bruch's membrane, choriocapillaris and the three retinal capillary plexuses, bipolar/amacrine/ganglion cells and glia, in 2D and 3D, with an illustration or H&E-style histology look. An **O₂ / ROS map** shows the oxygen gradient and superoxide leak; a guided **"what kills these cells"** progression steps through each stress with narration. A "where you are" eye inset shows the light path, magnified retina and layer strip. |
| **Vision Lab** | Per-eye perimetry-style maps (OD + OS) and a first-person scene compositor (Amsler grid, reading card, night street, Snellen chart) sharing one deterministic Rust field engine. Eye OD/OS/OU, field of view 15/30/60/90°, 9 scenarios, episode playback, aura vs TIA/stroke comparator, **aura hemifield side selector**, vasospasm affected-eye switch, central-30°/full-field metrics and positive-glow metrics. |
| **Differential** | Interactive **visual decision tree**: three simple questions (one eye vs both eyes on the same side, timing, positive shimmer vs negative dark/grey) highlight one of three pattern lanes, then link to seven mechanistic areas — **autoimmune, blood & vascular, virus, cancer-associated antibody, bacteria, genetics, cortical & mechanical**. Each area has a visual card, mechanism explainer, examples, simple questions to ask, discriminating tests, fit with this patient's three threads and caveats. Behind it sits a clinical reasoning library of 60 conditions (incl. VZV vasculopathy, antiphospholipid syndrome, MELAS/m.3243A>G, carotid dissection/low flow, PIC/MFC and secondary MEWDS, big blind spot syndrome, syphilitic placoid chorioretinitis), 17 safe home self-checks with their pitfalls, 29 weighted history questions and a first-principles analysis of the case. |
| **Flashes** | Animated **flash-pathophysiology simulation**: retinal vasospasm (a candidate mechanism for the patient's shimmer episodes), cortical spreading depression (aura comparator), vitreoretinal traction and occipital TIA/stroke. A live circuit diagram traces each **hemiretina** through the optic nerve, the **chiasm crossing** (nasal fibres decussate), optic tract, LGN and optic radiation to V1 with phase-dependent changes; a second panel shows the OD/OS visual-field perception; five step cards explain trigger → retina → pathway → cortex → perception. |
| **Case** | Structured dossier: snapshot chips, timeline, symptom clusters, investigations with evidence status, 12 evidence-tiered hypotheses with fit/gaps/discriminating tests (filterable), exposure analysis, VZV analysis, the half-field event, red flags and open questions. H7 (TIA/stroke) opens the TIA/stroke comparator. |
| **Optics** | Exact 2D meridional ray trace through four spherical refracting surfaces (vector Snell's law) with axial-length, accommodation and pupil-light controls; reduced-eye refraction, blur circle, acuity and the 9.5 D accommodation mapping; rendered ray diagram, live readouts and blur preview. |

The patient's narrative has three distinct threads that no single simple diagnosis explains:

1. Several-times-daily 5–10 minute **shimmering / bright spots described as monocular** (OD worse,
   monocularity not yet verified by a cover test) — episodic, positive.
2. Ten years of **fixed monocular "dead pixels"** accumulating stepwise — persistent, one eye, negative,
   plus an enlarged right-eye blind spot after the 2025 VZV meningitis.
3. **A homonymous half-field event**: the patient woke with a homonymous half-field loss; duration and
   degree of recovery are unknown; hospital records are unavailable.

The Differential and Flashes tabs make the reasoning visible. Recurrent transient monocular vision
loss and a homonymous event are stroke-equivalents until proven otherwise, so the urgent vascular
work-up comes first regardless of ranking. For the monocular episodes, vasospasm, embolic/thrombophilic
transient monocular vision loss and outer retinopathy are presented as co-equal candidates until
tested; for the half-field event, TIA/stroke, VZV vasculopathy and antiphospholipid syndrome are
must-not-miss causes, and migraine aura (cortical spreading depression) is a comparator to accept only
after they are excluded. Autoimmune, viral, cancer-associated antibody, bacterial and genetic
(including MELAS) branches each explain only parts of the story. Every branch is labelled as
educational reasoning, not a diagnosis.

## Design language

The dark viewport uses floating panels, gold selection accents and compact Inter typography.
Below 860 px, mobile navigation and sheets replace the desktop sidebars.
See [docs/01-research/refs](docs/01-research/refs) for the public anatomy
reference images (16 photos/diagrams/histology images including eye, iris macro, fundus, orbit/muscles, optic pathway, stomach wall, intestinal villi, GI layout and nerve structure) and the [material recipe notes](docs/01-research/refs/MATERIALS.md) that map them to procedural albedo/roughness/specular choices (documentation only, not shipped at runtime).

### Loading and updates

`apps/web/index.html` shows a single boot screen with a real progress bar and step labels
(module → wasm → WebGPU), with retries for both module import and wasm instantiation; it stays up
until the app is ready. After boot the page polls the same-origin `version.json` (written by
`scripts/web.sh` with a content-hash build id); when a new build is deployed it shows a small
"New version available" banner and reloads only on request or after a period without input.

## Architecture (all Rust)

```
apps/web                 thin wasm32 cdylib entry + custom light-CAD boot shell with progress bar
crates/oculum-core       eye catalog (6 systems, 37 structures), dimensions, case dossier,
                         clinical reasoning library (conditions, home tests, questions, case
                         analysis), differential decision tree + flash-mechanism data, tests
crates/oculum-optics     reduced-eye model + exact 2D Snell ray tracer
crates/oculum-vision     deterministic field engine (incl. cortical-magnification aura model), baseline
                         lesions, 9 scenarios, metrics, overlays
crates/oculum            Rune app: state/actions, six views (Atlas incl. Cells scale), flat theme, WGSL
                         eye + cell shaders, compositor, CPU rasterizers (perimetry, scenes, optics,
                         flash circuit)
crates/oculum-ajika      native Ajika incremental query cache for fast scenario/optics iteration
crates/oculum-serve      zero-dependency Rust static server (correct application/wasm MIME)
scripts/web-build.sh     Rune's upstream web pipeline (pinned Rune rev)
scripts/web.sh           dev / build / serve wrapper
vendor/                  Rune's vendored patched wgpu, wgpu-hal, naga, parley_engine crates
.github/workflows/pages.yml  test → build → upload → deploy to GitHub Pages
```

- **Rune revision** is pinned to `ebb7f1ed090048f6df9c74b5cbfdab7a657c76b1` in `Cargo.toml`; the web
  pipeline is Rune's own `scripts/web-build.sh` (`cargo build --target wasm32-unknown-unknown`,
  `wasm-bindgen`, `wasm-opt -O3` for Pages), based on `anomalyco/opencode-rune`.
- **Domain crates are pure safe Rust** (`#![forbid(unsafe_code)]`) with no Rune/DOM/GPU dependency,
  so they compile and are tested natively and to wasm unchanged.
- **State** is a single `AppState` in `crates/oculum/src/state.rs`; views are pure functions of it;
  handlers mutate it; `poll` advances playback, the flash simulation, auto-rotate, tour and derived
  caches; `on_key` handles shortcuts (keys 1–7 switch eye modes).
- **Rendering**: the body uses indexed mesh passes with depth and picking. The eye uses
  adaptive WebGPU compute tiles with cached colour and tissue IDs for SDF raymarching, analytic wet-cornea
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

# Native tests (37 tests: core 16, optics 7, vision 6 unit + 8 integration)
cargo test -p oculum-core -p oculum-optics -p oculum-vision
cargo run --release -p oculum-vision --example bench
cargo run --release -p oculum-ajika -- --memory suite

# Browser app (Rust -> wasm -> static folder)
scripts/web.sh dev              # fast wasm build into apps/web/dist
scripts/web.sh build            # size-optimized release build (opt-level z, fat LTO, wasm-opt -Oz if installed)
scripts/web.sh speed            # Pages profile: Rust O3, SIMD, fat LTO, Binaryen -O3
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
4. install checksum-pinned Binaryen and run `scripts/web.sh speed` into `apps/web/dist`
5. upload the static folder with `actions/upload-pages-artifact@v3` and deploy with
   `actions/deploy-pages@v4`

All URLs in the built bundle are relative, so it works under <https://lambdasolver2.github.io/oculum/>.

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
0 queries for unchanged inputs (cached query wall ≈0.2 ms, excluding process startup); pass `--memory`
for an in-memory database. Ajika does not cache Cargo builds, browser frames or GPU shader compilation.

## Verification

- **37 native Rust tests** pass (`oculum-core` 16 incl. anatomy catalog, clinical library integrity,
  expert-review regression checks and differential/flash data, `oculum-optics` 7, `oculum-vision`
  6 unit + 8 integration). They cover dimensions, 37-structure catalog/search, dossier invariants,
  library cross-references, reduced-eye optics, Snell tracing, field geometry, blind spot and its
  2025 enlargement, baseline 2014→2026 monotonic accumulation and calibration (OD **7.70%**, OS
  **2.61%** central 30° in 2026), binocular fusion, vasospasm/aura/TIA dynamics (including the
  accelerating cortical-magnification aura border), field-side/vessel consistency of the vasospasm,
  Susac and baseline lesions, all 9 scenarios and overlay invariants.
- **Independent review** found no P0 blockers; P1/P2 fixes and remaining open items are recorded in
  [docs/04-review/00-reviewer-report.md](docs/04-review/00-reviewer-report.md).
- **Browser checks** (Chromium/WebGPU, 1018×875, 940×640 and 1280×860): flat CAD layout, collapsible
  panels, responsive camera/instrument bars, 3D loading progress overlay, focus presets
  (All / Inside / Blood supply / Nerves), zoom buttons + wheel + Fit, picking with zoom, Compare the
  new Differential tree branches, Flashes simulation animation and mechanism switching, Vision Lab
  (baseline 2026 metrics), Case dossier, Optics (emmetrope → myope) and help modal.
- **Release bundle**: `scripts/web.sh` reports raw and gzip sizes for the current build. Historical measurements are in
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

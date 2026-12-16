# Testing & verification

Status: **current implementation** (Rust + Rune rewrite, 2026-12-15). The earlier Bun test plan in
git history is superseded.

## 1. Automated domain tests (native Rust)

Command:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p oculum-core -p oculum-optics -p oculum-vision
```

Current result: **24 passed, 0 failed**:
- `oculum-core` (4): derived eye geometry self-consistency (central, approximately 23.88 mm apex-
  retina, 24 mm globe), lens thickness, catalog count/uniqueness/fields, search and anatomy queries.
- `oculum-optics` (7): reduced-eye emmetrope refraction/acuity, axial-length myopia and blur scaling,
  pupil scaling, accommodation amplitude decline; Snell tracer emmetrope focus, axial
  lengthening/hyperopia defocus, accommodation shift, determinism and reduced-eye classification.
- `oculum-vision` unit (6): normal field limits at cardinal angles, blind spot geometry temporal per
  eye, field↔retina inversion round-trip, scotoma depth/feather/deterministic sampling, sector/
  hemifield/ring/haze primitives, binocular fusion and metric bounds.
- `oculum-vision` integration `tests/engine.rs` (7): baseline tables/calibration (OD 7.66%, OS 2.61%
  in 2026), **monocular-crescent defect survives binocular fusion** (regression from the earlier
  TypeScript review), vasospasm peak/residual, aura homonymous growth/resolution vs persistent TIA,
  scenario catalog invariants (anatomy ids exist, caveats/time bounds), all 9 scenario frames
  (metrics finite, overlays expected), immune monotonic accumulation and mitochondrial diurnal
  fluctuation.

Not covered by native tests: Rune view functions and WGSL runtime compilation (the Rune crate
itself was built for wasm32, not linked natively on Linux); Ajika and oculum-serve build natively
and were run manually; Rust JSON/schema validation is replaced by static types + data invariants
(the TypeScript Effect Schema validation layer does not exist in the Rust port).

## 2. Static checks / build

```bash
cargo check -p oculum-core -p oculum-optics -p oculum-vision
scripts/web.sh dev      # wasm32 dev build (warnings exist in oculum; no errors)
scripts/web.sh build    # size-optimized release build (see benchmarks)
# WGSL standalone validation used during development:
#   naga parse+validate eye/model.wgsl / vision.wgsl with a stubbed Rune prelude
```

WGSL shaders are validated in the browser by Rune's own wgpu pipeline; the standalone naga validator
was used for fast syntax/validation iteration during development (both shaders pass).

## 3. Browser verification (Chromium + WebGPU on Intel Gen-12LP, 1018×875 window)

Served with `oculum-serve 5199 apps/web/dist`. Verified in dev build (and release build where noted):

| Area | Check | Result |
|---|---|---|
| Boot | custom boot shell loads `app.js` + `app_bg.wasm`, fades out after first Rune frames, no console errors | pass |
| Atlas — Home | procedural eye, iris/pupil/limbus, sclera, muscles, vortex veins, HUD, labels, camera pills, instruments | pass |
| Atlas — cameras | Lateral, Cutaway, Fundus, Home via clicks; Cutaway exposes layered globe + vessels; Explode slider peels anterior segment and stays framed | pass |
| Atlas — Fundus | inside-vitreous retinal view with fovea/light reflex, macula, disc, arcades; scenario overlay | pass |
| Atlas — labels/picking | greedy non-overlapping labels, HUD avoidance, click list selects and populates inspector (Sclera card), selected highlight in shader | pass |
| Atlas — scenario | overlay HUD + legend update; `Pathway` mode wired for aura; scenario choice via left list | pass (Pathway overlay not exhaustively screenshot-checked) |
| Ray mode | toggles ON/OFF, toast explains heavy mode + one-click disable, auto-rotate/playback paused on enable; shader stays valid (dev build; copy updated to avoid "stochastic") | pass (visual diff subtle; soft shadow path compiles) |
| Vision — healthy | Amsler grid, clearly visible black physiological blind spot at ~15° temporal, 0% metrics, OD/OS maps with corrected NASAL/TEMPORAL labels | pass |
| Vision — baseline | 2026 metrics OD 7.66%, OS 2.61%, OU 0.73%; scotomas rendered in Amsler scene and OD/OS maps; captions; vision-refresh mark 191.6 ms in release wasm after grid reduction | pass |
| Vision — playback | Play from 2026 wraps to 2014 and advances (e.g. Year 2014.6 after ~2 s at 0.55 yr/s × ~2 s), fewer lesions at that year, Pause/Play icon updates | pass |
| Vision — UI | scene tabs, eye OD/OS/OU, FOV pills, quick scenario list, right-panel scenario detail, scrollable stage/panels | pass (remaining scenes reading/night/Snellen verified by code + healthy/baseline Amsler; not all screenshot-checked) |
| Case | full dossier renders, wrapped hero title/chips, left TOC/evidence tiers, right red flags; hypothesis filter/links present in code | pass (top sections visually checked; lower matrix/cards not scrolled in harness because synthetic wheel events are ignored) |
| Optics | emmetrope trace (focus 24.10 mm, retina 24.0), Myope preset updates trace/verdict/readouts (20/400, blur 297 µm, refraction −3.27 D, classification myopic after fix) and blur preview; pupil-light change now invalidates cached diagram/blur (review fix, verified in code; not screenshot-diffed) | pass |
| Tour | Start tour shows fixed-position card + footer controls (1/11, prev, pause, next, exit); auto-advance applied step 2 (Cutaway camera, cutaway 55%, light 50%, accommodation 35%) | pass (advance delayed under ~1 Hz rAF throttle) |
| Help | fixed-height centered modal with scrollable body, shortcuts, limits, technology, Close (Esc) | pass |
| Errors | no console errors observed during successful loads; a transient `ERR_CONTENT_LENGTH_MISMATCH` with the temporary Python server disappeared after switching to `oculum-serve` | pass |

### Verification environment caveat

The connected test browser throttles `requestAnimationFrame` to ~1 Hz (measured directly: 2 rAF
callbacks in 2.1 s even though timers fire normally). Rune web uses rAF for frames, so continuous
animations (auto-rotate, tour auto-advance, playback tick unless forced by input) appeared at ~1 fps
in this harness, and FPS numbers here measure the harness throttle, not the app. Rune's `poll`
clamps dt to 0.25 s per frame, so the 10 s tour auto-advance needs 40 frames and took longer in
this harness; it advanced after interaction frames. All manual browser timings in the benchmark doc
are labelled accordingly.

## 4. Known gaps (honest list)

- No automated browser/UI/shader pixel tests; verification is manual with telemetry from
  `window.__oculum` (frames, firstFrameMs, mark summaries).
- Native Rune headless `--snap` golden tests were not set up (workspace built for wasm; Linux
  native Rune needs windowing libs).
- Atlas picking uses projected anchors, not exact per-pixel SDF picking.
- Some catalog structures (aqueous, anterior chamber, vitreous, central retinal vessels) are shading/
  annotation effects rather than independent geometry; macula/fovea hide toggles alter shading/
  classification, not retina geometry.
- Scenario overlays in Atlas are shader modulations (fundus/atlas/WGSL) rather than the full 3D
  particle/shimmer placement of the original Three.js prototype; the Vision Lab carries the full
  field/overlay model.
- Ajika is not used inside the browser (native dev cache only; see ADR-015).
- The ray-traced mode is a heavier real-time SDF shader, not a progressive path tracer.
- Release bundle (`scripts/web.sh build`, `--size`) built and re-checked after review fixes: wasm
  15,853,834 B raw / 5,788,026 B gzip; cold firstFrameMs 2,253–2,630 ms; Fundus OD now shows the
  disc on screen right (nasal) consistent with the optic nerve; fundus HUD legend stacked.
- Independent reviewer items R-03 (full overlay uniform mapping), R-07 (min-width polish), R-09
  (aura side/TIA macular controls) and R-13 (state/WGSL/raster tests) remain open and are recorded in
  [docs/04-review/00-reviewer-report.md](../04-review/00-reviewer-report.md).


## Post-redesign verification addendum

- Native tests: **26 pass** (`oculum-core` 6, `oculum-optics` 7, `oculum-vision` 13) after adding
  `ddx` data tests, 29-structure anatomy catalog and short ciliary nerves.
- Clinical expert-review update: **37 native tests pass** (`oculum-core` 16, `oculum-optics` 7,
  `oculum-vision` 6 unit + 8 integration). New tests pin the corrected facts: canonical half-field
  wording, crescendo-TMVL scoring, neutral eyes-closed weights, first next step = urgent TMVL work-up,
  VZV vasculopathy outranking acute retinal necrosis, photostress/cover-test interpretation, traction
  flash geometry (nasal retina → temporal field), vasospasm patch/vessel consistency, Susac OS sector
  in the inferonasal field, OS baseline label sides, MIDD perifoveal ring, blind-spot enlargement and
  the cortical-magnification aura model.
- Final release: `scripts/web.sh build` succeeded; `app_bg.wasm` 16,366,307 B raw / 5,948,089 B
  gzip; `app.js` 162,073 B. WGSL eye shader validated with naga in `/tmp/opencode/wgslcheck`.
- Browser (Chromium/WebGPU): verified responsive layout at 1280×860, 1018×875, 940×640; Atlas
  loading overlay animation; focus presets All/Guts/Blood supply/Nerves; close/reopen panels; zoom
  buttons + wheel + Fit; picking after zoom; Differential triage lane switching; Flashes animation
  and OD/OS view; Vision baseline metrics; Case; Optics; help modal.
- Git repository hygiene verified: no `*.ts`/`*.tsx`/`package.json` source; no patient name in code,
  docs, or built bundle; `target/`, `dist/`, `.ajika-cache/`, logs gitignored.
- GitHub Pages: workflow `.github/workflows/pages.yml`; live check after deploy at
  <https://lambdasolver2.github.io/oculum/>.

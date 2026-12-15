# Review — OCULUM Rust + Rune rewrite

Status: 2026-12-15. This file collects (1) the independent reviewer report on the current Rust/Rune
implementation, (2) the disposition of the independent review of the earlier TypeScript prototype,
(3) the self-review findings from the port itself, and (4) open items. Nothing here is a diagnosis
or a claim of clinical validation.

---

## 1. Independent reviewer report — Rust + Rune implementation

**Scope.** Read-only review of `/workspaces/typescript-node/lambda-solver2` at the end of the Rust/Rune
rewrite: `crates/oculum-core`, `-optics`, `-vision`, `-ajika`, `-serve`, `crates/oculum`
(state/UI/WGSL raster), `apps/web`, `scripts/web.sh`, `Cargo.toml`, and the updated docs (README,
architecture, rendering, testing, limitations, benchmarks, journal). The reviewer did not modify
files, start servers or use the browser; findings are from code/docs reading plus the native test
suite.

### Verdict

*(Review performed on the code just before the final review-fix batch; fix dispositions were added
by the implementer and re-verified by rebuild/browser checks.)*

**No P0 blockers found.** The pure-Rust domain core is calibrated and well tested, the Rune/wasm
pipeline is genuine and reproducible, and the main earlier TypeScript review findings were fixed
or structurally eliminated. The reviewer found **four P1 correctness/consistency bugs** (optics
pupil-light cache invalidation, atlas retinal handedness vs optic nerve/fundus, atlas scenario
overlays bypassing the field engine, and visibility/isolate/accent gaps for retina-painted
structures) plus P2 issues around the V1 aura wave, cut-plane consistency with explode, layout
overflow on narrow widths/3-item legends, Susac quadrant labels, missing aura side/TIA macular
toggling controls, a deterministic shader described as "stochastic", Ajika's clock-dependent
static metadata, docs drift, and test gaps. The code-only fixes from this review were applied and
the release bundle rebuilt; remaining items are listed under disposition/open items.

### Findings

| ID | Priority | Area | Finding | Disposition |
|---|---|---|---|---|
| R-01 | P1 | Optics | `set_light()` did not set `optics_dirty`; pupil-light changes updated readouts but left the cached ray diagram and blur preview stale (both depend on pupil radius). | **Fixed** — `set_light` now marks optics dirty when the value changes; release rebuilt. |
| R-02 | P1 | Atlas / Fundus | Retina/retinal-vessel space used `q=(-p.x,p.y)` with the painted disc at `q=(-4.10,0.20)` so the painted disc landed at world +X (temporal) while the optic-nerve capsule/anatomy anchors sit at −X (nasal). Fundus camera right was +X. | **Fixed** — retina/fundus texture now uses `q=(p.x,p.y)` with disc at world −X; the fundus camera uses screen-right = −X (nasal) and +Y up so a right-eye fundus shows the disc on screen right, consistent with the optic nerve, anchors and temporal/nasal convention. |
| R-03 | P1 | Atlas overlays | `ScenarioFrame.overlays` is computed by the field engine but never consumed by the shader; `eye.wgsl` hard-codes simplified scenario modulations, had no baseline branch (so tour step 3 baseline+Fundus showed a normal fundus), and ignored `scenario_eye` (OS vasospasm still painted OD). | **Partially fixed** — added a year-gated baseline "dead pixel" branch in the fundus for OD (4 representative lesion spots at 2014.3/2016.4/2025.45/2025.92, using `u(24)`/`u(25)`), and scenario branches remain shader-modulated. Full uniform-driven overlay placement matching `OverlaySpec`s and bilateral eye routing in Atlas is **open** (limitations). |
| R-04 | P1 | Atlas visibility | `oc_retina_color` always drew retinal vessels and the disc; `oc_fundus` ignored visibility; isolate list excluded optic disc/retinal arteries/veins, so hiding Vascular left vessels, hiding disc was a no-op, and isolating 17/19/20 rendered empty; those ids lacked selection accents. | **Fixed/improved** — vessels gated by `oc_vis(19/20)`, disc by `oc_vis(17)`, macula/fovea by 13/14, retina base by 12; isolate allows 12 with 17/19/20/13/14; fundus/cutaway add teal/gold accents for selected/hovered arteries/veins. |
| R-05 | P2 | Shader / V1 | V1 aura wave radius `(t/2400)*24+2` exceeds the ~7.4 mm V1 ellipsoid after ~9 min (gone at default 18 min); `smoothstep(wave_r+0.8, wave_r-1.2, …)` had reversed edges (undefined); TIA used the animated aura wave. | **Fixed** — V1 wave normalised to local mm (`0.8 + t_min*0.19`, clamped 7.6 mm), valid smoothstep ordering, resolve envelope 32–40 min; new uniform slot 27 (`aura_tia`) makes TIA a persistent dense scotoma without positive border. Shader validated and release rebuilt. |
| R-06 | P2 | Cutaway + explode | `oc_cut` applied in shifted local coords for iris/lens/ciliary/zonules/analytic cornea but in world coords for shells, so both sliders cut structures at different planes. | **Fixed** — moved pieces now test the world-space cut box (`oc_cut(d, p)`), analytic cornea and lens pupil test use world hit point. |
| R-07 | P2 | Layout | 3-item legend rows had no wrap/shrink and overflowed HUD/controls for migraine/Susac; Case TOC used `para(...).grow(1)`; Case 3×140 chips overflow at min width; `panel_head`/guide columns need min-width guards at 940 px. | **Partially fixed** — legends stack vertically as wrap-safe columns; Case TOC uses `flex_para`; snapshot chips now 2 per row. Topbar/camera pills at declared min width 940 px were not fully re-laid-out; open. |
| R-08 | P2 | Clinical mapping | Susac OD sector labelled "Superotemporal BRAO" with `SuperiorTemporal` vessel while retinal artery occlusion maps to the opposite field quadrant; OS similarly inverted. | **Fixed** — OD sector label/artery now inferonasal retinal artery supplying a superotemporal field sector; OS uses superior-temporal retinal artery for its inferonasal field sector. |
| R-09 | P2 | Vision controls | Aura side hard-coded to `Side::Right`; no L/R hemifield selector; TIA macular-sparing control absent though engine supports both. | **Open** — documented gap; no UI control added. |
| R-10 | P2 | Copy | Ray-mode copy said "stochastic reflection" while shader is deterministic. | **Fixed** — copy now says heavier real-time reflection + soft-shadow SDF integration. |
| R-11 | P2 | Ajika | `ScenarioInfo` (documented static) embedded clock-dependent `time_label_now`, so changing clock couldn't reuse metadata cleanly. | **Fixed** — field removed; `scenario_info` now depends only on scenario id, so clock edits reuse it; `cargo check` passes. |
| R-12 | P2 | Docs drift | Old sections still described Three.js path tracing/WebGL2 and pre-rewrite numbers (6.5–7.5% OD, 181×181 metrics, glow cap 2); current code is 7.66%/2.61%, 7 OS lesions, `METRIC_N=121`, glow cap 3. | **Partially fixed** — banners/notes added to rendering, requirements, UI/UX, pathology scenarios, field engine and limitations docs; some historical sections remain as design history by intent. |
| R-13 | P2 | Tests | No tests for `state.rs` actions/poll/play-wrap/cache invalidation (the light-dirty bug, H7→TIA), shader projection/picking/WGSL branches, raster outputs/perimetry labels, left-side aura/macular sparing, or hypothesis `scenario_id` existence. | **Open** — noted in testing/limitations; domain tests remain 24 passing. |

**What is solid (reviewer):**

- Domain core is deterministic and calibrated; monotonic accumulation, binocular fusion including
  the monocular crescent, aura homonymy/vertical-meridian respect and persistent TIA pass tests;
  OS vasospasm covered.
- H7 correctly opens persistent TIA comparator; red flags, disclaimers and caveats present across
  Case, Help, top bar and Vision/Atlas copy; case dossier cautious and evidence-tiered.
- Uniform packing (27 slots at review time, now 28 incl. aura/TIA) exactly matched `eye.wgsl`
  indices; 14+14-bit visibility masks fit f32; pure-Rust crates use `#![forbid(unsafe_code)]`.
- Camera math, label projection and picking share `camera_cfg`; compositor texture order and field
  packing match `vision.wgsl`; perimetry NASAL/TEMPORAL labels corrected per eye.
- Genuine Rust pipeline: Rune pinned rev, upstream `web-build.sh` + wasm-bindgen, thin `apps/web`
  cdylib, Rust static server with `application/wasm`; no external assets/network; no TS source.
  Ray mode honestly described in README/Help; toast/disable works. Ajika is native-only for a real
  upstream reason and persistent cache works (repeat frame ≈0.2 ms, executed 0). Optics math/tests
  sound.

### What is solid

*(Folded into the findings table above — see the "What is solid (reviewer)" list at the end of §1.)*

---

## 2. Earlier independent review of the TypeScript prototype — disposition

An independent read-only review of the initial Effect-TS + Three.js implementation (37 passing Bun
tests) returned P0/P1/P2 findings. Most were fixed by construction in the Rust rewrite; a few remain
as deliberate limitations.

| ID | TypeScript finding | Rust/Rune disposition |
|---|---|---|
| P0-01 | Vision Lab recomputed perimetry grids (172×155 ×2), 320×320 scene and metrics synchronously on every tick/scrub (~0.6–1.0 s/update), blocking playback. | **Addressed structurally** — scene compositing moved to a WGSL texture compositor; perimetry grid raster reduced to 96×86; caches only refresh in `poll` when mode is Vision; Atlas playback no longer runs Vision caches. Still CPU-sampled on each dirty refresh, but no longer multiplies redundant draws; exact wasm timings exposed via `window.__oculum.summary`. |
| P1-01 | Optics accommodation model inconsistent: exact trace moved ~0.8 D while reduced eye used 9.5 D; UI contradicted itself at 100% accommodation. | **Partially addressed** — default relaxed readout bug (using fixed 24 mm axial length) fixed; exact trace now steepens anterior lens and thickens; the reduced-eye 9.5 D mapping is labelled as a separate teaching approximation in UI notes. Full unification remains open (limitations). |
| P1-02 | Binocular fusion `max()` erased defects in the monocular crescent (outside-field eye contributed transmission 1). | **Fixed** — `evaluate_binocular` uses only in-field eyes; regression test `monocular_crescent_defect_survives_binocular_fusion` asserts transmission <0.05 and OU full-field loss >0.1%. |
| P1-03 | Perimetry `TEMPORAL`/`NASAL` labels swapped for both eyes. | **Fixed** — OD left = NASAL/right = TEMPORAL, OS reversed; verified in OD/OS map screenshots. |
| P1-04 | Catalog structures missing geometry; iris not pickable; ciliary process count mismatch (64 vs 72). | **Mostly addressed differently** — iris/pupil/lens/ciliary with 72 ripples exist in SDF; aqueous/anterior chamber/vitreous/central retinal vessels remain shading/annotation structures without independent SDF (documented limitation); picking uses projected anchors. |
| P1-05 | Ray-mode integrity: playback kept rebuilding BVH; hidden anatomy re-shown; camera desync; stale error HUD. | **Obsolete / addressed** — Three.js path tracer removed; ray mode is a heavy SDF shader mode. Enabling pauses playback/auto-rotate/tour and Rune rebuilds uniforms in sync with camera. Toast has working disable action. |
| P1-06 | Case H7 (TIA/stroke) opened aura mode instead of persistent TIA comparator. | **Fixed** — `case_ui.rs` H7 link sets `set_aura_mode(AuraMode::Tia)` after selecting `migraine-aura`. |
| P1-07 | 3D vessel overlays vs field defects in opposite quadrants; optic disc eccentricity. | **Partially addressed** — shader fundus places disc nasal/temporal with 15° convention in field engine; atlas no longer draws the old 3D vessel overlay descriptors, so the contradiction is removed, but full 3D lesion/vessel overlay mapping is not implemented. |
| P1-08 | Missing binocular perimetry map/playback speed/scene blur; Amsler FOV default too wide. | **Partially addressed** — playback speed cycle (0.5×/1×/2×/4×), Amsler defaults to ±15°, FOV choices 15/30/60/90°; binocular map still absent (scene OU + OU metrics exist); scene blur control absent. |
| P1-09 | Responsive/1024 px contract, disclaimer hidden, reduced motion mostly ignored. | **Partially addressed** — persistent disclaimer chip in topbar at tested width; layout fits 1018 px; no drawers below 940 px min window; reduced-motion CSS only in boot page. |
| P2-01 | Stale UI caches, tour Next resumed paused tour, mini map eye etc. | **Fixed by architecture** — views are pure functions of state (no manual DOM caches); tour Next preserves `tour_playing`; overlaid tour/help regenerated from state. |
| P2-02 | Effect lifecycle / resource disposal / unused services / hard-coded ticker dt. | **Obsolete** — Effect layer removed; Rune owns GPU resources; `poll` uses frame dt; playback clocks advance by dt×play_mult with wrap. |
| P2-03 | Docs overclaimed SMAA, aqueous geometry, 60 fps, ray-paused overlays. | **Docs rewritten** — architecture/rendering/testing/limitations/benchmarks explicitly state real-time heavy SDF mode, anchor picking, annotation structures, rAF throttle caveat and unmeasured real-hardware FPS. |
| P2-04 | Test gaps (accommodation sign, binocular crescent, overlay mapping, H7 mapping, UI caches). | **Partially closed** — binocular crescent and calibration tests added; H7 logic implemented but not unit-tested in Rust UI; overlay/quadrant mapping and UI interactions rely on manual browser verification. |
| P2-05 | Minor calibration/doc drift; immune overlays capped at 10 of 15. | **Mostly addressed** — calibration test asserts 7.3–8.0% OD and 2.2–3.0% OS; caption still states ≈7.7%; overlay descriptor cap of 10 per eye remains as in original program. |

---

## 3. Self-review findings during the Rust port (all fixed unless marked)

| # | Area | Finding | Fix / status |
|---|---|---|---|
| S-01 | Toolchain | Rune git dependency failed in `rune-text` because Rune's own `[patch.crates-io]` (parley_engine) is ignored for dependencies. | Vendored Rune's wgpu/wgpu-hal/naga/parley_engine under `vendor/` and applied workspace patches; cargo update to 30.0.1. |
| S-02 | Toolchain | `Cargo.lock` wanted wasm-bindgen 0.2.130 while CLI was 0.2.129; pinned js-sys requires .130. | Installed wasm-bindgen-cli 0.2.130 (matches lock); documented in README. |
| S-03 | WGSL | Reserved identifiers `patch`, `target` rejected by WGSL parser. | Renamed to `lesion`, `tgt`; standalone naga validator added to iteration loop. |
| S-04 | Shader | Optimized `oc_map` bounding shortcuts broke ray marching (jumped past scene, or zero-distance false hits causing speckled shell artifacts). | Reverted to direct SDF union with only safe conditionals (inner shells when cut/explode/sclera hidden; pathway capsules only in view mode 2); verified clean render. |
| S-05 | Shader | Exploded anterior segment left the viewport at high explode values. | `camera_cfg` adds distance +27×explode and target Z +7.5×explode; used by labels/picking too. |
| S-06 | Shader | Pupil looked milky (lens + broad softbox reflection), vortex veins looked like purple pipes, fundus too flat/thick vessels. | Darkened lens through pupil, narrowed softboxes/lowered Fresnel baseline, thinner/darker veins, fundus color/vessel/disc/fovea rewrite. |
| S-07 | UI layout | `theme::slider` outer column used `.w_full()` inside fixed-width panel, making stage claim extra width and clipping right panel; bullet text `w_full()` inside rows overflowed cards. | Slider fixed width; `bullet`/`flex_para` use `grow(1).min_w(0).wrap()`; vision scene card fixed 224; badges wrapped in rows; long titles/chips wrap; filter buttons split rows. |
| S-08 | UI layout | `hud_overlay`/tour overlay were `el()` (row direction), producing one-line HUD and broken tour card; help modal overflowed viewport. | Changed overlays to `col()`; global tour overlay; help modal fixed height with scroll body and pinned footer close. |
| S-09 | Labels | Labels overlapped each other/HUD and deep retinal labels sat on the iris. | Camera-facing filter, priority ordering, greedy 56 px spacing, HUD avoidance, selected label evicts conflicting chips. |
| S-10 | Optics | Reduced-eye "relaxed" readout always used 24 mm (EMMETROPE), so Myope preset showed +0.00 D/emmetropic while trace showed myopic. | Both stage badge and right readout now use `s.axial_length_mm`; browser confirmed myopic after fix (pending final recheck in release). |
| S-11 | State | Vision/optics caches recomputed too broadly or not at all in some modes. | `vision_dirty`/`optics_dirty` flags; refresh in `poll` only for active mode; tour step refreshes immediately; perimetry grid reduced to 128×115 for UI. |
| S-12 | Tooling | Python `http.server` intermittently failed large wasm with `ERR_CONTENT_LENGTH_MISMATCH`; Bun/TS server violated "no TypeScript". | Added zero-dependency Rust `oculum-serve` with HTTP/1.1 Content-Length + `application/wasm`; `scripts/web.sh serve` uses it. |
| S-13 | Build output | Rune default generated page didn't match OCULUM brand and had no informative error UI. | Custom `apps/web/index.html` boot shell with brand, loading, error panel and first-frame fade; `scripts/web.sh` copies it and deletes `.d.ts` artifacts. |
| S-14 | Ajika | Upstream Ajika 0.2.1 fails to compile on wasm32 (Unix `FileExt::read_exact_at` in storage, getrandom feature). | Ajika used natively in `oculum-ajika` with persistent cache; wasm limitation documented (ADR-015). |
| S-15 | Verification | Browser harness throttles rAF to ~1 Hz, initially looked like a tour/auto-rotate bug and blocked meaningful FPS readings. | Measured rAF directly (2 callbacks/2.1 s); documented as harness caveat; tour/playback advanced correctly after input frames; no FPS claims in docs. |

---

## 4. Open items / known limitations

- Exact-trace accommodation vs reduced-eye 9.5 D model remains two approximations (labelled in UI notes).
- Atlas scenario overlays are shader modulations, not full 3D particles/shimmer/vessel overlays; no binocular perimetry map and no scene blur slider.
- Anchor-based picking (not exact SDF ray hit); some catalog structures are annotation/shading effects.
- Ray-traced mode is a heavier real-time SDF mode, not progressive path tracing; no throughput measurement/auto-disable.
- No automated browser/UI/shader/a11y tests; no WebGL2 fallback bundle; no responsive drawers below 940 px.
- No real-hardware FPS measurement (verification browser rAF throttled).
- H7 TIA link, hypothesis filters, keyboard shortcuts `1–4/R/L/C/E/?/Esc/Space` and non-Amsler scene tabs were implemented but not all were individually exercised in the browser harness.

---

## 5. What is solid

- Complete, honest clinical framing carried from the spec: case dossier with 12 tiered hypotheses,
  fit/gaps/tests, red flags, disclaimers, and model/evidence labels throughout.
- Deterministic pure-Rust domain engine with 24 passing tests, calibration OD 7.66% / OS 2.61% in
  2026, binocular crescent fix, aura vs persistent TIA distinction, vasospasm dynamics and all nine
  scenarios covered by invariant tests.
- Genuine all-Rust browser stack: Rune app, wasm32 cdylib, WebGPU ElementShader procedural SDF eye
  with cutaway/explode/fundus/pathway, WGSL scene compositor, CPU raster pipelines, custom boot shell
  and static server — no TypeScript source, no external assets, no runtime network dependencies.
- Practical Ajika integration with persistent redb cache and measurable reuse (0.2 ms cached query).
- Docs and benchmarks distinguish measured values from unmeasured claims; independent review
  findings were folded into the rewrite.

---

## 6. Re-verification note (final)

After this report was assembled, the release bundle was rebuilt and re-checked; see
[docs/05-benchmarks/00-benchmarks.md](../05-benchmarks/00-benchmarks.md) for final measured numbers
and [docs/06-journal/2026-12-15.md](../06-journal/2026-12-15.md) for the day's log.


---

## 7. Post-review UI / anatomy / safety follow-up (same day)

After the independent review and the first Rust release, the user reviewed the UI and requested a
professional (SpaceX-style) interface, responsive boxes, a realistic 3D eye, scroll zoom, explicit
internal/vascular/neural anatomy, a loading animation/progress bar, a visual differential decision
tree, a flash-pathophysiology simulation, removal of the patient's name, and public GitHub Pages
publishing. Dispositions:

- **R-07 (layout) — fixed.** Dark fixed-column layout replaced by flat light CAD overlays computed
  from the real root width (`Metrics`), collapsible panels, centred adaptive camera/view bars,
  responsive slider grid (5 → 3+2) and single-column/wrapping Vision/Case/Optics cards. Checked at
  1280×860, 1018×875 and 940×640.
- **R-09 (aura controls) — partially fixed.** Added `Right field / Left field` hemifield selector,
  passed through `ScenarioFrameOptions.side` and new shader uniform slot 28 (contralateral V1
  modulation). TIA macular-sparing UI remains open.
- **R-13 (tests) — partially improved.** Added `oculum-core` tests for decision-tree / flash data
  and updated 29-structure catalog checks (26 native tests total). UI/state/WGSL automated tests
  remain open.
- **R-03 (full overlay-uniform mapping) — still open.** Atlas pathology overlays remain shader
  branches rather than consuming every `OverlaySpec`; new focus modes and labels expose vascular /
  neural / internal anatomy more clearly, but full uniform-driven overlays are still a limitation.
- **New in this pass:** short ciliary nerves (29th structure, extra visibility uniform slot 29),
  focus presets (All / Guts / Blood supply / Nerves · V1), richer label placement, scroll zoom
  (shader + labels + picking), loading progress overlay driven by `cx.shader_status` and boot-shell
  retries, Differential and Flashes tabs, name removal, GitHub Pages workflow.
- **Review of new tabs**: content is pure-Rust data + views; tests assert domain coverage
  (autoimmune, blood, virus, cancer-antibody, bacteria, genetics), non-empty mechanisms/tests, lane
  consistency and flash-mechanism completeness. Clinical copy remains explicitly educational and
  includes red flags (sudden homonymous loss, new flashes with floaters/curtain).
- **Still open:** TIA macular-sparing control; automated browser/WGSL tests in CI; WebGL fallback;
  real-hardware FPS; touch/mobile optimisation below 640 px height; full uniform overlay mapping.

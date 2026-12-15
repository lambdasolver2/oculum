# Benchmarks & measured verification

All numbers below were measured on the actual workspace/container on 2026-12-15. Nothing here is a
marketing FPS claim; limitations of the verification browser are called out explicitly.

## 1. Machine & toolchain budget

| Item | Value |
|---|---|
| CPU | 13th Gen Intel(R) Core(TM) i7-1355U, 6 logical CPUs visible in container |
| Memory | 39 GiB RAM (~33 GiB available during build) |
| Disk | overlay ~631 GiB free |
| OS | Linux container, `/workspaces/typescript-node/lambda-solver2` (not a git repo) |
| Rust | rustc/cargo 1.99.1 (`rust-toolchain.toml`), target `wasm32-unknown-unknown` |
| wasm-bindgen CLI | 0.2.130 (matches `Cargo.lock`) |
| Rune | git rev `ebb7f1ed090048f6df9c74b5cbfdab7a657c76b1`; vendored wgpu/wgpu-hal/naga 30.0.1, parley_engine 0.12.0 |
| Ajika | 0.2.1 git `90233b35a15e49cf0b80b671b9e7c01af4e99f99` |
| Browser used for verification | Chromium with WebGPU; adapter vendor `intel`, architecture `gen-12lp`; viewport 1018×875 |
| Build profiles | `scripts/web.sh dev` (`web-dev`: deps opt-level 1), `scripts/web.sh build` (`--size`: opt-level z, fat LTO, codegen-units 1, panic abort, strip, `wasm-opt -Oz` if present) |

## 2. Native domain micro-benchmarks (release, x86_64)

Command: `cargo run --release -p oculum-vision --example bench` (compiled in 9.67 s; output saved
verbatim below). These are single-threaded wall times on this CPU; browser wasm is slower.

| Benchmark | Measured |
|---|---:|
| `evaluate_field` (baseline OD 2026, 12 lesions + blind spot) | 2.0 µs/op |
| `evaluate_field` (point outside every lesion) | 2.2 µs/op |
| `evaluate_field` OD at a second point (binocular helper proxy) | 1.5 µs/op |
| `sample_field` 160×144 (perimetry grid, baseline OD) | 51.29 ms/op |
| `sample_binocular` 160×144 | 78.00 ms/op |
| `field_metrics` 121×121 (baseline OD 2026) | 14.67 ms/op |
| `binocular_metrics` 121×121 | 37.18 ms/op |
| `frame_for_scenario` baseline 2026 (both eyes + 19 overlays) | 1.2 µs/op |
| `frame_for_scenario` baseline 2014 | 416 ns/op |
| `frame_for_scenario` vasospasm 180 s | 1.1 µs/op |
| `frame_for_scenario` migraine aura 1080 s | 457 ns/op |
| `frame_for_scenario` immune 2026 (seeded micro-scotomas) | 2.5 µs/op |
| `trace_fan` 17 rays, four spherical surfaces | 13.3 µs/op |
| `evaluate_reduced_eye` (emmetrope) | 146 ns/op |

**Calibration / verification values from the same run**

| Quantity | Value |
|---|---:|
| Baseline OD 2014 central-30° loss / lesions | 0.00% / 0 |
| Baseline OD 2026 central-30° loss / full-field / lesions | **7.66%** / 1.26% / 12 |
| Baseline OS 2026 central-30° loss / lesions | **2.61%** / 7 |
| Binocular OU 2026 central-30° / full-field | 0.73% / 0.10% |
| Vasospasm OD peak at 180 s central-30° / peak glow | 8.33% / 1.00 |
| Migraine aura OD at 1080 s central-30° / peak glow | 48.70% / 1.33 |
| Immune OU 2026 central-30° | 0.99% |

The app's Vision Lab refresh cost (dev wasm) includes two 128×115 perimetry maps, one 144×144
scene field, OD/OS/OU metrics and Pixels upload. Measured via `window.__oculum.summary`: dev wasm `optics-refresh` 36.9–48.1 ms, release wasm `optics-refresh` **46.5 ms**; release wasm `vision-refresh` was **291.4 ms** with 128×115 perimetry / 144×144 scene grids and measured **191.6–254.2 ms** across release runs after reducing UI sampling to 96×86 perimetry / 112×112 scene field (metrics remain exact 121×121); `optics-refresh` in release measured 46.5–58.8 ms. The vision refresh includes two perimetry rasters + scene field + Pixels uploads, so playback in Vision Lab refreshes at roughly 4–5 Hz in release wasm (UI remains responsive because the heavy work is not run in Atlas/Case/Optics).

## 3. Ajika incremental-cache timings (native debug binary unless noted)

Commands: `/tmp/opencode/ajika-target/debug/oculum-ajika` (debug build) with persistent cache
`.ajika-cache/oculum-ajika`; measured with `std::time::Instant` around the `db.run(...)` closure
(the CLI print includes process/DB-open time separately, about 20–85 ms cold).

| Case | Measured |
|---|---:|
| `suite` — all 9 scenarios at default clocks, cold cache | 913.75 ms total in-process (debug) |
| `frame baseline 2026` after `suite` | 0 executed / 0 validated / 1 decoded / 1 reused; CLI in-process `db.run` print 84.05 ms (cold process first op) |
| `frame baseline 2018` (new clock) | computed & cached; CLI wall 33.8 ms; repeating exact command: **0.20 ms** in-process, executed 0, validated 0, decoded 1, reused 1 |
| `optics 25.3 0 0.68` first run | 23.65 ms in-process (executed query) |
| `optics 25.3 0 0.68` second run | **0.16 ms** in-process (executed 0, validated 1, decoded 1, reused 1) |
| `bench`: 40 clock edits baseline 2014.0→2025.7 (debug) | 2996.17 ms total ≈ **74.9 ms/edit** (debug compute + cache writes) |
| `bench`: revisit cached 2017.0 | 48.9 ms wall for that step; later repeat `frame` 0.20 ms |

Interpretation: Ajika removes repeated computation for unchanged inputs and lets metadata-only
queries (`scenario_info`) stay cached when only the clock changes. Numbers are from an unoptimized
`oculum-ajika` binary (workspace `dev` profile; Rune wasn't built); a release build of the CLI would
lower the compute side further.

## 4. Web bundle sizes

Measured with `find`/`du` on `apps/web/dist` after each build.

| Bundle | Raw `app_bg.wasm` | JS (`app.js`) | Notes |
|---|---:|---:|---|
| Dev (`scripts/web.sh dev`, `web-dev`, deps opt-level 1) | 36,557,079 B (~34.9 MiB) | ~166 KB | unoptimized app crate, debug names kept, no wasm-opt |
| Release (`scripts/web.sh build`, `--size`, fat LTO, opt-level z) | **15,853,834 B** (**15.12** MiB) | **162,073** B | gzip/brotli and wasm-opt lines from build: 15,853,834 bytes raw, 5,788,026 bytes gzip (no `wasm-opt` binary was installed, so the optional `-Oz` pass was skipped); `app.js` is 162,073 bytes; build time: first fat-LTO release build 17m 12s; subsequent code-only incremental release rebuilds 11–14 s |

Fonts (`Inter-Regular/Medium/SemiBold.ttf`) are copied by Rune for full-face fallback (~0.9 MB);
`spell.wasm` (~202 KB) is Rune's bundled spell helper from default features. Total dist directory:
**17 MiB (`du -sh apps/web/dist`; wasm dominates)**.

(Release build log is recorded at the end of `docs/06-journal/2026-12-15.md`; fill values above
from `cargo`/`web-build.sh` output.)

## 5. Browser verification measurements (Chromium, dev bundle unless noted)

- **First frame** (`window.__oculum.firstFrameMs`, from custom boot shell start to first Rune frame
  drawn): dev ≈ **2.75–2.86 s** across three cold loads; overlay removes boot shell shortly after.
  First shader compilation/handover can take several seconds longer on this Intel adapter; the stage
  appears when Rune's async ElementShader pipeline is ready. Release measurement: **2.25–3.31 s** across four cold loads (2.25, 2.63, 2.25, 3.31 s) (first frame; shader handover can take a few seconds longer on the Intel adapter).
- **DOM/rAF throttle observation**: in this automation browser, `requestAnimationFrame` fired only 2
  times in 2.1 s while `setInterval(50 ms)` fired 42 times, even with `document.visibilityState ===
  "visible"` and `document.hasFocus() === true`. Rune web advances frames via rAF, so measured
  inter-frame deltas for auto-rotate/playback in this harness were ~1,014 ms (≈1 fps) regardless of
  shader work (the same 1 fps cadence occurred when the shader stage was black/uncompiled). This is
  a harness/rAF throttling artifact, not a GPU benchmark; no FPS claim is made for real hardware.
- **Playback**: Vision baseline Play from 2026 wrapped to 2014 and advanced to `Year 2014.6` within
  ~2 s of clicking Play (clock tick refresh marks observed; UI redraw triggered by input frames).
- **Layout**: verified at 1018×875: left 232 px, right 288 px, stage ~498 px; no horizontal overflow
  after fixes; all primary panels and footer controls visible. At narrower widths below Rune's
  `min_size` (940×640) layout is not designed to collapse into drawers.
- **Console**: no errors on successful loads; one benign Rune CPU-boot warning ("CPU canvas degraded
  GPU-only feature ElementShader … until GPU hand-over") appears once per cold load.
- **Network**: all runtime requests are local same-origin static files (`app.js`, `app_bg.wasm`,
  snippets, fonts) — no external requests. (Verified earlier with TS prototype's request log; the
  Rust bundle embeds no URLs and adds no fetch calls.)

## 6. Reproduce

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p oculum-core -p oculum-optics -p oculum-vision
cargo run --release -p oculum-vision --example bench
cargo run -p oculum-ajika -- suite && cargo run -p oculum-ajika -- frame baseline 2026

scripts/web.sh dev && ls -la apps/web/dist/app_bg.wasm
scripts/web.sh build && ls -la apps/web/dist/app_bg.wasm
target/release/oculum-serve 5199 apps/web/dist   # or: scripts/web.sh serve 5199
# open http://localhost:5199/ ; in DevTools console (main world):
#   window.__oculum  -> { frames, firstFrameMs, fps, deltas, summary }
```

## 7. Not measured (honest gaps)

- GPU frame time/FPS on real hardware (browser harness throttled rAF; no timestamp queries).
- Peak memory/RSS of the wasm app and shader pipeline compile time.
- Playback/tour cadence in a non-throttled browser (logic verified via manual frames and code).
- Mobile/touch or non-WebGPU browsers (no WebGL2 fallback bundle built).
- Energy use, bundle transfer over network (gzip/brotli sizes reported by build only).


---

## 8. Post-redesign release measurements (same day, final)

- **Bundle**: `app_bg.wasm` **16,367,923 bytes raw / 5,948,791 bytes gzip**; `app.js` 162,073 bytes;
  dist ≈17 MiB; incremental `scripts/web.sh build` 8–12 s after first build; no `wasm-opt` installed.
- **Native tests**: 26 pass (`oculum-core` 6, `oculum-optics` 7, `oculum-vision` 6 unit + 7
  integration). `cargo check -p oculum-ajika` still succeeds after anatomy additions.
- **Browser checks (Chromium/WebGPU, final build)**: 1280×860, 1018×875 and 940×640. Verified:
  six-tab flat CAD shell; boot shell; in-app "Compiling 3D eye" overlay with moving progress bar
  (clears on shader-ready); Atlas Guts cutaway and Nerves · V1 focus views; labels; close/reopen
  panel buttons; zoom via + (139% after two presses) and wheel (45% after three down-scrolls before
  sign fix; wheel handler moved to stage host and direction/sensitivity corrected, then re-tested);
  Differential tree triage switching (Lane A → Lane B when choosing Persistent); Flashes live circuit
  and OD/OS perception panels; Vision baseline 2026 metrics 7.66% / 2.61%; Case dossier; Optics
  emmetrope readouts; help modal; no patient name in built wasm/index.
- **Cold load**: `firstFrameMs` measured ≈2.3–3.4 s on this container; WebGPU shader pipeline
  hand-over took roughly 8–15 s in the automated harness on fresh loads, during which the animated
  in-app loading overlay is shown. Boot shell retries aborted module/wasm fetches; in-app overlay is
  driven by Rune `ShaderStatus` rather than a fixed timeout.
- **Not measured**: sustained FPS (harness rAF throttling), memory, GPU pipeline compile time in CI
  runners, mobile touch.

- **Post-material-study build**: rectangular softbox reflections + sclera subsurface wrap + iris
  pigment mottling added after reviewing 16 reference images; final wasm 16,367,923 B raw /
  5,948,791 B gzip (app.js 162,073 B). GitHub Pages workflow completed in 5m57s + 10s deploy; live
  URL returned HTTP 200.

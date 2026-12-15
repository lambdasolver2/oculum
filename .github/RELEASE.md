# Release & publishing notes

OCULUM is an educational visualization, not a medical device and not a diagnosis. Public
deployment is approved for this snapshot as a teaching/portfolio demo with the disclaimers and
"not a diagnosis" notices visible throughout the app, README and docs.

## Site

- Repository: <https://github.com/lambdasolver2/lambda-solver2> (public)
- Pages site: <https://lambdasolver2.github.io/lambda-solver2/>
- Workflow: `.github/workflows/pages.yml` on every push to `main` (and manual dispatch)

## Deploy pipeline

1. `actions/checkout@v4`
2. Rust stable + `wasm32-unknown-unknown` (`dtolnay/rust-toolchain@stable`)
3. `wasm-bindgen-cli` 0.2.130 (matches `Cargo.lock`)
4. Native tests: `cargo test -p oculum-core -p oculum-optics -p oculum-vision` (26 tests)
5. `scripts/web.sh build` → size-optimized release bundle into `apps/web/dist`
6. `actions/configure-pages@v5` → `actions/upload-pages-artifact@v3` → `actions/deploy-pages@v4`

The static bundle uses relative URLs, so it works from the `/lambda-solver2/` project subpath.
`target/`, `.ajika-cache/`, `*.log` and `apps/web/dist/` are built locally and gitignored; Pages
always rebuilds from source.

## Gate before public release

- [x] Full Rust/Rune browser app (six modes: Atlas, Vision Lab, Differential, Flashes, Case, Optics)
- [x] Native domain tests pass (26)
- [x] Release bundle builds and smoke-tested in Chromium/WebGPU (1280×860, 1018×875, 940×640)
- [x] Boot shell retries aborted module/wasm fetches and shows progress; in-app 3D loading overlay
      animates until the WebGPU shader pipeline is ready
- [x] No patient name anywhere in repository or built bundle; only "the patient"
- [x] Disclaimers present in UI (Help, top bar, Atlas inspector, Vision, Case, Differential, Flashes,
      Optics), README and docs
- [x] No external runtime assets/CDNs; public anatomy reference images are documentation-only under
      `docs/01-research/refs/` with source/license notes

## Honest claims

- The 3D eye is procedural SDF anatomy with population-average dimensions, not a patient scan; the
  patient's visual-field metrics (OD ≈7.66%, OS ≈2.61% central-30° in 2026) are model output
  calibrated near the narrative's subjective ~7% estimate.
- "Ray-traced" mode is a heavier deterministic real-time SDF mode (more steps, AO, soft shadows,
  glossy environment reflection), not progressive path tracing.
- The Differential tree and Flashes simulation are educational reasoning tools, not diagnostic
  protocols or clinical recordings.

# Limitations, safety and honest claims

## Medical / safety

- **Not medical advice, not a medical device, not a diagnosis.** OCULUM is an educational
  visualization built from a patient narrative. It cannot rule in or rule out any disease.
- The case history is self-reported and incomplete: no raw OCT, OCT-A, FAF, visual fields,
  mfERG/ERG, MRI, CSF report, hospital records or genetic testing are available. Details of
  the "bad weed" episode, medications, smoking, family history and the Oct 2026 admission
  tests are unknown.
- Visual-field defects, lesion positions/sizes, 3D overlays and percentages are
  **illustrative**. The "~7% right-eye loss" is the patient's subjective estimate; the app's
  computed percentage is a model metric over a schematic field, not perimetry and not
  comparable to clinical indices (MD, VFI, mean sensitivity).
- The app does not establish causation. It explicitly separates: one-time exposure injury,
  trigger/unmasking, coincidence, unrelated chronic disease; VZV direct ocular infection vs
  immune trigger vs exacerbation vs unrelated; post-COVID symptoms vs pre-COVID eye disease.
- Susac syndrome / CD8+ T-cell endotheliopathy, autoimmune retinopathy, mitochondrial
  dysfunction and retinal vasospasm are presented as hypotheses/teaching models with gaps,
  not conclusions. A real evaluation needs ophthalmology/neuro-ophthalmology, dilated
  exams, formal perimetry, electrophysiology, imaging, labs and specialist judgement.
- Emergency red flags shown in-app: sudden vision loss, half-field loss, focal neurological
  symptoms, vision loss with severe headache/fever/neck stiffness, known VZV meningitis
  with new eye symptoms, flashes/floaters/curtain, prolonged first aura — seek urgent care.

## Scientific / modeling

- Anatomy dimensions are population averages (not patient-specific); some structures are
  schematic (visual pathway, cortex, muscles, vessels exaggerated ~1.8× for visibility).
- Field extents, blind spot, retinal↔field scale (~3.4°/mm) and binocular fusion
  (`max(T_OD,T_OS)`) are simplified. No cortical magnification, luminance/contrast
  sensitivity, reaction time, fixation loss, suppression/rivalry, filling-in or
  photometric accuracy.
- Migraine aura model is a stylised expanding scintillating border, not a neural-field
  simulation. Vasospasm dynamics are parametric. Immune/viral/mitochondrial overlays are
  conceptual animations, not mechanistic simulations.
- Ray-traced mode is progressive/static and noisy at low sample counts; it renders a
  simplified ray-safe scene (cornea/lens hidden, plain albedo tints, overlays/cutaway
  paused) and relies on a small bun patch to `three-gpu-pathtracer@0.0.28`; it can be slow
  on integrated GPUs (toast + disable switch). It is "path-traced-like" beauty rendering,
  not a validated optical simulation of human vision or ocular tissue.

## Rendering / technical

- Requires WebGL2 for raster and for the optional path tracer. Performance depends on GPU;
  integrated GPUs may need Performance quality and ray tracing off.
- No external assets means anatomy is stylised procedural craft rather than scanned
  photogrammetry; some structures (eyelids, lacrimal gland, oblique muscles, orbital fat,
  full brain) are simplified or omitted to keep scope focused on the case.
- Blood language: compiler/WASM toolchain was not publicly available on 2026-12-15; the app
  is TypeScript. A future Blood kernel can be swapped in behind the pure field interface.
- The app does not diagnose or store personal health data; everything runs client-side. After
  load it only polls the same-origin `version.json` to offer an update banner.

## What would make it patient-specific

Real patient DICOM/imaging → segmentation (e.g., TotalSegmentator/3D Slicer for orbits,
brain; OCT/OCT-A for retina; perimetry for fields) → registered 3D patient model + measured
visual fields → evidence-based mechanistic annotations. None of those data exist in this
case; the repository documents the pipeline gap rather than pretending to fill it.


---

## Rust + Rune rewrite specific limitations (2026-12-15)

- **Lighting/geometry fidelity**: the 3D eye is a procedural SDF approximation (spheres, capsules,
  ellipsoids, tori, boxes). It is not a patient-specific or photogrammetric model; globe shells,
  lens/zonules, muscles and pathway are simplified teaching shapes. Cornea is an analytic reflection/
  refraction layer; tear film is a sheen rather than a fluid simulation. Fundus vessels are
  procedural distance fields, not anatomically segmented arcades.
- **Atlas structures without independent geometry**: aqueous humour, anterior chamber, vitreous,
  central retinal vessels and (partly) macula/fovea are annotations/shading effects or
  classification rings; hiding them does not remove a separate mesh. Hide/show works for modelled
  SDF groups. Some labels are deliberately sparse (priority + spacing) to avoid clutter.
- **Picking** in Atlas selects the nearest visible projected anchor, not exact ray-marched surface
  hit.
- **Scenario overlays in Atlas** are shader modulation (e.g. fundus lesions, V1 aura, orange
  fundus) rather than the full set of 3D particle/vessel overlays of the original Three.js
  prototype. Vision Lab carries the complete deterministic field rendering and overlays.
- **Ray-traced mode** is a heavier real-time SDF mode (more steps, AO, soft shadow, glossy bounce),
  not progressive path tracing; it does not accumulate samples or measure GPU throughput.
- **Performance**: the Atlas raymarcher is expensive on software/thin GPUs; quality presets tune
  step count/AO. The connected verification browser throttled requestAnimationFrame to ~1 Hz, so
  sustained FPS on real hardware is not measured in this repo. Use Performance quality if needed.
- **Ajika** is native-only (upstream 0.2.1 does not compile for wasm without patching storage).
  Browser memoization is manual (`Pixels` caches + dirty flags).
- **Testing**: 24 native Rust domain tests plus manual browser verification; no automated browser,
  screenshot, accessibility-tree, shader-pixel or native Rune runtime test suite. Native `cargo
  build` of the Rune crate on Linux was not required for the wasm deliverable.
- **Accessibility**: Rune roles/labels/range values are set on buttons and sliders, but not every
  custom element has full keyboard focus traversal, and canvas labels are not a complete screen-
  reader representation; there is no automated a11y audit.
- **Layout**: fixed 232 px left / 288 px right columns with flexible stage; at narrow widths the
  panels do not collapse into drawers (min window 940×640). Browser harness viewport 1018×875 fits.
- **Fonts/formatting**: default Rune Inter + IBM Plex Mono on web; paragraphs use Rune wrap, some
  dense card titles rely on wrapping rather than truncation.
- **Web target**: requires WebGPU (verified in Chromium). There is no WebGL2 fallback build in
  `scripts/web.sh` (Rune supports `--dual-gpu`; not wired here). Always-served multiple MB wasm
  (dev larger than release; see benchmarks). The CPU-first canvas shows a degraded warning until GPU
  handover and our custom boot overlay hides the UI until first Rune frames.


## Addendum — limits of the redesigned UI and new teaching tabs

- **3D eye realism**: the eye is still procedural SDF population-average anatomy, not a photoreal
  scan. Surface details (iris stroma, scleral vessel network, extraocular muscle shapes) are
  stylised approximations reviewed against public reference images in `docs/01-research/refs/`;
  no eyelids/conjunctival sac, tear drainage, orbit fat or bony orbit are modelled. Corneal
  refraction is analytic for the anterior surface only.
- **Differential tree**: educational clinical-reasoning aid, not a validated diagnostic algorithm;
  branches are curated summaries and cannot represent every rare disease or atypical presentation.
  It must not be used to rule out stroke, infection or cancer.
- **Flashes simulation**: schematic animation of four mechanisms; timing, glow and visual-field
  sketches are illustrative, not patient recordings or electrophysiology. Monocular vs homonymous
  drawings simplify field geometry.
- **Focus presets / Blood supply**: system hiding reveals model geometry; retinal vessels
  19/20/21/24 are shading/annotation effects rather than separate SDF tubes, so "Blood supply"
  cuts the globe to show them in context.
- **Loading overlay**: Rune exposes only Pending/Ready/Failed shader status, not numeric compile
  progress, so the bar is an animated indeterminate progress indicator, not a measured percentage.
- **Responsive range**: optimised down to 940×640 (Rune `min_size`) and tested at 1280×860; below
  ~760 px wide, stacked cards/toolbars may need scrolling and the top bar is not a mobile drawer.
- **TIA macular sparing**: engine supports `macular_sparing_deg` on hemifield defects, but the UI
  does not yet expose a macular-sparing toggle (aura hemifield side selector was added).
- **Patient name**: all repository and bundle references were removed; only "the patient" is used.
  Historical external links or caches outside the repository are not controlled here.

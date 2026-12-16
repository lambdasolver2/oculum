# How OCULUM renders anatomy

The anatomy assets supply shape, not a photograph of the final result. The
[source credits](../../apps/web/anatomy/detail/DETAIL.md) describe the Z-Anatomy,
BodyParts3D, Dundee and Easy Anat contributions. The atlas UI is Rust/Rune. The
body renderer uses Rust `wgpu` and [custom WGSL](../../crates/oculum/src/body/model.wgsl).

## What makes a muscle look different from a bone?

1. Offline, [the importer](../../scripts/pack-detail.py) decodes Draco geometry,
   transforms the mesh and packs positions, normals, tissue masks and IDs.
   [A NumPy preprocessing step](../../scripts/muscle-frames.py) computes the
   principal direction of each muscle from its vertex covariance. Wide muscles
   such as pectoralis major use a convergence point near their attachment.
2. The vertex shader computes material coordinates **before** moving the joints.
   The fragment shader evaluates bands, bundles and fine strands in these
   coordinates. This is why a muscle can rotate without the fibre pattern
   sliding over it. The mask blends muscle into paler tendon. The direction is
   illustrative, not a diffusion MRI measurement.
3. The geometry pass stores depth, surface normals, material signals and a
   structure ID for each visible pixel. The contact pass uses surrounding depth
   to estimate how much light reaches a point. Edge-aware filtering keeps
   shadows in the creases without smearing them over silhouettes.
4. The lighting pass combines warm key light, cool fill, rim light and
   material-dependent reflections. Porous bone has low gloss; moist organs
   have broader and tighter highlights. Procedural noise varies colour and
   texture in model space. This is an artistic lighting model, not an optical
   measurement of tissue.
5. Rune presents the image and receives input. Picking uses the ID plane from
   the **same** frame; a region's translucent context has no pickable ID.

## Eye and retinal views

The standalone globe uses a procedural signed-distance model and an analytic
preview, not a mesh texture. `eye/tiles.rs` schedules work; a module worker
reuses the compiled WebAssembly module and returns colour plus tissue IDs.
The browser bridge in `apps/web/render.js` only transports commands. Rendering,
quality selection, camera state and controls stay in Rust and WGSL.

Dragging and zooming select smaller interactive budgets. Once input settles,
the detailed shader renders strips and abandons obsolete refinement. The
other dimension is rendered in the background and cached by camera, uniforms
and viewport. A new scan plane or style invalidates that image. No GPU or
browser is guaranteed a particular frame rate.

## What a release build optimizes

`scripts/web.sh speed` requests Rust optimization level 3, SIMD128, fat link-time
optimization, one codegen unit, abort-on-panic and Binaryen `-O3`. The Pages
workflow pins Binaryen by checksum. These optimize the CPU/WebAssembly portion.
The GPU driver compiles WGSL separately, so a speed build alone cannot
remove first-use shader latency. Keep `scripts/web.sh dev` for iteration and
`scripts/web.sh build` to compare with the size-oriented build.

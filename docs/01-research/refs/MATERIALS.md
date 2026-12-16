# Material & texture notes derived from the reference set

The reference photos, macro shots, histology and diagrams in this folder were reviewed to define
the **procedural** materials in `crates/oculum/src/eye/model.wgsl` and the CPU-rasterized teaching scenes.
Nothing here is loaded as a runtime texture: OCULUM stays asset-free and generates all surface
detail with WGSL noise, analytic Fresnel/refraction and raster drawing.

## 1. Eye — what the photographs show and how it maps to the shader

| Tissue | Observation in references | Procedural material model in OCULUM | Still missing for true photo parity |
|---|---|---|---|
| **Cornea / tear film** | Almost invisible except for a sharp, bright specular reflection (softbox/window shape), a softer secondary reflection, and a faint blue-grey haze toward the limbus. Wet meniscus ring at the limbus. | Analytic sphere (R ≈ 7.8 mm) with Snell refraction (`n = 1.376`), Schlick Fresnel, procedural studio environment + two specular highlights. Grazing reflection fades toward the limbus to avoid a metal-bezel look. | Image-based lighting (HDRI), true rectangular softbox reflection, tear-film breakup/thickness variation, slight corneal astigmatism/asphericity. |
| **Sclera** | Warm off-white (never pure white), slightly bluish/cool in shadow, subtle mottling, warm pink flush close to the limbus and canthi, fine branching red conjunctival/episcleral vessels, wet clear sheen. | Base ivory mix driven by 2D sinusoidal mottling; blue-grey limbal darkening + warm limbal flush; analytic vessel ridge fields for fine arteries and larger veins, pulse-modulated; reduced diffuse/specular roughness for a wet surface; limbal gloss layer. | Continuous micro-normal/wrinkle detail, real subsurface scattering, spatially varying vessel calibre/branch angles, tear-film glitter. |
| **Iris** | Two zones: darker pupillary zone and lighter ciliary zone; scalloped **collarette** ring; radial collagen fibres/trabeculae; irregular dark **crypts** near the collarette; contraction furrows peripherally; dark pupillary ruff and outer limbal ring. Colour varies from hazel/gold to chestnut brown; surface is rough/spongy, not shiny. | Multi-scale procedural iris: scalloped collarette radius, radial fibre fields with low-frequency warp, crypt/furrow masks, pupillary zone/ciliary zone colour blend (warm brown/hazel), pupil-margin darkening, limbal ring, subtle depth shadow. Responds to pupil-light radius. | Anisotropic specular, real depth/parallax of crypts, pigment-spot randomness, per-eye unique texture, capillary detail under transillumination. |
| **Lens, ciliary body, zonules** | Clear/pearly biconvex lens with amber tint in cutaway diagrams; ciliary body is a vascular reddish-brown ring with folded processes; zonules are fine white fibres. | Pearly translucent lens ellipsoid with soft lamellar variation and studio reflection; ridged ciliary ring; fine capsule-chain zonules; all cut/exploded with world-space cut planes. | Real refraction/caustics through the lens, ciliary process micro-folds, translucent zonule strands. |
| **Extraocular muscles** | Broad, flat, fleshy red straps; parallel striations; **flat white fan-shaped tendons** spreading onto sclera (not round fingers); common tendinous ring at the orbital apex; superior oblique passes through the trochlea. | Curved capsule-chain rectus bellies hugging the globe from buried wide insertions to the orbital apex; oblique chains including the trochlea reflection; red striated shading with a lighter tendinous transition near insertion. | Flattened strap geometry, fan-shaped surface tendons, perimysium/fascia, micro-vessel networks on muscle, fat/orbit context. |
| **Optic nerve / ciliary nerves** | Cream-white myelinated nerve with a sheath, running posteriorly from the disc; ciliary ganglion and fine short ciliary nerves forward around the nerve. | Optic nerve capsule with longitudinal striation; visual pathway capsules/LGN/V1 lobes; short ciliary nerves as fine pale fascicles with a warmer ganglion nodule. | Sheath layers (dura/arachnoid/pia), tortuosity, real branching, microvasculature. |
| **Retina / fundus** | Warm orange-red reflex, darker fovea, pale pink-yellow optic disc with a central cup, darker tortuous venules and brighter narrower arterioles forming arcades, subtle choroidal tessellation. | `oc_retina_color` + fundus camera: orange retinal base with mottling, foveal/avascular darkening, pale disc with cup/pigment crescent, arcade arteries/veins generated in polar coordinates, foveal reflex; CPU perimetry and Flash visual-field panels use a parchment/ink palette. | Photo-accurate branching, nerve-fibre-layer sheen, tessellation, vessel wall reflex, OCT-like depth. |

## 2. Gut / GI wall — observations for an optional future module

The reference set includes GI material because the user asked for eye **and gut** material study.
No GI tract is currently part of the eye atlas; the following maps how those references would drive
a procedural gut model if added.

| Layer / tissue | Reference cue | Procedural material recipe |
|---|---|---|
| **Serosa (outer)** | Thin, wet, glistening membrane; bright grazing highlights. | Near-white/pink base, low roughness clearcoat, soft Fresnel sheen, sparse micro-vessels. |
| **Muscularis (longitudinal + circular)** | Pale pink-tan bundles with strong directional striations; layers cross at ~90°. | Anisotropic striated ridge noise in two rotated directions, low specular, subtle subsurface warm scatter. |
| **Submucosa** | Loose glossy collagen with vessels and lymphatics; pale, wet. | Low-contrast fibrous noise + branching vessel masks, higher clearcoat than muscle. |
| **Mucosa / villi** | Dense finger-like villi with pale goblet cells and darker crypts; histology stains give a plum/magenta palette, living tissue would be salmon-pink and wet. | Heightfield/SDF villus columns with rounded tips, subsurface scattering approximation (wrap diffuse + back-light transmission), AO in crypts, wet specular tips. |
| **Mesentery fat** | Yellow lobulated adipose tissue with vessels. | Warm yellow base, clustered sphere/lobule normal pattern, high roughness with oily sheen; branching red/blue vessels. |

## 3. Blood vessels, nerves and membranes

- **Artery wall**: three visible layers (intima, darker elastic media, pale fibrous adventitia); red
  lumen colour is darker when deoxygenated. Procedural model: layered colour ramp across radius,
  anisotropic elastic banding in media, glossy intima. In the eye model, arteries use red
  `#b42318`-family albedo and veins use darker plum tones (fundus veins are wider and darker).
- **Nerve**: cream-yellow living colour, longitudinal fascicular striation, pale perineurium
  septa. Used on the optic nerve and short ciliary nerves; the pathway is stylised pale tissue with
  cyan/orange flow accents.
- **Meninges / sheath**: the meninges 3D reference informed using a soft, low-contrast outer sheath
  look rather than bare nerve colour on the optic nerve.

## 4. Honest assessment

We now have **16 documentation reference images** (ophthalmic photographs, fundus, orbit/muscle
illustrations, optic-pathway anatomy, stomach-wall diagram, small-intestine histology, villi
diagram, GI layout, nerve structure). They are enough to derive believable palette, roughness,
layer order, landmark proportions and key visual cues for procedural PBR-style materials.

They are **not** enough by themselves for a scanned-photo-identical eye: true photo parity would
need image-based lighting, scanned displacement/normal textures, measured subsurface scattering
coefficients, caustics/refraction through the cornea and lens, and per-patient geometry — all of
which conflict with the project's "procedural, asset-free, wasm-sized" constraint. The current
shader is best described as a **procedural, physically-motivated (PBR-style) illustration**, and
the Flashes/Differential tabs are deterministic physics/physiology teaching models rather than
validated clinical simulations.

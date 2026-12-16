# Anatomy reference images (documentation only)

These 16 reference images were downloaded from Wikimedia Commons on 2026-12-15 to review the
procedural OCULUM 3D anatomy against real surface anatomy, macro photographs, histology, radiology
and published anatomical diagrams. They are **not** shipped in the browser bundle and are never
loaded at runtime. Only `README.md` and `MATERIALS.md` are source notes; every image keeps its
original license and attribution below.

## Eye & visual pathway

| File | Source (Wikimedia Commons) | Author | License | What we learn for materials |
|---|---|---|---|---|
| `human-eye-anterior-view.jpg` | [Human eye, anterior view](https://commons.wikimedia.org/wiki/File:Human_eye,_anterior_view.jpg) | Rapidreflex | CC BY-SA 4.0 | Warm hazel iris, dark limbal ring, wet corneal highlights, scleral vessel branching near canthi |
| `closeup-iris.jpg` | [Close-up of the iris of the eye](https://commons.wikimedia.org/wiki/File:Close-up_of_the_iris_of_the_eye.jpg) | Chad Miller | CC BY-SA 2.0 | Radial stromal fibres, scalloped collarette, golden pigment around pupil, crypts, wet cornea refraction |
| `human-eye-with-vessels.jpg` | [Human eye with blood vessels](https://commons.wikimedia.org/wiki/File:Human_eye_with_blood_vessels.jpg) | ROTFLOLEB | CC BY-SA 3.0 | Fine branching conjunctival/episcleral vessels on warm off-white sclera; cool iris fibre contrast; tear-film gloss |
| `human-eye-closeup-anterior.jpg` | [Human eye close up, anterior view](https://commons.wikimedia.org/wiki/File:Human_eye_closeup_anterior.jpg) — see [Human eye close up, anterior view](https://commons.wikimedia.org/wiki/File:Human_eye_close_up,_anterior_view.jpg) | Rapidreflex | CC BY-SA 4.0 | Brown iris macro: deep spongy crypts, rough sienna trabeculae, near-black limbal/pupil rims, crisp corneal reflection |
| `fundus-normal.jpg` | [Fundus of eye normal](https://commons.wikimedia.org/wiki/File:Fundus_of_eye_normal.jpg) | ignis | CC BY-SA 3.0 | Warm orange retina, darker fovea, pale-pink optic disc with central cup, darker venules + brighter arterioles in branching arcades, subtle choroidal tessellation |
| `nei-eye-sagittal.jpg` | [Human eye diagram — sagittal view](https://commons.wikimedia.org/wiki/File:Human_eye_diagram-sagittal_view-NEI.jpg) | National Eye Institute / NIH | Public domain (US federal work) | Corneal dome, anterior chamber, iris/lens/zonule/ciliary relation, vitreous cavity, layered retina/choroid/sclera, optic nerve |
| `nei-eye-cross-section.png` | [Human eye cross-sectional view, grayscale](https://commons.wikimedia.org/wiki/File:Human_eye_cross-sectional_view_grayscale.png) | National Institutes of Health | Public domain (US federal work) | Layered globe wall proportions and optic nerve insertion |
| `anterior-segment-diagram-ccbysa3.png` | [Schematic diagram of the human eye, English](https://commons.wikimedia.org/wiki/File:Schematic_diagram_of_the_human_eye_en.svg) | Rhcastilhos, Jmarchn | CC BY-SA 3.0 | Anterior-segment layering, lens/zonules/ciliary body, choroid and retinal vessel architecture |
| `eye-orbit-anatomy-anterior2.jpg` | [Eye orbit anatomy anterior2](https://commons.wikimedia.org/wiki/File:Eye_orbit_anatomy_anterior2.jpg) | Patrick J. Lynch, medical illustrator | CC BY 2.5 | How extraocular muscles actually meet the globe: broad fleshy red bellies with **flat white fan-shaped tendons** spreading onto sclera; sparse branching scleral vessels |
| `extraocular-muscles-openstax.jpg` | [1412 Extraocular Muscles](https://commons.wikimedia.org/wiki/File:1412_Extraocular_Muscles.jpg) | OpenStax College | CC BY 3.0 | Rectus and oblique paths, common tendinous ring, trochlea and superior oblique reflection |
| `optic-chiasm-gray773.png` | [Gray773](https://commons.wikimedia.org/wiki/File:Gray773.png) | Henry Vandyke Carter (Gray's Anatomy) | Public domain | Optic nerve → chiasm → tract → LGN → optic radiation → V1 route |
| `orbit_mri.jpg` | [MRI of human eye](https://commons.wikimedia.org/wiki/File:MRI_of_human_eye.jpg) | Genesis12 (English Wikipedia) | CC BY 2.5 | In-situ globe/orbit geometry and muscle cone context (not downloaded after rate limit; source noted for follow-up) |

## Gut, vessels & nerves (cross-system material study)

| File | Source (Wikimedia Commons) | Author | License | What we learn for materials |
|---|---|---|---|---|
| `stomach-wall-layers.jpg` | [Illu stomach layers](https://commons.wikimedia.org/wiki/File:Illu_stomach_layers.jpg) | U.S. Government (public domain illustration) | Public domain | Four-layer GI wall: glistening serosa, striated longitudinal/circular smooth muscle, vessel-rich submucosa, glandular mucosa with pits |
| `small-intestine-villi-lowmag.jpg` | [Small intestine low mag](https://commons.wikimedia.org/wiki/File:Small_intestine_low_mag.jpg) | Nephron | CC BY-SA 3.0 | Histology colour palette (pink/magenta/plum), finger-like villi, crypts, goblet-cell vacuoles, lamina propria cellularity |
| `villi-microvilli-diagram.png` | [Villi & microvilli of small intestine](https://commons.wikimedia.org/wiki/File:Villi_%26_microvilli_of_small_intestine.svg) | BallenaBlanca | CC BY-SA 4.0 | Brush-border microvilli fringe, enterocyte monolayer, crypt-villus geometry |
| `gi-tract-diagram.png` | [Stomach colon rectum diagram-en](https://commons.wikimedia.org/wiki/File:Stomach_colon_rectum_diagram-en.svg) | Indolences / Medium69 | Public domain | Whole-gut organ layout and relative scale |
| `nerve-structure.jpg` | [Illu nerve structure](https://commons.wikimedia.org/wiki/File:Illu_nerve_structure.jpg) | U.S. Government (public domain illustration) | Public domain | Epineurium → perineurium → fascicles → myelinated axons; pale cream-yellow living nerve colour |
| `artery_wall_layers.png` | [Artery](https://commons.wikimedia.org/wiki/File:Artery.svg) | Kelvinsong | CC BY-SA 3.0 | Intima/media/adventitia layers, elastic laminae, red oxygenated lumen (source checked; direct file not needed for current eye build) |

## Related files

- [MATERIALS.md](MATERIALS.md) — photograph/histology observations translated into procedural
  texture, roughness, subsurface and specular choices for the Rust/WGSL materials.
- `apps/web` never reads this directory; the runtime remains asset-free (procedural only).

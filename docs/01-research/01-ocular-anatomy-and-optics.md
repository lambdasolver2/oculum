# Ocular anatomy, optics and visual pathway — reference notes for the model

All dimensions are approximate population values (not patient measurements), in millimetres,
taken from standard ophthalmic anatomy/optics references and the prior-art procedural eye
reviewed in `00-autoresearch.md`. They are the source of truth for `packages/core` and the
procedural geometry in `packages/view`.

## 1. Coordinate conventions

- **Scene:** 1 unit = 1 mm. Optical axis = **+Z** (cornea anterior, optic nerve posterior);
  **+Y** superior; **+X** temporal for the right eye (OD), so the nose is at −X. Left eye is
  the mirror. Right eye is the default because the case is right-eye worse.
- **Fundus (retina) coordinates:** `u` = mm of retinal arc *temporal* to the fovea, `v` = mm
  *superior* to the fovea. Projection onto the retinal sphere radius `r`: spherical arc
  `θ = hypot(u,v)/r`, direction `(u/arc, -cosθ, -v/arc)` on the posterior pole.
- **Visual field coordinates:** degrees of visual angle from fixation, `x` positive to the
  subject's right, `y` positive up. The retinal image is **inverted and reversed**:
  `x_field ≈ −u_temporal × k`, `y_field ≈ −v_superior × k` (k ≈ 3.3–3.4°/mm near the
  posterior pole using a ~17 mm posterior nodal distance). Temporal retina sees the nasal
  field; superior retina sees the inferior field.
- **Right eye (OD)** field: temporal field is +x. Blind spot at ≈ (+15°, −1.5°).
- **Left eye (OS)** field: temporal field is −x. Blind spot at ≈ (−15°, −1.5°).

## 2. The globe (fibrous tunic)

| Structure | Model value (mm) | Notes |
|---|---|---|
| Sclera outer radius | 12.0 (mid-shell 11.8) | ~0.5 mm white collagen shell, 24 mm globe |
| Cornea anterior radius | 7.8 | aspheric prolate, conic constant Q ≈ −0.26 |
| Cornea semi-diameter | 5.75 (11.5 mm across) | limbus at ~29° from anterior pole |
| Cornea central thickness | 0.52–0.55 | epithelium 50 µm, Bowman ~10 µm, stroma ~450 µm, pre-Descemet ~15 µm, Descemet ~8 µm, endothelium ~5 µm |
| Cornea refractive index | 1.376 | not 1.5 |
| Tear film | ~3–5 µm (drawn thicker) | air–tear interface supplies most corneal power |
| Limbus | ~29° polar angle | transition sclera→cornea |

Corneal power ≈ **43 D** (of ~60 D total). Transparency comes from regular collagen spacing
and endothelial pumping; oedema/scarring scatters light.

## 3. Anterior segment and refractive media

| Structure | Model value | Notes |
|---|---|---|
| Anterior chamber depth | 3.0 mm | cornea endothelium → lens anterior surface |
| Iris | root at limbus − 0.16 mm, bows forward ~0.16 mm | pupil 2–4 mm (physiological 2–8 mm with light) |
| Pupil | base 4.0 mm, reactive 2–8 mm | sphincter (parasympathetic) / dilator (sympathetic) |
| Lens | biconvex; anterior radius 10.0, posterior radius −6.0 (sign convention), equator diameter 9.5, thickness ≈3.6–4.0 | refractive index ≈1.40–1.42; clear, warm tint |
| Ciliary body | ring at lens equator, outer ~5.9 / inner ~5.0 radius | 72 ciliary processes, zonular fibres |
| Zonules | 72 bundles, 3 fibres each | suspend lens from ciliary body |
| Aqueous humour | fills anterior chamber, n ≈ 1.336 | nourishes cornea/lens, drains at trabecular meshwork |
| Vitreous humour | radius ≈10.85, volume ~4 mL | 99% water + collagen/hyaluronan gel; attachments at ora serrata, optic disc, macula |

Accommodation: ciliary muscle contracts → zonules relax → lens steepens → power increases
(Hofstetter amplitude ≈ 18.5 − 0.3 × age D mean; ~10 D at 30 years, near 0 by 55).

## 4. Posterior coats and neural retina

Layers from outside in: sclera → choroid (11.35 mm mid) → Bruch's membrane/RPE → retina
(11.05 mm mid) → vitreous. The functional retina is ~0.25–0.4 mm thick and transparent;
the **retinal pigment epithelium** absorbs stray light and recycles visual pigment.

| Structure | Model value | Notes |
|---|---|---|
| Retina radius | 11.05 mm | extends to ora serrata ~11.2 mm arc from fovea |
| Macula | ~5.5 mm diameter, centred at fovea (posterior pole) | high cone density |
| Fovea / foveola | ~1.5 mm / ~0.35 mm | central ~1°; avascular zone radius ≈0.45 mm |
| Optic disc | radius ≈0.85 mm (1.7 mm diameter) | 15° nasal to fovea, slightly superior (~0.35 mm); blind spot source |
| Optic nerve | ~3 mm diameter (4–5 mm with sheaths); total ~45–50 mm: intraocular ~1, orbital ~25, canalicular ~9, intracranial ~10–16 mm | ~1.2 million retinal ganglion cell axons; central retinal artery/vein run inside the anterior orbital segment |
| Choroid | thin vascular layer ~0.25 mm | high-flow supply to RPE/outer retina (choriocapillaris) |

**Choroidal blood flow** is among the highest per gram in the body; the outer retina (rods,
cones, RPE) depends on it. The **inner retina** is supplied by the central retinal artery
(retinal branch arteries/veins forming superior/inferior temporal and nasal arcades around
the foveal avascular zone). **Posterior ciliary arteries** supply the choroid, optic disc and
anterior segment; **vortex veins** drain the choroid through the sclera; **episcleral/
conjunctival plexus** gives the surface its vessels.

Retinal vessels are ~0.05–0.15 mm in life; the 3D model exaggerates calibre ~1.8× so they
are visible at globe scale. Flow is animated with deterministic particles (Effect-managed).

## 5. Orbit and extraocular muscles

Six muscles move the globe: medial/lateral/superior/inferior rectus and superior/inferior
oblique. Rectus muscles originate at the orbital apex (Zinn's ring ≈24 mm behind the limbus
in the model) and insert on the sclera 5.5–7.7 mm behind the limbus. Model four recti as
flat fibrous bands (striated pink material) plus a hint of obliques; they move/rotate with
gaze animation. A thin Tenon's capsule / orbital fat is suggested rather than modelled.

## 6. Visual pathway (schematic overlay)

Retina → optic nerve → **optic chiasm** (nasal fibres cross; temporal fibres stay
ipsilateral) → optic tract → **LGN** (thalamus) → optic radiations (Meyer's loop inferiorly =
superior field; parietal fibres = inferior field) → **primary visual cortex** (V1, occipital
pole, calcarine sulcus). Lesion localization:

- Retina / optic nerve: **monocular** scotoma, central/arcuate/altitudinal; respects horizontal
  raphe (retinal nerve fibre layer) but not vertical meridian.
- Chiasm: bitemporal hemianopia.
- Optic tract / LGN / optic radiation / cortex: **contralateral homonymous** hemianopia/quadrantanopia,
  respects the **vertical meridian**; macular sparing possible in occipital lesions.
- Migraine aura (cortical spreading depression): positive scintillating zigzag border that
  crosses V1 at ~2–6 mm/min (typically ~3), homonymous; because cortical magnification is high
  at the fovea (M ≈ 17.3/(E + 0.75) mm/deg) the field border starts slowly near fixation and
  accelerates and widens outward, typically over ~20–30 min (ICHD-3: 5–60 min), followed by a
  negative scotoma that recovers.
- Chiasm lesions are heteronymous (bitemporal), not homonymous.

## 7. Optics (reduced eye + exact ray trace)

Reduced eye (Emsley/Gullstrand-style clinical model):

- principal plane 1.6 mm behind corneal apex; vitreous index n = 1.336; axial length 24.0 mm
- corneal power 43.0 D + lens 16.64 D ≈ **59.6 D** total in the reduced-eye *model* (emmetrope
  focuses at the retina); the real crystalline lens contributes ~19–21 D in situ
- retinal-plane dioptric distance `= 1336 / (axialLength − 1.6)`; refractive error
  `≈ retinalPlane − (cornea + lens + accommodation)` (negative = myopic, positive = hyperopic)
- axial length change of 1 mm ≈ 2.5–3 D; blur circle `≈ |defocus| × pupil × (depth/1000)`;
  acuity drops steeply with blur (~1 D near 20/120 in the empirical fit).
- Hofstetter: max ≈ 25 − 0.4·age, mean ≈ 18.5 − 0.3·age, min ≈ 15 − 0.25·age (D).

**Exact ray tracer (packages/optics):** 2D meridional fan of parallel or point-source rays
refracted at four spherical surfaces with vector Snell's law:
1. corneal anterior: radius +7.8 mm, n 1.000 → 1.376
2. corneal posterior: radius +6.5 mm, n 1.376 → 1.336
3. lens anterior: radius +10.0 mm (steepens with accommodation), n 1.336 → 1.42
4. lens posterior: radius −6.0 mm, n 1.42 → 1.336
retina placed at `axialLength` (slider 21–27 mm); accommodation slider changes lens radii and
position. The ray-trace is rendered on a 2D canvas in the Optics mode; tests assert the
emmetrope converges near the retina and that axial lengthening moves focus anteriorly
(myopia).

## 8. What each structure means for the case (scene ↔ scenario links)

| Anatomy id | Case relevance |
|---|---|
| `retina`, `rpe`, `photoreceptors` | permanent "dead pixel" scotomas (microinfarct / immune / metabolic) |
| `retinal-arteries`, `retinal-veins` | vasospasm, vaso-occlusive events, Susac BRAO, VZV vasculopathy |
| `choroid`, `choriocapillaris` | choroidal vasospasm/ischaemia, outer retinal injury |
| `cornea`, `lens`, `aqueous`, `iris`, `pupil` | optics, light reflex, accommodation, blur |
| `ciliary-body`, `zonules` | accommodation apparatus |
| `vitreous` | floaters (not the patient's "dead pixels"), vitritis (infection), haze |
| `optic-disc`, `optic-nerve` | blind spot, optic neuritis, VZV, demyelination, pathway |
| `visual-pathway`, `v1` | migraine aura / cortical spreading depression, homonymous defects, TIA/stroke |
| `extraocular-muscles` | orientation, eye movements; not the source of visual loss |
| `sclera`, `episcleral-vessels` | structural shell, uveitis/scleritis comparator |

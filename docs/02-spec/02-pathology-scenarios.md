# Pathology scenarios specification

Every scenario is a data-driven record (Effect Schema validated) + a field program
(receiving normalized time / year) + 3D overlay descriptors. Evidence tier is shown in the
UI and colors the badge:

- `case` — directly described in the narrative (still illustrative geometry).
- `plausible` — fits several features but unproven in this patient.
- `speculative` — user/mechanistic hypothesis without data.
- `comparator` — teaching contrast, not necessarily present in the patient.

## Scenario matrix

### S1 — `baseline` "Patient — 10-year accumulation (2014–2026)"
- **Tier:** case.
- **Anatomy:** retina, RPE, photoreceptors, retinal capillaries/choroid.
- **Field program:** seeded permanent scotomas per eye. OD: 10 spots (3 before 2017,
  3 in 2018–2022, 2 in 2023–2024, 1 larger mid-2025 spot r≈3.4°, 1 2026 enlargement r≈2.8°)
  + right eye worse; OS: 6 smaller spots (2.2% central-30° loss). Total OD central-30°
  loss calibrated ≈ 6.5–7.5%. Spots mostly within 25°, several paracentral (2–8°) and a few
  near fixation causing central interference; avoid exact fixation point (foveola spared) and
  physiological blind spot.
- **Time:** year slider 2014 → 2026 (fractional); each spot appears at its year with a brief
  fade-in. Default 2026.
- **3D overlay:** dark/pale chorioretinal patches at retinal coordinates corresponding to
  field spots (inverse mapping), subtle shimmer when a spot first appears; labels in panel.
- **Caveat:** 7% subjective estimate; model computes own %; spots not measured.
- **Next tests:** Humphrey 10-2 + 30-2, Goldmann kinetic, microperimetry, OCT macula,
  OCT-A, FAF, mfERG, ffERG.

### S2 — `vasospasm` "Transient retinal/choroidal vasospasm"
- **Tier:** plausible (patient's own leading hypothesis; retinal migraine is a diagnosis of exclusion).
- **Anatomy:** retinal arteries (and branches), choroid, inner/outer retina.
- **Field program (per eye, default OD):** monocular patch scotoma (eccentric 6–10° from
  fixation, radius ~2.5–4°) with bright shimmering/scintillating rim (positive phenomenon),
  "camera flash" gaussian burst early; time 0–10 min: onset 0–0.8 min, peak 1–5 min,
  resolution 5–8 min, residual micro-dot after 8 min if `leavesPermanent` (on by default,
  small 0.7° scotoma). OS has milder/rarer option (episodes can alternate eyes).
- **3D overlay:** constriction band on a retinal artery branch (emissive cyan-white ring,
  animated narrowing), hypoperfused retinal patch (dusky/blue emissive), shimmer particles.
- **Caveat:** never captured during an attack; normal inter-attack exams expected.
- **Next tests:** attack-capture OCT/OCT-A/FA/field; diary; specialist-directed medication trial.

### S3 — `migraine-aura` "Migraine aura vs TIA/stroke (the waking half-field event)"
- **Tier:** plausible (the patient labelled the event an aura) + comparator toggle. Canonical fact: the
  patient woke with a homonymous half-field loss; duration and degree of recovery are unknown;
  hospital records are unavailable.
- **Anatomy:** visual cortex (V1), optic radiations; pathology overlay cortical spreading
  wave ring over V1.
- **Field program (homonymous both eyes, right or left hemifield):**
  - *Aura mode (0–~26 min):* scintillating zigzag crescent starting near fixation; the front
    crosses V1 at a constant ~3 mm/min, which through cortical magnification gives a field
    radius E(t) = (E0 + 0.75)·e^{t·v/17.3} − 0.75 — slow near fixation, accelerating and widening
    outward, leaving the field after ~18 min; behind the border a negative scotoma that recovers
    from fixation outward ~8 min after the front passes.
  - *TIA/stroke comparator:* sudden, maximal-at-onset dense homonymous hemianopia with sharp
    respect of the vertical meridian, **no shimmer**, no march; resolves in TIA (by definition),
    persists in stroke (the model shows the persistent stroke case); flag urgent evaluation.
- **3D overlay:** V1 cortex patch with expanding emissive wave ring + posterior cerebral
  artery territory; optic pathways dim.
- **Caveat:** aura is typically binocular/homonymous and positive; 10-year monocular dead
  pixels not explained; sudden half-vision loss requires stroke workup.
- **Next tests:** DWI MRI, vascular imaging, ECG/Holter/echo, formal fields, headache diary.

### S4 — `susac` "Susac syndrome / CD8+ T-cell endotheliopathy"
- **Tier:** plausible hypothesis (H3) — incomplete fit.
- **Anatomy:** retinal branch arterioles, optic nerve/retina endothelium, cochlear vessels
  (info), brain microvessels; overlay CD8+ T-cells adhering to vessel wall, immune complexes.
- **Field program:** monocular branch-retinal-artery-occlusion sectors (altitudinal/wedge
  scotomas respecting horizontal raphe, e.g. superotemporal wedge OD, inferonasal wedge OS,
  plus small cumulative microinfarct spots). Static chronic pattern.
- **3D overlay:** branch artery occlusion with pale ischaemic retinal sector + small white
  Gass-like plaques along arterioles + drifting CD8 T-cells (cyan/white spheres) near vessel
  endothelium; tinnitus/cortex hint in brain pathway.
- **Caveat:** male sex less typical; no documented BRAO/audiogram/MRI corpus callosum lesions;
  needs specialist evaluation.
- **Next tests:** wide-field FA/FAF, OCT RNFL/macula, audiogram, brain MRI contrast/FLAIR,
  CSF studies, neuro-ophthalmology.

### S5 — `vzv` "VZV ocular disease (meningitis 2025)"
- **Tier:** comparator / unlikely cause of 10-year disease; possible acute modifier.
- **Anatomy:** retina (necrotizing retinitis), retinal vasculature, optic nerve, anterior
  uvea, vitreous.
- **Field program:** patchy peripheral + central dense sector loss with vitreous haze
  (cloudy veil) and floaters; acute onset; severe if untreated; both eyes possible but
  often unilateral initially.
- **3D overlay:** viral particles (violet enveloped icosahedra) in vitreous/retina, retinal
  whitening patches, vasculitis cuffing on vessels, vitreous haze sprites.
- **Caveat:** eye disorder predates meningitis by years; CSF VZV ≠ retinal VZV; routine exams
  reportedly normal. ARN/PORN usually visible and progressive.
- **Next tests:** dilated exam, wide-field FA/FAF, aqueous/vitreous VZV PCR/antibody, OCT.

### S6 — `immune` "Post-infectious immune / viral-protein photoreceptor injury"
- **Tier:** speculative (user idea).
- **Anatomy:** photoreceptors (rods/cones), RPE, retinal microglia/immune cells, persistent
  viral antigen deposits.
- **Field program:** bilateral multifocal mottled micro-scotomas enlarging over time, ring
  scotoma / paracentral cluster, photopsia shimmer; semiannual timeline 2014–2026.
- **3D overlay:** amber/white antibody particles + CD8/microglia near outer retina; gradual
  disappearance of photoreceptor dots (pale patches) with shimmer.
- **Caveat:** no antibody/ERG/FAF data; temporal onset pre-COVID/VZV; mechanism hypothetical.
- **Next tests:** anti-retinal antibodies, mfERG, ffERG, FAF, high-res OCT, genetic panel.

### S7 — `mitochondrial` "Metabolic / mitochondrial energy failure"
- **Tier:** speculative (user idea).
- **Anatomy:** photoreceptors (outer retina), RPE, retinal ganglion cells; extraocular
  muscles maybe fatigable.
- **Field program:** bilateral perifoveal ring scotoma around a spared fovea (MIDD /
  m.3243A>G pattern dystrophy) plus small paracentral spots, with illustrative fatigue
  fluctuation; time slider 0–24 h. A cecocentral scotoma would be the LHON optic-nerve pattern
  and is deliberately not used.
- **3D overlay:** dim ATP/energy pulses in outer retina, swollen/dim photoreceptor patches,
  vessels with reduced flow particles.
- **Caveat:** no documented hypoglycaemia/lactate/mitochondrial data; simplified teaching model.
- **Next tests:** audiogram, FAF/OCT for perifoveal atrophy, m.3243A>G on urine/buccal cells,
  lactate/pyruvate, MR spectroscopy; MELAS (stroke-like occipital episodes) must not be dismissed.

### S8 — `infectious` "Bacterial / viral retinitis comparator (endophthalmitis, CMV, toxoplasmosis)"
- **Tier:** comparator (user asked how virus/bacteria affect sight).
- **Anatomy:** vitreous, retina, choroid, anterior chamber.
- **Field program:** dense diffuse haze + central vision loss + floaters; bacterial
  endophthalmitis acute total haze; toxoplasma focal white retinochoroiditis patchy scotoma;
  CMV granular patches/hemorrhages with field loss. Toggle subtype via scenario variant?
  Keep two overlays: bacterial rods + neutrophils; viral particles; haze.
- **3D overlay:** rod-shaped bacteria and white neutrophils in vitreous, fluffy exudate;
  retinal necrotic patches; haze.
- **Caveat:** teaching comparator only; not in case.
- **Next tests:** urgent ophthalmology, vitreous/aqueous tap PCR/culture if real.

### S9 — `tia` merged into S3 as mode; also `susac` etc.

### S10 — `healthy` "Healthy eye reference"
- **Tier:** reference.
- **Field:** blind spot only; normal extents; no scotomas; normal 3D.

## Overlay descriptor model

```
type OverlaySpec =
  | { kind: "retinal-pat", side: "OD"|"OS", fieldPos: [xDeg,yDeg], radiusDeg, color, appearAt? }
  | { kind: "vessel-spasm", vessel: "superior-temporal"|..., phaseAt(t) }
  | { kind: "particles", particle: "virus"|"immune"|"bacteria"|"energy", region: "vitreous"|"retina"|"vessel"|"cortex", color, count }
  | { kind: "cortical-wave", side: "left"|"right", tNorm }
  | { kind: "haze", density(t) }
  | { kind: "vessel-occlusion", vessel, sectorAngle }
```

All overlays are derived from the same scenario model as the field defects (single source of
truth: `@oculum/pathology` program computes both for a given `(scenario, eye, t)`).

## Time models in UI

| Scenario | Time control | Range | Default |
|---|---|---|---|
| baseline | Year | 2014–2026 | 2026 |
| vasospasm | Episode | 0–10 min (play) | 3 min |
| migraine-aura | Episode | 0–40 min (play) + mode toggle Aura / TIA | 18 min (aura) |
| susac | static | — | — |
| vzv | Episode | 0–7 days? keep 0–1 (acute) | — |
| immune | Year | 2014–2026 | 2026 |
| mitochondrial | Day | 0–24 h | 8 h |
| infectious | static | — | — |
| healthy | static | — | — |

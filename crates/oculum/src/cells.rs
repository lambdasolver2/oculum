//! Cellular retina: data (cell types, photoreceptor killers) and uniform packing for cells/model.wgsl.
//! Educational, illustrative model — dimensions and oxygen values are typical literature values.

pub(crate) mod view;

use rune::{ElementShader, ShaderSpec, ShaderUniforms};

use crate::eye::CamCfg;
use crate::state::AppState;

pub const CELLS_WGSL: &str = include_str!("cells/model.wgsl");

/// Shared by the status query, drawing and optional Rune prewarming.
pub(crate) fn shader_spec() -> ShaderSpec {
    thread_local! {
        static SPEC: ShaderSpec = ShaderSpec::new(CELLS_WGSL);
    }
    SPEC.with(Clone::clone)
}

/// Continuous travel in micrometres. Integrating speed prevents red cells
/// from reversing or teleporting when perfusion or severity changes.
#[derive(Default)]
pub struct Circulation {
    pub time: f64,
    pub travel: [f64; 3],
    healthy_seconds: f64,
}
impl Circulation {
    pub fn advance(&mut self, dt: f64, stress: usize, s: f32) {
        let remaining = |start: f32, end: f32| {
            let x = f64::from(((s - start) / (end - start)).clamp(0., 1.));
            1. - x * x * (3. - 2. * x)
        };
        let choroid = if stress == 1 { remaining(0., 0.26) } else { 1. };
        let inner = match stress {
            2 => remaining(0., 0.2),
            8 => 0.4 + 0.6 * remaining(0.3, 0.82),
            _ => 1.,
        };
        let deep = match stress {
            10 => remaining(0., 0.25),
            8 => remaining(0.35, 0.8),
            _ => inner,
        };
        // Integrate a small cardiac pulse exactly; changing frame rate must not
        // change the mean transit speed or move cells in an occluded vessel.
        let omega = std::f64::consts::TAU * 1.15;
        let pulse = ((omega * self.time).cos() - (omega * (self.time + dt)).cos()) / omega;
        self.time += dt;
        if stress == 0 {
            self.healthy_seconds = (self.healthy_seconds + dt).rem_euclid(24.);
        } else {
            self.healthy_seconds = 0.;
        }
        self.travel[0] += 23. * choroid * (dt + 0.15 * pulse);
        self.travel[1] += 11. * inner * (dt + 0.10 * pulse);
        self.travel[2] += 9. * deep * (dt + 0.06 * pulse);
    }
}

/// A cell type / layer shown in the cellular view (`kind` matches the shader ids).
pub struct CellType {
    pub kind: i32,
    pub name: &'static str,
    pub layer: &'static str,
    /// Local anchor: lateral `a` (µm), depth `d` from Bruch's membrane (µm), z (µm).
    pub anchor: [f32; 3],
    pub color: u32,
    pub role: &'static str,
    pub supply: &'static str,
    pub vulnerability: &'static str,
}

pub const CELL_TYPES: &[CellType] = &[
    CellType {
        kind: 15,
        name: "Ganglion cell",
        layer: "GCL",
        anchor: [0.0, 205.0, 0.4],
        color: 0xcc619e,
        role: "Output neuron: integrates bipolar/amacrine input and fires action potentials down its axon (optic nerve) to the LGN. ~1.2 million per eye; midget cells carry fine detail and colour, parasol cells motion.",
        supply: "Inner retina: superficial capillary plexus from the central retinal artery (~15-25 mmHg).",
        vulnerability: "Large energy demand for spiking and long unmyelinated intraocular axons rich in mitochondria → killed by retinal artery occlusion, glaucoma (axon injury at the lamina cribrosa), mitochondrial optic neuropathy (LHON, ethambutol, B12/folate deficiency).",
    },
    CellType {
        kind: 16,
        name: "Nerve fibre layer",
        layer: "NFL",
        anchor: [40.0, 226.0, 0.4],
        color: 0xebd69e,
        role: "Unmyelinated ganglion-cell axons running to the optic disc; transparent so light can pass to the photoreceptors.",
        supply: "Radial peripapillary and superficial capillaries.",
        vulnerability: "Thins in glaucoma and after any RGC loss; cotton-wool spots = blocked axoplasmic flow from focal ischaemia.",
    },
    CellType {
        kind: 14,
        name: "Amacrine cell",
        layer: "INL (inner)",
        anchor: [10.0, 161.0, -4.0],
        color: 0xd98cbf,
        role: "Inhibitory interneurons (GABA/glycine, dopamine) shaping timing, motion and rod-cone switching in the inner plexiform layer.",
        supply: "Intermediate + deep capillary plexuses.",
        vulnerability: "Inner-retinal ischaemia (artery occlusion, diabetes).",
    },
    CellType {
        kind: 13,
        name: "Bipolar cell",
        layer: "INL",
        anchor: [7.5, 143.0, 0.4],
        color: 0x33adb3,
        role: "Second-order neuron: graded signals from photoreceptor terminals to ganglion cells. ON (mGluR6) and OFF types split the image into brighter / darker channels.",
        supply: "Deep and intermediate capillary plexuses — the watershed hit in paracentral acute middle maculopathy (PAMM).",
        vulnerability: "Retinal artery occlusion, PAMM, diabetic capillary dropout; ON-bipolar autoantibodies in melanoma-associated retinopathy.",
    },
    CellType {
        kind: 12,
        name: "Horizontal cell",
        layer: "OPL / INL",
        anchor: [3.0, 126.0, -4.5],
        color: 0x59b36b,
        role: "Lateral feedback to photoreceptor terminals → centre-surround antagonism (edge contrast, colour opponency).",
        supply: "Deep capillary plexus.",
        vulnerability: "Inner/middle retinal ischaemia.",
    },
    CellType {
        kind: 17,
        name: "Retinal capillary",
        layer: "3 plexuses",
        anchor: [-45.0, 120.6, 0.4],
        color: 0xe06b66,
        role: "Superficial (GCL), intermediate (INL/IPL) and deep (OPL/INL) plexuses feed the inner two-thirds of the retina. Blood-retina barrier: tight-junction endothelium + pericytes.",
        supply: "Central retinal artery (end-artery system, no collaterals).",
        vulnerability: "Emboli / thrombosis (artery occlusion), diabetes (pericyte loss → microaneurysms, leakage, capillary dropout), hypertension, vasospasm.",
    },
    CellType {
        kind: 18,
        name: "Müller glia",
        layer: "full thickness",
        anchor: [15.0, 182.0, -6.5],
        color: 0xccdbe6,
        role: "Radial glia spanning ELM → ILM: recycle glutamate and K+, buffer water, store glycogen, guide light like optical fibres.",
        supply: "Mixed; very hypoxia-tolerant (glycolytic).",
        vulnerability: "Become reactive (gliosis) in almost every disease; Müller dysfunction drives macular oedema and cysts.",
    },
    CellType {
        kind: 11,
        name: "Photoreceptor synapse",
        layer: "OPL",
        anchor: [10.0, 112.6, 0.4],
        color: 0xa89edb,
        role: "Rod spherules and cone pedicles release glutamate continuously in the dark; light hyperpolarises the cell and reduces release (ribbon synapses).",
        supply: "Deep capillary plexus.",
        vulnerability: "Middle-retinal (deep plexus) ischaemia.",
    },
    CellType {
        kind: 10,
        name: "Photoreceptor nuclei",
        layer: "ONL",
        anchor: [-15.0, 66.0, 0.4],
        color: 0x5242a0,
        role: "Cell bodies of ~92 million rods and ~4.6 million cones (Curcio) packed 8–10 nuclei deep; the ONL thickness on OCT is a direct readout of how many photoreceptors are left.",
        supply: "Diffusion from the choroid (no retinal capillaries in the outer retina).",
        vulnerability: "Thinning ONL = photoreceptor death (RP, detachment, AMD, AZOOR).",
    },
    CellType {
        kind: 9,
        name: "Cone inner segment · mitochondria",
        layer: "IS (ellipsoid zone)",
        anchor: [15.0, 48.0, 0.4],
        color: 0xfad166,
        role: "Densely packed mitochondria generate ATP to run the Na+/K+ pumps that maintain the dark current — photoreceptors have among the highest O2 consumption per gram of any tissue.",
        supply: "Choriocapillaris via diffusion through RPE and outer segments (pO2 falls to near 0-5 mmHg here in the dark).",
        vulnerability: "Sits at the oxygen minimum → first to fail in choroidal ischaemia; mitochondrial disease; the 'ellipsoid zone' line on OCT disappears when they are sick.",
    },
    CellType {
        kind: 8,
        name: "Rod inner segment · mitochondria",
        layer: "IS (ellipsoid zone)",
        anchor: [5.0, 48.0, 0.4],
        color: 0x948ce0,
        role: "Mitochondria + protein synthesis for the outer segment (~10% of discs renewed daily).",
        supply: "Choroid by diffusion.",
        vulnerability: "Hypoxia, mitochondrial dysfunction; oxidative stress.",
    },
    CellType {
        kind: 7,
        name: "Cone outer segment",
        layer: "OS",
        anchor: [0.0, 33.0, 0.4],
        color: 0xf2b838,
        role: "Folded membrane with S, M or L opsin — daylight, colour, high acuity (fovea is cones only).",
        supply: "Choroid; tips engulfed by RPE microvilli.",
        vulnerability: "Secondary death in RP (rods gone → oxidative stress, loss of rod-derived survival factor), AMD, detachment.",
    },
    CellType {
        kind: 6,
        name: "Rod outer segment",
        layer: "OS",
        anchor: [5.0, 26.0, 0.4],
        color: 0x736bcc,
        role: "~1000 stacked discs full of rhodopsin: single-photon sensitivity for night vision. Discs are rich in DHA (polyunsaturated) → highly oxidisable.",
        supply: "Choroid; tips phagocytosed daily by the RPE.",
        vulnerability: "Rhodopsin / phototransduction mutations (RP), light damage, detachment (shortening within hours).",
    },
    CellType {
        kind: 5,
        name: "Retinal pigment epithelium",
        layer: "RPE",
        anchor: [-52.0, 5.0, 0.4],
        color: 0x573320,
        role: "Recycles visual pigment (visual cycle, RPE65), phagocytoses shed discs, pumps fluid out of the subretinal space, absorbs stray light (melanin), forms the outer blood-retina barrier.",
        supply: "Choriocapillaris (directly beneath).",
        vulnerability: "Lipofuscin/A2E accumulation, oxidative damage, drusen (AMD), RPE65 mutations, hydroxychloroquine toxicity.",
    },
    CellType {
        kind: 4,
        name: "Bruch's membrane",
        layer: "BM",
        anchor: [-40.0, -3.5, 0.4],
        color: 0xebd19e,
        role: "5-layer basement-membrane complex between RPE and choriocapillaris; the diffusion barrier for O2, nutrients and waste.",
        supply: "—",
        vulnerability: "Thickens and accumulates lipid with age → drusen, reduced diffusion, and breaks that admit choroidal neovessels (wet AMD).",
    },
    CellType {
        kind: 2,
        name: "Choriocapillaris",
        layer: "choroid",
        anchor: [12.0, -5.2, 0.4],
        color: 0xdb7570,
        role: "Very wide fenestrated capillaries with the highest blood flow per gram in the body; supplies the RPE and photoreceptors (outer third of the retina).",
        supply: "Short posterior ciliary arteries (ophthalmic artery).",
        vulnerability: "Giant-cell arteritis, posterior ciliary artery occlusion, shock, choroidal vasospasm, age-related loss under drusen.",
    },
    CellType {
        kind: 3,
        name: "Red blood cell",
        layer: "lumen",
        anchor: [-36.0, -47.0, -1.0],
        color: 0xcc1412,
        role: "Haemoglobin delivers O2; the choroid's very high flow keeps venous blood almost arterial (~90% saturated) — oxygen supply exceeds extraction.",
        supply: "—",
        vulnerability: "Anaemia, carbon monoxide, hyperviscosity, sickle cell (vaso-occlusion).",
    },
    CellType {
        kind: 1,
        name: "Choroid (large vessels + melanocytes)",
        layer: "choroid",
        anchor: [48.0, -33.0, 0.4],
        color: 0x9e4d42,
        role: "Haller's (large) and Sattler's (medium) vessel layers + melanocytes; also cools the retina and absorbs stray light.",
        supply: "Short and long posterior ciliary arteries; drains via vortex veins.",
        vulnerability: "Inflammation (choroiditis), central serous chorioretinopathy (hyperpermeable choroid), ischaemia.",
    },
];

/// What can kill retinal cells — each driven from first principles in the cellular view.
pub struct CellStress {
    pub name: &'static str,
    pub short: &'static str,
    pub kills: &'static str,
    pub mechanism: &'static str,
    pub timescale: &'static str,
    pub clue: &'static str,
    /// Guided tour: (show 2D illustration, O2 map on) + narration for onset / early / established / end.
    pub guide_2d: bool,
    pub guide_o2: bool,
    pub stages: [&'static str; 4],
}

pub const CELL_STRESSES: &[CellStress] = &[
    CellStress {
        name: "Healthy (dark-adapted)",
        short: "Healthy",
        kills: "Follow oxygen from blood to neurons",
        mechanism: "Light crosses the inner retina to reach rods and cones. Signals return through bipolar cells to ganglion cells. The choriocapillaris supplies the photoreceptors by diffusion across Bruch's membrane and the pigment epithelium (RPE). In darkness, ion pumps work continuously, so oxygen falls to a minimum at the mitochondria. The inner retina has its own capillaries.",
        timescale: "Steady state; outer segments renew ~10% per day.",
        clue: "Compare the warm choroid with the cooler photoreceptor layer on the oxygen map. Switch to 2D to trace the path of light from left to right.",
        guide_2d: false,
        guide_o2: true,
        stages: [
            "The choroid supplies oxygen to rods and cones. Blood flow is shown in slow motion.",
            "In darkness, mitochondria use oxygen to power ion pumps. Oxygen is lowest here.",
            "The retinal artery supplies the inner retina through three capillary networks.",
            "Ganglion cells send signals to the brain. Their axons form the optic nerve.",
        ],
    },
    CellStress {
        name: "Choroidal ischaemia",
        short: "Choroid ischaemia",
        kills: "Photoreceptors + RPE (outer retina)",
        mechanism: "If choroidal flow stops (giant-cell arteritis, posterior ciliary artery occlusion, shock, severe vasospasm) the outer retina loses its only O2 source. The ellipsoid mitochondria cannot make ATP → Na+/K+ pumps fail → cells depolarise and swell (can fire = photopsia), outer segments shorten, then apoptosis. The inner retina, fed by retinal capillaries, survives.",
        timescale: "Dysfunction in seconds-minutes; irreversible photoreceptor loss after ~hours.",
        clue: "Fundus may look normal early; OCT later shows loss of the ellipsoid zone; ICG shows choroidal non-perfusion.",
        guide_2d: false,
        guide_o2: true,
        stages: [
            "Choroidal flow falls: red cells slow and stop in the choriocapillaris.",
            "Without oxygen, mitochondria make less ATP and ion pumps fail.",
            "Outer segments shorten; photoreceptors start apoptosis. Inner retina is spared.",
            "The pigment layer and photoreceptors are damaged. Inner capillaries still flow.",
        ],
    },
    CellStress {
        name: "Retinal artery occlusion",
        short: "Artery occlusion",
        kills: "Ganglion, amacrine, bipolar cells (inner retina)",
        mechanism: "The central retinal artery is an end artery. An embolus or thrombus stops the three capillary plexuses: inner retinal neurons (high-energy spiking ganglion cells first) lose ATP, swell with intracellular oedema — the retina turns opaque white — and die. Photoreceptors still get choroidal O2, which is why the fovea (no inner retina) shows a cherry-red spot.",
        timescale: "Ganglion cells irreversibly damaged after ~90-240 min of complete ischaemia (animal data).",
        clue: "Sudden painless monocular loss; whitened retina, cherry-red spot, boxcar segmentation. Stroke-equivalent: urgent stroke work-up.",
        guide_2d: true,
        guide_o2: true,
        stages: [
            "An embolus blocks the central retinal artery: capillary flow stops.",
            "Inner-retinal O₂ falls; ganglion and bipolar cells swell (opaque white retina).",
            "Ganglion cells die first (highest energy use), then bipolar / amacrine cells.",
            "The nerve fibre layer thins. The choroid still supplies photoreceptors.",
        ],
    },
    CellStress {
        name: "Light & oxidative damage",
        short: "Oxidative / light",
        kills: "Outer segments, RPE",
        mechanism: "Outer segments combine very high O2, intense light and membranes rich in DHA (6 double bonds) — the perfect recipe for lipid peroxidation. Photosensitisers (all-trans-retinal, lipofuscin / A2E in the RPE) make singlet oxygen and free radicals; mitochondria leak superoxide. When antioxidant capacity (glutathione, SOD, lutein/zeaxanthin) is exceeded, discs and RPE are damaged and lipofuscin accumulates.",
        timescale: "Acute (solar/laser retinopathy: hours) or chronic (decades, ageing / AMD).",
        clue: "Solar retinopathy: small foveal outer-retinal hole on OCT. Chronic: autofluorescence changes, drusen.",
        guide_2d: false,
        guide_o2: true,
        stages: [
            "Intense light generates reactive oxygen species in the discs (green sparks).",
            "Lipid peroxidation damages outer-segment discs; lipofuscin (A2E) builds up in the RPE.",
            "Antioxidant defences overwhelmed: discs disorganise, outer segments shorten.",
            "Photoreceptor and RPE loss in the most exposed area (e.g. solar maculopathy).",
        ],
    },
    CellStress {
        name: "Mitochondrial failure",
        short: "Mitochondria",
        kills: "Ganglion cells (papillomacular bundle first)",
        mechanism: "Ganglion-cell axons are unmyelinated inside the eye, so conduction is expensive and mitochondria cluster in the nerve fibre layer. Complex I mutations (LHON), ethambutol, linezolid, methanol, B12/folate deficiency reduce ATP and raise ROS → the smallest, most active fibres (papillomacular bundle, central vision) die first.",
        timescale: "Subacute: weeks to months (LHON second eye within weeks-months).",
        clue: "Painless central / centrocaecal scotoma, colour loss, early disc hyperaemia then temporal pallor.",
        guide_2d: false,
        guide_o2: false,
        stages: [
            "Complex I fails (LHON / toxins): less ATP, more superoxide in ganglion-cell axons.",
            "The smallest, busiest fibres (papillomacular bundle) fail first — central vision dims.",
            "Ganglion cells undergo apoptosis; nerve fibre layer thins.",
            "Ganglion cells and axons lost: central scotoma, optic disc pallor.",
        ],
    },
    CellStress {
        name: "Retinal detachment",
        short: "Detachment",
        kills: "Photoreceptors",
        mechanism: "Subretinal fluid separates photoreceptors from the RPE and choriocapillaris. Diffusion distance grows, so the ellipsoid zone becomes anoxic; the RPE can no longer recycle pigment or phagocytose discs. Outer segments degenerate within hours and photoreceptors undergo apoptosis (peak ~1-3 days); the fovea's prognosis depends on how long it is detached.",
        timescale: "Hours-days: macula-off > ~3 days predicts worse acuity.",
        clue: "Flashes + floaters (traction) then a curtain; urgent surgery — 'macula-on' is an emergency.",
        guide_2d: true,
        guide_o2: false,
        stages: [
            "Subretinal fluid lifts the neural retina off the RPE.",
            "Diffusion distance grows: inner segments become anoxic; the RPE can't recycle pigment.",
            "Outer segments degenerate within hours; apoptosis peaks at ~1-3 days.",
            "Photoreceptor loss — why 'macula-on' detachment is an emergency.",
        ],
    },
    CellStress {
        name: "Retinitis pigmentosa",
        short: "RP (genetic)",
        kills: "Rods first, then cones",
        mechanism: "A mutation in a rod gene (e.g. rhodopsin, PDE6, RPGR) kills rods by misfolded protein stress or toxic cGMP/Ca2+. With rods gone, O2 consumption falls and outer-retinal pO2 rises → oxidative damage to cones; cones also lose the rod-derived survival factor (RdCVF). RPE pigment migrates around vessels (bone spicules).",
        timescale: "Years-decades: night blindness → tunnel vision → central loss.",
        clue: "Night blindness, ring scotoma, bone-spicule pigment, attenuated arterioles, waxy disc, reduced ERG.",
        guide_2d: true,
        guide_o2: false,
        stages: [
            "A rod gene mutation stresses rods (misfolded protein / toxic cGMP).",
            "Rods die across the periphery — night blindness, ring scotoma.",
            "With fewer rods using oxygen, oxidative stress rises and cone segments shrink.",
            "Cones die too; RPE pigment migrates into the retina (bone spicules).",
        ],
    },
    CellStress {
        name: "Age-related macular degeneration",
        short: "AMD / drusen",
        kills: "RPE, then photoreceptors above it",
        mechanism: "Lipid and complement-rich debris (drusen) accumulates between the RPE and a thickened Bruch's membrane, lengthening the diffusion path and starving the RPE. RPE cells die (geographic atrophy) and the photoreceptors that depend on them follow. Hypoxic RPE releases VEGF → choroidal neovessels can break through Bruch's (wet AMD), leaking fluid and blood.",
        timescale: "Dry: years; wet: weeks (treatable with anti-VEGF).",
        clue: "Metamorphopsia on the Amsler grid, drusen, sudden distortion = possible wet conversion (urgent).",
        guide_2d: true,
        guide_o2: false,
        stages: [
            "Lipid / complement debris (drusen) forms under the RPE on a thickened Bruch's membrane.",
            "Diffusion is impaired; RPE over drusen becomes stressed and accumulates lipofuscin.",
            "Pigment cells can die over drusen. Photoreceptors then lose their support.",
            "In wet AMD, new vessels can cross Bruch’s membrane and leak under the retina.",
        ],
    },
    CellStress {
        name: "Diabetic retinopathy",
        short: "Diabetes",
        kills: "Capillaries → inner retinal neurons",
        mechanism: "Chronic hyperglycaemia (polyol, AGE, PKC pathways, mitochondrial superoxide) kills pericytes and endothelium. Capillaries bulge into microaneurysms, leak (oedema, hard exudates) and close (non-perfusion) → inner-retinal hypoxia → VEGF → new vessels. Neurons (ganglion, amacrine) also degenerate early.",
        timescale: "Years; proliferative change and macular oedema threaten sight.",
        clue: "Microaneurysms, dot-blot haemorrhages, cotton-wool spots, exudates; screen yearly.",
        guide_2d: false,
        guide_o2: true,
        stages: [
            "Chronic hyperglycaemia injures pericytes and endothelium.",
            "A weak spot in the capillary bulges outward. This microaneurysm may leak.",
            "Deep capillary flow slows. Oxygen falls in the surrounding retina.",
            "Ganglion cells can die. Poor oxygen supply can also trigger new vessel growth.",
        ],
    },
    CellStress {
        name: "Glaucoma",
        short: "Glaucoma",
        kills: "Ganglion cells (axons at the lamina cribrosa)",
        mechanism: "Pressure-related strain and poor perfusion at the lamina cribrosa block axoplasmic transport of neurotrophins (BDNF) and stress axonal mitochondria → retrograde ganglion-cell apoptosis. Loss follows nerve-fibre bundles, so field defects are arcuate and respect the horizontal raphe.",
        timescale: "Years (acute angle closure: hours-days).",
        clue: "Asymptomatic until late; cupping, RNFL thinning on OCT, arcuate/nasal-step defects.",
        guide_2d: true,
        guide_o2: false,
        stages: [
            "Strain at the lamina cribrosa blocks axonal transport (neurotrophins, mitochondria).",
            "Axons in the nerve fibre layer begin to drop out (arcuate pattern).",
            "Ganglion cells undergo retrograde apoptosis.",
            "Thinned nerve fibre layer, cupped disc, arcuate field loss.",
        ],
    },
    CellStress {
        name: "Paracentral acute middle maculopathy (PAMM)",
        short: "PAMM",
        kills: "Bipolar & horizontal cells (middle retina, INL)",
        mechanism: "The deep capillary plexus at the INL/OPL border is a watershed at the end of the retinal circulation. When perfusion pressure falls (branch or central artery hypoperfusion, vasospasm, sickle cell, hypercoagulability) it fails first: the inner nuclear layer becomes ischaemic while ganglion cells (superficial plexus) and photoreceptors (choroid) survive. The INL then thins permanently — a lifelong footprint on OCT.",
        timescale: "Minutes–hours of ischaemia; INL thinning visible on OCT within weeks and permanent.",
        clue: "Small paracentral negative scotoma; hyper-reflective INL band on OCT acutely, later INL thinning; en-face OCT shows fern-like or globular lesions; look for an embolic / vascular cause.",
        guide_2d: true,
        guide_o2: true,
        stages: [
            "Flow slows in the deep capillaries. Oxygen falls in the middle retina.",
            "Bipolar and horizontal cells swell — hyper-reflective INL band on OCT.",
            "Middle-retinal neurons die. Separate supplies protect ganglion cells and photoreceptors.",
            "Permanent INL thinning — a fixed paracentral 'dead pixel'.",
        ],
    },
    CellStress {
        name: "Outer retinitis (AZOOR / MEWDS spectrum)",
        short: "AZOOR / MEWDS",
        kills: "Photoreceptor outer segments → photoreceptors (zonal)",
        mechanism: "An (often post-viral or autoimmune) inflammatory process targets the photoreceptor–RPE interface: outer segments and the ellipsoid zone are disrupted in a zone that typically starts at or spreads from the optic disc, producing photopsia (stressed photoreceptors fire) and an enlarging blind spot or scotoma. MEWDS usually recovers within weeks; AZOOR can progress to permanent zonal photoreceptor and later RPE loss with a demarcation line.",
        timescale: "Days–weeks (MEWDS: recovery in ~6–10 weeks; AZOOR: months, may progress or recur).",
        clue: "Photopsia + enlarging blind spot in a near-normal fundus; ellipsoid-zone loss on OCT, hyperautofluorescent zone on FAF, abnormal mfERG; young myopic women over-represented.",
        guide_2d: true,
        guide_o2: false,
        stages: [
            "Inflammation disrupts contact between photoreceptors and the pigment layer.",
            "Outer segments / ellipsoid zone break up in the zone (photopsia, enlarging blind spot).",
            "In AZOOR the zone can expand and cells die. MEWDS usually resolves.",
            "Zonal photoreceptor loss with a demarcation line; RPE atrophy may follow.",
        ],
    },
    CellStress {
        name: "Autoimmune retinopathy (CAR)",
        short: "Autoimmune (CAR)",
        kills: "Photoreceptors (diffuse)",
        mechanism: "Antibodies against retinal proteins (e.g. recoverin, α-enolase) — often paraneoplastic (small-cell lung cancer, others) — enter photoreceptors, disturb calcium signalling and trigger apoptosis. Cones are hit early (photosensitivity, colour loss, central scotomas) and rods (night blindness, ring scotomas). Melanoma-associated retinopathy instead targets ON-bipolar cells (TRPM1).",
        timescale: "Weeks–months, subacute and bilateral.",
        clue: "Bilateral rapidly progressive loss with photopsia and a near-normal fundus; markedly reduced ERG; search for a hidden cancer.",
        guide_2d: true,
        guide_o2: false,
        stages: [
            "Anti-retinal antibodies reach photoreceptors (often before the cancer is known).",
            "Outer segments shorten; photosensitivity, flickering photopsia, colour loss.",
            "Diffuse photoreceptor apoptosis — ERG amplitudes fall.",
            "Widespread loss of rods and cones leaves gaps in the outer segment layer.",
        ],
    },
];

pub fn stress(i: usize) -> &'static CellStress {
    &CELL_STRESSES[i.min(CELL_STRESSES.len() - 1)]
}

pub fn cell_type(kind: i32) -> Option<&'static CellType> {
    CELL_TYPES.iter().find(|c| c.kind == kind)
}

/// World point of a cell-type anchor (world x = 85 - d, y = a).
pub fn anchor_world(c: &CellType, state: &AppState) -> [f32; 3] {
    let [a, mut d, z] = c.anchor;
    let s = state.cell_sev;
    let stress = state.cell_stress;
    if stress == 5 && d > 12. {
        d += 28. * s;
    }
    if stress == 7 && (5..=11).contains(&c.kind) {
        d += drusen_lift(a, s);
    }
    if c.kind == 16 {
        d += 1.2 * (a * 0.08).sin();
    }
    if matches!(c.kind, 6 | 7) {
        // Track the midpoint as the discs retract toward the connecting cilium.
        let cone = c.kind == 7;
        let ramp = |lo: f32, hi: f32| {
            let t = ((s - lo) / (hi - lo)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let loss = match stress {
            1 => 0.6 * ramp(0.15, 0.8),
            3 => 0.45 * ramp(0.3, 1.),
            5 => 0.75 * s,
            6 if cone => 0.9 * ramp(0.45, 0.9),
            6 => s,
            11 => 0.85 * ramp(0.1, 0.6),
            12 => 0.6 * ramp(0.2, 0.9),
            _ => 0.,
        };
        d += (40. - c.anchor[1]) * loss;
    }
    if c.kind == 3 {
        let a = (state.circulation.travel[0] as f32).rem_euclid(13.) - 45.5;
        return [
            132. - 1.25 * (a * 0.055).sin() - 0.41 * (a * 0.11).sin(),
            a,
            -0.7 - 0.34 * (a * 0.19).sin(),
        ];
    }
    [85.0 - d, a, z]
}

fn drusen_lift(a: f32, s: f32) -> f32 {
    let mound = |x: f32| (-x * x).exp();
    11. * s * (mound((a + 28.) / 13.) + 0.8 * mound((a - 22.) / 11.))
}

fn stage_index(state: &AppState) -> usize {
    if state.cell_stress == 0 {
        (state.circulation.healthy_seconds / 6.) as usize
    } else {
        ((state.cell_sev * 4.) as usize).min(3)
    }
}

/// One anatomical target for each of the four teaching stages per mechanism.
/// A lost cell's marker denotes its former layer, not a surviving cell.
pub fn focus(state: &AppState) -> (&'static str, [f32; 3]) {
    const TARGETS: [[i32; 4]; 13] = [
        [2, 8, 17, 15],
        [2, 8, 6, 5],
        [17, 15, 13, 16],
        [6, 5, 7, 5],
        [16, 16, 15, 16],
        [5, 8, 6, 10],
        [6, 6, 7, 5],
        [4, 5, 5, 2],
        [17, 17, 17, 15],
        [16, 16, 15, 16],
        [17, 13, 12, 13],
        [5, 8, 6, 10],
        [10, 7, 10, 6],
    ];
    let stage = stage_index(state);
    let kind = TARGETS[state.cell_stress][stage];
    let c = cell_type(kind).unwrap();
    let mut at = anchor_world(c, state);
    let label = match (state.cell_stress, stage) {
        (5, 0) => {
            at = [73. - 14. * state.cell_sev, 0., 0.];
            "Subretinal space"
        }
        (6, 3) => {
            at = [-65., 14., -3.];
            "Migrated pigment"
        }
        (7, 0) => {
            at = [87.5 - 5.5 * state.cell_sev, -28., 0.];
            "Drusen under the RPE"
        }
        (7, 1) | (7, 2) => {
            at = [80.7 - drusen_lift(-26., state.cell_sev), -26., 0.4];
            "RPE over drusen"
        }
        (7, 3) => {
            at = [82.5, -26., 0.];
            "New choroidal vessel"
        }
        (8, 1) => {
            at = [-33., 35., -1.5];
            "Microaneurysm"
        }
        (10, 0) | (8, 0) | (8, 2) => {
            at = [-33., -5., 0.];
            "Deep capillary plexus"
        }
        (2, 0) => {
            at = [-128., 5., 0.];
            "Superficial plexus"
        }
        (11, 0) => {
            at = [74., 5., 0.];
            "Rod–RPE interface"
        }
        (12, 3) => "Outer segment layer",
        (_, _) => match kind {
            2 => "Choriocapillaris",
            5 => "Pigment epithelium",
            6 => "Rod outer segments",
            7 => "Cone outer segments",
            8 => "Inner-segment mitochondria",
            10 => "Photoreceptor nuclei",
            12 => "Horizontal cell layer",
            13 => "Bipolar cell layer",
            15 => "Ganglion cell layer",
            16 => "Nerve fibre layer",
            _ => c.name,
        },
    };
    (label, at)
}

pub fn two_d(state: &AppState) -> bool {
    state.cell_2d
}

// Like eye::stage_fit, retain the layout for asynchronous picking as well as drawing.
thread_local! {
    static VERTICAL_FIT: std::cell::Cell<(f32,f32)> = const { std::cell::Cell::new((0.,1.)) };
}

fn set_vertical_fit(top: f32, bottom: f32, h: f32) {
    VERTICAL_FIT.set((1. - (top + bottom) / h, ((bottom - top) / h).clamp(0.15, 1.)));
}

fn vertical_offset(state: &AppState) -> f32 {
    VERTICAL_FIT.get().0 + state.pan[1]
}

/// 3D camera of the cellular diorama.
pub fn cell_cfg(state: &AppState) -> CamCfg {
    let mut c = cell_cfg_base(state);
    // The cell renderer is not mirrored: flip the horizontal pan to match the mirrored basis.
    let up = VERTICAL_FIT.get().0 * c.dist * 17_f32.to_radians().tan();
    crate::eye::apply_pan(&mut c, [-state.pan[0], state.pan[1] - up]);
    c
}

fn cell_cfg_base(state: &AppState) -> CamCfg {
    let [aspect, centre, span] = crate::eye::stage_fit();
    let frame = (aspect * span).clamp(0.25, 1.9);
    let dist = (635. / frame).max(286. / VERTICAL_FIT.get().1) / state.zoom.clamp(0.45, 4.);
    let yaw = 0.28 + state.orbit_yaw;
    let pitch = (0.12 + state.orbit_pitch).clamp(-1.2, 1.2);
    let shift = (centre * 2. - 1.) * aspect * dist * 17_f32.to_radians().tan();
    CamCfg {
        yaw,
        pitch,
        dist,
        target: [
            -shift * yaw.cos() - if state.cell_stress == 5 { 14. * state.cell_sev } else { 0. },
            0.,
            -6. + shift * yaw.sin(),
        ],
        view_mode: 0.0,
        fov_deg: 34.0,
    }
}

/// 2D histology framing: (half-height µm, x offset in q units).
pub fn histo_fit(state: &AppState) -> (f32, f32) {
    let [aspect, cfrac, wfrac] = crate::eye::stage_fit();
    let usable = (wfrac * if state.labels { 0.68 } else { 0.94 }).clamp(0.12, 1.0);
    let half = (170. / (aspect.max(0.2) * usable)).max(72. / VERTICAL_FIT.get().1) / state.zoom.clamp(0.45, 4.0);
    let offset = if state.cell_stress == 5 {
        14. * state.cell_sev / half
    } else {
        0.
    };
    (half, (cfrac * 2.0 - 1.0) * aspect + state.pan[0] + offset)
}

/// Screen position of a world point in the current cellular view.
pub fn project(state: &AppState, aspect: f32, p: [f32; 3], w: f32, h: f32) -> Option<(f32, f32)> {
    if two_d(state) {
        let (half, qoff) = histo_fit(state);
        let qx = p[0] / half + qoff;
        let qy = p[1] / half + vertical_offset(state);
        let u = (qx / aspect + 1.0) * 0.5;
        let v = (1.0 - qy) * 0.5;
        if !(-0.02..=1.02).contains(&u) || !(-0.02..=1.02).contains(&v) {
            return None;
        }
        Some((u * w, v * h))
    } else {
        crate::eye::project_point_m(&cell_cfg(state), aspect, p, w, h, false)
    }
}

pub fn cell_shader(state: &AppState, aspect: f32, draft: bool) -> ElementShader {
    let mut u = ShaderUniforms::new();
    for v in params(state, aspect, draft) {
        u = u.f32(v);
    }
    ElementShader::new(shader_spec()).uniforms(u)
}

pub fn params(state: &AppState, aspect: f32, draft: bool) -> [f32; 22] {
    let cfg = cell_cfg(state);
    let fovs = 1.0 / (cfg.fov_deg.to_radians() * 0.5).tan();
    let (half, qoff) = histo_fit(state);
    let [choroid, retinal, deep] = state.circulation.travel.map(|x| x as f32);
    let floats = [
        aspect.max(0.2),
        state.circulation.time as f32,
        cfg.yaw,
        cfg.pitch,
        if two_d(state) { half } else { cfg.dist },
        cfg.target[0],
        cfg.target[1],
        cfg.target[2],
        fovs,
        if two_d(state) { 1.0 } else { 0.0 },
        state.cell_stress as f32,
        state.cell_sev,
        if state.cell_o2 { 1.0 } else { 0.0 },
        if draft { -1.0 } else { state.quality.value() },
        state.cell_selected.map_or(-1.0, |k| k as f32),
        state.cell_hovered.map_or(-1.0, |k| k as f32),
        qoff,
        vertical_offset(state),
        // 18: 2D style (0 cell illustration, 1 H&E histology).
        if state.cell_histo { 1.0 } else { 0.0 },
        choroid,
        retinal,
        deep,
    ];
    floats
}

//! The 6 anatomical systems and 37 eye / orbit / visual-pathway structures shown in the atlas.

/// One of the six teaching systems used to group structures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SystemId {
    Fibrous,
    Vascular,
    Uvea,
    Optical,
    Neural,
    Muscles,
}

impl SystemId {
    pub const ALL: [SystemId; 6] = [
        SystemId::Fibrous,
        SystemId::Vascular,
        SystemId::Uvea,
        SystemId::Optical,
        SystemId::Neural,
        SystemId::Muscles,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            SystemId::Fibrous => "fibrous",
            SystemId::Vascular => "vascular",
            SystemId::Uvea => "uvea",
            SystemId::Optical => "optical",
            SystemId::Neural => "neural",
            SystemId::Muscles => "muscles",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            SystemId::Fibrous => "Fibrous tunic",
            SystemId::Vascular => "Vascular supply",
            SystemId::Uvea => "Uvea & accommodation",
            SystemId::Optical => "Optical media",
            SystemId::Neural => "Retina & neural pathway",
            SystemId::Muscles => "Extraocular muscles",
        }
    }

    pub const fn short(self) -> &'static str {
        match self {
            SystemId::Fibrous => "Fibrous",
            SystemId::Vascular => "Vessels",
            SystemId::Uvea => "Uvea",
            SystemId::Optical => "Optics",
            SystemId::Neural => "Neural",
            SystemId::Muscles => "Muscles",
        }
    }

    pub const fn color(self) -> &'static str {
        match self {
            SystemId::Fibrous => "#e9e2d3",
            SystemId::Vascular => "#e05245",
            SystemId::Uvea => "#b06a4b",
            SystemId::Optical => "#8fd3e8",
            SystemId::Neural => "#f2c9a0",
            SystemId::Muscles => "#c46a60",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            SystemId::Fibrous => {
                "The outer structural shell: sclera, cornea and the corneoscleral limbus."
            }
            SystemId::Vascular => {
                "Five circulations: retinal arteries/veins, central retinal vessels, posterior ciliary arteries, vortex veins and the episcleral plexus."
            }
            SystemId::Uvea => {
                "Iris, ciliary body and zonules — aperture control and the accommodation apparatus."
            }
            SystemId::Optical => {
                "Tear film, aqueous humour, pupil, crystalline lens, vitreous humour."
            }
            SystemId::Neural => {
                "Retina, macula/fovea, RPE, optic disc, optic nerve and the schematic visual pathway to V1."
            }
            SystemId::Muscles => "Rectus and oblique muscles that rotate the globe.",
        }
    }
}

/// Static metadata for a system.
#[derive(Clone, Copy, Debug)]
pub struct AnatomySystem {
    pub id: SystemId,
    pub name: &'static str,
    pub short: &'static str,
    pub color: &'static str,
    pub description: &'static str,
}

pub const SYSTEMS: [AnatomySystem; 6] = [
    AnatomySystem {
        id: SystemId::Fibrous,
        name: SystemId::Fibrous.name(),
        short: SystemId::Fibrous.short(),
        color: SystemId::Fibrous.color(),
        description: SystemId::Fibrous.description(),
    },
    AnatomySystem {
        id: SystemId::Vascular,
        name: SystemId::Vascular.name(),
        short: SystemId::Vascular.short(),
        color: SystemId::Vascular.color(),
        description: SystemId::Vascular.description(),
    },
    AnatomySystem {
        id: SystemId::Uvea,
        name: SystemId::Uvea.name(),
        short: SystemId::Uvea.short(),
        color: SystemId::Uvea.color(),
        description: SystemId::Uvea.description(),
    },
    AnatomySystem {
        id: SystemId::Optical,
        name: SystemId::Optical.name(),
        short: SystemId::Optical.short(),
        color: SystemId::Optical.color(),
        description: SystemId::Optical.description(),
    },
    AnatomySystem {
        id: SystemId::Neural,
        name: SystemId::Neural.name(),
        short: SystemId::Neural.short(),
        color: SystemId::Neural.color(),
        description: SystemId::Neural.description(),
    },
    AnatomySystem {
        id: SystemId::Muscles,
        name: SystemId::Muscles.name(),
        short: SystemId::Muscles.short(),
        color: SystemId::Muscles.color(),
        description: SystemId::Muscles.description(),
    },
];

pub const SYSTEM_IDS: [&str; 6] = ["fibrous", "vascular", "uvea", "optical", "neural", "muscles"];

pub const STRUCTURE_IDS: [&str; 37] = [
    "sclera",
    "cornea",
    "tear-film",
    "limbus",
    "anterior-chamber",
    "iris",
    "pupil",
    "lens",
    "ciliary-body",
    "zonules",
    "aqueous",
    "vitreous",
    "retina",
    "macula",
    "fovea",
    "rpe",
    "choroid",
    "optic-disc",
    "optic-nerve",
    "retinal-arteries",
    "retinal-veins",
    "central-retinal-vessels",
    "posterior-ciliary-arteries",
    "vortex-veins",
    "episcleral-vessels",
    "extraocular-muscles",
    "visual-pathway",
    "v1",
    "short-ciliary-nerves",
    "orbital-bones",
    "lacrimal-gland",
    "levator-palpebrae",
    "ophthalmic-veins",
    "optic-chiasm",
    "optic-tract",
    "lgn",
    "optic-radiation",
];

/// Complete atlas record for one anatomical structure.
#[derive(Clone, Copy, Debug)]
pub struct AnatomyStructure {
    pub id: &'static str,
    pub name: &'static str,
    pub system: SystemId,
    pub color: &'static str,
    pub dimensions: &'static str,
    pub description: &'static str,
    pub clinical: &'static str,
    pub tags: &'static [&'static str],
    pub scenario_tags: &'static [&'static str],
    pub label_priority: u8,
    /// Approximate world-space anchor in millimetres (optical axis +Z, +Y superior, +X temporal).
    pub anchor: [f32; 3],
    pub pickable: bool,
}

macro_rules! s {
    ($id:literal, $name:literal, $system:ident, $color:literal, $dims:literal, $desc:literal, $clinical:literal, $tags:expr, $scenario:expr, $priority:literal, $anchor:expr) => {
        AnatomyStructure {
            id: $id,
            name: $name,
            system: SystemId::$system,
            color: $color,
            dimensions: $dims,
            description: $desc,
            clinical: $clinical,
            tags: $tags,
            scenario_tags: $scenario,
            label_priority: $priority,
            anchor: $anchor,
            pickable: true,
        }
    };
    ($id:literal, $name:literal, $system:ident, $color:literal, $dims:literal, $desc:literal, $clinical:literal, $tags:expr, $scenario:expr, $priority:literal, $anchor:expr, $pickable:literal) => {
        AnatomyStructure {
            id: $id,
            name: $name,
            system: SystemId::$system,
            color: $color,
            dimensions: $dims,
            description: $desc,
            clinical: $clinical,
            tags: $tags,
            scenario_tags: $scenario,
            label_priority: $priority,
            anchor: $anchor,
            pickable: $pickable,
        }
    };
}

pub const STRUCTURES: &[AnatomyStructure] = &[
    s!(
        "sclera", "Sclera", Fibrous, "#ece5d6",
        "24 mm globe · ~0.5 mm shell",
        "Dense white collagen shell — the 'white of the eye'. It resists intraocular pressure, anchors the extraocular muscles and is continuous with the cornea at the limbus.",
        "Scleral inflammation (scleritis) is painful; thinning/blue sclera occurs in collagen disorders; the sclera itself is not the source of the patient's visual field defects.",
        &["outer shell", "collagen", "tunica fibrosa"], &["structural"], 9, [-8.2, 6.2, 2.2]
    ),
    s!(
        "cornea", "Cornea", Fibrous, "#bfe8f5",
        "R 7.8 mm · ⌀ 11.5 mm · 0.53 mm thick · n 1.376",
        "The transparent front window. An aspheric (prolate, Q ≈ −0.26) dome; together with the tear film its air–tissue interface supplies about 43 D of the eye's ~60 D of focusing power.",
        "Corneal shape decides focus (astigmatism, keratoconus); transparency depends on ordered collagen and the endothelial pump. Scarring/oedema scatters light. The cornea is avascular and immunologically privileged.",
        &["refraction", "aspheric", "tear film", "transparency"], &["refractive"], 1, [0.0, 0.0, 12.45]
    ),
    s!(
        "tear-film", "Tear film", Optical, "#d8f5ff",
        "~3–5 µm (drawn thicker)",
        "A microscopic three-layer film (lipid, aqueous, mucin) that smooths the corneal surface and is the true first optical interface of the eye.",
        "Dry eye destabilises the film and causes fluctuating blur/burning; lipid-layer interference gives the oily sheen at the lid margin.",
        &["ocular surface", "first surface"], &[], 11, [0.8, 3.4, 12.6], false
    ),
    s!(
        "limbus", "Corneoscleral limbus", Fibrous, "#e8d3c2",
        "~1.5 mm transition zone",
        "The border between clear cornea and white sclera, housing the corneal epithelial stem cells and the aqueous drainage angle.",
        "Site of limbal stem-cell deficiency; surgical landmark; the trabecular meshwork behind it drains aqueous humour (glaucoma).",
        &["stem cells", "trabecular meshwork"], &[], 16, [4.3, 3.2, 10.6]
    ),
    s!(
        "anterior-chamber", "Anterior chamber", Optical, "#cfeaf2",
        "~3.0 mm deep",
        "Space between corneal endothelium and iris/lens filled with aqueous humour.",
        "Depth is a key glaucoma parameter; cells/flare (uveitis) or blood (hyphema) become visible here.",
        &["aqueous", "angle"], &[], 18, [2.6, 3.6, 9.6], false
    ),
    s!(
        "iris", "Iris", Uvea, "#8a5a2d",
        "~11.5 mm diameter · 0.3–0.5 mm thick",
        "Pigmented muscular diaphragm: radial dilator and circular sphincter muscles around the pupil; its crypts, collarette and fibres make each iris unique.",
        "Inflammation (iritis/uveitis) causes pain, photophobia and cells; pigment dispersion and trauma can damage it.",
        &["pupil", "uvea", "sphincter", "dilator"], &["inflammation"], 4, [2.9, 2.4, 9.9]
    ),
    s!(
        "pupil", "Pupil", Optical, "#05070c",
        "2–8 mm diameter",
        "The aperture of the eye. Sphincter (parasympathetic) constricts in light/accommodation; dilator (sympathetic) dilates in darkness.",
        "Pupil size governs retinal illuminance and depth of focus (smaller pupil = sharper but dimmer). A relative afferent pupillary defect signals optic-nerve or severe retinal disease.",
        &["aperture", "light reflex"], &["autonomic"], 6, [0.0, 0.0, 9.6]
    ),
    s!(
        "lens", "Crystalline lens", Optical, "#f3ead8",
        "⌀ 9.5 mm · ~3.8 mm thick · R 10 / −6 mm · n ~1.42",
        "Biconvex, transparent, avascular crystalline lens suspended behind the iris. It contributes ~19–21 D in situ (unaccommodated) and changes shape (accommodation) to focus near objects.",
        "Cataract scatters light; presbyopia results from stiffening with age; subluxation occurs in connective-tissue disorders (Marfan).",
        &["accommodation", "refraction", "lens fibres"], &["refractive"], 3, [0.0, 0.0, 8.1]
    ),
    s!(
        "ciliary-body", "Ciliary body", Uvea, "#a8543c",
        "ring · outer 5.9 / inner 5.0 mm radius · 72 processes",
        "Ring of smooth muscle and secretory epithelium between choroid and iris. It produces aqueous humour and, by relaxing the zonules, changes lens curvature for accommodation.",
        "Ciliary muscle spasm can cause accommodative pain; cyclitis is part of intermediate uveitis.",
        &["accommodation", "aqueous production", "ciliary muscle"], &[], 8, [5.0, 3.6, 9.3]
    ),
    s!(
        "zonules", "Zonules of Zinn", Uvea, "#e5e8ef",
        "72 fibre bundles · 3 fibres each",
        "Fragile suspensory ligament fibres from ciliary processes to the lens equator. Tension flattens the lens for distance; relaxation lets it round for near focus.",
        "Weak/loose zonules (pseudoexfoliation, Marfan, homocystinuria, trauma) cause lens dislocation.",
        &["suspensory ligament", "accommodation"], &[], 14, [4.5, 0.2, 9.0], false
    ),
    s!(
        "aqueous", "Aqueous humour", Optical, "#d4eef5",
        "~0.25 mL · n 1.336",
        "Clear fluid secreted by the ciliary body, flowing through the pupil into the anterior chamber and draining at the angle. It feeds the avascular cornea and lens.",
        "Blocked drainage raises intraocular pressure (glaucoma); protein/cells cloud it in uveitis.",
        &["fluid", "intraocular pressure"], &[], 22, [0.9, 2.7, 10.0], false
    ),
    s!(
        "vitreous", "Vitreous humour", Optical, "#b8d7e6",
        "~4 mL · radius ≈ 10.85 mm · n 1.336",
        "Transparent collagen–hyaluronan gel filling the posterior 4/5 of the globe. It transmits light and cushions the retina; it is firmly attached at the ora serrata, optic disc and macula.",
        "With age it liquefies and separates (floaters, PVD, retinal tears); it is the route for vitritis/endophthalmitis. The patient distinguishes his fixed scotomas from floaters.",
        &["gel", "floaters", "vitritis"], &["inflammation", "infection"], 12, [0.0, -1.0, 0.0], false
    ),
    s!(
        "retina", "Retina", Neural, "#f2b89b",
        "~0.25–0.4 mm thick · inner radius ≈ 11.05 mm",
        "Light-sensitive neural sheet: ~92 million rods and ~4.6 million cones (Curcio) synapse through bipolar cells onto retinal ganglion cells whose axons form the optic nerve. Its inner layers are supplied by the central retinal artery; outer layers by the choroid.",
        "The retina has among the highest oxygen/ATP demand per gram in the body. Focal ischaemia, inflammation or photoreceptor/RPE loss produces corresponding visual-field scotomas — the 'dead pixels' in this case.",
        &["photoreceptors", "rods", "cones", "ganglion cells", "scotoma"],
        &["baseline", "vasospasm", "vzv", "susac", "immune", "mitochondrial", "infectious"],
        5, [4.6, -4.2, -8.0]
    ),
    s!(
        "macula", "Macula", Neural, "#e0a45a",
        "~5.5 mm diameter · centred on fovea",
        "Specialised central retina (temporal to the optic disc) with yellow xanthophyll pigment, dense cones and high metabolic demand — responsible for reading, faces and colour.",
        "Macular disease (AMD, oedema, dystrophy) causes central distortion or scotoma. Routine OCT can miss subtle outer-retinal disease if not looked for carefully.",
        &["central vision", "cones", "xanthophyll"], &["baseline", "immune", "mitochondrial"], 7, [0.6, 0.5, -10.9]
    ),
    s!(
        "fovea", "Fovea / foveola", Neural, "#e8ad52",
        "~1.5 mm / 0.35 mm · avascular zone 0.45 mm",
        "The pit at the centre of the macula where inner retinal layers are displaced so light reaches tightly packed cones directly. It provides the sharpest central vision (~1° of field).",
        "The foveal avascular zone relies entirely on the choroid; it is spared by retinal vessels but vulnerable to choroidal ischaemia and immune/metabolic injury.",
        &["central 1 degree", "foveal avascular zone", "cones"], &["baseline", "vasospasm", "immune", "mitochondrial"], 10, [0.0, 0.0, -11.0]
    ),
    s!(
        "rpe", "Retinal pigment epithelium", Neural, "#5c3a2b",
        "monolayer · Bruch's membrane beneath",
        "Pigmented monolayer supporting photoreceptors: recycles visual pigment, absorbs stray light, forms the outer blood-retinal barrier and phagocytoses outer segments.",
        "RPE atrophy/dysfunction is the final common pathway of many outer retinal diseases; lesions here appear as pale/atrophic patches on fundus examination and autofluorescence.",
        &["outer blood-retinal barrier", "visual cycle", "atrophy"], &["baseline", "immune", "mitochondrial", "vzv"], 20, [3.2, -5.6, -8.8]
    ),
    s!(
        "choroid", "Choroid & choriocapillaris", Vascular, "#7a2f2a",
        "~0.25 mm · outer radius ≈ 11.35 mm",
        "Dark red-brown vascular tunic between sclera and RPE, with one of the highest blood flows per gram in the body. The choriocapillaris feeds all retinal photoreceptors and the fovea.",
        "Choroidal ischaemia/vasospasm can cause outer-retinal injury; choroidal neovascularisation bleeds; uveal melanoma arises here.",
        &["blood flow", "outer retina", "choriocapillaris"], &["vasospasm", "baseline", "vzv", "susac"], 13, [-8.6, -4.2, -4.0]
    ),
    s!(
        "optic-disc", "Optic disc", Neural, "#f0c6a2",
        "⌀ ≈ 1.7 mm · 15° nasal to fovea",
        "Where ~1.2 million ganglion-cell axons leave the eye. It has no photoreceptors, creating the physiological blind spot ~15° temporal in the field.",
        "Disc oedema/swelling (papilloedema, papillitis) or cupping (glaucoma) is evaluated here; the blind spot enlarges with disc swelling.",
        &["optic nerve head", "blind spot", "cup"], &["vzv", "susac"], 15, [-2.86, 0.5, -10.6]
    ),
    s!(
        "optic-nerve", "Optic nerve (CN II)", Neural, "#e8c4a4",
        "⌀ ~3 mm (4–5 mm with sheaths) · ~45–50 mm total: intraocular ~1, orbital ~25, canalicular ~9, intracranial ~10–16 mm",
        "Myelinated ganglion-cell axons plus the central retinal artery/vein, wrapped in meningeal sheaths continuous with the brain. It carries the entire visual signal to the chiasm.",
        "Optic neuritis (demyelinating, VZV, MOG/NMO, sarcoid) causes painful monocular loss, dyschromatopsia and an afferent pupillary defect; glioma/meningioma compress it.",
        &["cranial nerve II", "demyelination", "axons"], &["vzv", "susac", "tia", "migraine-aura"], 2, [-3.1, 0.6, -16.0]
    ),
    s!(
        "retinal-arteries", "Retinal arteries", Vascular, "#e24a38",
        "arcades ~0.1 mm in life (model ×1.8)",
        "Branches of the central retinal artery sweeping temporal and nasal arcades around the foveal avascular zone. They are end-arteries supplying the inner retina.",
        "Vasospasm narrows them transiently (transient monocular scotomas); emboli/thrombosis occlude them (CRAO/BRAO); branch occlusion produces a sector field defect; vasculitis cuffs them.",
        &["end arteries", "arcades", "vasospasm", "BRAO", "CRAO"], &["vasospasm", "susac", "vzv", "tia"], 8, [4.8, 3.0, -8.2]
    ),
    s!(
        "retinal-veins", "Retinal veins", Vascular, "#5f3b7a",
        "arcades ~0.14 mm in life (model ×1.8)",
        "Drain the inner retina into the central retinal vein; wider and darker than the arteries on fundoscopy.",
        "Vein occlusion (CRVO/BRVO) causes haemorrhage and field loss; congestion and tortuosity are visible on fundus exam.",
        &["drainage", "arcades"], &["vzv", "susac"], 21, [4.8, -3.0, -8.2]
    ),
    s!(
        "central-retinal-vessels", "Central retinal artery & vein", Vascular, "#d94b3c",
        "run within the optic nerve · ~0.2 mm",
        "Travel inside the optic nerve and emerge at the disc to supply/drain the retina. The artery is a branch of the ophthalmic artery.",
        "Central retinal artery occlusion causes sudden dense vision loss (emergency); the vein is a target in CRVO.",
        &["optic nerve", "central vessels"], &["vasospasm", "tia", "susac"], 24, [-3.0, 0.5, -14.2], false
    ),
    s!(
        "posterior-ciliary-arteries", "Posterior ciliary arteries", Vascular, "#c9483c",
        "short & long posterior ciliary arteries",
        "Branches of the ophthalmic artery that pierce the sclera around the optic nerve and supply the choroid, optic disc and anterior segment.",
        "Inflammation/occlusion causes choroidal ischaemia and disc swelling (anterior ischaemic optic neuropathy in older vasculopathic patients).",
        &["choroidal supply", "optic disc", "anterior segment"], &["vasospasm", "vzv"], 25, [-5.4, -1.6, -7.8], false
    ),
    s!(
        "vortex-veins", "Vortex veins", Vascular, "#5b3a8a",
        "4–6 veins piercing sclera near equator",
        "The main drainage of the choroid: large venous ampullae that bend and pierce the sclera obliquely behind the equator.",
        "Visible as dark choroidal vessels; vortex vein dilatation occurs in some choroidal vascular disorders.",
        &["choroidal drainage", "equator"], &[], 26, [8.6, -4.2, -4.0], false
    ),
    s!(
        "episcleral-vessels", "Episcleral / conjunctival vessels", Vascular, "#d8695a",
        "plexus in sclera/conjunctiva",
        "Fine surface vessels concentrated near the limbus that give a 'red eye' when dilated.",
        "Injection patterns distinguish conjunctivitis from deeper scleritis/uveitis; not a cause of the patient's scotomas.",
        &["red eye", "conjunctiva", "plexus"], &[], 27, [7.0, 4.4, 6.8], false
    ),
    s!(
        "extraocular-muscles", "Extraocular muscles", Muscles, "#c46a60",
        "4 recti + 2 obliques · ~1.15 mm thick bands",
        "Six striated muscles rotate the globe: medial/lateral/superior/inferior rectus and superior/inferior oblique, controlled by cranial nerves III, IV and VI.",
        "Misalignment causes diplopia; pain with eye movement suggests optic neuritis/myositis. Not the source of the patient's visual-field loss.",
        &["rectus", "oblique", "gaze", "cranial nerves III IV VI"], &[], 17, [7.6, 6.4, -0.5]
    ),
    s!(
        "visual-pathway", "Visual pathway", Neural, "#d9b8a8",
        "optic nerves → chiasm → tracts → LGN → radiations → V1 · ~16 cm eye to occipital pole",
        "The whole afferent route (selecting it highlights every part): nasal retinal fibres cross in the optic chiasm while temporal fibres stay ipsilateral, so each optic tract, LGN, radiation and V1 carries the OPPOSITE visual hemifield from both eyes. In the Pathway view the fibres are coloured by the hemifield they carry (amber = right field, teal = left field).",
        "Lesion location predicts field geometry: pre-chiasmal = monocular; chiasm = bitemporal; retro-chiasmal = contralateral homonymous respecting the vertical meridian. Migraine aura is cortical spreading depression over V1/associative cortex.",
        &["chiasm", "LGN", "optic radiations", "homonymous", "cortical spreading depression"],
        &["migraine-aura", "tia", "susac"], 19, [-31.0, 7.0, -53.0], false
    ),
    s!(
        "v1", "Primary visual cortex (V1)", Neural, "#d8a99b",
        "calcarine fissure · medial occipital lobe · ~2 mm thick · ~20–30 cm² per hemisphere",
        "Striate cortex (named after the white stria of Gennari in layer 4B) lining both banks of the calcarine fissure. The field is mapped retinotopically: the fovea at the occipital pole with huge magnification (~half of V1 serves the central 10°), the periphery anteriorly. The upper visual field maps to the lower bank (lingual gyrus), the lower field to the upper bank (cuneus); each hemisphere sees the opposite hemifield. The two eyes' inputs stay in ocular-dominance columns; only the far-temporal crescent (60–90°) of the opposite eye is monocular, at the most anterior end.",
        "Cortical spreading depression travels ~3 mm/min across the cortex; because magnification falls with eccentricity the scintillating border speeds up in degrees per minute as it moves outward, leaving a transient homonymous scotoma that recovers behind it. Occipital infarction (posterior cerebral artery) gives a persistent, highly congruous homonymous hemianopia; macular sparing reflects the dual supply of the pole from the middle cerebral artery. A lesion of the anterior tip affects only the opposite eye's temporal crescent — a monocular-looking defect from the brain.",
        &["occipital cortex", "retinotopy", "aura", "hemianopia", "calcarine", "striate cortex", "macular sparing"], &["migraine-aura", "tia"], 23, [-24.0, 22.6, -134.0]
    ),
    s!(
        "short-ciliary-nerves", "Short ciliary nerves", Neural, "#e6d39a",
        "6–10 fine branches · ciliary ganglion → globe",
        "Postganglionic parasympathetic fibres from the ciliary ganglion (with sympathetic vasomotor fibres) that travel forward around the optic nerve and pierce the posterior sclera to supply the ciliary muscle, sphincter pupillae and choroidal vessels.",
        "These are the efferent limb of the pupillary light reflex and accommodation; injury causes a tonic (Adie) pupil or impaired accommodation. They are shown separately from the afferent optic nerve (CN II).",
        &["ciliary ganglion", "parasympathetic", "pupil", "accommodation", "autonomic"],
        &[], 20, [-6.2, 0.5, -17.5]
    ),
    s!(
        "orbital-bones", "Bony orbit", Fibrous, "#e6dcc6",
        "pyramid ~40 × 35 mm at the rim · ~45 mm deep · ~30 mL",
        "Seven bones (frontal, zygomatic, maxilla, ethmoid, lacrimal, palatine, sphenoid) form a four-sided pyramid whose apex is the optic canal. The medial walls are nearly parallel; the lateral walls diverge at ~90° to each other, so the orbital axis points ~23° away from the visual axis. The roof is removed in this view, as in classic dissection plates.",
        "The thin medial wall (lamina papyracea) and floor fracture in blunt trauma (blow-out); orbital apex lesions affect CN II, III, IV, V1 and VI together. Not involved in the patient's retinal / cortical symptoms.",
        &["orbit", "optic canal", "lamina papyracea", "blow-out", "apex"], &[], 26, [11.2, 4.0, -9.0]
    ),
    s!(
        "lacrimal-gland", "Lacrimal gland", Optical, "#e0a090",
        "almond-shaped · ~20 × 12 × 5 mm · superotemporal",
        "Serous gland in the lacrimal fossa of the frontal bone, split by the levator aponeurosis into orbital and palpebral lobes. It secretes the aqueous layer of the tear film; its parasympathetic supply comes from the facial nerve via the pterygopalatine ganglion, its blood from the lacrimal artery.",
        "Inflammation (dacryoadenitis), sarcoidosis, IgG4 disease and lymphoma enlarge it (S-shaped lid); reduced secretion causes aqueous-deficient dry eye with fluctuating blur — an optical mimic, not a cause of fixed scotomas.",
        &["tears", "dry eye", "dacryoadenitis", "tear film"], &[], 24, [13.0, 10.0, -0.5]
    ),
    s!(
        "levator-palpebrae", "Levator palpebrae superioris", Muscles, "#c46a60",
        "~40 mm muscle + ~15 mm aponeurosis · CN III",
        "Arises at the orbital apex above the annulus of Zinn, runs forward above the superior rectus and fans into an aponeurosis that lifts the upper lid; Müller's muscle beneath it is sympathetic.",
        "Ptosis with a dilated pupil = third-nerve palsy (compressive until proven otherwise); mild ptosis with a small pupil = Horner syndrome (sympathetic — e.g. carotid dissection, relevant to transient monocular vision loss).",
        &["eyelid", "ptosis", "CN III", "Horner", "aponeurosis"], &[], 22, [-1.8, 13.4, -6.0]
    ),
    s!(
        "ophthalmic-veins", "Ophthalmic veins", Vascular, "#5a4a8a",
        "superior ~2–3 mm · inferior smaller · valveless",
        "The superior ophthalmic vein runs from the angular vein at the medial canthus back above the superior rectus and leaves through the superior orbital fissure to the cavernous sinus; the inferior vein drains the floor. The vortex veins of the choroid drain into them.",
        "Valveless connections between face, orbit and cavernous sinus explain spread of infection (cavernous sinus thrombosis) and the dilated superior ophthalmic vein of a carotid–cavernous fistula (red eye, pulsatile proptosis, raised venous pressure).",
        &["superior ophthalmic vein", "cavernous sinus", "carotid-cavernous fistula", "venous drainage"], &[], 25, [-8.0, 13.6, -2.5]
    ),
    s!(
        "optic-chiasm", "Optic chiasm", Neural, "#e3cdb8",
        "~13 mm wide × 8 mm long × 4 mm thick · ~10 mm above the pituitary",
        "Where the two optic nerves meet above the sella turcica. Fibres from the NASAL half of each retina (~53% of axons) cross to the opposite optic tract; temporal fibres stay on their own side. From here back, each side of the brain receives the opposite visual hemifield from both eyes, which is why every lesion behind the chiasm gives a homonymous defect.",
        "Compression from below (pituitary macroadenoma) hits the crossing nasal fibres first: bitemporal hemianopia, often superior first; from above (craniopharyngioma) inferior first. A junctional lesion (optic nerve + chiasm) gives a central scotoma in one eye plus a superotemporal defect in the other. Chiasmal defects are heteronymous; the patient's half-field event was homonymous, so it localises behind the chiasm.",
        &["chiasm", "decussation", "bitemporal hemianopia", "pituitary", "junctional scotoma", "heteronymous"], &[], 20, [-31.0, 7.4, -53.0]
    ),
    s!(
        "optic-tract", "Optic tract", Neural, "#dcc6b0",
        "~25–30 mm · flattened band ~5 mm wide",
        "From the chiasm each tract winds posterolaterally around the cerebral peduncle to the lateral geniculate nucleus. It carries the opposite hemifield: the temporal fibres of the same-side eye plus the crossed nasal fibres of the other eye. About 10% of axons leave before the LGN for the pretectal nuclei (pupil light reflex) and the superior colliculus.",
        "Tract lesions give an incongruous homonymous hemianopia, a relative afferent pupillary defect in the eye with the temporal field loss (its crossed nasal fibres are the larger share), and over months band ('bow-tie') atrophy of that eye's disc. Blood supply: anterior choroidal artery.",
        &["optic tract", "incongruous hemianopia", "RAPD", "band atrophy", "anterior choroidal artery"], &[], 21, [-20.5, 9.6, -65.5]
    ),
    s!(
        "lgn", "Lateral geniculate nucleus (LGN)", Neural, "#c9a3a0",
        "~10 × 6 mm · 6 layers · posterior thalamus",
        "Thalamic relay where the optic-tract axons synapse. Six layers: crossed fibres (other eye) end in layers 1, 4 and 6, uncrossed fibres in 2, 3 and 5; layers 1–2 are magnocellular (motion, contrast), 3–6 parvocellular (detail, red–green colour), with koniocellular cells (blue–yellow) between them. The two eyes stay segregated until V1, and most LGN input is actually feedback from the cortex.",
        "Isolated lesions are rare and give sectoral homonymous defects that follow the blood supply: a horizontal wedge straddling the horizontal meridian (lateral choroidal artery) or its complement, upper and lower wedges sparing it (anterior choroidal artery). Pupil reflexes are spared because the pupillomotor fibres left the tract before the LGN.",
        &["thalamus", "lateral geniculate", "magnocellular", "parvocellular", "sectoranopia"], &[], 21, [-9.2, 15.2, -80.0]
    ),
    s!(
        "optic-radiation", "Optic radiation (Meyer's loop)", Neural, "#e0d2bf",
        "~80–100 mm fan · LGN → calcarine banks",
        "Geniculocalcarine fibres fan out from the LGN. Fibres from the inferior retina (superior field) first sweep forward around the temporal horn of the lateral ventricle — Meyer's loop — then turn back through the temporal lobe; fibres from the superior retina (inferior field) run straight back through the parietal lobe; macular fibres travel between them to the occipital pole. They end on the lower (lingual) and upper (cuneus) banks of the calcarine fissure.",
        "Temporal-lobe lesions (tumour, epilepsy surgery, stroke) cut Meyer's loop: superior homonymous quadrantanopia ('pie in the sky'); parietal lesions give an inferior quadrantanopia ('pie on the floor'), often with an optokinetic asymmetry. The further back the lesion, the more congruous the defect. Supplied by the anterior choroidal, middle and posterior cerebral arteries; a demyelinating or ischaemic radiation lesion can also cause homonymous loss.",
        &["Meyer's loop", "geniculocalcarine", "quadrantanopia", "pie in the sky", "temporal lobe", "parietal lobe"], &[], 21, [3.6, 12.6, -96.0]
    ),
];

/// Look up a structure by its stable id.
pub fn structure(id: &str) -> Option<&'static AnatomyStructure> {
    STRUCTURES.iter().find(|s| s.id == id)
}

/// All structures belonging to one system, in catalog order.
pub fn structures_in_system(system: SystemId) -> Vec<&'static AnatomyStructure> {
    STRUCTURES.iter().filter(|s| s.system == system).collect()
}

/// Case-insensitive substring search over name, id, system, tags and clinical text.
pub fn search_structures(query: &str) -> Vec<&'static AnatomyStructure> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return STRUCTURES.iter().collect();
    }
    STRUCTURES
        .iter()
        .filter(|s| {
            s.name.to_lowercase().contains(&q)
                || s.id.contains(&q)
                || s.system.id().contains(&q)
                || s.tags.iter().any(|t| t.to_lowercase().contains(&q))
                || s.scenario_tags.iter().any(|t| t.to_lowercase().contains(&q))
                || s.clinical.to_lowercase().contains(&q)
                || s.description.to_lowercase().contains(&q)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::*;

    #[test]
    fn derived_geometry_is_self_consistent_and_near_the_24_mm_globe() {
        assert!(cornea_apex_y() > limbus_y());
        assert!(cornea_half_angle() > 0.7 && cornea_half_angle() < 0.95);
        assert!(axial_length() > 23.5 && axial_length() < 25.5);
        assert!(lens_thickness() > 3.0 && lens_thickness() < 4.5);
        assert!(D.retina_r < D.choroid_r && D.choroid_r < D.sclera_r);
        assert!(cornea_sag(0.0).abs() < 1e-6);
        assert!(cornea_sag(3.0) > 0.5);
        assert!((axial_length() - AXIAL_LENGTH).abs() < 1e-4);
        assert!((cornea_apex_y() - CORNEA_APEX_Y).abs() < 1e-4);
        assert!((limbus_y() - LIMBUS_Y).abs() < 1e-4);
        assert!((cornea_half_angle() - CORNEA_HALF_ANGLE).abs() < 1e-4);
        assert!((lens_thickness() - LENS_THICKNESS).abs() < 1e-4);
    }

    #[test]
    fn ids_are_unique_and_catalog_is_complete() {
        assert_eq!(STRUCTURES.len(), STRUCTURE_IDS.len());
        for (i, s) in STRUCTURES.iter().enumerate() {
            assert_eq!(s.id, STRUCTURE_IDS[i]);
            assert!(!STRUCTURE_IDS[..i].contains(&s.id), "duplicate id {}", s.id);
            assert!(SYSTEM_IDS.contains(&s.system.id()));
            assert!(s.description.len() > 20);
            assert!((1..=30).contains(&s.label_priority));
            assert_eq!(s.anchor.len(), 3);
        }
        for required in [
            "cornea", "iris", "lens", "retina", "fovea", "rpe", "choroid", "optic-nerve",
            "retinal-arteries", "visual-pathway", "v1",
        ] {
            assert!(STRUCTURE_IDS.contains(&required));
        }
    }

    #[test]
    fn queries_and_search_find_structures() {
        assert_eq!(structure("cornea").unwrap().name, "Cornea");
        assert!(structure("nope").is_none());
        assert!(structures_in_system(SystemId::Optical).len() >= 4);
        assert!(search_structures("blind spot").iter().any(|s| s.id == "optic-disc"));
        assert_eq!(search_structures("").len(), STRUCTURES.len());
        let labels = STRUCTURES.iter().filter(|s| s.label_priority <= 12).count();
        assert!(labels >= 12 && labels < STRUCTURES.len());
    }
}

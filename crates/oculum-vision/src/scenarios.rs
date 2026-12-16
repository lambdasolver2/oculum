//! Scenario catalog: nine teaching scenarios across evidence tiers.

use crate::types::*;

#[derive(Clone, Copy, Debug)]
pub struct LegendItem {
    pub color: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Scenario {
    pub id: ScenarioId,
    pub title: &'static str,
    pub short_title: &'static str,
    pub tier: ScenarioTier,
    pub summary: &'static str,
    pub mechanism: &'static str,
    pub anatomy: &'static [&'static str],
    pub time: TimeModel,
    pub caveats: &'static [&'static str],
    pub next_tests: &'static [&'static str],
    pub supports_aura_toggle: bool,
    pub active_eye_default: Eye,
    pub legend: &'static [LegendItem],
}

pub const SCENARIO_IDS: [&str; 9] = [
    "healthy",
    "baseline",
    "vasospasm",
    "migraine-aura",
    "susac",
    "vzv",
    "immune",
    "mitochondrial",
    "infectious",
];

pub static SCENARIOS: [Scenario; 9] = [
    Scenario {
        id: ScenarioId::Healthy,
        title: "Healthy eye reference",
        short_title: "Healthy reference",
        tier: ScenarioTier::Reference,
        summary: "Normal monocular visual fields with only the physiological blind spot.",
        mechanism: "Light is focused by cornea and lens onto the retina; retinal ganglion-cell axons leave at the optic disc, creating the normal blind spot ~15° temporal. Everything else in the normal field is seen.",
        anatomy: &["cornea", "lens", "retina", "fovea", "optic-disc", "optic-nerve"],
        time: TimeModel { kind: TimeKind::Static, min: 0.0, max: 1.0, default_t: 0.0, unit: "", play_speed: 0.0, label: "Static reference" },
        caveats: &["Normal field extents are schematic population averages."],
        next_tests: &[],
        supports_aura_toggle: false,
        active_eye_default: Eye::OD,
        legend: &[
            LegendItem { color: "#4fd1c5", label: "Normal field" },
            LegendItem { color: "#0b0e14", label: "Physiological blind spot" },
        ],
    },
    Scenario {
        id: ScenarioId::Baseline,
        title: "Patient — 10-year accumulation (2014–2026)",
        short_title: "10-year dead pixels",
        tier: ScenarioTier::Case,
        summary: "~10 fixed 'dead-pixel' scotomas accumulate over a decade, right eye substantially worse, with an enlarged right-eye blind spot mid-2025 and another new/enlarged area in 2026.",
        mechanism: "Illustrative model of focal chorioretinal/photoreceptor loss: each lesion removes a small patch of visual field at a fixed position. Because the retinal image is inverted and reversed, lesions sit on the opposite side of the retina from the perceived scotoma. Core mechanism (microvascular, immune or metabolic) is left open — see the hypothesis scenarios.",
        anatomy: &["retina", "rpe", "fovea", "choroid", "retinal-arteries"],
        time: TimeModel { kind: TimeKind::Year, min: 2014.0, max: 2026.0, default_t: 2026.0, unit: "year", play_speed: 0.55, label: "Accumulation year" },
        caveats: &[
            "The ~7% right-eye loss is the patient's subjective estimate; the app's percentage is an illustrative model over a schematic field, not perimetry.",
            "Raw longitudinal visual-field plots are not available; lesion positions/sizes are illustrative.",
            "Some permanent defects are perceived as too small for standard clinical imaging.",
            "The mid-2025 lesion is drawn as an enlargement of the physiological blind spot; its cause (papilloedema during meningitis, MEWDS, AZOOR, myopic peripapillary atrophy) is undetermined.",
        ],
        next_tests: &[
            "Humphrey 10-2 + 24-2 with fixation monitoring; fundus-tracked microperimetry (Amsler is insensitive to small scotomas because of perceptual filling-in)",
            "Registered en-face OCT (OPL/INL), NIR reflectance, OCT-A deep plexus, blue + NIR FAF; OCT RNFL/ONH and peripapillary FAF/ICGA for the enlarged blind spot",
            "Wide-field FA/ICGA; mfERG + ISCEV full-field ERG",
            "Attack-capture imaging during transient episodes",
        ],
        supports_aura_toggle: false,
        active_eye_default: Eye::OD,
        legend: &[
            LegendItem { color: "#ffb866", label: "Fixed scotoma" },
            LegendItem { color: "#ff6b6b", label: "2025 lesion" },
            LegendItem { color: "#67e8f9", label: "2026 lesion" },
        ],
    },
    Scenario {
        id: ScenarioId::Vasospasm,
        title: "Transient retinal / choroidal vasospasm (one candidate mechanism)",
        short_title: "Vasospasm",
        tier: ScenarioTier::Plausible,
        summary: "Hypothesis: episodes of retinal/choroidal arteriolar narrowing cause brief monocular positive shimmer/flash followed by a negative scotoma lasting 5–10 minutes; rare episodes leave a small permanent dot. Co-equal alternatives until tested: embolic/thrombophilic transient monocular vision loss and outer retinopathy.",
        mechanism: "Constriction of a retinal arteriole (retinal migraine / vasospastic amaurosis model) transiently reduces inner-retinal perfusion. The modelled patch sits in the superior paracentral field, i.e. inferior retina in the inferotemporal arteriole territory. A positive burst at onset is itself a hypothesis — ischaemic TMVL is predominantly negative. The ischaemic patch is a negative scotoma that fades as flow returns; a residual micro-infarct can persist.",
        anatomy: &["retinal-arteries", "posterior-ciliary-arteries", "choroid", "retina", "fovea"],
        time: TimeModel { kind: TimeKind::Episode, min: 0.0, max: 600.0, default_t: 180.0, unit: "min", play_speed: 20.0, label: "Episode clock (5–10 min)" },
        caveats: &[
            "Never captured during an attack with OCT/OCT-A/FA/visual field.",
            "Retinal migraine is a diagnosis of exclusion (ICHD-3 1.2.4); embolic, thrombophilic, carotid and inflammatory causes of TMVL must be excluded first.",
            "Normal OCT/OCT-A argues substantially against repeated PAMM/BRAO, because INL thinning is permanent.",
            "Lowering the head / drinking water helping is patient-reported and unverified.",
        ],
        next_tests: &[
            "Urgent TMVL work-up first: CTA/MRA arch-to-vertex incl. dissection, ECG + prolonged rhythm monitoring, TTE with bubble, bloods incl. antiphospholipid antibodies",
            "Capture during an attack: OCT/OCT-A, wide-field FA/FAF, fundus photos, field",
            "Trigger and headache diary",
            "Specialist-directed calcium-channel blocker trial only after the above",
        ],
        supports_aura_toggle: false,
        active_eye_default: Eye::OD,
        legend: &[
            LegendItem { color: "#67e8f9", label: "Arterial constriction" },
            LegendItem { color: "#ffd27a", label: "Shimmer / flash" },
            LegendItem { color: "#ff8a5c", label: "Ischaemic retina" },
        ],
    },
    Scenario {
        id: ScenarioId::MigraineAura,
        title: "Migraine aura vs TIA / stroke (the waking half-field event)",
        short_title: "Aura vs TIA",
        tier: ScenarioTier::Plausible,
        summary: "A positive scintillating zig-zag border marches across one hemifield in both eyes (cortical spreading depression), starting slowly near fixation and accelerating outward, leaving a transient homonymous scotoma. The comparator is a sudden, maximal-at-onset dense homonymous hemianopia with no shimmer — transient in TIA, persistent in stroke. The patient woke with a homonymous half-field loss; its duration and degree of recovery are unknown and hospital records are unavailable.",
        mechanism: "Cortical spreading depression crosses primary visual cortex (V1) at ~3 mm/min; through cortical magnification (M = 17.3/(E + 0.75) mm/deg) that constant cortical speed becomes a field border E(t) = (E0 + 0.75)·e^{t·v/17.3} − 0.75 that accelerates and widens toward the periphery, with a transient negative field behind it. Because each hemisphere represents the opposite hemifield, the defect is homonymous and respects the vertical meridian. A sudden dense hemianopia without positive phenomena suggests occipital ischaemia (TIA if it resolves, infarction if it persists) and requires emergency stroke evaluation.",
        anatomy: &["v1", "visual-pathway", "optic-nerve"],
        time: TimeModel { kind: TimeKind::Episode, min: 0.0, max: 2400.0, default_t: 1080.0, unit: "min", play_speed: 60.0, label: "Episode clock (0–40 min)" },
        caveats: &[
            "Typical aura is binocular, homonymous and positive; monocular episodes several times/day and 10 years of permanent dead pixels are not explained by aura.",
            "Canonical fact for this case: the patient woke with a homonymous half-field loss; duration and degree of recovery are unknown; hospital records are unavailable.",
            "Sudden half-field loss on waking requires stroke/TIA exclusion (DWI MRI, vascular imaging, ECG/echo) regardless of a later 'aura' label.",
            "Aura lasting >60 min or with focal weakness/speech change is a red flag.",
        ],
        next_tests: &[
            "Brain MRI DWI + MRA/CTA; ECG/Holter, echo/PFO as indicated",
            "Formal visual fields during/after the event",
            "Headache diary using ICHD-3 criteria for migraine with aura",
        ],
        supports_aura_toggle: true,
        active_eye_default: Eye::OU,
        legend: &[
            LegendItem { color: "#f6b45b", label: "Scintillating border" },
            LegendItem { color: "#ff6b6b", label: "Negative scotoma" },
            LegendItem { color: "#c4a1ff", label: "Cortical spreading wave" },
        ],
    },
    Scenario {
        id: ScenarioId::Susac,
        title: "Susac syndrome / CD8+ T-cell endotheliopathy",
        short_title: "Susac / BRAO",
        tier: ScenarioTier::Plausible,
        summary: "Autoimmune microangiopathy of brain, retina and inner ear with branch retinal artery occlusions (BRAOs), microinfarcts, tinnitus and encephalopathy.",
        mechanism: "Cytotoxic CD8+ T cells adhere to microvascular endothelium, causing endothelial swelling, occlusion and small infarcts. In the retina, branch retinal artery occlusion produces a sector/altitudinal visual-field defect that respects the horizontal raphe (nerve-fibre bundle territory) but not the vertical meridian; repeated microinfarcts leave small scotomas.",
        anatomy: &["retinal-arteries", "retina", "optic-nerve", "visual-pathway"],
        time: TimeModel { kind: TimeKind::Static, min: 0.0, max: 1.0, default_t: 0.0, unit: "", play_speed: 0.0, label: "Chronic pattern" },
        caveats: &[
            "No documented BRAO on fundus/FA, no audiogram, MRI reported nondiagnostic (no corpus callosum 'snowballs').",
            "Male sex is less typical (~3:1 female predominance) but does not exclude the diagnosis.",
            "This is a hypothesis with incomplete fit, not a diagnosis.",
        ],
        next_tests: &[
            "Wide-field FA/FAF, dilated fundus exam, OCT RNFL/macula",
            "Audiogram",
            "Brain MRI contrast/FLAIR/DWI focused on corpus callosum; CSF protein/pleocytosis",
            "Neuro-ophthalmology / neuroimmunology evaluation",
        ],
        supports_aura_toggle: false,
        active_eye_default: Eye::OD,
        legend: &[
            LegendItem { color: "#67e8f9", label: "CD8+ T cells" },
            LegendItem { color: "#ffd27a", label: "BRAO occlusion / microinfarct" },
            LegendItem { color: "#94a3b8", label: "Ischaemic sector" },
        ],
    },
    Scenario {
        id: ScenarioId::Vzv,
        title: "VZV ocular disease (after the 2025 meningitis)",
        short_title: "VZV ocular",
        tier: ScenarioTier::Comparator,
        summary: "Varicella-zoster virus can cause necrotising retinitis, retinal vasculopathy/occlusion, optic neuritis and uveitis — typically acute, visible and progressive. The eye disorder here predates meningitis by a decade, so this is a comparator/modifier, not the likely cause of the chronic disease. Separately, VZV vasculopathy (TIA/stroke/TMVL months to years after zoster or VZV meningitis) is a treatable must-not-miss for the later homonymous event.",
        mechanism: "VZV reaches the eye via direct viral cytopathic injury, immune dysregulation and/or vasculopathy. The comparator shows viral particles in vitreous/retina, patchy retinal whitening/necrosis, vasculitis cuffing and vitreous haze producing dense patchy field loss. CSF VZV positivity does not prove VZV inside the retina.",
        anatomy: &["retina", "retinal-arteries", "optic-nerve", "vitreous", "iris"],
        time: TimeModel { kind: TimeKind::Static, min: 0.0, max: 1.0, default_t: 0.0, unit: "", play_speed: 0.0, label: "Acute comparator" },
        caveats: &[
            "Chronic eye disease began ~10 years before the 2025 VZV meningitis.",
            "ARN/PORN is usually visibly severe; routine exams reported nondiagnostic.",
            "CSF VZV positivity ≠ retinal VZV infection; aqueous/vitreous PCR is needed for proof.",
        ],
        next_tests: &[
            "Dilated exam, wide-field FA/FAF, OCT",
            "Aqueous/vitreous VZV PCR + antibody if active ocular inflammation",
            "Review ocular exam documented during the 2025 admission",
            "For the later homonymous event: CSF anti-VZV IgG antibody index (more sensitive than PCR late), MRI DWI + vessel-wall imaging, MRA/CTA (VZV vasculopathy)",
        ],
        supports_aura_toggle: false,
        active_eye_default: Eye::OD,
        legend: &[
            LegendItem { color: "#b48cff", label: "VZV virions" },
            LegendItem { color: "#ff8a5c", label: "Retinal whitening / necrosis" },
            LegendItem { color: "#cfe3f5", label: "Vitreous haze" },
        ],
    },
    Scenario {
        id: ScenarioId::Immune,
        title: "Post-infectious immune / viral-protein photoreceptor injury",
        short_title: "Immune hypothesis",
        tier: ScenarioTier::Speculative,
        summary: "Hypothesis: persistent viral proteins or retinal antigens provoke antibody/T-cell attack on rods and cones, producing shimmering photopsias and multifocal tiny scotomas that slowly enlarge over years.",
        mechanism: "In this speculative model, immune effectors (antibodies, CD8+ T cells, microglia) recognize antigens on photoreceptors/RPE. Removing the 'flagged' cells creates patchy outer-retinal loss; the inflammation generates shimmer/photopsia. No antibody, ERG, FAF or outer-retinal OCT data exist to support this in the patient.",
        anatomy: &["retina", "rpe", "fovea", "choroid"],
        time: TimeModel { kind: TimeKind::Year, min: 2014.0, max: 2026.0, default_t: 2026.0, unit: "year", play_speed: 0.55, label: "Accumulation year" },
        caveats: &[
            "Speculative mechanism; no anti-retinal antibody, ERG/mfERG, FAF or outer-retinal OCT data.",
            "Onset predates both COVID and VZV; a trigger could at most modify a pre-existing process.",
            "Shimmer is represented schematically.",
        ],
        next_tests: &[
            "Anti-retinal / anti-RPE antibody panel",
            "mfERG + ISCEV full-field ERG + EOG/VEP",
            "Quantitative fundus autofluorescence and high-resolution outer-retinal OCT",
            "Genetic retinal dystrophy panel",
        ],
        supports_aura_toggle: false,
        active_eye_default: Eye::OD,
        legend: &[
            LegendItem { color: "#f6b45b", label: "Immune effectors" },
            LegendItem { color: "#ffb866", label: "Photoreceptor loss" },
            LegendItem { color: "#ffe9b0", label: "Photopsia / shimmer" },
        ],
    },
    Scenario {
        id: ScenarioId::Mitochondrial,
        title: "Metabolic / mitochondrial energy failure",
        short_title: "Mitochondrial",
        tier: ScenarioTier::Speculative,
        summary: "Hypothesis: the metabolically demanding outer retina/RPE fails when mitochondrial ATP production is impaired. In MIDD / m.3243A>G the pattern is perifoveal RPE atrophy with ring or paracentral scotomas around a spared fovea; the same variant causes MELAS (stroke-like episodes with hemianopia, hearing loss, migraine), so it should not be dismissed here.",
        mechanism: "Photoreceptors and RPE consume enormous oxygen and ATP. In this simplified teaching model, energy failure dims a perifoveal ring of outer retina (MIDD-type pattern dystrophy) with diurnal fluctuation and shimmer. A cecocentral scotoma would instead indicate a mitochondrial optic neuropathy (LHON pattern). Focal scattered unilateral lesions are less typical; no metabolic or genetic data exist in the case.",
        anatomy: &["retina", "rpe", "fovea", "choroid"],
        time: TimeModel { kind: TimeKind::Day, min: 0.0, max: 86400.0, default_t: 28800.0, unit: "hour", play_speed: 4800.0, label: "Time of day (0–24 h)" },
        caveats: &[
            "No documented hypoglycaemia, lactate/pyruvate abnormality or mitochondrial features — but hearing loss, migraine and a stroke-like hemianopia would all fit MELAS, so test rather than dismiss.",
            "Usually bilateral/symmetric; focal scattered lesions are less typical.",
            "Speculative teaching model, not evidence about this patient.",
        ],
        next_tests: &[
            "m.3243A>G testing (urine sediment/buccal more sensitive than blood); audiogram; glucose/HbA1c",
            "FAF/OCT for perifoveal RPE atrophy; lactate/pyruvate",
            "OCT-A/FA to distinguish ischaemia from metabolic pattern",
        ],
        supports_aura_toggle: false,
        active_eye_default: Eye::OU,
        legend: &[
            LegendItem { color: "#4fd1c5", label: "Energy deficit" },
            LegendItem { color: "#67e8f9", label: "ATP / flow pulse" },
            LegendItem { color: "#ffb866", label: "Perifoveal ring scotoma" },
        ],
    },
    Scenario {
        id: ScenarioId::Infectious,
        title: "Bacterial / viral retinitis comparator",
        short_title: "Bacteria / virus",
        tier: ScenarioTier::Comparator,
        summary: "Teaching comparator for how pathogens cloud and destroy sight: bacterial endophthalmitis fills the vitreous with bacteria and inflammatory cells, while viral retinitis (CMV, toxoplasma is parasitic, HSV/VZV) creates patchy retinal necrosis. Acute, painful, red eye with dense haze and vision loss.",
        mechanism: "Bacteria proliferate in the vitreous (endophthalmitis) triggering neutrophils, fibrin and exudate that block light (diffuse haze) and damage the retina. Viral retinitis causes full-thickness retinal necrosis and vasculitis. Both are ophthalmic emergencies and look nothing like a 10-year indolent scotoma story — included to understand how infection affects sight.",
        anatomy: &["vitreous", "retina", "choroid", "retinal-arteries", "iris"],
        time: TimeModel { kind: TimeKind::Static, min: 0.0, max: 1.0, default_t: 0.0, unit: "", play_speed: 0.0, label: "Acute comparator" },
        caveats: &[
            "Not documented in this patient — teaching comparator only.",
            "Toxoplasmosis is a parasite, not a bacterium or virus; shown in the same 'infectious retinitis' family.",
            "If truly present, this is an emergency requiring ophthalmology and intravitreal therapy.",
        ],
        next_tests: &["Urgent ophthalmology exam", "Aqueous/vitreous tap for PCR and culture", "Blood cultures and systemic workup as indicated"],
        supports_aura_toggle: false,
        active_eye_default: Eye::OD,
        legend: &[
            LegendItem { color: "#ff8f6b", label: "Bacteria / neutrophils" },
            LegendItem { color: "#b48cff", label: "Viral particles" },
            LegendItem { color: "#cfe3f5", label: "Vitreous exudate" },
        ],
    },
];

pub fn scenario_by_id(id: ScenarioId) -> &'static Scenario {
    SCENARIOS
        .iter()
        .find(|s| s.id == id)
        .expect("catalog contains every ScenarioId")
}

pub fn scenario_index(id: ScenarioId) -> usize {
    SCENARIOS.iter().position(|s| s.id == id).unwrap_or(0)
}

pub fn scenario_by_str(id: &str) -> Option<&'static Scenario> {
    ScenarioId::parse(id).map(scenario_by_id)
}

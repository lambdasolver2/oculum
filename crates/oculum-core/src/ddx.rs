//! Differential-diagnosis decision tree and flash-pathophysiology teaching data.
//!
//! This is educational clinical reasoning, not a diagnostic engine: the tree links a small set of
//! simple history questions to mechanistic domain areas (autoimmune, blood/vascular, viral,
//! cancer-associated antibody, bacterial, genetic and cortical/mechanical comparators) and names
//! the tests that would discriminate between them.

/// Broad mechanistic domain used to colour the decision tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DdxDomain {
    Autoimmune,
    BloodVascular,
    Virus,
    CancerAntibody,
    Bacteria,
    Genetics,
    CorticalMechanical,
}

impl DdxDomain {
    pub const ALL: [DdxDomain; 7] = [
        DdxDomain::Autoimmune,
        DdxDomain::BloodVascular,
        DdxDomain::Virus,
        DdxDomain::CancerAntibody,
        DdxDomain::Bacteria,
        DdxDomain::Genetics,
        DdxDomain::CorticalMechanical,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            DdxDomain::Autoimmune => "autoimmune",
            DdxDomain::BloodVascular => "blood",
            DdxDomain::Virus => "virus",
            DdxDomain::CancerAntibody => "cancer",
            DdxDomain::Bacteria => "bacteria",
            DdxDomain::Genetics => "genetics",
            DdxDomain::CorticalMechanical => "cortical",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            DdxDomain::Autoimmune => "Autoimmune",
            DdxDomain::BloodVascular => "Blood & vascular",
            DdxDomain::Virus => "Virus",
            DdxDomain::CancerAntibody => "Cancer & antibody",
            DdxDomain::Bacteria => "Bacteria",
            DdxDomain::Genetics => "Genetics",
            DdxDomain::CorticalMechanical => "Cortical & mechanical",
        }
    }

    pub const fn short(self) -> &'static str {
        match self {
            DdxDomain::Autoimmune => "IMMUNE",
            DdxDomain::BloodVascular => "BLOOD",
            DdxDomain::Virus => "VIRUS",
            DdxDomain::CancerAntibody => "ANTIBODY",
            DdxDomain::Bacteria => "BACTERIA",
            DdxDomain::Genetics => "GENETIC",
            DdxDomain::CorticalMechanical => "CORTEX/MECH",
        }
    }

    pub const fn color(self) -> &'static str {
        match self {
            DdxDomain::Autoimmune => "#6d44b5",
            DdxDomain::BloodVascular => "#b42318",
            DdxDomain::Virus => "#2574b3",
            DdxDomain::CancerAntibody => "#a56410",
            DdxDomain::Bacteria => "#157a3c",
            DdxDomain::Genetics => "#0f7f8f",
            DdxDomain::CorticalMechanical => "#64748b",
        }
    }
}

/// One branch of the visual decision tree (a simple pattern from the history).
#[derive(Clone, Copy, Debug)]
pub struct DdxLane {
    pub id: &'static str,
    pub step: &'static str,
    pub title: &'static str,
    pub question: &'static str,
    pub pattern: &'static str,
    pub summary: &'static str,
    pub categories: &'static [DdxDomain],
    pub color: &'static str,
}

pub const DDX_LANES: [DdxLane; 3] = [
    DdxLane {
        id: "episodic-monocular",
        step: "A",
        title: "Episodic · one eye · positive shimmer",
        question: "Do the flashes happen in ONE eye, last minutes, and look like sparkles, streaks or a shimmering border?",
        pattern: "Monocular · transient · positive",
        summary: "A monocular phenomenon points to the retina, choroid or optic nerve before the chiasm. In this patient: transient shimmer described as monocular (not yet verified by a cover test), several times a day, 5–10 minutes — recurrent transient monocular vision loss is a stroke-equivalent until embolic, thrombophilic and carotid causes are excluded.",
        categories: &[DdxDomain::BloodVascular, DdxDomain::CorticalMechanical, DdxDomain::Autoimmune],
        color: "#b42318",
    },
    DdxLane {
        id: "stepwise-scotomas",
        step: "B",
        title: "Stepwise · one eye · fixed dark spots",
        question: "Are there persistent 'dead pixels' or grey patches in ONE eye that accumulate or remain over months to years?",
        pattern: "Monocular · persistent / stepwise · negative",
        summary: "Fixed monocular scotomas localise to the retina, retinal pigment epithelium or optic nerve. A 10-year stepwise course is not typical for a single stroke or one-time exposure.",
        categories: &[DdxDomain::Autoimmune, DdxDomain::Genetics, DdxDomain::CancerAntibody, DdxDomain::Virus, DdxDomain::Bacteria, DdxDomain::BloodVascular],
        color: "#2574b3",
    },
    DdxLane {
        id: "homonymous-sudden",
        step: "C",
        title: "Sudden · both eyes · same side (homonymous)",
        question: "Did half of the vision disappear suddenly in BOTH eyes on the same side?",
        pattern: "Homonymous · sudden · negative field loss",
        summary: "A homonymous defect respecting the vertical meridian localises behind the chiasm (optic tract, radiation or V1). Sudden loss without shimmer is a stroke/TIA emergency until excluded — transient if TIA, persistent if stroke. In this patient: the patient woke with a homonymous half-field loss; duration and degree of recovery are unknown; hospital records are unavailable.",
        categories: &[DdxDomain::BloodVascular, DdxDomain::CorticalMechanical, DdxDomain::CancerAntibody, DdxDomain::Genetics, DdxDomain::Autoimmune, DdxDomain::Virus, DdxDomain::Bacteria],
        color: "#a56410",
    },
];

/// Detailed educational card for one mechanistic domain area.
#[derive(Clone, Copy, Debug)]
pub struct DdxCategory {
    pub domain: DdxDomain,
    pub title: &'static str,
    pub tagline: &'static str,
    pub mechanism: &'static str,
    pub diseases: &'static [&'static str],
    pub ask: &'static [&'static str],
    pub tests: &'static [&'static str],
    pub patient_fit: &'static str,
    pub caveat: &'static str,
    pub scenario: Option<&'static str>,
    pub atlas_structure: Option<&'static str>,
}

pub const DDX_CATEGORIES: [DdxCategory; 7] = [
    DdxCategory {
        domain: DdxDomain::Autoimmune,
        title: "Autoimmune & immune-mediated",
        tagline: "Immune attack on retina, optic nerve or brain",
        mechanism: "Loss of immune tolerance lets T cells or antibodies injure retinal neurons, photoreceptors, RPE, optic nerve or small vessels. Damage can be focal (susac-like branch occlusions), diffuse outer retinopathy, or part of a systemic syndrome with hearing, brain or spinal-cord involvement.",
        diseases: &[
            "Susac syndrome — CD8+ T-cell endotheliopathy causing branch retinal artery occlusions, hearing loss and encephalopathy",
            "MOG/AQP4 antibody optic neuritis; autoimmune retinopathy / AZOOR",
            "Sarcoidosis, Behçet and other uveitic syndromes",
        ],
        ask: &[
            "Any hearing loss, tinnitus, vertigo or confusion (Susac)?",
            "Pain on eye movement, washed-out colour or a pupil that reacts poorly?",
            "Mouth/genital ulcers, rash, joint pain, dry eyes or other autoimmune disease?",
        ],
        tests: &[
            "OCT macula + OCT-A, fundus autofluorescence, ERG/EOG",
            "MRI brain/orbits and AQP4/MOG antibodies only if the phenotype fits",
            "Lumbar puncture when CNS signs are present; neuro-ophthalmology / immunology review",
        ],
        patient_fit: "Plausible for the stepwise scotomas and stepwise immune hypothesis, and Susac-like branch occlusions could explain sector loss. But there is no documented hearing loss, encephalopathy, pain on eye movement, or confirmed branch occlusion on imaging.",
        caveat: "Autoimmune is a category of mechanisms, not a diagnosis; antibody tests have false positives and must follow a compatible phenotype.",
        scenario: Some("susac"),
        atlas_structure: Some("retina"),
    },
    DdxCategory {
        domain: DdxDomain::BloodVascular,
        title: "Blood, vascular & migraine–vasospasm",
        tagline: "Perfusion failure, constriction, occlusion or stroke",
        mechanism: "The retina has two supplies: the central retinal artery for the inner retina and the choroid for the outer retina. Transient constriction (vasospasm) fires retinal cells briefly — positive shimmer — while persistent occlusion kills tissue and leaves a negative scotoma. Behind the chiasm, emboli or thrombus in V1/optic radiation cause sudden homonymous hemianopia.",
        diseases: &[
            "Embolic / crescendo transient monocular vision loss: carotid or vertebral dissection, PFO/cardiac embolism, antiphospholipid syndrome and thrombophilia",
            "VZV vasculopathy after zoster or VZV meningitis (treatable: IV aciclovir + steroids); carotid low flow (positional or light-induced dimming)",
            "Retinal migraine / arteriolar vasospasm (diagnosis of exclusion, ICHD-3 1.2.4); CRAO / BRAO / PAMM; Susac microangiopathy; sickle cell, hyperviscosity, Purtscher-like retinopathy",
            "Occipital TIA or ischaemic stroke; PRES and hypertensive retinopathy",
        ],
        ask: &[
            "Was the loss sudden and painless? Is it monocular or homonymous?",
            "Vascular risk factors: blood pressure, diabetes, smoking, atrial fibrillation, clotting disorders?",
            "Migraine history, pregnancy/post-partum, vasoactive drugs?"
        ],
        tests: &[
            "Urgent stroke-equivalent work-up: CTA or MRA arch-to-vertex incl. dissection; ECG + prolonged rhythm monitoring; TTE with bubble study (PFO)",
            "FBC, ESR/CRP, glucose, lipids; antiphospholipid antibodies (lupus anticoagulant, anticardiolipin, anti-β2GPI — repeat at 12 weeks), thrombophilia screen, homocysteine, syphilis serology",
            "MRI brain with DWI/SWI + vessel-wall sequence; CSF anti-VZV IgG antibody index if VZV vasculopathy is possible; dilated fundus, registered OCT/OCT-A, FA",
        ],
        patient_fit: "The transient monocular episodes have three co-equal candidate mechanisms until tested — embolic/thrombophilic TMVL, vasospasm and outer retinopathy — and the vascular ones must be worked up first. Separately, the patient woke with a homonymous half-field loss; duration and degree of recovery are unknown; hospital records are unavailable — a TIA/stroke red flag, with VZV vasculopathy (after the VZV meningitis) and antiphospholipid syndrome as treatable must-not-miss causes. A normal OCT/OCT-A argues against repeated retinal infarcts as the source of the 10 years of stepwise 'dead pixels'.",
        caveat: "Vasospasm is a diagnosis of exclusion and is rarely captured unless imaging happens during an attack; any sudden homonymous loss — even if it resolves — needs emergency assessment.",
        scenario: Some("vasospasm"),
        atlas_structure: Some("retinal-arteries"),
    },
    DdxCategory {
        domain: DdxDomain::Virus,
        title: "Viral & post-viral",
        tagline: "VZV, HSV, CMV and post-infectious immune injury",
        mechanism: "Herpesviruses can reach the retina during reactivation or meningitis, producing necrotising retinitis or occlusive vasculitis. Even after the virus is controlled, persistent viral proteins or cross-reactive immune responses may drive outer-retinal inflammation and photoreceptor/RPE loss.",
        diseases: &[
            "VZV vasculopathy — TIA, stroke or TMVL months to years after zoster or VZV meningitis; treatable with IV aciclovir + steroids",
            "VZV retinitis / acute retinal necrosis (ARN); VZV meningitis-associated eye disease",
            "HSV and CMV retinitis (CMV in immunocompromised hosts)",
            "Post-infectious immune-mediated outer retinopathy",
        ],
        ask: &[
            "Recent shingles, cold sores, fever, severe headache or neck stiffness?",
            "Known VZV meningitis, immunosuppression, transplant or HIV risk?",
            "New floaters, photophobia, eye pain or pain with eye movement?"
        ],
        tests: &[
            "Dilated fundus exam with scleral depression; wide-field imaging; OCT and FAF",
            "Aqueous/vitreous PCR for VZV, HSV, CMV when retinitis is suspected",
            "For ischaemic events after VZV: CSF anti-VZV IgG antibody index (more sensitive than PCR late), MRI DWI + vessel-wall imaging, MRA/CTA",
            "HIV testing when indicated; lumbar puncture if meningitis or CNS involvement is suspected",
        ],
        patient_fit: "VZV meningitis in 2025 is documented, so VZV vasculopathy is a treatable must-not-miss for the later homonymous half-field event, and viral or post-viral injury is plausible around the newer spots. It does not explain the decade of stepwise scotomas that began long before.",
        caveat: "No ocular PCR, aqueous sample, CSF antibody index or acute-phase retinal examination exists in this narrative; the link remains a hypothesis to be tested, not dismissed.",
        scenario: Some("vzv"),
        atlas_structure: Some("retina"),
    },
    DdxCategory {
        domain: DdxDomain::CancerAntibody,
        title: "Cancer-associated antibody (paraneoplastic)",
        tagline: "A tumour triggers antibodies that cross-react with retina or optic nerve",
        mechanism: "A systemic tumour expresses proteins shared with retinal or optic-nerve cells. The immune response against the tumour also attacks photoreceptors, bipolar cells or ganglion cells, often causing bilateral, subacute visual loss before the cancer is found.",
        diseases: &[
            "Cancer-associated retinopathy (CAR) — recoverin, α-enolase; often small-cell lung cancer",
            "Melanoma-associated retinopathy (MAR) — TRPM1; night blindness and shimmering lights",
            "Paraneoplastic optic neuropathy / CRMP5; bilateral diffuse uveal melanocytic proliferation",
        ],
        ask: &[
            "Weight loss, night sweats, chronic cough, smoking history, breast or skin lesion?",
            "Rapidly progressive night blindness, photosensitivity or shimmering lights in BOTH eyes?",
            "Known cancer, or new changing mole / dark skin spot?"
        ],
        tests: &[
            "OCT, FAF, full-field and multifocal ERG (often bilateral cone/bipolar dysfunction)",
            "Antiretinal antibody panel — only when the clinical picture fits; results need expert interpretation",
            "Age-appropriate cancer screening (CT chest/abdomen/pelvis, mammography, skin exam) with oncology",
        ],
        patient_fit: "A paraneoplastic retinopathy is usually bilateral and subacute, whereas the patient describes asymmetric monocular 'dead pixels' accumulating over a decade. It stays on the list because effective treatment depends on finding a tumour early.",
        caveat: "Antibody panels are specialised and not routine; a negative panel does not exclude paraneoplastic disease, and a positive low-titre antibody can be non-specific.",
        scenario: Some("immune"),
        atlas_structure: Some("retina"),
    },
    DdxCategory {
        domain: DdxDomain::Bacteria,
        title: "Bacterial & spirochaetal",
        tagline: "Syphilis, Bartonella, TB and Lyme — the great imitators",
        mechanism: "Bacteria can infect the eye directly or trigger immune complexes that inflame retinal vessels, choroid, optic nerve or vitreous. Ocular syphilis in particular can mimic almost any inflammatory eye disease and may present with uveitis, neuroretinitis or chorioretinitis.",
        diseases: &[
            "Ocular syphilis (uveitis, neuroretinitis, chorioretinitis, optic neuritis)",
            "Cat-scratch disease (Bartonella henselae) — neuroretinitis, focal retinitis",
            "Tuberculosis, Lyme disease, Whipple disease (rare ocular involvement)",
        ],
        ask: &[
            "Exposure to cats/kittens, ticks, unpasteurised dairy, or travel to endemic areas?",
            "Genital ulcer or rash, fever, weight loss, chronic cough or night sweats?",
            "Immunosuppression, injection drug use, or new sex partner / STI history?"
        ],
        tests: &[
            "Treponemal + non-treponemal syphilis serology (EIA/TPPA + RPR/VDRL) and HIV testing",
            "Bartonella serology/PCR if cat exposure; IGRA and chest imaging if TB is possible",
            "CSF examination if neurosyphilis or CNS infection is suspected; treat the infection, not just the eye",
        ],
        patient_fit: "No bacterial trigger is described in the narrative. Chronic stepwise monocular scotomas over 10 years would be unusual for untreated ocular syphilis or Bartonella, which tend to be active and inflammatory rather than silent.",
        caveat: "Serology can be falsely negative early; Lyme serology is over-ordered and has low specificity without a compatible exposure and syndrome.",
        scenario: Some("infectious"),
        atlas_structure: Some("choroid"),
    },
    DdxCategory {
        domain: DdxDomain::Genetics,
        title: "Genetic & mitochondrial",
        tagline: "Inherited retinal dystrophies and mitochondrial disease",
        mechanism: "Pathogenic variants in photoreceptor, RPE, mitochondrial or metabolic genes cause progressive retinal degeneration, often beginning in childhood or young adulthood. Mitochondrial DNA is inherited maternally and can produce stroke-like episodes (including homonymous hemianopia) plus retinal or optic-nerve involvement (MELAS).",
        diseases: &[
            "Retinitis pigmentosa, cone-rod dystrophy, Stargardt disease, Best disease",
            "MELAS / MIDD (m.3243A>G): stroke-like occipital episodes with hemianopia, migraine, hearing loss, diabetes, perifoveal pattern dystrophy with ring/paracentral scotomas",
            "Wolfram syndrome (DIDMOAD), X-linked retinoschisis and other monogenic syndromes",
        ],
        ask: &[
            "Family history — especially maternal inheritance, consanguinity or childhood visual problems?",
            "Night blindness, poor colour vision, photosensitivity or slowly worsening peripheral vision?",
            "Hearing loss, diabetes, seizures, stroke-like episodes or developmental delay?"
        ],
        tests: &[
            "Pedigree and family eye examinations; OCT, FAF, full-field and multifocal ERG, kinetic visual fields",
            "Genetic testing via a retinal dystrophy panel; m.3243A>G testing on urine sediment or buccal cells (blood may miss low heteroplasmy); audiogram",
            "Clinical genetics and neuro-metabolic referral when systemic features are present",
        ],
        patient_fit: "An inherited retinal dystrophy fits asymmetric scattered 'dead pixels' poorly, but MELAS/m.3243A>G should NOT be dismissed: it links a stroke-like homonymous event that may recover, migraine, hearing symptoms (tinnitus without an audiogram) and a perifoveal maculopathy. An audiogram, FAF and urine m.3243A>G testing would answer this branch.",
        caveat: "Genetic testing can find variants of uncertain significance; results need a clinical geneticist and should not be over-interpreted.",
        scenario: Some("mitochondrial"),
        atlas_structure: Some("retina"),
    },
    DdxCategory {
        domain: DdxDomain::CorticalMechanical,
        title: "Cortical aura & eye mechanics",
        tagline: "Migraine spreading depression and vitreoretinal traction",
        mechanism: "Cortical spreading depression is a slow self-propagating wave of neuronal/glial depolarisation across V1 followed by suppression, producing a positive scintillating border that marches outward and leaves a temporary negative scotoma. Vitreoretinal traction is mechanical: the vitreous pulls on peripheral retina and triggers brief monocular arc flashes.",
        diseases: &[
            "Migraine aura / cortical spreading depression — binocular, homonymous zig-zag border that starts near fixation and accelerates outward (constant ~3 mm/min across V1), 5–60 min",
            "Vitreoretinal traction / posterior vitreous detachment — brief monocular arc flashes in the temporal visual field (traction on the nasal peripheral retina), often with floaters",
            "Occipital seizure (brief coloured circles in the contralateral hemifield) or TIA/stroke comparator — sudden homonymous loss without a shimmering border (resolves in TIA, persists in stroke)",
        ],
        ask: &[
            "Are the lines seen by BOTH eyes in the same half of vision? Do they zig-zag and expand?",
            "Did new floaters, a curtain or a shadow appear? Any eye trauma or high myopia?",
            "How long do episodes last, and is there a migraine or seizure history?"
        ],
        tests: &[
            "Clinical description and visual-field testing (static and kinetic); drawing what the patient sees is diagnostic",
            "Dilated fundus examination with scleral depression and macular OCT to exclude tear/detachment",
            "Urgent stroke imaging for any sudden homonymous loss, even if it resolved; EEG/neuroimaging if seizure is suspected",
        ],
        patient_fit: "Migraine aura is an important comparator but does NOT unify the story: 10 years of fixed monocular scotomas and shimmer described as monocular, 5–10 minutes, several times a day point to the eye; and the patient woke with a homonymous half-field loss; duration and degree of recovery are unknown; hospital records are unavailable. Aura is a diagnosis to reach after ischaemia is excluded, not before.",
        caveat: "Never label sudden half-vision loss as 'just another aura' without emergency assessment; vitreoretinal traction is not a cause of fixed scotomas.",
        scenario: Some("migraine-aura"),
        atlas_structure: Some("v1"),
    },
];

/// Mechanism cards for the dedicated flash-pathophysiology simulation tab.
#[derive(Clone, Copy, Debug)]
pub struct FlashMechanism {
    pub id: &'static str,
    pub title: &'static str,
    pub short: &'static str,
    pub domain: DdxDomain,
    pub trigger: &'static str,
    pub retina_step: &'static str,
    pub pathway_step: &'static str,
    pub cortex_step: &'static str,
    pub perception_step: &'static str,
    pub pathway: &'static [&'static str],
    pub why: &'static str,
    pub clue: &'static str,
    pub caveat: &'static str,
    pub scenario: Option<&'static str>,
    pub tia: bool,
    pub atlas_structure: &'static str,
    pub color: &'static str,
}

pub const FLASH_MECHANISMS: [FlashMechanism; 4] = [
    FlashMechanism {
        id: "vasospasm",
        title: "Retinal vasospasm — candidate mechanism for the patient's shimmer episodes",
        short: "Retinal vasospasm",
        domain: DdxDomain::BloodVascular,
        trigger: "Hypothesis: a branch arteriole of the central retinal artery — in this simulation the inferotemporal arteriole, which supplies inferior retina and therefore the SUPERIOR paracentral field — constricts transiently, reducing blood flow to a patch of inner retina.",
        retina_step: "Ischaemic inner-retinal neurons may depolarise and fire briefly before falling silent — a positive burst is hypothesised but unproven (ischaemic TMVL is predominantly negative). Silent tissue produces the negative scotoma.",
        pathway_step: "The signal travels from that eye's retina → optic nerve → optic chiasm → optic tract → lateral geniculate nucleus → optic radiation → primary visual cortex (V1). Because the input is from one eye, the phenomenon is monocular.",
        cortex_step: "V1 receives a monocular, spatially localised burst and maps it to the visual field of that eye (the right eye is worse in this patient).",
        perception_step: "Several times a day for 5–10 minutes: shimmering, bright spots or a flashing border in one eye (in the simulation: the superior paracentral field), sometimes leaving a tiny fixed dark spot afterwards.",
        pathway: &["Retina (spasm)", "Optic nerve", "Chiasm", "Optic tract", "LGN", "V1"],
        why: "Transient ischaemic depolarisation creates a POSITIVE visual experience (light/shimmer). Tissue that fails to conduct creates a NEGATIVE scotoma. Both can coexist when the spasm is incomplete or leaves a small infarct.",
        clue: "The patient describes transient disturbances as monocular (unverified), several per day, 5–10 minutes, with shimmering/bright spots and OD worse. Duration does not separate retina from cortex (aura lasts 5–60 min); only a cover test does.",
        caveat: "One of three co-equal candidates (with embolic/thrombophilic TMVL and outer retinopathy). It is a diagnosis of exclusion: the urgent TMVL work-up (arch-to-vertex CTA/MRA, rhythm monitoring, bubble echo, antiphospholipid and thrombophilia tests) comes first, and proof requires capturing an attack with OCT-A, fluorescein angiography or field testing.",
        scenario: Some("vasospasm"),
        tia: false,
        atlas_structure: "retinal-arteries",
        color: "#b42318",
    },
    FlashMechanism {
        id: "cortical-csd",
        title: "Cortical spreading depression — migraine aura comparator",
        short: "Cortical aura (CSD)",
        domain: DdxDomain::CorticalMechanical,
        trigger: "A self-propagating wave of neuronal and glial depolarisation begins in V1, usually without any retinal lesion.",
        retina_step: "The eyes, retina and optic nerves are normal. The visual signal reaches the cortex unchanged; the phenomenon is generated in the brain.",
        pathway_step: "Both eyes project to V1; each occipital hemisphere represents the opposite visual hemifield. The patient therefore sees the same event in BOTH eyes on the SAME side (homonymous), respecting the vertical meridian.",
        cortex_step: "The depolarisation wave crawls across the cortical surface at a roughly constant ~3 mm/min. Because cortical magnification is high at the fovea and falls with eccentricity (M ≈ 17.3/(E + 0.75) mm/deg), the field border follows E(t) = (E0 + 0.75)·e^{t·v/17.3} − 0.75: slow near fixation, accelerating and widening toward the periphery. Behind it, cortical suppression causes a negative scotoma.",
        perception_step: "A scintillating zig-zag border (fortification spectrum) starts near fixation and expands at an accelerating rate over ~20–30 minutes (ICHD-3: 5–60 min), leaving a transient grey/blank area behind it, then resolves. It is binocular and homonymous.",
        pathway: &["V1 (CSD wave)", "Visual association cortex", "Both eyes · same hemifield"],
        why: "Cortical spreading depression explains the positive expanding zig-zag border and its march; it does NOT explain a decade of fixed monocular 'dead pixels', and a homonymous defect that does not resolve is not aura.",
        clue: "The patient's shimmer described as monocular does not fit typical aura (though its 5–10 minute duration does). For the half-field event, the patient woke with a homonymous half-field loss; duration and degree of recovery are unknown; hospital records are unavailable — waking with it hides any march. Treat aura as a comparator and a potential red herring, never as a blanket explanation.",
        caveat: "Aura lasting >60 minutes, negative-only or maximal-at-onset homonymous loss, or a defect that persists, is a red flag for stroke/TIA and requires emergency evaluation. This is the TIA/stroke contrast used in Vision Lab.",
        scenario: Some("migraine-aura"),
        tia: false,
        atlas_structure: "v1",
        color: "#6d44b5",
    },
    FlashMechanism {
        id: "vitreoretinal",
        title: "Vitreoretinal traction — mechanical photopsia",
        short: "Vitreoretinal traction",
        domain: DdxDomain::CorticalMechanical,
        trigger: "The vitreous gel pulls on the NASAL peripheral retina at the vitreous base, especially during a posterior vitreous detachment.",
        retina_step: "Mechanical stretch directly depolarises retinal photoreceptors and neurons, producing a brief flash without ischaemia or a spreading wave.",
        pathway_step: "The mechanically evoked signal follows the normal visual pathway from the affected eye to V1; it is strictly monocular.",
        cortex_step: "Because the retinal image is inverted and reversed, a signal from the NASAL peripheral retina is mapped by V1 to the TEMPORAL visual field of that eye — the flash is seen in the temporal periphery.",
        perception_step: "A brief spark, arc or ring of light in the temporal (outer) periphery of ONE eye's visual field, often when moving the eye or in dim light; may be accompanied by new floaters or a dark curtain if a retinal tear progresses.",
        pathway: &["Vitreoretinal traction", "Retina", "Optic nerve", "LGN → V1"],
        why: "Mechanical depolarisation is brief and monocular, unlike the 5–10 minute shimmering episodes the patient reports; a fixed dark spot persists only if the retina tears or detaches, which is a clinical emergency.",
        clue: "Not documented in this narrative. New floaters, flashes plus a curtain would prompt same-day dilated fundus examination and OCT.",
        caveat: "This is a comparator for monocular positive phenomena; it does not explain stepwise scotomas or homonymous field loss.",
        scenario: Some("healthy"),
        tia: false,
        atlas_structure: "vitreous",
        color: "#64748b",
    },
    FlashMechanism {
        id: "occipital-tia",
        title: "Occipital TIA / stroke — the must-not-miss reading of the waking half-field event",
        short: "Occipital TIA / stroke",
        domain: DdxDomain::BloodVascular,
        trigger: "An embolus or thrombus reduces blood flow to the occipital cortex or optic radiation.",
        retina_step: "The retina and optic nerves are normal; the failing tissue is cortical or retro-chiasmal.",
        pathway_step: "Left V1 / optic radiation → right homonymous hemifield; right V1 / optic radiation → left homonymous hemifield. Both eyes lose the same side of vision.",
        cortex_step: "Ischaemic neurons cannot respond, so there is negative field loss without any positive shimmer.",
        perception_step: "Sudden, painless, maximal-at-onset homonymous hemianopia with no zig-zag border and no march. A TIA resolves (by definition); a stroke persists. Sudden half-vision loss is a stroke emergency until excluded.",
        pathway: &["Occipital cortex", "Posterior cerebral artery", "Homonymous hemifield"],
        why: "Negative onset at maximum, without shimmer or march, separates ischaemia from migraine aura; persistence then separates stroke from TIA. In young adults look for dissection, PFO, antiphospholipid syndrome/thrombophilia, VZV vasculopathy and MELAS-type stroke-like episodes.",
        clue: "Canonical fact: the patient woke with a homonymous half-field loss; duration and degree of recovery are unknown; hospital records are unavailable. The patient later called it a migraine aura. Waking with a homonymous loss removes the onset time and any chance of seeing a march, so it is treated as ischaemic until imaging and records say otherwise.",
        caveat: "This is the serious comparator in the case; it does not prove stroke either. Emergency assessment (stroke team, MRI with DWI, arch-to-vertex vascular imaging, rhythm monitoring, bubble echo) is required in real life.",
        scenario: Some("migraine-aura"),
        tia: true,
        atlas_structure: "v1",
        color: "#a56410",
    },
];

pub fn flash_mechanism(index: usize) -> &'static FlashMechanism {
    &FLASH_MECHANISMS[index.min(FLASH_MECHANISMS.len() - 1)]
}

pub fn ddx_category(domain: DdxDomain) -> &'static DdxCategory {
    DDX_CATEGORIES
        .iter()
        .find(|c| c.domain == domain)
        .unwrap_or(&DDX_CATEGORIES[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ddx_domains_cover_the_requested_areas_and_are_unique() {
        let mut ids = std::collections::BTreeSet::new();
        for d in DdxDomain::ALL {
            assert!(ids.insert(d.id()));
            assert!(!d.label().is_empty());
            assert!(d.color().starts_with('#'));
        }
        for need in ["autoimmune", "blood", "virus", "cancer", "bacteria", "genetics"] {
            assert!(ids.contains(need), "missing domain {need}");
        }
        assert_eq!(DDX_CATEGORIES.len(), 7);
        for c in &DDX_CATEGORIES {
            assert!(!c.mechanism.is_empty());
            assert!(!c.tests.is_empty());
            assert!(!c.ask.is_empty());
            assert!(!c.diseases.is_empty());
            assert!(!c.caveat.is_empty());
        }
    }

    #[test]
    fn tree_lanes_and_flash_mechanisms_are_complete() {
        assert_eq!(DDX_LANES.len(), 3);
        for lane in &DDX_LANES {
            assert!(!lane.question.is_empty());
            assert!(!lane.categories.is_empty());
        }
        for lane in &DDX_LANES {
            for d in lane.categories {
                assert!(DDX_CATEGORIES.iter().any(|c| c.domain == *d));
            }
        }
        for (i, m) in FLASH_MECHANISMS.iter().enumerate() {
            assert_eq!(flash_mechanism(i).id, m.id);
            assert!(!m.pathway.is_empty());
            assert!(!m.why.is_empty());
            assert!(!m.clue.is_empty());
            assert!(!m.caveat.is_empty());
        }
        let vaso = flash_mechanism(0);
        assert!(vaso.pathway_step.contains("monocular") || vaso.perception_step.contains("one eye"));
        let csd = flash_mechanism(1);
        assert!(csd.pathway_step.contains("homonymous"));
    }

    #[test]
    fn half_field_event_and_flash_geometry_are_consistent() {
        // One canonical fact: duration and recovery of the homonymous event are unknown.
        let lane_c = DDX_LANES.iter().find(|l| l.id == "homonymous-sudden").unwrap();
        assert!(!lane_c.question.contains("stay that way"));
        assert!(lane_c.summary.contains("duration and degree of recovery are unknown"));
        assert!(!lane_c.pattern.contains("persistent"));
        let tia = FLASH_MECHANISMS.iter().find(|m| m.id == "occipital-tia").unwrap();
        assert!(tia.perception_step.contains("A TIA resolves"));
        // Vasospasm is a candidate mechanism, not "the" explanation.
        assert!(flash_mechanism(0).title.contains("candidate mechanism"));
        // Traction on NASAL peripheral retina is seen in the TEMPORAL field.
        let traction = FLASH_MECHANISMS.iter().find(|m| m.id == "vitreoretinal").unwrap();
        assert!(traction.cortex_step.contains("NASAL peripheral retina"));
        assert!(traction.cortex_step.contains("TEMPORAL visual field"));
        // CSD text describes the accelerating (cortical-magnification) border, not a linear rate.
        assert!(!flash_mechanism(1).cortex_step.contains("2.5°"));
    }
}

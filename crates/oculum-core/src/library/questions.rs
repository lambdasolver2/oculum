//! Structured history questions for flashes and transient visual phenomena.
//!
//! Weights are qualitative log-likelihood nudges (−3 … +3), chosen for teaching, not derived
//! from a validated model.

use super::{Answer, CaseQuestion};

pub static CASE_QUESTIONS: &[CaseQuestion] = &[
    CaseQuestion {
        id: "q-cover-test",
        question: "During an episode, what happened when you covered each eye in turn?",
        why_it_matters: "Monocular phenomena arise in the eye or optic nerve; homonymous phenomena arise behind the chiasm. This one answer halves the differential. Pitfalls: patients often attribute a homonymous defect to the eye with the temporal loss, and the far temporal crescent (beyond ~60°) is seen by one eye only even when the lesion is cortical.",
        answers: &[
            Answer { label: "Only one eye sees it", shifts: &[("retinal-vasospasm", 3), ("retinal-migraine", 3), ("amaurosis-fugax", 3), ("carotid-low-flow", 2), ("optic-neuritis", 1), ("papilloedema-iih", 1), ("posterior-vitreous-detachment", 2), ("retinal-tear", 2), ("rhegmatogenous-retinal-detachment", 2), ("azoor", 2), ("migraine-aura-typical", -3), ("occipital-tia", -3), ("occipital-epilepsy", -3), ("visual-snow-syndrome", -2)] },
            Answer { label: "Both eyes, same side of space", shifts: &[("migraine-aura-typical", 3), ("occipital-tia", 3), ("occipital-stroke", 3), ("occipital-epilepsy", 3), ("retinal-vasospasm", -3), ("retinal-migraine", -3), ("amaurosis-fugax", -3), ("posterior-vitreous-detachment", -3)] },
            Answer { label: "Everywhere in both eyes", shifts: &[("visual-snow-syndrome", 3), ("hypoglycaemia", 2), ("orthostatic-hypotension", 2), ("digoxin-toxicity", 1), ("pde5-inhibitor-effects", 1)] },
            Answer { label: "Never tested", shifts: &[] },
        ],
    },
    CaseQuestion {
        id: "q-duration",
        question: "How long does each flash or episode last?",
        why_it_matters: "Mechanisms have characteristic time constants: mechanical traction (< 1 s), seizure (seconds–2 min), embolus (seconds–minutes), CSD (5–60 min), drug effects (hours), visual snow (continuous).",
        answers: &[
            Answer { label: "Under a second", shifts: &[("posterior-vitreous-detachment", 3), ("retinal-tear", 2), ("moore-lightning-streaks", 2), ("pressure-phosphenes", 2), ("migraine-aura-typical", -3), ("retinal-vasospasm", -2)] },
            Answer { label: "Seconds (under ~30 s)", shifts: &[("papilloedema-iih", 3), ("orthostatic-hypotension", 2), ("occipital-epilepsy", 1), ("amaurosis-fugax", 1)] },
            Answer { label: "About 1–4 minutes", shifts: &[("occipital-epilepsy", 2), ("amaurosis-fugax", 2), ("retinal-vasospasm", 1)] },
            Answer { label: "About 5–60 minutes", shifts: &[("migraine-aura-typical", 3), ("retinal-migraine", 3), ("retinal-vasospasm", 2), ("occipital-tia", 1), ("posterior-vitreous-detachment", -3)] },
            Answer { label: "Hours or longer / continuous", shifts: &[("visual-snow-syndrome", 2), ("persistent-aura-without-infarction", 2), ("pde5-inhibitor-effects", 1), ("azoor", 1), ("autoimmune-retinopathy", 1), ("occipital-stroke", 1)] },
        ],
    },
    CaseQuestion {
        id: "q-shape",
        question: "What does it look like?",
        why_it_matters: "V1 orientation columns produce zig-zags; colour-selective seizure foci produce circles; traction produces arcs; outer retinopathy produces shimmer within a patch.",
        answers: &[
            Answer { label: "Zig-zag / fortification border expanding outward", shifts: &[("migraine-aura-typical", 3), ("persistent-aura-without-infarction", 1), ("retinal-vasospasm", -1)] },
            Answer { label: "Brief white arc or lightning streak at the edge", shifts: &[("posterior-vitreous-detachment", 3), ("retinal-tear", 2), ("moore-lightning-streaks", 3), ("migraine-aura-typical", -2)] },
            Answer { label: "Coloured circles or blobs", shifts: &[("occipital-epilepsy", 3), ("migraine-aura-typical", -1)] },
            Answer { label: "Shimmer, sparkle or heat-haze in one patch", shifts: &[("retinal-vasospasm", 2), ("retinal-migraine", 2), ("azoor", 2), ("autoimmune-retinopathy", 1), ("mewds", 1)] },
            Answer { label: "Fine static everywhere", shifts: &[("visual-snow-syndrome", 3)] },
            Answer { label: "Formed images (faces, people, patterns)", shifts: &[("charles-bonnet-syndrome", 3)] },
            Answer { label: "Dimming, greying or black curtain only", shifts: &[("amaurosis-fugax", 3), ("occipital-tia", 2), ("orthostatic-hypotension", 1), ("rhegmatogenous-retinal-detachment", 1), ("migraine-aura-typical", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-march",
        question: "Does it start small and slowly spread or move across the vision over several minutes?",
        why_it_matters: "A gradual march over ≥5 minutes is the fingerprint of cortical spreading depolarisation; ischaemia is maximal at onset.",
        answers: &[
            Answer { label: "Yes, it spreads gradually", shifts: &[("migraine-aura-typical", 3), ("retinal-migraine", 1), ("occipital-tia", -2), ("amaurosis-fugax", -2)] },
            Answer { label: "No, it is full-size immediately", shifts: &[("occipital-tia", 2), ("amaurosis-fugax", 2), ("central-retinal-artery-occlusion", 1), ("migraine-aura-typical", -2)] },
            Answer { label: "It stays in exactly the same spot", shifts: &[("retinal-vasospasm", 2), ("azoor", 1), ("pamm", 1), ("migraine-aura-typical", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-eyes-closed",
        question: "Is it still visible with your eyes closed in a dark room?",
        why_it_matters: "Optical phenomena (tear film, halos, floaters) need light, so persistence with eyes closed only EXCLUDES optical causes. Positive phenomena from the retina persist with eyes closed just as cortical ones do, so this answer does not separate eye from brain (use the cover test). Negative phenomena (dimming, a dark patch) cannot be judged with the eyes closed at all.",
        answers: &[
            // Deliberately neutral (0) for retinal and cortical mechanisms: both persist with eyes closed.
            Answer { label: "Yes, still visible", shifts: &[("migraine-aura-typical", 0), ("retinal-vasospasm", 0), ("dry-eye", -3), ("keratoconus", -3)] },
            Answer { label: "No, disappears", shifts: &[("dry-eye", 2), ("keratoconus", 2), ("vitreous-haemorrhage", 1), ("entoptic-phenomena", 1)] },
        ],
    },
    CaseQuestion {
        id: "q-eye-movement",
        question: "Are the flashes triggered by moving your eyes?",
        why_it_matters: "Movement-triggered photopsia implies mechanical stimulation — vitreous traction or a demyelinated optic nerve.",
        answers: &[
            Answer { label: "Yes", shifts: &[("posterior-vitreous-detachment", 3), ("retinal-tear", 2), ("moore-lightning-streaks", 2), ("optic-neuritis", 1), ("retinal-vasospasm", -1)] },
            Answer { label: "No", shifts: &[("posterior-vitreous-detachment", -1), ("moore-lightning-streaks", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-floaters",
        question: "Have you noticed new floaters — a ring, cobweb, or shower of dots?",
        why_it_matters: "New floaters with flashes indicate vitreous separation and possibly a tear or haemorrhage — same-day exam.",
        answers: &[
            Answer { label: "Yes, a shower of many dots or a haze", shifts: &[("retinal-tear", 3), ("vitreous-haemorrhage", 3), ("posterior-vitreous-detachment", 2), ("rhegmatogenous-retinal-detachment", 2), ("uveitis", 1), ("migraine-aura-typical", -2)] },
            Answer { label: "No new floaters", shifts: &[("retinal-tear", -1), ("vitreous-haemorrhage", -2), ("posterior-vitreous-detachment", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-curtain",
        question: "Is there a shadow or curtain that stays in part of one eye's vision?",
        why_it_matters: "A fixed spreading shadow is retinal detachment or vascular occlusion until proven otherwise.",
        answers: &[
            Answer { label: "Yes, from the edge and spreading", shifts: &[("rhegmatogenous-retinal-detachment", 3), ("branch-retinal-artery-occlusion", 1)] },
            Answer { label: "Yes, sudden upper or lower half", shifts: &[("branch-retinal-artery-occlusion", 3), ("naion", 3), ("giant-cell-arteritis", 1)] },
            Answer { label: "No", shifts: &[("rhegmatogenous-retinal-detachment", -2)] },
        ],
    },
    CaseQuestion {
        id: "q-residue",
        question: "After an episode, does anything stay behind (a fixed dark spot)?",
        why_it_matters: "Full recovery fits migraine and TIA; a residue implies tissue loss — infarct, outer retinopathy or detachment.",
        answers: &[
            Answer { label: "Never — full recovery each time", shifts: &[("migraine-aura-typical", 2), ("retinal-migraine", 1), ("occipital-tia", 1), ("amaurosis-fugax", 1), ("pamm", -2)] },
            Answer { label: "Sometimes a small fixed spot remains", shifts: &[("retinal-vasospasm", 2), ("pamm", 3), ("acute-macular-neuroretinopathy", 2), ("branch-retinal-artery-occlusion", 2), ("susac-syndrome", 2), ("azoor", 2), ("migraine-aura-typical", -2)] },
        ],
    },
    CaseQuestion {
        id: "q-headache",
        question: "Is there a headache during or within an hour after?",
        why_it_matters: "Migraine headache supports aura mechanisms but does not exclude seizure, dissection or TIA.",
        answers: &[
            Answer { label: "Yes, throbbing migraine-like headache after", shifts: &[("migraine-aura-typical", 2), ("retinal-migraine", 2), ("occipital-epilepsy", 1)] },
            Answer { label: "Constant headache worse lying/straining, with pulsatile whooshing", shifts: &[("papilloedema-iih", 3)] },
            Answer { label: "New headache with scalp tenderness or jaw pain on chewing", shifts: &[("giant-cell-arteritis", 3)] },
            Answer { label: "No headache", shifts: &[("migraine-aura-typical", -1), ("retinal-migraine", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-age",
        question: "How old was the person at the first episode?",
        why_it_matters: "Age moves priors more than any symptom: GCA and atherosclerotic emboli are rare under 50; PVD peaks 50–70; migraine typically starts young.",
        answers: &[
            Answer { label: "Under 40", shifts: &[("migraine-aura-typical", 1), ("retinal-migraine", 1), ("azoor", 1), ("mewds", 1), ("optic-neuritis", 1), ("giant-cell-arteritis", -3), ("dry-amd", -3), ("wet-amd", -3), ("posterior-vitreous-detachment", -1)] },
            Answer { label: "40–60", shifts: &[("posterior-vitreous-detachment", 2), ("central-serous-chorioretinopathy", 1)] },
            Answer { label: "Over 60", shifts: &[("giant-cell-arteritis", 2), ("amaurosis-fugax", 2), ("naion", 1), ("wet-amd", 2), ("dry-amd", 2), ("charles-bonnet-syndrome", 1), ("retinal-migraine", -2)] },
        ],
    },
    CaseQuestion {
        id: "q-vascular-risk",
        question: "Any vascular risk factors: high BP, diabetes, smoking, high cholesterol, atrial fibrillation, clotting problems?",
        why_it_matters: "Risk factors raise the prior for embolic and occlusive disease and lower the comfort of a migraine label.",
        answers: &[
            Answer { label: "Yes, one or more", shifts: &[("amaurosis-fugax", 2), ("central-retinal-artery-occlusion", 1), ("branch-retinal-artery-occlusion", 1), ("retinal-vein-occlusion", 2), ("occipital-tia", 2), ("naion", 1), ("diabetic-retinopathy", 1)] },
            Answer { label: "None known", shifts: &[("amaurosis-fugax", -1), ("occipital-tia", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-posture",
        question: "Do symptoms come on when standing up, bending or straining?",
        why_it_matters: "Postural seconds-long obscurations suggest disc swelling or systemic hypotension.",
        answers: &[
            Answer { label: "Yes, with light-headedness on standing", shifts: &[("orthostatic-hypotension", 3), ("papilloedema-iih", 1)] },
            Answer { label: "Yes, with headache and whooshing in the ears", shifts: &[("papilloedema-iih", 3)] },
            Answer { label: "Lowering the head seems to help", shifts: &[("orthostatic-hypotension", 1), ("retinal-vasospasm", 1), ("carotid-low-flow", 1)] },
            Answer { label: "No relation", shifts: &[] },
        ],
    },
    CaseQuestion {
        id: "q-eye-pain",
        question: "Is there pain — on moving the eye, or a painful red eye?",
        why_it_matters: "Pain on eye movement suggests optic neuritis; a painful red eye with halos suggests angle closure or uveitis.",
        answers: &[
            Answer { label: "Pain when moving the eye", shifts: &[("optic-neuritis", 3)] },
            Answer { label: "Painful red eye with halos or vomiting", shifts: &[("acute-angle-closure", 3), ("uveitis", 1)] },
            Answer { label: "Red, light-sensitive, aching eye", shifts: &[("uveitis", 3), ("endophthalmitis", 1)] },
            Answer { label: "No pain", shifts: &[("optic-neuritis", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-heat",
        question: "Does vision dim with exercise, a hot shower or fever?",
        why_it_matters: "Uhthoff's phenomenon is a signature of demyelinated axons with a low conduction safety factor.",
        answers: &[
            Answer { label: "Yes", shifts: &[("optic-neuritis", 3)] },
            Answer { label: "No", shifts: &[] },
        ],
    },
    CaseQuestion {
        id: "q-hearing",
        question: "Any hearing loss, tinnitus or vertigo?",
        why_it_matters: "Low-frequency sensorineural loss with retinal events suggests Susac; pulsatile tinnitus suggests raised ICP; non-pulsatile tinnitus is common in visual snow.",
        answers: &[
            Answer { label: "Measured hearing loss or vertigo episodes", shifts: &[("susac-syndrome", 3), ("melas", 2)] },
            Answer { label: "Pulsatile (heartbeat) whooshing", shifts: &[("papilloedema-iih", 3)] },
            Answer { label: "Continuous non-pulsatile ringing only", shifts: &[("visual-snow-syndrome", 1), ("susac-syndrome", 1)] },
            Answer { label: "None", shifts: &[("susac-syndrome", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-neuro",
        question: "Any weakness, numbness, speech, balance or double-vision symptoms with the episodes?",
        why_it_matters: "Additional neurological deficits indicate brain involvement — stroke/TIA pathway.",
        answers: &[
            Answer { label: "Yes", shifts: &[("occipital-tia", 3), ("occipital-stroke", 3), ("vzv-vasculopathy", 1), ("antiphospholipid-syndrome", 1), ("melas", 1), ("migraine-aura-typical", 1), ("susac-syndrome", 1), ("hypoglycaemia", 1)] },
            Answer { label: "No", shifts: &[] },
        ],
    },
    CaseQuestion {
        id: "q-distortion",
        question: "Do straight lines look wavy, or objects smaller in one eye?",
        why_it_matters: "Metamorphopsia and micropsia indicate macular photoreceptor displacement (fluid, membrane).",
        answers: &[
            Answer { label: "Yes", shifts: &[("wet-amd", 3), ("central-serous-chorioretinopathy", 3), ("rhegmatogenous-retinal-detachment", 1)] },
            Answer { label: "No", shifts: &[("wet-amd", -1), ("central-serous-chorioretinopathy", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-night",
        question: "Is night vision or adapting to dim rooms getting worse?",
        why_it_matters: "Nyctalopia indicates rod or RPE dysfunction: inherited dystrophy, autoimmune/paraneoplastic retinopathy, vitamin A deficiency, AMD.",
        answers: &[
            Answer { label: "Yes", shifts: &[("retinitis-pigmentosa", 3), ("autoimmune-retinopathy", 2), ("dry-amd", 1), ("visual-snow-syndrome", 1)] },
            Answer { label: "No", shifts: &[("retinitis-pigmentosa", -2)] },
        ],
    },
    CaseQuestion {
        id: "q-drugs",
        question: "Which medicines or substances are taken (including steroids, digoxin, PDE5 inhibitors, hydroxychloroquine, decongestants, stimulants)?",
        why_it_matters: "Drug effects are common, reversible and easily missed; vasoactive substances modulate retinal and choroidal tone.",
        answers: &[
            Answer { label: "Digoxin", shifts: &[("digoxin-toxicity", 3)] },
            Answer { label: "Sildenafil / vardenafil / tadalafil", shifts: &[("pde5-inhibitor-effects", 3), ("naion", 1)] },
            Answer { label: "Hydroxychloroquine long-term", shifts: &[("hydroxychloroquine-retinopathy", 3)] },
            Answer { label: "Any steroid (tablet, spray, cream, injection)", shifts: &[("central-serous-chorioretinopathy", 3)] },
            Answer { label: "Sympathomimetics / stimulants / decongestants / nicotine", shifts: &[("acute-macular-neuroretinopathy", 2), ("retinal-vasospasm", 2), ("pamm", 1)] },
            Answer { label: "Topiramate recently started", shifts: &[("acute-angle-closure", 2)] },
            Answer { label: "None relevant", shifts: &[] },
        ],
    },
    CaseQuestion {
        id: "q-procedure",
        question: "Any recent eye surgery, eye injection or eye injury?",
        why_it_matters: "Post-procedure pain and vision loss is endophthalmitis until proven otherwise; trauma causes tears and detachment.",
        answers: &[
            Answer { label: "Yes, within the last weeks", shifts: &[("endophthalmitis", 3), ("retinal-tear", 1), ("rhegmatogenous-retinal-detachment", 1)] },
            Answer { label: "No", shifts: &[("endophthalmitis", -2)] },
        ],
    },
    CaseQuestion {
        id: "q-myopia",
        question: "Are you significantly short-sighted?",
        why_it_matters: "Myopia brings earlier PVD, more lattice degeneration and tears, and is common in AZOOR/MEWDS.",
        answers: &[
            Answer { label: "Yes, moderate or high myopia", shifts: &[("posterior-vitreous-detachment", 1), ("retinal-tear", 2), ("rhegmatogenous-retinal-detachment", 2), ("azoor", 1), ("mewds", 1), ("punctate-inner-choroidopathy", 2), ("big-blind-spot-syndrome", 1)] },
            Answer { label: "No / long-sighted", shifts: &[("acute-angle-closure", 1)] },
        ],
    },
    CaseQuestion {
        id: "q-infection",
        question: "Any recent viral illness, shingles, meningitis or flu-like prodrome?",
        why_it_matters: "Post-viral states precede MEWDS, AZOOR and optic neuritis; herpes viruses can cause acute retinal necrosis.",
        answers: &[
            Answer { label: "Flu-like illness in the weeks before", shifts: &[("mewds", 2), ("azoor", 1), ("optic-neuritis", 1), ("acute-macular-neuroretinopathy", 1)] },
            Answer { label: "Shingles, herpes meningitis or encephalitis", shifts: &[("vzv-vasculopathy", 3), ("acute-retinal-necrosis", 1), ("uveitis", 1)] },
            Answer { label: "No", shifts: &[] },
        ],
    },
    CaseQuestion {
        id: "q-systemic",
        question: "Weight loss, night sweats, smoking history or a known cancer or melanoma?",
        why_it_matters: "Paraneoplastic retinopathy can precede the cancer diagnosis.",
        answers: &[
            Answer { label: "Yes", shifts: &[("autoimmune-retinopathy", 3), ("giant-cell-arteritis", 1)] },
            Answer { label: "No", shifts: &[("autoimmune-retinopathy", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-diabetes",
        question: "Diabetes treated with insulin or sulfonylureas, or symptoms after missed meals?",
        why_it_matters: "Hypoglycaemia is a fast, treatable systemic mimic; diabetes also causes retinopathy and haemorrhage.",
        answers: &[
            Answer { label: "Yes, and episodes come with sweating/shaking", shifts: &[("hypoglycaemia", 3), ("diabetic-retinopathy", 1)] },
            Answer { label: "Diabetes but no hypoglycaemic symptoms", shifts: &[("diabetic-retinopathy", 2), ("vitreous-haemorrhage", 1), ("retinal-vein-occlusion", 1)] },
            Answer { label: "No diabetes", shifts: &[("diabetic-retinopathy", -3), ("hypoglycaemia", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-blink-light",
        question: "Is the flash linked to blinking, rubbing, or a bright light just before?",
        why_it_matters: "Phenomena time-locked to blinks, pressure or bright light are optical, mechanical or photochemical rather than vascular or cortical.",
        answers: &[
            Answer { label: "With each blink, clears after blinking", shifts: &[("dry-eye", 3)] },
            Answer { label: "During rubbing or hard blinks/sneezes", shifts: &[("pressure-phosphenes", 3)] },
            Answer { label: "After a bright light or camera flash", shifts: &[("photostress-afterimage", 3)] },
            Answer { label: "Bright light makes one eye go dim for a while", shifts: &[("carotid-low-flow", 3), ("central-serous-chorioretinopathy", 1)] },
            Answer { label: "Not linked", shifts: &[("dry-eye", -1), ("pressure-phosphenes", -1), ("photostress-afterimage", -1)] },
        ],
    },
    CaseQuestion {
        id: "q-frequency",
        question: "How often do episodes happen?",
        why_it_matters: "Several stereotyped events per day suggest crescendo embolic TMVL (an urgent stroke-equivalent), seizure, vasospasm or obscurations; migraine auras are usually less frequent.",
        answers: &[
            Answer { label: "Several times a day", shifts: &[("amaurosis-fugax", 2), ("retinal-vasospasm", 2), ("occipital-epilepsy", 2), ("carotid-low-flow", 1), ("antiphospholipid-syndrome", 1), ("papilloedema-iih", 1), ("orthostatic-hypotension", 1), ("migraine-aura-typical", -1)] },
            Answer { label: "A few per month or less", shifts: &[("migraine-aura-typical", 2), ("retinal-migraine", 1)] },
            Answer { label: "Constant", shifts: &[("visual-snow-syndrome", 3), ("persistent-aura-without-infarction", 2)] },
        ],
    },
    CaseQuestion {
        id: "q-clotting-family",
        question: "Any personal or family history of blood clots, miscarriage, livedo (lace-like skin mottling), sickle cell, or maternal relatives with deafness and diabetes?",
        why_it_matters: "Thrombophilia and antiphospholipid syndrome cause transient monocular loss, retinal infarcts and young stroke; haemoglobinopathies cause macular infarcts; a maternal pattern of deafness and diabetes suggests m.3243A>G (MIDD/MELAS).",
        answers: &[
            Answer { label: "Clots, miscarriage or livedo", shifts: &[("antiphospholipid-syndrome", 3), ("amaurosis-fugax", 1), ("occipital-tia", 1)] },
            Answer { label: "Sickle cell disease or trait in the family", shifts: &[("sickle-cell-retinopathy", 3), ("pamm", 1)] },
            Answer { label: "Maternal relatives with deafness and/or diabetes", shifts: &[("melas", 3)] },
            Answer { label: "None known", shifts: &[] },
        ],
    },
    CaseQuestion {
        id: "q-hallucination-insight",
        question: "Do you see formed images you know are not real, in an area where vision is already poor?",
        why_it_matters: "Release hallucinations with preserved insight in visual loss are Charles Bonnet syndrome; loss of insight points elsewhere.",
        answers: &[
            Answer { label: "Yes, and I know they are not real", shifts: &[("charles-bonnet-syndrome", 3)] },
            Answer { label: "No", shifts: &[("charles-bonnet-syndrome", -2)] },
        ],
    },
];

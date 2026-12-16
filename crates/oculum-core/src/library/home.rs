//! Safe, simple home / bedside self-checks (educational).

use super::{HomeTest, TestResult};

/// Shown with every home test.
pub const HOME_TEST_DISCLAIMER: &str = "These checks are educational and help you describe symptoms precisely. They never replace an examination and must never delay urgent care: a normal home check does not exclude a serious problem. If any emergency red flag is present, stop testing and seek emergency care now.";

/// Symptoms that require emergency care (call emergency services or go to an emergency department).
pub const EMERGENCY_RED_FLAGS: &[&str] = &[
    "Sudden loss of vision in one eye, even if it recovers (possible artery occlusion or TIA)",
    "Sudden loss of half the field in both eyes, or any facial droop, arm/leg weakness, numbness, speech or balance problem (possible stroke)",
    "A shadow or curtain spreading across the vision of one eye (possible retinal detachment)",
    "A sudden shower of new floaters with flashes (possible retinal tear)",
    "Painful red eye with blurred vision, halos around lights, headache or vomiting (possible acute angle closure)",
    "Pain, redness or falling vision after eye surgery or an eye injection (possible endophthalmitis)",
    "Age over ~50 with new headache, scalp tenderness, jaw pain on chewing or transient visual loss (possible giant cell arteritis)",
    "Visual symptoms with fever, neck stiffness, confusion or the worst headache of your life",
    "Visual symptoms with confusion, sweating or shakiness in someone on insulin or sulfonylureas (possible hypoglycaemia)",
    "An aura that lasts longer than 60 minutes, is the first ever after middle age, or comes with weakness or speech change",
];

pub static HOME_TESTS: &[HomeTest] = &[
    HomeTest {
        id: "cover-each-eye",
        name: "Cover one eye, then the other — during the episode",
        how_to: &[
            "1. While the flash, shimmer or dark patch is present, cover the LEFT eye with the palm (no pressure) and look at a plain wall.",
            "2. Note whether the phenomenon is still there and where it is.",
            "3. Switch: cover the RIGHT eye and look again.",
            "4. Close both eyes in a dark room and note whether it persists.",
            "5. Write down the answers immediately with the time.",
        ],
        what_it_discriminates: "Monocular (eye / optic nerve, in front of the chiasm) versus binocular (chiasm: heteronymous, usually bitemporal; optic tract, radiation or visual cortex: homonymous). The single most informative bedside manoeuvre for transient visual phenomena.",
        interpretation: &[
            TestResult { finding: "Seen with only ONE eye open, disappears when that eye is covered", meaning: "The source is in front of the chiasm: that eye's retina/choroid OR its optic nerve (e.g. optic neuritis, papilloedema obscurations). Pitfall: if the phenomenon is only in the far temporal periphery (beyond ~60°), it is seen by one eye even when the lesion is cortical — check whether it extends toward the centre.", points_to: &["retinal-vasospasm", "retinal-migraine", "amaurosis-fugax", "carotid-low-flow", "posterior-vitreous-detachment", "retinal-tear", "azoor", "central-retinal-artery-occlusion", "optic-neuritis", "papilloedema-iih"] },
            TestResult { finding: "Seen with EITHER eye, on the SAME side of space (e.g. both see it to the left)", meaning: "Homonymous — the source is behind the chiasm, usually the visual cortex. Pitfall: without covering, people usually blame the eye on the side of the loss (the eye that loses its larger temporal half-field).", points_to: &["migraine-aura-typical", "occipital-tia", "occipital-stroke", "occipital-epilepsy", "vzv-vasculopathy"] },
            TestResult { finding: "Seen everywhere in both eyes, persists with eyes closed", meaning: "Global or cortical-gain phenomenon.", points_to: &["visual-snow-syndrome", "persistent-aura-without-infarction", "hypoglycaemia"] },
            TestResult { finding: "Blur clears when you blink or changes with each blink", meaning: "Optical (tear film/cornea), not neural.", points_to: &["dry-eye", "keratoconus"] },
        ],
        safety_note: "Do not press on the eye. If the episode is a sudden blackout, curtain, or half-field loss, seek emergency care first — do not wait to finish testing.",
    },
    HomeTest {
        id: "amsler-grid",
        name: "Amsler grid (each eye separately)",
        how_to: &[
            "1. Use a printed or on-screen Amsler grid (a square grid with a central dot) in good light, with reading glasses if used.",
            "2. Hold it at reading distance (~30–35 cm) and cover one eye.",
            "3. Look only at the central dot; notice whether any lines are wavy, missing, blurred or dark.",
            "4. Draw any abnormal area onto the grid with a pen; repeat for the other eye.",
            "5. Date and keep the drawings for comparison.",
        ],
        what_it_discriminates: "Central 10° of field: distortion (metamorphopsia — fluid or membrane lifting photoreceptors) versus missing areas (scotomas from retinal infarcts, outer retinopathy or optic nerve). It is insensitive to small scotomas because the brain fills them in (perceptual filling-in); mapping small 'dead pixels' needs a 10-2 field or fundus-tracked microperimetry.",
        interpretation: &[
            TestResult { finding: "All lines straight and complete in both eyes", meaning: "No detectable central distortion or large scotoma — small scotomas are often filled in and missed, and peripheral defects are outside the grid.", points_to: &[] },
            TestResult { finding: "Wavy or bent lines in one eye", meaning: "Macular fluid or membrane.", points_to: &["wet-amd", "central-serous-chorioretinopathy"] },
            TestResult { finding: "Sharp-edged missing patch or wedge near the centre", meaning: "Focal retinal (inner or outer) loss.", points_to: &["pamm", "acute-macular-neuroretinopathy", "branch-retinal-artery-occlusion", "azoor", "hydroxychloroquine-retinopathy"] },
            TestResult { finding: "Missing patch in both eyes on the same side of the grid", meaning: "Possible homonymous defect — cortical.", points_to: &["occipital-stroke", "occipital-tia"] },
        ],
        safety_note: "A new distortion or missing area is a reason for a prompt eye examination (within days; same day if sudden).",
    },
    HomeTest {
        id: "confrontation-fields",
        name: "Finger-count confrontation fields with a partner",
        how_to: &[
            "1. Sit facing a partner at about 1 metre, eyes level.",
            "2. Cover your left eye; the partner closes their right eye. Look at the partner's open eye.",
            "3. The partner holds up 1, 2 or 5 fingers midway between you in each of the four quadrants.",
            "4. Say how many fingers you see without looking away; then compare both hands held in opposite quadrants for dimness.",
            "5. Repeat with the other eye.",
        ],
        what_it_discriminates: "Gross quadrant or hemifield defects: homonymous (cortex) vs altitudinal (optic nerve/retinal artery) vs peripheral curtain (detachment).",
        interpretation: &[
            TestResult { finding: "Counts correctly in all quadrants with each eye", meaning: "No gross defect (insensitive for small or early defects).", points_to: &[] },
            TestResult { finding: "Missed quadrant/half on the same side in BOTH eyes", meaning: "Homonymous defect — behind the chiasm.", points_to: &["occipital-stroke", "occipital-tia"] },
            TestResult { finding: "Missed upper or lower half in ONE eye", meaning: "Altitudinal defect — optic nerve head or branch artery.", points_to: &["naion", "branch-retinal-artery-occlusion", "giant-cell-arteritis"] },
            TestResult { finding: "Peripheral shadow in one eye", meaning: "Possible detachment or peripheral retinal loss.", points_to: &["rhegmatogenous-retinal-detachment", "retinitis-pigmentosa", "acute-retinal-necrosis"] },
        ],
        safety_note: "This is a crude screen. Formal perimetry is needed for real assessment; any new defect needs prompt examination.",
    },
    HomeTest {
        id: "blind-spot-mapping",
        name: "Blind-spot mapping (physiological blind spot size)",
        how_to: &[
            "1. Draw a small cross on white paper; tape it at eye level on a wall.",
            "2. Cover the left eye, stand ~30 cm away and fixate the cross with the right eye.",
            "3. Move a pencil tip slowly from the cross toward the right (temporally) until the tip disappears, and mark that spot.",
            "4. Continue moving outward until it reappears; mark again. Repeat vertically through the blind spot.",
            "5. Repeat for the other eye and compare the size of the two outlines.",
        ],
        what_it_discriminates: "Enlarged blind spot (optic disc swelling or peripapillary outer retinal disease) versus normal size. Its measured size also varies with refraction (uncorrected or high myopia) and with myopic peripapillary atrophy, so compare the two eyes with glasses on and confirm on a 24-2 field.",
        interpretation: &[
            TestResult { finding: "Blind spots similar in size and position (about 15° temporal to fixation, typically ~5° wide × ~7° high)", meaning: "Normal physiological blind spots.", points_to: &[] },
            TestResult { finding: "One blind spot clearly larger", meaning: "Peripapillary retinal or disc disease in that eye — or myopic peripapillary atrophy/refractive difference; needs OCT RNFL/ONH, peripapillary FAF/ICGA and a measured 24-2 blind spot.", points_to: &["azoor", "mewds", "big-blind-spot-syndrome", "punctate-inner-choroidopathy", "syphilitic-chorioretinitis", "papilloedema-iih"] },
            TestResult { finding: "Both enlarged", meaning: "Bilateral disc swelling or bilateral outer retinopathy.", points_to: &["papilloedema-iih", "autoimmune-retinopathy"] },
        ],
        safety_note: "Home mapping is approximate and depends on viewing distance, refraction and peripapillary atrophy; headache with pulsatile tinnitus or postural obscurations needs prompt assessment for disc swelling.",
    },
    HomeTest {
        id: "red-desaturation",
        name: "Red-desaturation comparison between eyes",
        how_to: &[
            "1. Find a bright red object (bottle cap, book cover) in good light.",
            "2. Look at it with the right eye only, then the left eye only.",
            "3. Rate how red it looks in each eye (e.g. right 100%, left 70%).",
        ],
        what_it_discriminates: "Optic nerve dysfunction (red appears washed-out, pink or brownish in the affected eye) versus macular/retinal or normal.",
        interpretation: &[
            TestResult { finding: "Equally red in both eyes", meaning: "No gross optic nerve asymmetry.", points_to: &[] },
            TestResult { finding: "Red clearly duller in one eye", meaning: "Suggests optic nerve dysfunction in that eye.", points_to: &["optic-neuritis", "naion", "giant-cell-arteritis"] },
        ],
        safety_note: "Subjective and affected by cataract/macular disease; a positive result needs an examination of pupils (RAPD) by a clinician.",
    },
    HomeTest {
        id: "pinhole-test",
        name: "Pinhole test",
        how_to: &[
            "1. Make a 1–2 mm hole in a card with a pen tip.",
            "2. Cover one eye and read a distant sign or eye chart through the hole.",
            "3. Compare with reading without the pinhole; repeat for the other eye.",
        ],
        what_it_discriminates: "Optical blur (refractive error, irregular cornea, tear film) improves with pinhole; retinal, optic nerve or media-opacity blur does not.",
        interpretation: &[
            TestResult { finding: "Clearer through pinhole", meaning: "Optical cause.", points_to: &["keratoconus", "dry-eye"] },
            TestResult { finding: "No better or worse through pinhole", meaning: "Retinal, optic nerve or media opacity cause.", points_to: &["vitreous-haemorrhage", "central-serous-chorioretinopathy", "diabetic-retinopathy", "optic-neuritis"] },
        ],
        safety_note: "Do not use as a reason to delay assessment of sudden vision loss.",
    },
    HomeTest {
        id: "photostress-recovery",
        name: "Photostress recovery time",
        how_to: &[
            "1. Find a line of print you can just read with each eye at a fixed distance.",
            "2. Cover one eye. Look at a phone torch held ~3 cm from the open eye for 10 seconds (never the sun, never a laser).",
            "3. Immediately time how long until you can read that line again.",
            "4. Rest, then repeat with the other eye and compare.",
        ],
        what_it_discriminates: "Macular (photoreceptor–RPE) disease prolongs recovery; optic nerve disease typically does not — so a normal result neither confirms nor excludes an optic neuropathy.",
        interpretation: &[
            TestResult { finding: "Recovery within ~30–60 s and similar between eyes (typical)", meaning: "No gross macular dysfunction. This does not point to any diagnosis and does not exclude optic neuropathy or small/extrafoveal retinal lesions.", points_to: &[] },
            TestResult { finding: "One eye clearly slower (e.g. >60 s or much longer than the other)", meaning: "Macular dysfunction in that eye (or, rarely, critical carotid low flow).", points_to: &["central-serous-chorioretinopathy", "dry-amd", "wet-amd", "autoimmune-retinopathy", "solar-laser-maculopathy", "carotid-low-flow"] },
        ],
        safety_note: "Use only a phone torch or penlight for 10 s. Never look at the sun, lasers or welding arcs. Skip after recent eye surgery or if light causes pain.",
    },
    HomeTest {
        id: "eye-movement-phosphenes",
        name: "Eye-movement phosphene check (dark room)",
        how_to: &[
            "1. Sit in a dim or dark room for a minute.",
            "2. Cover one eye and make several brisk left–right and up–down eye movements.",
            "3. Note any flash: where, its shape, and how long it lasts. Repeat with the other eye.",
        ],
        what_it_discriminates: "Mechanically evoked flashes (vitreous traction, demyelinated optic nerve) versus spontaneous ones (vascular, cortical).",
        interpretation: &[
            TestResult { finding: "No flashes", meaning: "No movement-evoked photopsia.", points_to: &[] },
            TestResult { finding: "Brief arc in the temporal periphery of one eye with movement", meaning: "Vitreoretinal traction.", points_to: &["posterior-vitreous-detachment", "retinal-tear", "moore-lightning-streaks"] },
            TestResult { finding: "Flash or sparkle with eye movement plus pain or dim colour vision in that eye", meaning: "Movement phosphenes of optic neuritis.", points_to: &["optic-neuritis"] },
        ],
        safety_note: "New movement-evoked flashes — especially with new floaters — need a dilated retinal exam the same day.",
    },
    HomeTest {
        id: "pressure-phosphenes-check",
        name: "Gentle pressure-phosphene demonstration",
        how_to: &[
            "1. Close the eyes in a dim room.",
            "2. With a fingertip, press VERY gently on the outer corner of the closed upper lid for 1–2 seconds.",
            "3. Notice a faint glow appearing on the opposite (inner/nasal) side of vision; release.",
        ],
        what_it_discriminates: "Demonstrates normal mechanical phosphenes and the inverted retinal map; helps a patient decide whether their 'flash' is the same mechanical type.",
        interpretation: &[
            TestResult { finding: "Faint glow opposite the pressure point that stops on release", meaning: "Normal mechanical phosphene.", points_to: &["pressure-phosphenes"] },
            TestResult { finding: "Spontaneous flashes feel the same and occur during rubbing/hard blinks", meaning: "Likely benign pressure phosphenes.", points_to: &["pressure-phosphenes"] },
        ],
        safety_note: "Optional, very gentle and brief — this is a one-off demonstration, not a habit: eye rubbing and pressing should be discouraged (keratoconus risk). Pressure on the globe can trigger the oculocardiac reflex (slow pulse, faintness) — stop at once if light-headed, and skip it with heart-rhythm problems. Do NOT do this after any recent refractive (LASIK/SMILE/PRK) or intraocular surgery or injection, with glaucoma, keratoconus, a retinal tear/detachment history, a red or painful eye, or contact lenses in. Never press hard or for long.",
    },
    HomeTest {
        id: "aura-drawing-timer",
        name: "Draw the aura on paper with a timer (march rate)",
        how_to: &[
            "1. Keep paper with a central fixation dot near you.",
            "2. When an episode starts, start a phone timer, look at the dot and sketch the shape and position.",
            "3. Redraw every 2–3 minutes on a fresh sheet, labelling the time; note colour, flicker and whether it moves.",
            "4. Note total duration, and any headache, numbness or speech change.",
        ],
        what_it_discriminates: "Cortical spreading depolarisation (slowly expanding C-shaped zig-zag) vs seizure (brief coloured circles) vs vascular (sudden, non-marching) vs retinal (fixed position).",
        interpretation: &[
            TestResult { finding: "C-shaped flickering zig-zag that expands outward over 10–30 min", meaning: "Classic march of cortical spreading depolarisation.", points_to: &["migraine-aura-typical"] },
            TestResult { finding: "Coloured circles lasting under ~2–3 min, frequent", meaning: "Possible occipital seizure.", points_to: &["occipital-epilepsy"] },
            TestResult { finding: "Same fixed patch every time, does not march", meaning: "Fixed retinal or vascular territory.", points_to: &["retinal-vasospasm", "retinal-migraine", "amaurosis-fugax"] },
            TestResult { finding: "Sudden full-size defect from the start", meaning: "Vascular until proven otherwise.", points_to: &["occipital-tia", "amaurosis-fugax"] },
        ],
        safety_note: "If the loss is sudden, persistent or comes with weakness/speech change, call emergency services instead of drawing.",
    },
    HomeTest {
        id: "symptom-diary",
        name: "Symptom diary with triggers",
        how_to: &[
            "1. For each episode log: date/time, duration, which eye (cover test result), shape, colour, motion, positive/negative.",
            "2. Log context: posture, exertion, heat, meals, caffeine, alcohol, nicotine, medicines, sleep, screen use, stress, menstrual cycle.",
            "3. Log associated symptoms: headache, nausea, tinnitus, hearing change, numbness, weakness.",
            "4. Note what ended the episode and whether anything stayed behind.",
        ],
        what_it_discriminates: "Patterns (frequency, triggers, stereotypy) that separate migraine, vasospasm, seizure, hypotension, drug effects and optical problems.",
        interpretation: &[
            TestResult { finding: "Stereotyped minutes-long monocular events with vasoactive triggers", meaning: "Suggests a vascular/vasospastic mechanism.", points_to: &["retinal-vasospasm", "retinal-migraine"] },
            TestResult { finding: "Seconds-long obscurations with posture change", meaning: "Disc swelling or hypotension.", points_to: &["papilloedema-iih", "orthostatic-hypotension"] },
            TestResult { finding: "Events cluster after doses of a medicine", meaning: "Drug effect.", points_to: &["pde5-inhibitor-effects", "digoxin-toxicity"] },
            TestResult { finding: "Continuous static unchanged by triggers", meaning: "Gain disorder.", points_to: &["visual-snow-syndrome"] },
        ],
        safety_note: "A diary supports, but never replaces, examination. Bring it to appointments.",
    },
    HomeTest {
        id: "bp-glucose-check",
        name: "Blood pressure / glucose check during symptoms",
        how_to: &[
            "1. If you own a validated home BP monitor, measure seated, then after 1 and 3 minutes standing.",
            "2. If you have diabetes or a glucose meter, check glucose during the episode.",
            "3. Record values with the symptom diary.",
        ],
        what_it_discriminates: "Systemic causes (hypotension, very high BP, hypoglycaemia) versus local eye or brain mechanisms.",
        interpretation: &[
            TestResult { finding: "Normal BP without postural drop; normal glucose", meaning: "Systemic mimic less likely.", points_to: &[] },
            TestResult { finding: "Drop ≥20 systolic or ≥10 diastolic within 3 min of standing", meaning: "Orthostatic hypotension.", points_to: &["orthostatic-hypotension"] },
            TestResult { finding: "Glucose below ~3.9 mmol/L (70 mg/dL)", meaning: "Hypoglycaemia — treat now.", points_to: &["hypoglycaemia"] },
            TestResult { finding: "Very high BP (e.g. ≥180/120) with visual symptoms", meaning: "Hypertensive emergency possible; also a vascular risk factor.", points_to: &["retinal-vein-occlusion", "occipital-tia", "papilloedema-iih"] },
        ],
        safety_note: "Sit down before standing tests if you feel faint. Very high BP or low glucose with symptoms needs urgent care.",
    },
    HomeTest {
        id: "near-reading-card",
        name: "Near reading card / text check for metamorphopsia and missing letters",
        how_to: &[
            "1. Use a page of small print in good light at reading distance.",
            "2. Cover one eye and read a paragraph; note missing letters, bending lines, or letters that look smaller.",
            "3. Repeat with the other eye.",
        ],
        what_it_discriminates: "Central macular disease (distortion, micropsia, parafoveal ring loss) versus homonymous reading problems (missing the ends or starts of lines with both eyes).",
        interpretation: &[
            TestResult { finding: "Reads normally with each eye", meaning: "No gross central defect.", points_to: &[] },
            TestResult { finding: "Letters missing or bent in one eye", meaning: "Macular disease in that eye.", points_to: &["wet-amd", "central-serous-chorioretinopathy", "pamm", "acute-macular-neuroretinopathy", "hydroxychloroquine-retinopathy"] },
            TestResult { finding: "Loses the start or end of lines with both eyes open", meaning: "Possible homonymous defect.", points_to: &["occipital-stroke"] },
        ],
        safety_note: "New sudden distortion warrants a prompt examination.",
    },
    HomeTest {
        id: "halo-check",
        name: "Halo check around a point light",
        how_to: &[
            "1. In a dim room, look at a small light (street lamp, phone torch across the room).",
            "2. Cover each eye in turn; note halos, colours, starbursts or ghost images.",
            "3. Blink several times and look again; try a pinhole.",
        ],
        what_it_discriminates: "Corneal oedema (coloured rainbow halos, angle closure) versus tear film/corneal irregularity (smearing that changes with blinks) versus lens scatter.",
        interpretation: &[
            TestResult { finding: "Coloured rainbow rings with pain/red eye", meaning: "Corneal oedema from high pressure — emergency.", points_to: &["acute-angle-closure"] },
            TestResult { finding: "Starbursts/ghosting improved by pinhole", meaning: "Irregular optics.", points_to: &["keratoconus", "dry-eye"] },
            TestResult { finding: "Halo with photophobia and red eye but no pressure symptoms", meaning: "Anterior inflammation.", points_to: &["uveitis"] },
        ],
        safety_note: "Halos with eye pain, headache or vomiting: go to an emergency department now.",
    },
    HomeTest {
        id: "colour-contrast-compare",
        name: "Colour and contrast comparison between eyes",
        how_to: &[
            "1. Look at a white page and a coloured picture under the same light.",
            "2. Compare the eyes one at a time: is one tinted (yellow, blue), dimmer or lower contrast?",
            "3. Note any tint that is the same in both eyes.",
        ],
        what_it_discriminates: "Unilateral optic nerve or macular disease (asymmetric) versus drug effects (bilateral tint).",
        interpretation: &[
            TestResult { finding: "Same in both eyes, no tint", meaning: "No gross asymmetry.", points_to: &[] },
            TestResult { finding: "Bilateral yellow-green tint", meaning: "Possible digoxin effect.", points_to: &["digoxin-toxicity"] },
            TestResult { finding: "Bilateral blue tint after a dose", meaning: "PDE5-inhibitor effect.", points_to: &["pde5-inhibitor-effects"] },
            TestResult { finding: "One eye dimmer/duller", meaning: "Optic nerve or macular disease in that eye.", points_to: &["optic-neuritis", "central-serous-chorioretinopathy", "autoimmune-retinopathy"] },
        ],
        safety_note: "Tint plus palpitations, confusion or nausea in someone on digoxin needs urgent medical review.",
    },
    HomeTest {
        id: "blink-test",
        name: "Blink and lubricate test",
        how_to: &[
            "1. When vision is blurred or 'shimmery', blink firmly 3–4 times.",
            "2. If available, instil a preservative-free lubricating drop and wait one minute.",
            "3. Note whether the symptom clears.",
        ],
        what_it_discriminates: "Tear-film (optical) disturbances versus retinal or neural phenomena.",
        interpretation: &[
            TestResult { finding: "Clears with blinking or drops", meaning: "Optical tear-film cause.", points_to: &["dry-eye"] },
            TestResult { finding: "Unchanged", meaning: "Not tear-film; consider retinal or neural cause.", points_to: &["retinal-vasospasm", "migraine-aura-typical"] },
        ],
        safety_note: "If the eye is red and painful, avoid self-treatment and seek assessment.",
    },
    HomeTest {
        id: "blue-field-entoptic",
        name: "Blue-field entoptic check",
        how_to: &[
            "1. On a clear day, look at uniform blue sky (never toward the sun) or a bright blue screen.",
            "2. Notice tiny bright dots darting along short curved paths, speeding with each heartbeat.",
            "3. Cover each eye in turn — the dots should be present in both.",
        ],
        what_it_discriminates: "Normal entoptic phenomena versus pathological sparkles; reassures when the patient's 'sparkles' are this phenomenon.",
        interpretation: &[
            TestResult { finding: "Pulse-synchronous dots in both eyes", meaning: "Normal blue-field (Scheerer) phenomenon.", points_to: &["entoptic-phenomena"] },
            TestResult { finding: "Dots plus continuous static everywhere, palinopsia, night-vision issues", meaning: "Consider visual snow syndrome.", points_to: &["visual-snow-syndrome"] },
            TestResult { finding: "Sparkles only in one region of one eye", meaning: "Not entoptic — needs retinal assessment.", points_to: &["azoor", "autoimmune-retinopathy"] },
        ],
        safety_note: "Never look at or near the sun.",
    },
];

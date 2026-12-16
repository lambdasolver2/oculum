//! Short anatomy rounds. The same catalogue meshes drive the tour, recognition
//! choices, pointer grading and the explanation following each answer.
use super::*;
mod curriculum;
use curriculum::{PATH, SECTIONS, units};

// Exact catalogue name, spatial cue and functional explanation. Keep each set
// small enough to rotate and pick even on the phone stage.
type Card = (&'static str, &'static str, &'static str);
// Keep application startup independent of atlas parsing. This is also the
// length of the v2 storage format; the catalogue test checks it against PATH.
const STRUCTURES: usize = 776;
struct Lesson {
    system: usize,
    title: &'static str,
    cards: [Card; 4],
}

#[rustfmt::skip]
const CORE: &[Lesson] = &[
    Lesson { system: 0, title: "Skull vault & jaw", cards: [
        ("Frontal bone", "Look above the orbits.", "The forehead curves back to form the roof of each orbit."),
        ("Right parietal bone", "Find the broad plate high on the side.", "It meets its opposite number at the sagittal suture along the crown."),
        ("Occipital bone", "Rotate to the back of the skull.", "The spinal cord continues from the brainstem through its foramen magnum."),
        ("Mandible", "Look for a horseshoe with two upright ends.", "Its condyles articulate with the temporal bones to move the lower jaw."),
    ]},
    Lesson { system: 0, title: "Neck & spine", cards: [
        ("Atlas (C1)", "Find the top ring without a body.", "The skull rocks on its superior facets when you nod."),
        ("Axis (C2)", "Find the peg projecting up into the ring.", "The dens acts as a pivot when the head turns with C1."),
        ("Vertebra C7", "Look for the low cervical spine with a long posterior projection.", "Its prominent spinous process marks the transition toward the thorax."),
        ("Vertebra T1", "Find the lowest vertebra in this set.", "The first thoracic vertebra articulates with the first rib."),
    ]},
    Lesson { system: 0, title: "Chest wall", cards: [
        ("Manubrium of sternum", "Find the broad notched upper plate.", "The clavicles meet it on either side of the jugular notch."),
        ("Body of sternum", "Follow the long flat midline plate down.", "Its junction with the manubrium marks the level of the second costal cartilage."),
        ("Right first rib", "Find the shorter, upper curve.", "The subclavian vessels cross its superior surface on their way to the arm."),
        ("Right second rib", "Look for the longer of the two arcs.", "Its cartilage reaches the sternal angle, a useful starting point for counting ribs."),
    ]},
    Lesson { system: 0, title: "Shoulder to elbow", cards: [
        ("Right clavicle", "Find a horizontal S-shaped strut.", "It holds the shoulder away from the trunk and transmits load to the sternum."),
        ("Right scapula", "Rotate to see a triangular blade.", "Its shallow glenoid cavity receives the humeral head."),
        ("Right humerus", "Follow the single long bone of the arm.", "Its head meets the scapula; its trochlea meets the ulna."),
        ("Right ulna", "Look for the hook at the elbow.", "The olecranon forms the point of the elbow and receives the triceps tendon."),
    ]},
    Lesson { system: 0, title: "Forearm & wrist", cards: [
        ("Right radius", "Look for the forearm bone broadest at the wrist.", "It turns about the ulna during pronation and bears most of the load from the wrist."),
        ("Right scaphoid bone", "Look on the thumb side of the proximal carpal row.", "This boat-shaped bone bridges the carpal rows and articulates with the radius."),
        ("Right lunate bone", "Look just medial to the scaphoid.", "Its crescent profile cups the head of the capitate."),
        ("Right capitate bone", "Find the large central carpal farther from the radius.", "Its rounded head turns within the proximal row during wrist movement."),
    ]},
    Lesson { system: 0, title: "Pelvis & hip", cards: [
        ("Sacrum", "Find the wedge at the back of the pelvis.", "Fused vertebrae transmit spinal loads to the two hip bones."),
        ("Coccyx", "Look below the tip of the sacrum.", "The small tailbone anchors part of the pelvic floor."),
        ("Right hip bone", "Find the flared wing and deep lateral socket.", "Ilium, ischium and pubis meet at the acetabulum."),
        ("Right femur", "Follow the rounded head into the socket.", "Its angled neck offsets the shaft, giving hip muscles leverage."),
    ]},
    Lesson { system: 0, title: "Knee to ankle", cards: [
        ("Right patella", "Look for a small shield in front of the knee.", "This sesamoid bone increases the leverage of the quadriceps tendon."),
        ("Right tibia", "Find the broad medial shin bone.", "Its plateau bears weight at the knee; its lower end forms the medial malleolus."),
        ("Right fibula", "Look for a slender lateral shaft.", "Its distal end forms the lateral malleolus, helping stabilize the ankle."),
        ("Right talus", "Look between the two ankle projections.", "It transfers weight from the leg to the hindfoot."),
    ]},
    Lesson { system: 0, title: "Inside the knee", cards: [
        ("Right anterior cruciate ligament", "Trace the band from the front of the tibial plateau up and back.", "It resists forward displacement of the tibia relative to the femur."),
        ("Right posterior cruciate ligament", "Find the band rising from the back of the plateau.", "It resists backward displacement of the tibia relative to the femur."),
        ("Right medial meniscus", "Find the more open C-shaped cushion.", "It distributes load and is tethered to the deep medial collateral ligament."),
        ("Right lateral meniscus", "Look for the nearly closed ring.", "It is more mobile than its medial partner as the knee bends."),
    ]},
    Lesson { system: 1, title: "Arm actions", cards: [
        ("Right acromial part of deltoid muscle", "Look over the outer shoulder.", "These middle fibres abduct the arm, lifting it out to the side."),
        ("Right long head of biceps brachii", "Follow the front of the arm up to the shoulder.", "It crosses two joints and helps flex the elbow and supinate the forearm."),
        ("Right brachialis muscle", "Look deep to the biceps near the elbow.", "It inserts on the ulna, so it flexes the elbow in any forearm rotation."),
        ("Right long head of triceps brachii", "Turn to the back of the arm.", "It crosses the shoulder and extends the elbow through the olecranon."),
    ]},
    Lesson { system: 1, title: "Hip & thigh", cards: [
        ("Right gluteus maximus muscle", "Find the broad posterior hip muscle.", "Powerful hip extension helps raise the trunk when rising from a chair."),
        ("Right gluteus medius muscle", "Look above and lateral to the largest gluteal muscle.", "It keeps the opposite side of the pelvis from dropping during single-leg stance."),
        ("Right rectus femoris muscle", "Find the long central front thigh muscle.", "Unlike the vasti it crosses the hip, so it flexes the hip as well as extending the knee."),
        ("Right long head of biceps femoris", "Follow the back of the thigh to the outer knee.", "This hamstring extends the hip and flexes the knee."),
    ]},
    Lesson { system: 1, title: "Ankle control", cards: [
        ("Right tibialis anterior muscle", "Look on the front of the shin.", "Dorsiflexion lifts the toes clear of the ground during swing."),
        ("Right soleus muscle", "Look deep to the calf heads.", "It plantarflexes the ankle even with a bent knee and helps steady standing posture."),
        ("Right medial head of gastrocnemius", "Find the inner, usually longer calf bulge.", "It starts above the medial femoral condyle and contributes to push-off."),
        ("Right lateral head of gastrocnemius", "Find the outer calf bulge.", "Both heads cross the knee and ankle and join the calcaneal tendon."),
    ]},
    Lesson { system: 1, title: "Head & neck", cards: [
        ("Right temporalis muscle", "Find the fan above the ear.", "Its fibres converge on the coronoid process to elevate and retract the jaw."),
        ("Right superficial part of masseter", "Find the short thick band over the jaw angle.", "It raises the mandible to close the teeth together."),
        ("Right sternocleidomastoid muscle", "Trace the diagonal strap from behind the ear.", "Acting alone, it turns the face toward the opposite side."),
        ("Right descending part of trapezius muscle", "Look behind the neck toward the shoulder.", "These upper fibres elevate and help upwardly rotate the scapula."),
    ]},
    Lesson { system: 2, title: "Heart chambers", cards: [
        ("Right atrium", "Find the upper chamber on the subject’s right.", "It receives systemic venous blood and empties through the tricuspid valve."),
        ("Right ventricle", "Look for the broad anterior chamber.", "It ejects blood through the pulmonary valve toward the lungs."),
        ("Left atrium", "Rotate behind the heart to see the upper posterior chamber.", "Pulmonary veins bring oxygenated blood here before it crosses the mitral valve."),
        ("Left ventricle", "Follow the heart down to its apex.", "Its thick muscular wall generates pressure to drive systemic blood flow."),
    ]},
    Lesson { system: 2, title: "Great vessels", cards: [
        ("Pulmonary trunk", "Find the outflow crossing in front of the aorta.", "It divides into the two pulmonary arteries serving the lungs."),
        ("Ascending aorta", "Follow the short upward segment below the arch.", "The coronary arteries originate near its root."),
        ("Aortic arch", "Look for the bend above the heart.", "Its branches supply the head, neck and upper limbs."),
        ("Superior vena cava", "Find the large vertical vein on the subject’s right.", "It returns blood from above the diaphragm to the right atrium."),
    ]},
    Lesson { system: 2, title: "Arm arteries", cards: [
        ("Right axillary artery", "Start in the armpit.", "The subclavian artery changes name at the lateral border of the first rib."),
        ("Right brachial artery", "Find the main trunk of the arm.", "It usually divides near the elbow into radial and ulnar arteries."),
        ("Right radial artery", "Follow the thumb side of the forearm.", "Its superficial course near the wrist makes the pulse easy to feel."),
        ("Right ulnar artery", "Follow the little-finger side.", "It usually supplies most of the superficial palmar arch."),
    ]},
    Lesson { system: 2, title: "Venous return", cards: [
        ("Right cephalic vein", "Trace the outer arm toward the shoulder.", "It passes in the deltopectoral groove before draining into the axillary vein."),
        ("Right basilic vein", "Look along the inner arm.", "It joins deep brachial veins to help form the axillary vein."),
        ("Right median cubital vein", "Find the short bridge at the elbow.", "It commonly connects the two major superficial veins across the cubital fossa."),
        ("Right axillary vein", "Follow the proximal deep channel near the shoulder.", "It becomes the subclavian vein at the outer edge of the first rib."),
    ]},
    Lesson { system: 3, title: "Cerebral landmarks", cards: [
        ("Right precentral gyrus", "Find the ridge just in front of the central sulcus.", "Primary motor cortex here directs voluntary movement on the opposite side."),
        ("Right postcentral gyrus", "Find the ridge behind the central sulcus.", "Primary somatosensory cortex receives touch and position information."),
        ("Corpus callosum", "Find the curved bridge at the midline.", "Its fibres connect cortical regions across the hemispheres."),
        ("Right hippocampus", "Look deep in the medial temporal region.", "This curved structure helps form new episodic memories."),
    ]},
    Lesson { system: 3, title: "Deep brain", cards: [
        ("Right thalamus", "Find the central oval above the brainstem.", "It relays much sensory information to the cerebral cortex."),
        ("Hypothalamus", "Look below the thalamus near the midline.", "It links autonomic and endocrine regulation of hunger, thirst and temperature."),
        ("Right pons", "Look for the rounded upper brainstem bulge in this set.", "Pontine nuclei relay cortical information to the cerebellum."),
        ("Right medulla oblongata", "Follow the brainstem downward.", "It contains networks essential for breathing and cardiovascular regulation."),
    ]},
    Lesson { system: 3, title: "Eye & tear film", cards: [
        ("Right lacrimal gland", "Look above the outer corner of the eye.", "It contributes the watery component of the tear film."),
        ("Right cornea", "Find the clear dome at the front.", "The air–cornea interface provides most of the eye’s focusing power."),
        ("Right lens", "Find the small disc behind the front dome.", "Changing its curvature brings nearby objects into focus."),
        ("Right retina", "Look for the broad inner cup at the back.", "Photoreceptors convert light into signals that reach the brain through the optic nerve."),
    ]},
    Lesson { system: 4, title: "Arm nerves", cards: [
        ("Right axillary nerve", "Find the short branch curling around the shoulder.", "It supplies the deltoid and skin over the lateral shoulder."),
        ("Right radial nerve", "Trace the nerve behind the humerus.", "It supplies elbow, wrist and finger extensors."),
        ("Right median nerve", "Follow the central path down the forearm.", "It passes through the carpal tunnel and supplies most thenar muscles."),
        ("Right ulnar nerve", "Look behind the medial elbow.", "It passes behind the medial epicondyle and supplies most intrinsic hand muscles."),
    ]},
    Lesson { system: 4, title: "Leg nerves", cards: [
        ("Right femoral nerve", "Look in front of the hip.", "It supplies quadriceps, enabling active knee extension."),
        ("Right sciatic nerve", "Follow the thick posterior thigh trunk.", "It carries fibres that continue into the tibial and common fibular nerves."),
        ("Right tibial nerve", "Trace the posterior leg toward the inner ankle.", "It supplies plantarflexors and carries sensation from the sole."),
        ("Right common fibular nerve", "Look for the branch turning around the outer knee.", "It winds around the fibular neck before dividing into deep and superficial branches."),
    ]},
    Lesson { system: 5, title: "Conducting airways", cards: [
        ("Epiglottis", "Find the leaf above the airway.", "It folds over the laryngeal inlet during swallowing."),
        ("Trachea", "Follow the central tube downward.", "C-shaped cartilage supports this airway while leaving room for the oesophagus behind it."),
        ("Right main bronchus", "Find the shorter, more vertical branch.", "Its relatively direct course makes it a common route for aspirated material."),
        ("Left main bronchus", "Look for the longer, more horizontal branch.", "It passes under the aortic arch on the way to the left lung."),
    ]},
    Lesson { system: 6, title: "Upper digestive tract", cards: [
        ("Oesophagus", "Trace the narrow tube above the stomach.", "Peristaltic waves propel a swallowed bolus through the diaphragm."),
        ("Stomach", "Find the expanded sac on the subject’s left.", "It mixes food with acid and enzymes before releasing chyme through the pylorus."),
        ("Duodenum", "Follow the first C-shaped bend beyond the stomach.", "It receives bile and pancreatic secretions to support digestion."),
        ("Jejunum", "Look for the coils beyond the first bend.", "Its prominent folds provide surface area for nutrient absorption."),
    ]},
    Lesson { system: 6, title: "Colon route", cards: [
        ("Ascending colon", "Start on the subject’s right.", "It carries contents upward from the caecum toward the liver."),
        ("Transverse colon", "Follow the bridge across the abdomen.", "It connects the hepatic and splenic flexures and hangs from a mesocolon."),
        ("Descending colon", "Trace the left side downward.", "It carries increasingly formed stool toward the pelvis."),
        ("Sigmoid colon", "Find the mobile loop low in the pelvis.", "Its S-shaped course connects the descending colon to the rectum."),
    ]},
    Lesson { system: 7, title: "Urine pathway", cards: [
        ("Right kidney", "Find the bean-shaped organ high in the posterior abdomen.", "Nephrons filter plasma and adjust salt and water balance."),
        ("Right ureter", "Trace the long narrow tube descending into the pelvis.", "Smooth muscle contractions propel urine from renal pelvis to bladder."),
        ("Urinary bladder", "Look for a rounded pelvic reservoir.", "The detrusor muscle contracts to empty stored urine."),
        ("Urethra", "Follow the outlet below the reservoir.", "This final passage carries urine from the bladder to the exterior."),
    ]},
    Lesson { system: 7, title: "Male reproductive tract", cards: [
        ("Right testis", "Find the low oval gonad.", "Seminiferous tubules produce sperm; interstitial cells produce testosterone."),
        ("Right epididymis", "Look along the posterior testicular surface.", "Its coiled duct supports sperm maturation and storage."),
        ("Right ductus deferens", "Trace the long ascending duct.", "Its muscular wall propels sperm toward the ejaculatory duct."),
        ("Prostate", "Look for the central gland below the bladder.", "It surrounds the proximal urethra and contributes fluid to semen."),
    ]},
    Lesson { system: 8, title: "Endocrine signals", cards: [
        ("Pineal gland", "Find the small upper midline gland.", "Its melatonin secretion helps signal darkness to the body."),
        ("Thyroid gland", "Find the butterfly shape in the neck.", "Its follicular cells produce hormones that regulate metabolic activity."),
        ("Right suprarenal gland", "Look above the right kidney.", "Its cortex makes steroid hormones and its medulla releases catecholamines."),
        ("Pancreas", "Find the long gland crossing the upper abdomen.", "Its islets release insulin and glucagon to regulate blood glucose."),
    ]},
    Lesson { system: 8, title: "Immune surveillance", cards: [
        ("Right palatine tonsil", "Look high at the side of the throat.", "Lymphoid tissue here samples material entering through the mouth."),
        ("Right lobe of thymus", "Find the gland behind the upper sternum.", "Developing T cells undergo selection in this organ."),
        ("Right central axillary nodes", "Look for a cluster in the armpit.", "They receive lymph from other axillary groups before it passes to apical nodes."),
        ("Spleen", "Find the largest organ in this set, under the left ribs.", "It filters blood rather than lymph and removes ageing red cells."),
    ]},
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Discover,
    Name,
    Point,
}
use Stage::*;

impl Stage {
    fn label(self) -> &'static str {
        match self {
            Discover => "Discover",
            Name => "Name it",
            Point => "Point to it",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Task {
    lesson: usize,
    index: usize,
    stage: Stage,
}

impl Task {
    fn card(self) -> Card {
        PATH[self.lesson].cards[self.index]
    }

    fn mesh(self) -> usize {
        PATH[self.lesson].ids[self.index]
    }

    fn key(self) -> usize {
        PATH[self.lesson].offset + self.index
    }
}

// Store individual successes, so revisiting a round never awards duplicate
// credit. A later miss queues that specific skill for another attempt.
#[derive(serde::Serialize, Deserialize, Default, Clone, Copy)]
struct Progress {
    seen: bool,
    named: bool,
    located: bool,
    retry_name: bool,
    retry_point: bool,
}

impl Progress {
    fn record(&mut self, stage: Stage, correct: bool) {
        match stage {
            Discover => self.seen = true,
            Name => {
                self.named |= correct;
                self.retry_name = !correct;
            }
            Point => {
                self.located |= correct;
                self.retry_point = !correct;
            }
        }
    }
    fn done(self, stage: Stage) -> bool {
        match stage {
            Discover => self.seen,
            Name => self.named,
            Point => self.located,
        }
    }
}

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "oculum.anatomy.path.v2";

// Access may be denied in private browsing. In that case the same ledger
// continues to work for the session.
#[cfg(target_arch = "wasm32")]
fn storage() -> Option<wasm_bindgen::JsValue> {
    js_sys::Reflect::get(web_sys::window()?.as_ref(), &"localStorage".into()).ok()
}

fn load() -> Vec<Progress> {
    let count = STRUCTURES;
    #[cfg(target_arch = "wasm32")]
    if let Some(data) = storage()
        .and_then(|store| js_sys::Reflect::get(&store, &STORAGE_KEY.into()).ok())
        .and_then(|v| v.as_string())
        .and_then(|raw| serde_json::from_str::<Vec<Progress>>(&raw).ok())
        .filter(|data| data.len() == count)
    {
        return data;
    }
    let ledger = vec![Progress::default(); count];
    #[cfg(target_arch = "wasm32")]
    if let Some(old) = storage()
        .and_then(|store| js_sys::Reflect::get(&store, &"oculum.anatomy.path.v1".into()).ok())
        .and_then(|v| v.as_string())
        .and_then(|raw| serde_json::from_str::<Vec<Progress>>(&raw).ok())
        .filter(|data| data.len() == CORE.len() * 4)
    {
        let mut migrated = ledger;
        for lesson in PATH.iter() {
            if let Some(i) = CORE
                .iter()
                .position(|original| original.title == lesson.title)
            {
                migrated[lesson.offset..lesson.offset + 4].copy_from_slice(&old[i * 4..i * 4 + 4]);
            }
        }
        return migrated;
    }
    ledger
}

#[derive(Default)]
enum Page {
    #[default]
    Map,
    Preview,
    Round,
    Summary,
}

enum Answer {
    Correct,
    Miss(usize),
    Revealed,
}

pub(super) struct Learning {
    page: Page,
    lesson: usize,
    progress: Vec<Progress>,
    tasks: Vec<Task>,
    cursor: usize,
    answer: Option<Answer>,
    hint: bool,
    missed: Vec<Task>,
    // A mixed round draws from multiple lessons and has no next stage.
    course: Option<Stage>,
    seed: u32,
    search: TextEdit,
    results_page: usize,
    practice: bool,
    timed: bool,
    split: Option<f64>,
    elapsed: f64,
}

impl Default for Learning {
    fn default() -> Self {
        Self {
            page: Page::Map,
            lesson: 0,
            progress: load(),
            tasks: Vec::new(),
            cursor: 0,
            answer: None,
            hint: false,
            missed: Vec::new(),
            course: None,
            seed: 0x3271_ae19,
            search: TextEdit::new(""),
            results_page: 0,
            practice: false,
            timed: false,
            split: None,
            elapsed: 0.,
        }
    }
}

impl Learning {
    fn record(&mut self, task: Task, correct: bool) {
        self.progress[task.key()].record(task.stage, correct);
        #[cfg(target_arch = "wasm32")]
        if let (Some(store), Ok(raw)) = (storage(), serde_json::to_string(&self.progress)) {
            let _ = js_sys::Reflect::set(&store, &STORAGE_KEY.into(), &raw.into());
        }
    }

    fn count(&self, lesson: usize, stage: Stage) -> usize {
        let l = &PATH[lesson];
        self.progress[l.offset..][..l.cards.len()]
            .iter()
            .filter(|p| p.done(stage))
            .count()
    }

    fn review(&self) -> Vec<Task> {
        let mut tasks = Vec::new();
        for (lesson, topic) in PATH.iter().enumerate() {
            for (index, p) in self.progress[topic.offset..][..topic.cards.len()]
                .iter()
                .enumerate()
            {
                for (stage, retry) in [(Name, p.retry_name), (Point, p.retry_point)] {
                    if retry {
                        tasks.push(Task {
                            lesson,
                            index,
                            stage,
                        });
                    }
                }
            }
        }
        tasks
    }
}

pub(super) fn open(s: &mut AppState) {
    s.dissect = false;
    let b = &mut s.body;
    b.other = false;
    b.library.active = false;
    b.resources = false;
    b.listing = false;
    b.plane = 0;
    b.orbit = false;
    b.bone_opacity = 1.;
    b.restore();
    b.question = Some(0);
    b.phone = phone::Sheet::Quiz;
    b.learning.page = Page::Map;
}

fn close(s: &mut AppState) {
    let b = &mut s.body;
    b.question = None;
    b.phone = phone::Sheet::None;
    b.restore();
}

fn frame(b: &mut Body, task: Task, solo: bool, highlight: bool) {
    let lesson = &PATH[task.lesson];
    b.system = lesson.system;
    b.mask = SYSTEMS[lesson.system].1;
    b.plane = 0;
    b.hidden.clear();
    b.region(0);
    let ids = if solo {
        vec![task.mesh()]
    } else {
        lesson.ids.clone()
    };
    b.isolate(ids);
    b.selected = highlight.then(|| task.mesh());
    b.phone = phone::Sheet::Quiz;
}

fn preview(b: &mut Body, lesson: usize) {
    b.learning.lesson = lesson;
    b.learning.page = Page::Preview;
    frame(
        b,
        Task {
            lesson,
            index: 0,
            stage: Discover,
        },
        false,
        false,
    );
}

fn show(b: &mut Body) {
    let l = &mut b.learning;
    l.answer = None;
    l.hint = false;
    let Some(&task) = l.tasks.get(l.cursor) else {
        l.page = Page::Summary;
        return;
    };
    if task.stage == Discover {
        l.record(task, true);
    }
    l.split = l.timed.then(now);
    frame(b, task, false, task.stage != Point);
}

fn start(b: &mut Body, mut tasks: Vec<Task>, course: Option<Stage>) {
    let l = &mut b.learning;
    if course != Some(Discover) {
        // Vary order on each replay without a platform-specific RNG.
        l.seed ^= (b.last_frame * 1000.) as u32;
        for i in (1..tasks.len()).rev() {
            l.seed = l.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            tasks.swap(i, (l.seed >> 8) as usize % (i + 1));
        }
    }
    l.course = course;
    l.timed = false;
    l.elapsed = 0.;
    l.split = None;
    l.tasks = tasks;
    l.cursor = 0;
    l.missed.clear();
    l.page = Page::Round;
    show(b);
}

fn stage(b: &mut Body, stage: Stage) {
    let lesson = b.learning.lesson;
    let tasks = (0..PATH[lesson].cards.len())
        .map(|index| Task {
            lesson,
            index,
            stage,
        })
        .collect();
    start(b, tasks, Some(stage));
}

fn grade(b: &mut Body, choice: Option<usize>) {
    let l = &mut b.learning;
    if !matches!(l.page, Page::Round) || l.answer.is_some() {
        return;
    }
    let task = l.tasks[l.cursor];
    if let Some(started) = l.split.take() {
        l.elapsed += (now() - started).max(0.);
    }
    let correct = choice == Some(task.index);
    l.answer = Some(match choice {
        Some(_) if correct => Answer::Correct,
        Some(index) => Answer::Miss(index),
        None => Answer::Revealed,
    });
    if !correct {
        l.missed.push(task);
    }
    l.record(task, correct);
    if b.only
        .as_ref()
        .is_some_and(|ids| !ids.contains(&task.mesh()))
    {
        frame(b, task, true, true);
    } else {
        b.selected = Some(task.mesh());
        b.phone = phone::Sheet::Quiz;
    }
}

pub(super) fn pick(b: &mut Body, id: usize) {
    let l = &b.learning;
    if !matches!(l.page, Page::Round) || l.answer.is_some() {
        return;
    }
    let task = l.tasks[l.cursor];
    // Ignore stale picks from the previous GPU frame or unrelated scenes.
    let Some(index) = PATH[task.lesson].ids.iter().position(|&mesh| mesh == id) else {
        return;
    };
    match task.stage {
        Point => grade(b, Some(index)),
        Discover => {
            b.learning.cursor = index;
            show(b);
        }
        Name => {}
    }
}

fn action(label: impl Into<String>, primary: bool, f: impl Fn(&mut AppState) + 'static) -> El {
    let label = label.into();
    col()
        .role("button")
        .focusable(true)
        .label(label.clone())
        .w_full()
        .min_h(42.)
        .padding(10.)
        .radius(10.)
        .fill(if primary { GOLD_BG } else { CARD })
        .border(1., if primary { GOLD } else { BORDER })
        .hover_fill(CARD_HI)
        .child(para(label, 11.5, if primary { ACCENT_INK } else { TEXT }))
        .on_press(f)
}

fn controls() -> El {
    row().w_full().flex_wrap().center_y().gap(6.)
}

// Measure only the answer intervals. Feedback and review can take as long as
// the learner needs, and a background animation loop isn't needed for timing.
fn now() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() / 1000.
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: OnceLock<std::time::Instant> = OnceLock::new();
        START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_secs_f64()
    }
}

fn filtered(l: &Learning) -> Vec<usize> {
    let query = l.search.text.trim().to_lowercase();
    PATH.iter()
        .enumerate()
        .filter(|(_, topic)| {
            if query.is_empty() {
                topic.unit == PATH[l.lesson].unit
            } else {
                query
                    .split_whitespace()
                    .all(|word| topic.search.contains(word))
            }
        })
        .map(|(i, _)| i)
        .collect()
}

fn practice(b: &mut Body, mode: Option<Stage>, timed: bool) {
    let mut tasks = Vec::new();
    let mut seed = b.learning.seed ^ (b.last_frame * 1000.) as u32;
    for lesson in filtered(&b.learning) {
        let n = PATH[lesson].cards.len();
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let pick = (seed >> 8) as usize % n;
        // Unit tests sample one structure per lesson. Free practice draws
        // without replacement from the entire selected pool.
        for index in 0..n {
            if mode.is_none() && index != pick {
                continue;
            }
            let stage = mode.unwrap_or(if tasks.len() % 2 == 0 { Name } else { Point });
            tasks.push(Task {
                lesson,
                index,
                stage,
            });
        }
    }
    if tasks.is_empty() {
        return;
    }
    start(b, tasks, None);
    if mode.is_some() {
        b.learning.tasks.truncate(10);
    }
    if timed {
        b.learning.timed = true;
        b.learning.split = Some(now());
    }
}

fn map(l: &Learning, mut ui: El) -> El {
    let mastered = l.progress.iter().filter(|p| p.named && p.located).count();
    let seen = l.progress.iter().filter(|p| p.seen).count();
    let review = l.review().len();
    ui = ui.child(section_title("Anatomy path")).child(lead(format!(
        "{} units  ·  {} lessons  ·  {seen} explored\n{mastered} of {} named and located",
        units().count(),
        PATH.len(),
        l.progress.len()
    )));
    if review > 0 {
        ui = ui.child(action(
            format!("Review mistakes  ·  {review}"),
            true,
            |s| {
                let tasks = s.body.learning.review();
                start(&mut s.body, tasks, None);
            },
        ));
    }
    ui = ui
        .child(
            controls()
                .child(chip("Lessons", !l.practice, |s| s.body.learning.practice = false).h(38.))
                .child(
                    chip("Free practice", l.practice, |s| {
                        s.body.learning.practice = true
                    })
                    .h(38.),
                ),
        )
        .child(
            text_input(&l.search, style(11.5, 450.))
                .key("learning-search")
                .label("Search lessons and structures")
                .placeholder("Find a lesson or structure", MUTED)
                .single_line()
                .w_full()
                .h(42.)
                .padding(10.)
                .radius(10.)
                .fill(INSET)
                .border(1., BORDER)
                .color(TEXT)
                .on_edit(|s: &mut AppState| {
                    s.body.learning.results_page = 0;
                    &mut s.body.learning.search
                }),
        );
    let current = &PATH[l.lesson];
    let matches = filtered(l);
    let search = !l.search.text.trim().is_empty();
    if search {
        ui = ui.child(
            controls()
                .child(lead(format!("{} matching lessons", matches.len())))
                .child(chip("Clear", false, |s| {
                    s.body.learning.search = TextEdit::new("");
                    s.body.learning.results_page = 0;
                })),
        );
        if matches.is_empty() {
            return ui.child(note(
                "Try a shorter name, such as “carpal” or “renal”.",
                MUTED,
            ));
        }
    } else {
        let mut sections = controls();
        let mut groups = controls();
        for &(name, first, last) in SECTIONS {
            let active = (first..=last).contains(&current.unit);
            sections = sections.child(
                chip(name, active, move |s| {
                    s.body.learning.lesson = units().find(|(_, u)| u.unit == first).unwrap().0;
                })
                .h(38.),
            );
            if active {
                for (i, unit) in units().filter(|(_, u)| (first..=last).contains(&u.unit)) {
                    groups = groups.child(
                        chip(
                            format!("{:02}", unit.unit),
                            unit.unit == current.unit,
                            move |s| {
                                s.body.learning.lesson = i;
                            },
                        )
                        .label(unit.group)
                        .h(40.),
                    );
                }
            }
        }
        ui = ui
            .child(sections)
            .child(rule_line())
            .child(groups)
            .child(para(
                format!("Unit {:02} · {}", current.unit, current.group),
                13.,
                ACCENT_INK,
            ));
    }
    let pool: usize = matches.iter().map(|&i| PATH[i].cards.len()).sum();
    let done: usize = matches
        .iter()
        .map(|&i| l.count(i, Name) + l.count(i, Point))
        .sum();
    ui = ui.child(note(
        format!("{pool} structures  ·  {done}/{} marks", pool * 2),
        MUTED,
    ));
    if l.practice {
        ui = ui.child(lead(format!(
            "Draw {} questions from the selected lessons. Search across units or clear the search to use one unit.",
            pool.min(10)
        )));
        for timed in [false, true] {
            if timed {
                ui = ui.child(eyebrow("TIME TRIAL")).child(note(
                    "Beat 60 seconds. Each miss adds 3 s. The clock pauses during feedback.",
                    MUTED,
                ));
            }
            let mut options = controls();
            for mode in [Name, Point] {
                options = options.child(
                    chip(mode.label(), timed, move |s| {
                        practice(&mut s.body, Some(mode), timed)
                    })
                    .h(42.),
                );
            }
            ui = ui.child(options);
        }
        return ui;
    }
    if !search {
        ui = ui.child(action(
            format!("Unit test  ·  {} questions", matches.len()),
            false,
            |s| practice(&mut s.body, None, false),
        ));
    }
    const PER_PAGE: usize = 10;
    let page = if search {
        l.results_page.min((matches.len() - 1) / PER_PAGE)
    } else {
        0
    };
    let limit = if search { PER_PAGE } else { matches.len() };
    let mut previous = 0;
    for &i in matches.iter().skip(page * PER_PAGE).take(limit) {
        let lesson = &PATH[i];
        if search && previous != lesson.unit {
            previous = lesson.unit;
            ui = ui.child(note(format!("Unit {previous}  ·  {}", lesson.group), GOLD));
        }
        let done = l.count(i, Name) + l.count(i, Point);
        ui = ui.child(action(
            format!(
                "{:02}   {}  ·  {done}/{}",
                i + 1,
                lesson.title,
                lesson.cards.len() * 2
            ),
            i == l.lesson,
            move |s| preview(&mut s.body, i),
        ));
    }
    if search && matches.len() > PER_PAGE {
        let mut nav = controls();
        if page > 0 {
            nav = nav.child(chip("Previous", false, move |s| {
                s.body.learning.results_page = page - 1
            }));
        }
        if (page + 1) * PER_PAGE < matches.len() {
            nav = nav.child(chip("More results", true, move |s| {
                s.body.learning.results_page = page + 1
            }));
        }
        return ui.child(nav);
    }
    if search {
        return ui;
    }
    ui.child(action("Mixed test  ·  1 per system", false, |s| {
        let mut seed = s.body.learning.seed ^ (s.body.last_frame * 1000.) as u32;
        let mut draw = |count: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize % count
        };
        let tasks = (0..SYSTEMS.len())
            .map(|system| {
                let mut lessons = PATH
                    .iter()
                    .enumerate()
                    .filter(|(_, lesson)| lesson.system == system);
                let choice = draw(lessons.clone().count());
                let lesson = lessons.nth(choice).unwrap().0;
                Task {
                    lesson,
                    index: draw(PATH[lesson].cards.len()),
                    stage: if system % 2 == 0 { Name } else { Point },
                }
            })
            .collect();
        start(&mut s.body, tasks, None);
    }))
}

fn preview_view(l: &Learning, mut ui: El) -> El {
    let lesson = &PATH[l.lesson];
    ui = ui
        .child(para(lesson.title, 15., TEXT))
        .child(lead(
            lesson
                .cards
                .iter()
                .map(|card| card.0)
                .collect::<Vec<_>>()
                .join("  ·  "),
        ))
        .child(note(
            "Explore these structures, then earn one mark for each name and each 3D location.",
            MUTED,
        ));
    for mode in [Discover, Name, Point] {
        ui = ui.child(action(
            format!(
                "{}    {}/{}",
                mode.label(),
                l.count(l.lesson, mode),
                lesson.cards.len()
            ),
            mode == Discover,
            move |s| stage(&mut s.body, mode),
        ));
    }
    ui
}

fn next(b: &mut Body) {
    b.learning.cursor += 1;
    show(b);
}

fn round(b: &Body, mut ui: El) -> El {
    let l = &b.learning;
    let task = l.tasks[l.cursor];
    let (name, cue, fact) = task.card();
    let lesson = &PATH[task.lesson];
    let last = l.cursor + 1 == l.tasks.len();
    ui = ui.child(note(
        format!(
            "{}   ·   {}   {}/{}",
            lesson.title,
            task.stage.label(),
            l.cursor + 1,
            l.tasks.len()
        ),
        MUTED,
    ));
    if l.timed {
        let score = l.elapsed + 3. * l.missed.len() as f64;
        ui = ui.child(eyebrow(if l.answer.is_some() {
            format!("PAUSED  ·  {score:.1} / 60 s")
        } else {
            format!("TIME TRIAL  ·  LAST SPLIT {score:.1} s")
        }));
    }
    if let Some(answer) = &l.answer {
        ui = ui.child(match answer {
            Answer::Correct => para("Correct", 13., GREEN),
            Answer::Miss(index) => {
                let (wrong, clue, _) = lesson.cards[*index];
                para(format!("You chose {wrong} · {clue}"), 11.5, WARN)
            }
            Answer::Revealed => para("Added to review", 11.5, GOLD),
        });
    }
    if task.stage == Discover || l.answer.is_some() {
        let solo = b.only.as_ref().is_some_and(|ids| ids.len() == 1);
        ui = ui
            .child(para(name, 14., ACCENT_INK))
            .child(lead(if cue.ends_with('.') {
                cue.to_string()
            } else {
                format!("Look for: {cue}")
            }))
            .child(lead(fact));
        let mut buttons = controls();
        if task.stage == Discover && l.cursor > 0 {
            buttons = buttons.child(
                chip("Back", false, |s| {
                    s.body.learning.cursor -= 1;
                    show(&mut s.body);
                })
                .h(40.),
            );
        }
        return ui
            .child(
                buttons
                    .child(
                        chip(if solo { "Group" } else { "Isolate" }, false, move |s| {
                            frame(&mut s.body, task, !solo, true)
                        })
                        .h(40.),
                    )
                    .child(
                        chip(if last { "Finish" } else { "Next" }, true, |s| {
                            next(&mut s.body)
                        })
                        .h(40.),
                    ),
            )
            .child(note(
                "Drag to rotate. On a phone, lower the drawer to inspect the model and tap Quiz to return.",
                MUTED,
            ));
    }
    if task.stage == Point {
        ui = ui.child(para(format!("Find {name}"), 14., TEXT));
        // All four/five real meshes stay eligible when a capsule, nerve or
        // deeper surface is hidden. Order doesn't depend on the correct answer.
        let solo = b.only.as_deref().and_then(|ids| match ids {
            [id] => lesson.ids.iter().position(|mesh| mesh == id),
            _ => None,
        });
        if let Some(index) = solo {
            let id = lesson.ids[index];
            ui = ui
                .child(lead(format!(
                    "Shape {} of {} · Rotate to compare the surfaces.",
                    index + 1,
                    lesson.ids.len()
                )))
                .child(action("Choose this shape", true, move |s| {
                    pick(&mut s.body, id)
                }))
                .child(
                    controls()
                        .child(
                            chip("Next shape", false, move |s| {
                                let index = (index + 1) % lesson.ids.len();
                                frame(&mut s.body, Task { index, ..task }, true, false);
                            })
                            .h(40.),
                        )
                        .child(
                            chip("Group", false, move |s| {
                                frame(&mut s.body, task, false, false)
                            })
                            .h(40.),
                        ),
                );
        } else {
            ui = ui
                .child(lead(
                    "Drag to rotate. Tap the structure on the model to answer.",
                ))
                .child(action("Locate in 3D", true, move |s| {
                    frame(&mut s.body, task, false, false);
                    s.body.phone = phone::Sheet::None;
                }))
                .child(action("Compare one at a time", false, move |s| {
                    frame(&mut s.body, Task { index: 0, ..task }, true, false)
                }));
        }
    } else {
        let solo = b.only.as_ref().is_some_and(|ids| ids.len() == 1);
        ui = ui
            .child(lead(if solo {
                "Name this structure."
            } else {
                "Which structure is highlighted in gold?"
            }))
            .child(chip(
                if solo { "Show group" } else { "Isolate target" },
                false,
                move |s| frame(&mut s.body, task, !solo, true),
            ));
        for (index, card) in lesson.cards.iter().enumerate() {
            ui = ui.child(action(card.0, false, move |s| {
                grade(&mut s.body, Some(index))
            }));
        }
    }
    if l.hint {
        ui = ui.child(para(cue, 11.5, GOLD));
    }
    ui.child(
        controls()
            .child(
                chip("Hint", l.hint, |s| {
                    s.body.learning.hint = !s.body.learning.hint
                })
                .h(40.),
            )
            .child(chip("Reveal", false, |s| grade(&mut s.body, None)).h(40.)),
    )
}

fn summary(l: &Learning, mut ui: El) -> El {
    let total = l.tasks.len();
    let missed = l.missed.len();
    ui = ui.child(section_title(if l.course == Some(Discover) {
        "Tour complete".to_string()
    } else {
        format!("{} / {total} correct", total - missed)
    }));
    if l.timed {
        let adjusted = l.elapsed + 3. * missed as f64;
        ui = ui
            .child(para(
                format!(
                    "{adjusted:.1} s  ·  {}",
                    if adjusted <= 60. {
                        "Target met"
                    } else {
                        "Target: 60 s"
                    }
                ),
                14.,
                GOLD,
            ))
            .child(note(
                format!(
                    "{:.1} s answering  +  {} s for misses",
                    l.elapsed,
                    missed * 3
                ),
                MUTED,
            ));
    }
    if missed > 0 {
        ui = ui
            .child(lead(
                l.missed
                    .iter()
                    .map(|task| task.card().0)
                    .collect::<Vec<_>>()
                    .join("  ·  "),
            ))
            .child(action(format!("Retry missed  ·  {missed}"), true, |s| {
                let tasks = s.body.learning.missed.clone();
                let course = s.body.learning.course;
                start(&mut s.body, tasks, course);
            }));
    }
    match l.course {
        Some(Discover) => {
            ui = ui.child(action("Practise · Name it", true, |s| {
                stage(&mut s.body, Name)
            }))
        }
        Some(Name) => {
            ui = ui.child(action("Master · Point to it", missed == 0, |s| {
                stage(&mut s.body, Point)
            }))
        }
        Some(Point) if l.lesson + 1 < PATH.len() => {
            let i = l.lesson + 1;
            ui = ui.child(action(
                format!("Next · {}", PATH[i].title),
                missed == 0,
                move |s| preview(&mut s.body, i),
            ));
        }
        _ => {}
    }
    ui.child(action("Repeat round", false, |s| {
        let tasks = s.body.learning.tasks.clone();
        let course = s.body.learning.course;
        let timed = s.body.learning.timed;
        start(&mut s.body, tasks, course);
        s.body.learning.timed = timed;
        s.body.learning.split = timed.then(now);
    }))
}

pub(super) fn view(b: &Body) -> El {
    let l = &b.learning;
    let mut ui = col().w_full().gap(9.).child(heading("LEARN  /  3D", close));
    if !matches!(l.page, Page::Map) {
        let mut nav = controls().child(chip("Path", false, open));
        if !matches!(l.page, Page::Preview) && l.course.is_some() {
            nav = nav.child(chip("Lesson", false, |s| {
                let i = s.body.learning.lesson;
                preview(&mut s.body, i);
            }));
        }
        ui = ui.child(nav);
    }
    match l.page {
        Page::Map => map(l, ui),
        Page::Preview => preview_view(l, ui),
        Page::Round => round(b, ui),
        Page::Summary => summary(l, ui),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_has_distinct_pickable_meshes() {
        let mut ids = std::collections::HashSet::new();
        let mut labels = std::collections::HashSet::new();
        assert_eq!(units().count(), 25);
        assert_eq!(PATH.len(), 186);
        for (lesson, unit) in PATH.iter().enumerate() {
            assert!(unit.system < SYSTEMS.len());
            assert!((4..=5).contains(&unit.cards.len()));
            for index in 0..unit.cards.len() {
                let task = Task {
                    lesson,
                    index,
                    stage: Point,
                };
                let id = task.mesh();
                assert_eq!(task.key(), ids.len());
                assert!(
                    labels.insert(task.card().0),
                    "duplicate label: {}",
                    task.card().0
                );
                assert!(ids.insert(id), "duplicate: {}", task.card().0);
                let part = &catalog().parts[id];
                assert!(part.index_count > 0 && part.vertex_count > 0);
            }
        }
        assert_eq!(ids.len(), STRUCTURES);
    }

    #[test]
    fn search_practice_and_review_share_the_same_mesh_keys() {
        let mut b = Body::new();
        b.learning.search = TextEdit::new("Renal VEIN");
        let matches = filtered(&b.learning);
        assert!(matches.iter().any(|&i| PATH[i].title == "Renal vessels"));
        practice(&mut b, Some(Point), true);
        assert!(b.learning.tasks.iter().all(|t| matches.contains(&t.lesson)));
        let task = b.learning.tasks[0];
        grade(&mut b, None);
        assert!(b.learning.split.is_none());
        assert!(b.learning.review() == [task]);
    }

    #[test]
    fn only_a_correct_retry_clears_the_missed_skill() {
        let mut b = Body::new();
        stage(&mut b, Point);
        let target = b.learning.tasks[0];
        let wrong = Task {
            index: (target.index + 1) % 4,
            ..target
        };
        pick(&mut b, usize::MAX);
        assert!(b.learning.answer.is_none());
        frame(&mut b, wrong, true, false);
        pick(&mut b, wrong.mesh());
        assert_eq!(b.only.as_deref(), Some([target.mesh()].as_slice()));
        pick(&mut b, target.mesh());
        assert_eq!(b.learning.review().len(), 1);
        b.learning.record(
            Task {
                stage: Name,
                ..target
            },
            true,
        );
        let review = b.learning.review();
        assert!(review == [target]);
        start(&mut b, review, None);
        pick(&mut b, target.mesh());
        assert!(b.learning.review().is_empty());
        assert_eq!(b.learning.count(target.lesson, Point), 1);
    }
}

//! Organ-system directory. Resolve names against a specific mesh pack: e.g.
//! cardiac and cerebral ventricles must never enter one another's scenes.
use super::*;
use crate::state::CameraPreset;

type Rules = &'static [(usize, &'static str)];
enum Item {
    Group(&'static str, &'static [Item]),
    Scene(&'static str, Rules),
    Eye(&'static str, CameraPreset),
    Illustration(usize, usize),
    Note(&'static str),
}
use Item::{Eye, Group, Illustration, Note, Scene};

// Part::pack() numbers. Only use the original reference for missing structures.
const BASE_BONE: usize = 0;
const BASE_GUT: usize = 8;
const URINARY: usize = 9;
const EAR: usize = 12;
const BONE: usize = 16;
const MUSCLE: usize = 17;
const ARTERY: usize = 19;
const VEIN: usize = 20;
const HEART: usize = 21;
const CNS: usize = 22;
const AIR: usize = 23;
const GUT: usize = 24;
const GLAND: usize = 26;
const LYMPH: usize = 27;
const SENSE: usize = 28;
const GENITAL: usize = 29;
const NERVE: usize = 31;
const DERMATOMES: usize = 32;
const TERRITORIES: usize = 33;
const FEMALE: usize = 34;
// Supplemental packs share the sensory and urinary visibility layers.
const HEARING: usize = 35;
const RENAL_PELVIS: usize = 36;

const GREAT: &str = "ascending aorta|aortic arch|pulmonary trunk|pulmonary artery";
const RETURN: &str = "superior vena cava|vena cava (thoracic|pulmonary vein";
const CIRCLE: &str = "communicating artery|left anterior cerebral artery|right anterior cerebral artery|posterior cerebral artery|internal carotid artery|=basilar artery";
const CEREBRAL: &str = "cerebral artery|communicating artery|callosomarginal|pericallosal|striate branches|parieto-occipital|sulcus|angular gyrus|frontobasal|basilar artery";
const ORBITAL: &str = "ophthalmic artery|central retinal|posterior ciliary|lacrimal artery|supra-orbital|supratrochlear";
const MESENTERIC: &str = "mesenteric|ileocolic|colic artery|sigmoid arteries|appendicular";
const PORTAL: &str =
    "portal vein|mesenteric vein|splenic vein|colic vein|sigmoid veins|gastro-omental";
const PALM: &str = "palmar|radial artery|ulnar artery";
const FOOT: &str = "plantar|dorsalis pedis|metatarsal|digital arteries of foot|tarsal artery|arcuate artery|calcaneal";

#[rustfmt::skip]
const CARDIO: &[Item] = &[
    Group("Heart", &[
        Scene("Structure of the heart", &[(HEART,"*")]),
        Scene("Heart valves", &[(HEART,"leaflet|papillary")]),
        Illustration(1,0),
        Scene("Coronary arteries", &[(ARTERY,"coronary|interventricular|circumflex artery of heart|ascending aorta")]),
        Scene("Veins of the heart", &[(VEIN,"coronary sinus|cardiac vein|vein of left ventricle")]),
        Scene("Great vessels", &[(ARTERY,GREAT),(VEIN,RETURN)]),
    ]),
    Group("Arteries", &[
        Scene("Arteries overview", &[(ARTERY,"*")]),
        Scene("Aortic arch", &[(ARTERY,"ascending aorta|aortic arch|thoracic aorta|brachiocephalic trunk|common carotid|subclavian artery")]),
        Group("Head and neck", &[
            Scene("Carotids", &[(ARTERY,"carotid")]),
            Scene("External carotid", &[(ARTERY,"external carotid|facial artery|maxillary artery|superficial temporal|left occipital artery|right occipital artery|ascending pharyngeal|middle meningeal")]),
            Scene("Ophthalmic artery", &[(ARTERY,ORBITAL)]),
            Scene("Subclavian and vertebral", &[(ARTERY,"subclavian|vertebral|basilar artery|thyrocervical|costocervical|internal thoracic")]),
            Scene("Cerebral arterial circle", &[(ARTERY,CIRCLE)]),
            Scene("Cerebral arteries", &[(ARTERY,CEREBRAL)]),
        ]),
        Scene("Aorta", &[(ARTERY,"aorta|aortic arch")]),
        Group("Abdomen and pelvis", &[
            Scene("Coeliac trunk", &[(ARTERY,"coeliac|hepatic|splenic| gastric artery|gastroduodenal")]),
            Scene("Mesenteric arteries", &[(ARTERY,MESENTERIC)]),
            Scene("Iliacs and pelvis", &[(ARTERY,"iliac artery|iliolumbar|obturator|internal pudendal|gluteal|median sacral")]),
        ]),
        Group("Upper limb", &[
            Scene("Upper limb arteries", &[(ARTERY," axillary|brachial|humeral|radial artery|ulnar|interosseous|carpal|palmar|digital arteries of hand|radial collateral")]),
            Scene("Palmar arches", &[(ARTERY,PALM)]),
        ]),
        Group("Lower limb", &[
            Scene("Lower limb arteries", &[(ARTERY,"femoral|popliteal|genicular|tibial|fibular"),(ARTERY,FOOT)]),
            Scene("Arteries of the foot", &[(ARTERY,FOOT)]),
        ]),
    ]),
    Group("Veins", &[
        Scene("Veins overview", &[(VEIN,"*")]),
        Scene("Dural sinuses", &[(VEIN,"sagittal sinus|straight sinus|transverse sinus|sigmoid sinus|petrosal sinus|cavernous sinus|occipital sinus|basilar venous plexus")]),
        Scene("Veins of the neck", &[(VEIN,"jugular|vertebral|brachiocephalic|subclavian|thyroid")]),
        Scene("Venae cavae and azygos", &[(VEIN,"vena cava|azygos")]),
        Scene("Portal system", &[(VEIN,PORTAL)]),
        Scene("Superficial upper limb", &[(VEIN," cephalic vein|basilic|median cubital|median antebrachial|dorsal venous network of hand|superficial venous palmar")]),
        Scene("Deep upper limb", &[(VEIN," axillary|brachial veins|radial veins|ulnar veins|deep venous palmar")]),
        Scene("Saphenous veins", &[(VEIN,"saphenous|dorsal venous arch of foot")]),
        Scene("Deep lower limb", &[(VEIN,"femoral|popliteal|genicular|tibial|fibular|plantar")]),
    ]),
    Group("Lymphatic", &[
        Scene("Lymphatic overview", &[(LYMPH,"*")]),
        Scene("Lymphoid organs", &[(LYMPH,"thymus|spleen|tonsil")]),
        Scene("Head and neck lymph nodes", &[(LYMPH,"cervical|jugul|auricular|parotid|mandibular|occipital|mastoid|submental|nasolabial|retropharyngeal|thyroid|pretracheal|supraclavicular|bucinator")]),
        Scene("Axillary lymph nodes", &[(LYMPH,"axillary|interpectoral")]),
        Scene("Thoracic lymph nodes", &[(LYMPH,"thoracic|bronchial|intrapulmonary|pericardial|azygos|intercostal|parasternal|subaortic|brachiocephalic|ligamentum arteriosum|superior diaphragmatic")]),
        Scene("Abdominopelvic lymph nodes", &[(LYMPH,"iliac|lumbar|mesenteric|pancreatic|colic|vesical|caecal|pararectal|sigmoid| gastric|epigastric|gastro-omental|pyloric|coeliac|splenic|obturator|sacral|-aortic nodes|lateral aortic nodes|caval|cystic|appendicular")]),
        Scene("Inguinal lymph nodes", &[(LYMPH,"inguinal")]),
    ]),
    Scene("Mediastinum", &[(HEART,"*"),(ARTERY,GREAT),(VEIN,RETURN),(AIR,"trachea|main bronchus"),(LYMPH,"thymus")]),
];

const CRANIAL: &str = "nerve (|vestibular nerve|trigeminal|ophthalmic nerve|maxillary nerve|mandibular nerve|optic chiasm|optic tract";
const STEM: &str = "midbrain|pons|medulla oblongata|colliculus|olive";
const NUCLEI: &str = "nucleus of|nucleus ambiguus|salivatory nucleus|vestibular nuclei";
const SINUS: &str = "cavernous sinus";
const WALL: &str = "oculomotor|trochlear|ophthalmic|maxillary";
const FISSURE: &str = "oculomotor|trochlear|ophthalmic|abducens";
const BASE: &str = "temporal bone|sphenoid bone|occipital bone|frontal bone";
const VIII: &str = "vestibulocochlear nerve| cochlear nerve";
const VII_VIII: &str = "facial nerve|vestibular nerve";

#[rustfmt::skip]
const fn cranial_nerves(overview: Item) -> [Item;13] {[
    overview,
    Scene("I · Olfactory", &[(NERVE,"olfactory")]),
    Scene("II · Optic", &[(NERVE,"optic")]),
    Scene("III · Oculomotor", &[(NERVE,"oculomotor")]),
    Scene("IV · Trochlear", &[(NERVE,"trochlear")]),
    Scene("V · Trigeminal", &[(NERVE,"trigeminal|mandibular|maxillary|ophthalmic|alveolar|buccal|lingual nerve|mental nerve|mylohyoid")]),
    Scene("VI · Abducens", &[(NERVE,"abducens")]),
    Scene("VII · Facial", &[(NERVE,"facial nerve|chorda tympani")]),
    Scene("VIII · Vestibulocochlear", &[(NERVE,"vestibular nerve"),(HEARING,VIII)]),
    Scene("IX · Glossopharyngeal", &[(NERVE,"glossopharyngeal")]),
    Scene("X · Vagus", &[(NERVE,"vagus")]),
    Scene("XI · Accessory", &[(NERVE,"accessory nerve")]),
    Scene("XII · Hypoglossal", &[(NERVE,"hypoglossal")]),
]}

#[rustfmt::skip]
const CENTRAL: &[Item] = &[
    Group("Brain", &[
        Scene("Lobes", &[(CNS,"frontal gyrus|temporal gyrus|occipital gyrus|parietal lobule|precentral gyrus|postcentral gyrus|supramarginal gyrus|angular gyrus|occipital pole|temporal pole|insula")]),
        Scene("Gyri and sulci", &[(CNS,"gyrus|gyri|sulcus|sulci")]),
        Scene("Grey nuclei", &[(CNS,"caudate|pallidus|putamen|lentiform|thalamus|amygdaloid|red nucleus|septal nuclei")]),
        Scene("Ventricles", &[(CNS,"ventricle|choroid plexus|aqueduct|interventricular")]),
        Scene("Cerebellum", &[(CNS,"cerebellum|vermis|quadrangular lobule|semilunar lobule|central lobule|gracile lobule|biventral lobule|culmen|declive|flocculus|cerebellar peduncle")]),
        Scene("Blood supply", &[(ARTERY,CEREBRAL),(ARTERY,"vertebral artery|cerebellar artery|internal carotid artery")]),
    ]),
    Group("Brainstem and cranial nerves", &cranial_nerves(Scene("Overview · Brainstem and cranial nerves", &[(CNS,STEM),(NERVE,CRANIAL),(HEARING,VIII)]))),
    Scene("Cranial nerve nuclei", &[(CNS,NUCLEI),(HEARING,"cochlear nucleus")]),
    Scene("Spinal cord", &[(CNS,"spinal|spinothalamic|spinocerebellar|spinotectal|fasciculus|central canal|intermediolateral|intermediomedial|posterolateral tract|nucleus proprius")]),
    Group("Cavernous sinus", &[
        Scene("Cavernous sinus overview", &[(VEIN,SINUS),(ARTERY,"internal carotid"),(NERVE,"oculomotor|trochlear|ophthalmic|maxillary|abducens")]),
        Scene("Lateral wall", &[(VEIN,SINUS),(NERVE,WALL)]),
        Scene("Inside the sinus", &[(VEIN,SINUS),(ARTERY,"internal carotid"),(NERVE,"abducens")]),
        Scene("Carotid siphon", &[(ARTERY,"internal carotid"),(VEIN,SINUS)]),
        Scene("Coronal section", &[(BONE,"sphenoid bone"),(VEIN,SINUS),(GLAND,"hypophysis"),(ARTERY,"internal carotid"),(NERVE,FISSURE)]),
        Scene("Roof and oculomotor triangle", &[(VEIN,SINUS),(NERVE,"oculomotor"),(CNS,"midbrain")]),
        Scene("Superior orbital fissure", &[(BONE,"sphenoid bone"),(NERVE,FISSURE),(VEIN,"superior ophthalmic")]),
        Scene("Tributaries and drainage", &[(VEIN,"cavernous sinus|petrosal sinus|ophthalmic|basilar venous")]),
        Scene("Inside the skull", &[(BONE,BASE),(VEIN,SINUS)]),
    ]),
    Group("Orbit and eye movements", &[
        Eye("Gaze",CameraPreset::Orbit),
        Scene("Muscles", &[(MUSCLE,"rectus muscle|inferior oblique muscle|superior oblique muscle|levator palpebrae"),(SENSE,"sclera")]),
        Eye("Eye in section",CameraPreset::Section),
        Eye("Anterior segment",CameraPreset::Anterior),
        Eye("Fundus",CameraPreset::Fundus),
        Scene("Innervation", &[(NERVE,"optic nerve|oculomotor|abducens|trochlear|ophthalmic"),(SENSE,"sclera")]),
        Scene("Vessels", &[(ARTERY,ORBITAL),(VEIN,"ophthalmic"),(SENSE,"retina")]),
        Scene("Orbital walls", &[(BONE,"sphenoid bone|frontal bone|lacrimal bone|maxilla|zygomatic bone|palatine bone"),(BASE_BONE,"ethmoid")]),
        Scene("Lacrimal apparatus", &[(SENSE,"lacrimal")]),
    ]),
    Group("Ear and hearing", &[
        Scene("From ear canal to cochlea", &[(EAR,"external ear"),(HEARING,"*"),(NERVE,"vestibular nerve")]),
        Scene("Ear canal and eardrum", &[(EAR,"external ear"),(HEARING,"right tympanic membrane")]),
        Illustration(2,0), // Ossicles
        Illustration(2,1), // Stapes and oval window
        Scene("VII and VIII", &[(NERVE,VII_VIII),(HEARING,VIII),(HEARING,"cochlear nucleus"),(CNS,"vestibular nuclei|motor nucleus of facial")]),
        Illustration(2,2), // Labyrinth
        Illustration(2,3), // Vestibule and canals
        Illustration(2,4), // Utricle and saccule
        Group("cochlea", &[
            Illustration(2,5), // Cochlear scalae
            Illustration(2,6), // Cochlear section
            Illustration(2,7), // Cochlear duct
            Illustration(2,8), // Organ of Corti
            Illustration(2,9), // Hair cells
            Scene("Cochlear innervation", &[(HEARING,VIII),(HEARING,"cochlear nucleus")]),
            Illustration(2,10), // Stereocilia
        ]),
    ]),
];

const PLEXUS: &str = "brachial plexus";
const TERMINAL: &str = " axillary nerve|musculocutaneous|median nerve|ulnar nerve|radial nerve";
const COLLATERAL: &str =
    "scapular nerve|thoracodorsal|long thoracic|pectoral nerve|subclavian nerve";
const LUMBAR: &str = "ilio-inguinal|iliohypogastric|genitofemoral|lateral femoral cutaneous| femoral nerve|obturator nerve";
const LOWER: &str = "gluteal nerve|sciatic|tibial nerve|fibular nerve|sural|plantar nerve|saphenous nerve|posterior femoral cutaneous";
const DISTAL: &str = "tibial nerve|plantar nerve|medial sural";

#[rustfmt::skip]
const PERIPHERAL: &[Item] = &[
    Group("Cranial nerves", &cranial_nerves(Scene("Cranial nerves overview", &[(NERVE,CRANIAL),(HEARING,VIII)]))),
    Group("Interactive brachial plexus", &[
        Scene("In situ", &[(NERVE,PLEXUS),(BONE,"clavicle|scapula"),(ARTERY,"subclavian| axillary")]),
        Scene("Terminal branches", &[(NERVE,PLEXUS),(NERVE,TERMINAL)]),
        Scene("Collateral branches", &[(NERVE,PLEXUS),(NERVE,COLLATERAL)]),
    ]),
    Group("Skull base · foramina", &[
        Scene("Internal skull base", &[(BONE,BASE),(BASE_BONE,"ethmoid")]),
        Scene("External skull base", &[(BONE,BASE),(BASE_BONE,"ethmoid"),(BONE,"maxilla|palatine bone|vomer")]),
        Group("Openings", &[
            Scene("Cribriform plate", &[(BASE_BONE,"ethmoid"),(NERVE,"olfactory")]),
            Scene("Optic canal", &[(BONE,"sphenoid bone"),(NERVE,"optic nerve"),(ARTERY,"ophthalmic artery")]),
            Scene("Superior orbital fissure", &[(BONE,"sphenoid bone"),(NERVE,FISSURE),(VEIN,"superior ophthalmic")]),
            Scene("Foramen rotundum", &[(BONE,"sphenoid bone"),(NERVE,"maxillary nerve")]),
            Scene("Foramen ovale", &[(BONE,"sphenoid bone"),(NERVE,"mandibular nerve")]),
            Scene("Foramen spinosum", &[(BONE,"sphenoid bone"),(ARTERY,"middle meningeal")]),
            Scene("Carotid canal", &[(BONE,"temporal bone"),(ARTERY,"internal carotid")]),
            Scene("Foramen lacerum", &[(BONE,"temporal bone|sphenoid bone|occipital bone"),(ARTERY,"internal carotid")]),
            Scene("Internal acoustic meatus", &[(BONE,"temporal bone"),(NERVE,VII_VIII),(HEARING,VIII)]),
            Scene("Stylomastoid foramen", &[(BONE,"temporal bone"),(NERVE,"facial nerve")]),
            Scene("Jugular foramen", &[(BONE,"occipital bone|temporal bone"),(NERVE,"glossopharyngeal|vagus|accessory nerve"),(VEIN,"internal jugular")]),
            Scene("Hypoglossal canal", &[(BONE,"occipital bone"),(NERVE,"hypoglossal")]),
            Scene("Foramen magnum", &[(BONE,"occipital bone"),(CNS,"medulla oblongata"),(ARTERY,"vertebral artery")]),
            Note("Openings are shown by their bones and neighbouring nerves or vessels."),
        ]),
    ]),
    Group("Upper limb", &[
        Scene("Upper limb nerves", &[(NERVE,PLEXUS),(NERVE,TERMINAL),(NERVE,COLLATERAL),(NERVE,"brachial cutaneous|interosseous nerve of forearm")]),
        Scene("Brachial plexus", &[(NERVE,PLEXUS)]),
        Scene("Shoulder", &[(BONE,"scapula|humerus"),(NERVE," axillary nerve|scapular nerve")]),
        Scene("Axillary", &[(NERVE," axillary nerve|superior lateral brachial cutaneous")]),
        Scene("Musculocutaneous", &[(NERVE,"musculocutaneous|lateral antebrachial cutaneous")]),
        Scene("Median", &[(NERVE,"median nerve|anterior interosseous nerve")]),
        Scene("Ulnar", &[(NERVE,"ulnar nerve")]),
        Scene("Radial", &[(NERVE,"radial nerve|posterior interosseous nerve|posterior antebrachial cutaneous")]),
        Group("Anatomical relations", &[
            Scene("Axilla", &[(NERVE,PLEXUS),(ARTERY," axillary"),(VEIN," axillary"),(MUSCLE,"pectoralis minor")]),
            Scene("Cubital fossa", &[(ARTERY,"brachial artery|radial artery|ulnar artery"),(VEIN,"median cubital"),(NERVE,"median nerve|radial nerve"),(MUSCLE,"biceps brachii|pronator teres|brachioradialis")]),
            Scene("Carpal tunnel", &[(MUSCLE,"flexor retinaculum of wrist"),(NERVE,"median nerve"),(MUSCLE,"flexor digitorum profundus|flexor digitorum superficialis|flexor pollicis longus")]),
        ]),
    ]),
    Scene("Trunk", &[(NERVE,"intercostal|sympathetic|spinal nerve|spinal ganglion|cauda equina")]),
    Group("Lower limb", &[
        Scene("Lower limb nerves", &[(NERVE,LUMBAR),(NERVE,LOWER)]),
        Scene("Lumbar plexus", &[(NERVE,LUMBAR)]),
        Scene("Femoral", &[(NERVE," femoral nerve|saphenous nerve")]),
        Scene("Obturator", &[(NERVE,"obturator nerve")]),
        Scene("Gluteal", &[(NERVE,"gluteal nerve")]),
        Scene("Sciatic", &[(NERVE,"sciatic|tibial nerve|common fibular nerve")]),
        Scene("Tibial", &[(NERVE,DISTAL)]),
        Scene("Common fibular", &[(NERVE,"fibular nerve")]),
        Group("Anatomical relations", &[
            Scene("Femoral triangle", &[(NERVE," femoral nerve"),(ARTERY,"femoral artery"),(VEIN,"femoral vein"),(MUSCLE,"sartorius|adductor longus")]),
            Scene("Popliteal fossa", &[(NERVE,"tibial nerve|common fibular"),(ARTERY,"popliteal"),(VEIN,"popliteal"),(MUSCLE,"gastrocnemius|biceps femoris|semitendinosus")]),
            Scene("Tarsal tunnel", &[(NERVE,DISTAL),(ARTERY,"posterior tibial"),(VEIN,"posterior tibial"),(MUSCLE,"flexor retinaculum of ankle")]),
        ]),
    ]),
    Scene("Dermatomes", &[(DERMATOMES,"*")]),
    Group("Myotomes", &[
        Scene("C5", &[(MUSCLE,"deltoid muscle|biceps brachii")]),
        Scene("C6", &[(MUSCLE,"biceps brachii|extensor carpi radialis")]),
        Scene("C7", &[(MUSCLE,"triceps brachii|flexor carpi radialis")]),
        Scene("C8", &[(MUSCLE,"flexor digitorum profundus|flexor pollicis longus")]),
        Scene("T1", &[(MUSCLE,"palmar interossei|dorsal interossei muscles of hand")]),
        Scene("L2", &[(MUSCLE,"iliacus muscle|psoas major")]),
        Scene("L3", &[(MUSCLE,"rectus femoris|vastus")]),
        Scene("L4", &[(MUSCLE,"tibialis anterior muscle")]),
        Scene("L5", &[(MUSCLE,"=left extensor hallucis longus|=right extensor hallucis longus")]),
        Scene("S1", &[(MUSCLE,"gastrocnemius|soleus muscle")]),
        Scene("S2", &[(MUSCLE,"semitendinosus|semimembranosus|biceps femoris")]),
        Note("Representative muscles for each root. Most receive input from several roots."),
    ]),
    Scene("Sensory territories", &[(TERRITORIES,"*")]),
    Scene("Cutaneous nerves", &[(NERVE,"cutaneous|sural nerve|saphenous nerve")]),
];

const BRONCHI: &str = "bronchus|trachea";
const LOBES: &str = "lobe of left lung|lobe of right lung";
const SMALL: &str = "duodenum|ileum|jejunum";
const LARGE: &str = " colon|caecum|appendix|rectum|anal canal|taenia";
const BILIARY: &str = "bile duct|gallbladder";
const RENAL: &str = " renal artery|branch of renal artery|intrarenal arteries";

#[rustfmt::skip]
const RESPIRATORY: &[Item] = &[
    Scene("Nasal mucosa", &[(AIR,"mucosa")]),
    Scene("Nasal cartilages", &[(AIR,"nasal septal cartilage|alar cartilage")]),
    Group("Larynx and trachea", &[
        Scene("Larynx and trachea overview", &[(AIR,"trachea|vocal fold|epiglottis"),(MUSCLE,"arytenoid|cricothyroid"),(BASE_BONE,"cricoid cartilage|thyroid cartilage|arytenoid cartilage")]),
        Scene("Vocal folds", &[(AIR,"vocal fold"),(MUSCLE,"thyro-arytenoid")]),
    ]),
    Scene("Bronchial tree", &[(AIR,BRONCHI)]),
    Group("Lungs", &[
        Scene("Lungs overview", &[(AIR,LOBES),(AIR,"main bronchus|trachea")]),
        Scene("Pleura", &[(AIR,"pleura")]),
        Scene("Lung segments", &[(AIR,"segment of left lung|segment of right lung")]),
    ]),
    Group("Lobule and alveolus", &[
        Illustration(3,0),Illustration(3,1),Illustration(3,2),
        Scene("Air and blood", &[(AIR,BRONCHI),(ARTERY,"lung|pulmonary"),(VEIN,"lung|pulmonary")]),
        Illustration(3,3),Illustration(3,4),
        Group("Pulmonary alveoli",&[Illustration(3,5),Illustration(3,6),Illustration(3,7)]),
        Scene("In the lung", &[(AIR,"segmental bronchus"),(LYMPH,"intrapulmonary")]),
    ]),
];

#[rustfmt::skip]
const DIGESTIVE: &[Item] = &[
    Group("Digestive tract", &[
        Scene("Digestive tract overview", &[(GUT,"tongue|pharynx|oesophagus|stomach"),(GUT,SMALL),(GUT,LARGE)]),
        Scene("Mouth and tongue", &[(GUT,"gingiva|tongue|palate")]),
        Scene("Pharynx", &[(GUT,"pharynx|palate"),(AIR,"laryngopharynx|epiglottis")]),
        Scene("Oesophagus and stomach", &[(GUT,"oesophagus|stomach")]),
        Scene("Small intestine", &[(GUT,SMALL)]),
        Scene("Colon and appendix", &[(GUT,LARGE)]),
    ]),
    Group("Intestinal wall", &[
        Illustration(4,0),
        Scene("Whole loop", &[(GUT,"jejunum")]),
        Scene("Cross-section", &[(GUT,"jejunum")]),
        Illustration(4,1),Illustration(4,2),
        Scene("Mesentery and vessels", &[(BASE_GUT,"mesentery of small intestine"),(ARTERY,MESENTERIC),(VEIN,"mesenteric")]),
        Illustration(4,3),
    ]),
    Group("Liver and pancreas", &[
        Scene("Liver and pancreas overview", &[(GUT,"=liver|pancreas|pancreatic duct"),(GUT,BILIARY)]),
        Scene("Liver segments", &[(GUT,"segment of liver")]),
        Scene("Biliary tract", &[(GUT,BILIARY),(BASE_GUT,"hepatic duct|cystic duct|hepatic biliary tree")]),
        Scene("Liver, stomach, pancreas and vessels", &[(GUT,"=liver|stomach|pancreas"),(ARTERY,"coeliac|hepatic| gastric artery|splenic"),(VEIN,PORTAL)]),
    ]),
    Group("Hepatic lobule", &[
        Illustration(5,0),Illustration(5,1),
        Scene("Portal tract", &[(ARTERY,"hepatic artery"),(VEIN,"portal vein"),(GUT,BILIARY)]),
        Scene("Blood flow", &[(ARTERY,"hepatic artery"),(VEIN,"portal vein|hepatic veins")]),
        Illustration(5,2),Illustration(5,3),Illustration(5,4),Illustration(5,5),Illustration(5,6),
        Scene("In the liver", &[(GUT,"segment of liver"),(VEIN,"portal vein|hepatic veins")]),
    ]),
    Scene("Salivary glands", &[(GUT,"parotid|submandibular|sublingual")]),
];

// This pelvis is a separate reference. Even adjacent organs and vessels
// must come from the same pack rather than the whole-body urinary layer.
const UTERUS: &str = "=body of uterus|cervix of uterus|fundus of uterus|isthmus of uterus";
const ADNEXA: &str =
    "uterine tube|ovary|broad ligament of uterus|round ligament of uterus|uterosacral ligament";
const PELVIC_ORGANS: &str = "urinary bladder|female urethra|=vagina|=rectum|anal canal";
const PERINEAL_MUSCLES: &str = "bulbospongiosus|ischiocavernosus|levator ani|transverse perineal muscle|external anal sphincter|perineal body";

#[rustfmt::skip]
const FEMALE_SCENES: &[Item] = &[
    Scene("Female genital overview", &[(FEMALE,UTERUS),(FEMALE,ADNEXA),(FEMALE,"=vagina|vaginal orifice|vestibule of vagina|labium|clitoris|bulb of vestibule|mons pubis")]),
    Scene("Uterus and adnexa", &[(FEMALE,UTERUS),(FEMALE,ADNEXA)]),
    Scene("Bladder, vagina, rectum", &[(FEMALE,PELVIC_ORGANS),(FEMALE,UTERUS)]),
    Scene("Vessels and ureters", &[(FEMALE,"artery|arteries|vein|ureter|urinary bladder"),(FEMALE,UTERUS)]),
    Scene("Peritoneum and pouch of Douglas", &[(FEMALE,"pelvic peritoneum|recto-uterine pouch|vesico-uterine pouch|urinary bladder|=rectum|=vagina"),(FEMALE,UTERUS)]),
    Scene("Vulva and perineum", &[(FEMALE,"clitoris|labium|bulb of vestibule|vestibule of vagina|vaginal orifice|external urethral orifice|mons pubis|anal canal"),(FEMALE,PERINEAL_MUSCLES)]),
    Scene("Perineal muscles", &[(FEMALE,PERINEAL_MUSCLES)]),
    Scene("All", &[(FEMALE,"*")]),
];

#[rustfmt::skip]
const UROGENITAL: &[Item] = &[
    Group("Kidneys and urinary tract", &[
        Scene("Urinary tract overview", &[(URINARY,"*")]),
        Scene("Kidney", &[(URINARY,"kidney")]),
        Scene("Bladder and urethra", &[(URINARY,"bladder|urethra")]),
        Scene("Kidneys and vessels", &[(URINARY,"kidney"),(ARTERY,RENAL),(VEIN,"renal vein")]),
    ]),
    Scene("Genital", &[(GENITAL,"*")]),
    Group("Female genital", FEMALE_SCENES),
    Group("Kidney structure", &[
        Scene("Section view", &[(URINARY,"right kidney"),(RENAL_PELVIS,"right renal pelvis"),(ARTERY,"intrarenal arteries of right kidney"),(VEIN,"intrarenal veins of right kidney")]),
        Scene("Whole kidney", &[(URINARY,"right kidney")]),
        Illustration(6,0),
        Scene("Upper urinary tract", &[(URINARY,"kidney|ureter")]),
        Scene("Blood supply", &[(ARTERY,RENAL),(VEIN,"renal vein")]),
        Group("Nephron",&[Illustration(6,1),Illustration(6,2),Illustration(6,3),Illustration(6,4),Illustration(6,5),Illustration(6,6)]),
        // The base ureters already contain collecting-system geometry.
        Scene("Renal pelvis", &[(RENAL_PELVIS,"renal pelvis")]),
    ]),
];

#[rustfmt::skip]
const ENDOCRINE: &[Item] = &[
    Scene("Thyroid and parathyroids", &[(GLAND,"thyroid")]),
    Scene("Pituitary and pineal glands", &[(GLAND,"hypophysis|pineal")]),
    Scene("Suprarenal glands", &[(GLAND,"suprarenal")]),
];

const SYSTEM_MENUS: [&[Item]; 7] = [
    CARDIO,
    CENTRAL,
    PERIPHERAL,
    RESPIRATORY,
    DIGESTIVE,
    UROGENITAL,
    ENDOCRINE,
];

fn matches_name(name: &str, term: &str) -> bool {
    match term.strip_prefix('=') {
        Some(exact) => name == exact,
        None => term == "*" || name.contains(term),
    }
}

// Only resolve on selection, never in the per-frame UI builder.
fn members(rules: Rules) -> Vec<usize> {
    catalog()
        .parts
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            if p.id.starts_with("MR-") {
                return None;
            }
            let pack = p.pack();
            let hit = |terms: &str| {
                let name = p.name.to_ascii_lowercase();
                terms.split('|').any(|term| matches_name(&name, term))
            };
            rules
                .iter()
                .any(|&(id, terms)| pack == id && hit(terms))
                .then_some(i)
        })
        .collect()
}

fn choose(b: &mut Body, name: &'static str, rules: Rules) {
    let ids = members(rules);
    if ids.is_empty() {
        return;
    }
    let branch = b.tree.branch;
    b.restore();
    b.tree.branch = branch;
    b.listing = false;
    b.resources = false;
    b.isolate(ids);
    b.tree.scene = Some(name);
    b.angles = match name {
        "Internal skull base" | "Inside the skull" | "Heart valves" => [0., 1.5],
        "External skull base" | "Cerebral arterial circle" => [0., -1.5],
        "Thyroid and parathyroids" | "Popliteal fossa" => [std::f32::consts::PI, 0.],
        "Lobes" | "Gyri and sulci" | "Cerebellum" | "Spinal cord" => [1.35, 0.],
        "Bladder, vagina, rectum" => [std::f32::consts::FRAC_PI_2, 0.],
        "Peritoneum and pouch of Douglas" => [1.25, 0.65],
        "Vulva and perineum" | "Perineal muscles" => [0., -1.5],
        "Uterus and adnexa" | "Vessels and ureters" => [-0.28, 0.35],
        "Female genital overview" | "All" => [-0.45, 0.45],
        "Ear canal and eardrum" => [-1.25, -0.3],
        "From ear canal to cochlea"
        | "Cochlear innervation"
        | "VIII · Vestibulocochlear"
        | "VII and VIII" => [0., 1.15],
        _ => [0.; 2],
    };
    // Keep long vessels and nerve trunks in the model, but frame the local landmark.
    let anchor = match name {
        "Cubital fossa" => "Right median cubital vein",
        "Carpal tunnel" => "Right flexor retinaculum of wrist",
        "Tarsal tunnel" => "Right flexor retinaculum of ankle",
        "Popliteal fossa" => "Right popliteal artery",
        "Axilla" => "Right axillary artery",
        "Coronal section"
        | "Inside the sinus"
        | "Carotid siphon"
        | "Cavernous sinus overview"
        | "Lateral wall"
        | "Roof and oculomotor triangle" => "Anterior intercavernous sinus",
        "Jugular foramen" | "Foramen magnum" | "Foramen lacerum" => "Occipital bone",
        "Carotid canal" => "Right temporal bone",
        "VII and VIII" => "Right vestibulocochlear nerve (VIII)",
        _ => "",
    };
    if let Some(&id) = b
        .tree
        .original
        .iter()
        .find(|&&i| catalog().parts[i].name == anchor)
    {
        b.focus(&[id]);
        b.half = b
            .half
            .max(if name == "VII and VIII" { 0.038 } else { 0.065 });
    }
    // Let Layers derive regions from the meshes. Bilateral limbs have a
    // midline pivot, and many nerves and vessels cross regional boundaries.
    b.region = if rules[0].0 == FEMALE { 5 } else { 0 };
    if matches!(rules[0].0, DERMATOMES | TERRITORIES) {
        // Frame the entire skin map at the atlas overview scale, centred
        // on its own bounds so switching between the two maps stays aligned.
        b.half = REGIONS[0].2;
    }
    let axis = match name {
        "Coronal section" | "Section view" => 3,
        "Cross-section" => 2,
        _ => 0,
    };
    slice::set(b, axis);
}

fn short_label(parent: &str, name: &'static str) -> &'static str {
    if name.ends_with(" overview") || name.starts_with("Overview ·") {
        return "Overview";
    }
    if parent == "Cranial nerves" || parent == "Brainstem and cranial nerves" {
        if let Some((number, _)) = name.split_once(" · ") {
            return number;
        }
    }
    name
}
fn count(items: &[Item]) -> usize {
    items
        .iter()
        .map(|item| match item {
            Group(_, children) => count(children),
            Note(_) => 0,
            _ => 1,
        })
        .sum()
}
pub(super) fn menu(b: &Body) -> El {
    let mut list = col().w_full().gap(7.);
    let mut items = SYSTEM_MENUS[b.system - 2];
    let mut title = SYSTEMS[b.system].0;
    let mut level = 2;
    loop {
        let mut choices = row().w_full().flex_wrap().gap(5.);
        if level == 2 {
            choices = choices.child(tree::node("Overview", b.only.is_none(), false, |s| {
                s.dissect = false;
                s.body.plane = 0;
                s.body.load_system(s.body.system);
            }));
        }
        let mut next = None;
        let mut note = None;
        for (index, item) in items.iter().enumerate() {
            let (label, button) = match *item {
                Note(text) => {
                    note = Some(text);
                    continue;
                }
                Group(name, children) => {
                    let open = if level == 2 {
                        b.subsection == index + 1
                    } else if level == 3 {
                        b.tree.branch == Some(name)
                    } else {
                        b.path.get(level - 4) == Some(&name)
                    };
                    if open {
                        next = Some((name, children));
                    }
                    (
                        name,
                        tree::group(name, count(children), open, level, move |s| {
                            if level == 2 {
                                s.body.subsection = if open { 0 } else { index + 1 };
                                s.body.tree.branch = None;
                                s.body.path.clear();
                            } else if level == 3 {
                                s.body.tree.branch = (!open).then_some(name);
                                s.body.path.clear();
                            } else {
                                s.body.path.truncate(level - 4);
                                if !open {
                                    s.body.path.push(name);
                                }
                            }
                        }),
                    )
                }
                Scene(name, rules) => (
                    name,
                    tree::node(
                        short_label(title, name),
                        b.tree.scene == Some(name),
                        true,
                        move |s| {
                            s.dissect = false;
                            choose(&mut s.body, name, rules);
                        },
                    ),
                ),
                Illustration(g, i) => {
                    let name = micro::pages(g)[i];
                    (
                        name,
                        tree::node(name, false, true, move |s| micro::open(s, g, i)),
                    )
                }
                Eye(name, camera) => (
                    name,
                    tree::node(name, false, true, move |s| {
                        open_eye(s);
                        s.set_camera(camera);
                    }),
                ),
            };
            choices = choices.child(button.label(label));
        }
        let mut section = col().w_full().gap(7.).child(choices);
        if let Some(text) = note {
            section = section.child(para(text, 10.2, MUTED));
        }
        if level > 2 && next.is_none() {
            let selected = b.tree.scene.filter(|label| {
                items
                    .iter()
                    .any(|item| matches!(item,Scene(name,_) if name==label))
            });
            section = section.child(
                txt(selected.unwrap_or("Choose a scene"), 10.2, 550., MUTED)
                    .w_full()
                    .wrap(),
            );
        }
        list = list.child(tree::level(level, title, section));
        let Some((name, children)) = next else {
            break;
        };
        title = name;
        items = children;
        level += 1;
    }
    list
}

#[cfg(all(feature = "review", target_arch = "wasm32"))]
pub(super) fn review(cases: &mut review::Cases) {
    fn walk(
        cases: &mut review::Cases,
        system: usize,
        items: &[Item],
        path: &str,
        section: usize,
        branch: Option<&'static str>,
    ) {
        for (i, item) in items.iter().enumerate() {
            match *item {
                Group(name, children) => {
                    let (section, branch) = if section == 0 {
                        (i + 1, None)
                    } else {
                        (section, Some(name))
                    };
                    walk(
                        cases,
                        system,
                        children,
                        &format!("{path} / {name}"),
                        section,
                        branch,
                    );
                }
                Scene(name, rules) => cases.add("systems", format!("{path} / {name}"), move |b| {
                    b.load_system(system);
                    b.subsection = section;
                    b.tree.branch = branch;
                    choose(b, name, rules);
                    b.tree.scene == Some(name)
                }),
                Eye(..) | Note(_) | Illustration(..) => {}
            }
        }
    }
    for (i, items) in SYSTEM_MENUS.iter().enumerate() {
        walk(cases, i + 2, items, SYSTEMS[i + 2].0, 0, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn navigate_all_buttons_through_the_rendered_tree() {
        fn render(s: &AppState, _: &mut Cx<AppState>) -> El {
            col().w(242.).child(system_tree(&s.body))
        }
        fn walk_buttons(
            rt: &mut rune::Runtime<AppState>,
            items: &[Item],
            level: usize,
            counts: &mut [usize; 3],
        ) {
            let key = format!("tree-level-{level}");
            for item in items {
                let name = match *item {
                    Note(_) => continue,
                    Scene(name, _) | Group(name, _) | Eye(name, _) => name,
                    Illustration(g, i) => micro::pages(g)[i],
                };
                rt.click_by_role_in(&key, "button", name);
                rt.settle_all();
                rt.frame(1. / 60.);
                match *item {
                    Group(_, children) => {
                        let child_key = format!("tree-level-{}", level + 1);
                        assert!(
                            rt.elements()
                                .iter()
                                .any(|e| e.key.as_deref() == Some(&child_key)),
                            "{key} / {name}"
                        );
                        walk_buttons(rt, children, level + 1, counts);
                        rt.click_by_role_in(&key, "button", name);
                        rt.settle_all();
                        rt.frame(1. / 60.);
                    }
                    Scene(name, _) => {
                        assert_eq!(rt.state.body.tree.scene, Some(name), "{key}");
                        assert!(!rt.state.body.visible().is_empty());
                        counts[0] += 1;
                    }
                    Illustration(_, _) => {
                        assert!(rt.state.body.micro.active, "{name}");
                        rt.state.body.micro.active = false;
                        counts[1] += 1;
                    }
                    Eye(_, camera) => {
                        assert!(!rt.state.body.active);
                        assert_eq!(rt.state.camera, camera);
                        show_body(&mut rt.state);
                        counts[2] += 1;
                    }
                    Note(_) => unreachable!(),
                }
            }
        }
        let mut rt = rune::Runtime::new(
            AppState::new(),
            render,
            (242., 2400.),
            rune::Env::new(true, 1.),
        );
        rt.frame(1. / 60.);
        let mut counts = [0; 3];
        for (i, items) in SYSTEM_MENUS.iter().enumerate() {
            rt.click_by_role("button", SYSTEMS[i + 2].0);
            rt.settle_all();
            rt.frame(1. / 60.);
            assert_eq!(rt.state.body.system, i + 2);
            rt.click_by_role_in("tree-level-2", "button", "Overview");
            walk_buttons(&mut rt, items, 2, &mut counts);
        }
        assert_eq!(counts, [193, 38, 4]);
    }

    fn walk(items: &[Item], visit: &mut impl FnMut(&'static str, Rules)) {
        for item in items {
            match *item {
                Group(_, children) => walk(children, visit),
                Scene(name, rules) => visit(name, rules),
                Eye(..) | Note(_) | Illustration(..) => {}
            }
        }
    }

    #[test]
    fn catalogue_coverage() {
        let parts = &catalog().parts;
        let mut total = HashSet::new();
        for (index, items) in SYSTEM_MENUS.iter().enumerate() {
            let mut labels = HashSet::new();
            let mut meshes = HashSet::new();
            let mut b = Body::new();
            b.load_system(index + 2);
            walk(items, &mut |name, rules| {
                assert!(labels.insert(name), "ambiguous scene: {name}");
                choose(&mut b, name, rules);
                assert_eq!(b.tree.scene, Some(name));
                assert_eq!(b.visible(), b.tree.original);
                assert!(b.half.is_finite() && b.half > 0.);
                for &(pack, terms) in rules {
                    for term in terms.split('|') {
                        assert!(
                            !term.is_empty()
                                && b.tree.original.iter().any(|&i| {
                                    parts[i].pack() == pack
                                        && matches_name(&parts[i].name.to_ascii_lowercase(), term)
                                }),
                            "{name}: missing '{term}' in pack {pack}"
                        );
                    }
                }
                for &id in &b.tree.original {
                    let p = &parts[id];
                    assert!(p.index_count > 0 && p.vertex_count > 0 && !p.id.starts_with("MR-"));
                    meshes.insert(id);
                    total.insert(id);
                }
            });
            println!(
                "{}: {} scenes, {} meshes",
                SYSTEMS[index + 2].0,
                labels.len(),
                meshes.len()
            );
        }
        println!("{} distinct preset meshes", total.len());
    }

    #[test]
    fn supplemental_scenes_keep_their_own_reference_and_framing() {
        let mut b = Body::new();
        b.load_system(4);
        for (name, pack, count) in [
            ("Dermatomes", DERMATOMES, 62),
            ("Sensory territories", TERRITORIES, 72),
        ] {
            let rules = PERIPHERAL
                .iter()
                .find_map(|item| match *item {
                    Scene(label, rules) if label == name => Some(rules),
                    _ => None,
                })
                .unwrap();
            choose(&mut b, name, rules);
            assert_eq!(b.tree.original.len(), count);
            assert!(
                b.tree
                    .original
                    .iter()
                    .all(|&id| catalog().parts[id].pack() == pack)
            );
            assert!(b.pivot[1] - b.half < 0. && b.pivot[1] + b.half > 1.71);
        }

        b.load_system(7);
        walk(FEMALE_SCENES, &mut |name, rules| {
            choose(&mut b, name, rules);
            assert_eq!(b.mask(), 1 << 18, "{name}");
            assert_eq!(b.region, 5);
            assert!(
                (0.79..0.95).contains(&b.pivot[1]) && b.half < 0.28,
                "{name}"
            );
            let ids = &b.tree.original;
            assert!(ids.iter().all(|&i| catalog().parts[i].pack() == FEMALE));
            let has = |part: &str| ids.iter().any(|&i| catalog().parts[i].name == part);
            match name {
                "Uterus and adnexa" => {
                    assert!(has("Body of uterus") && has("Right ovary") && has("Left ovary"))
                }
                "Vessels and ureters" => assert!(has("Left ureter") && has("Right uterine artery")),
                "Peritoneum and pouch of Douglas" => assert!(has("Recto-uterine pouch")),
                "Perineal muscles" => assert!(has("Levator ani") && b.angles[1] < -1.),
                "All" => assert_eq!(ids.len(), 83),
                _ => assert!(ids.len() < 83),
            }
        });
    }

    #[test]
    fn anatomical_boundaries() {
        for items in SYSTEM_MENUS {
            walk(items, &mut |name, rules| {
                let ids = members(rules);
                let has = |needle: &str| {
                    ids.iter()
                        .any(|&i| catalog().parts[i].name.contains(needle))
                };
                // Both collecting-system references use the urinary switch.
                // A preset must not rely on the renderer to hide duplicates.
                if ids
                    .iter()
                    .any(|&i| catalog().parts[i].pack() == RENAL_PELVIS)
                {
                    assert!(!has("ureter"), "{name}");
                }
                match name {
                    "Hearing overview" => {
                        assert_eq!(
                            ids.iter()
                                .filter(|&&i| catalog().parts[i].pack() == HEARING)
                                .count(),
                            12
                        );
                        assert!(has("tympanic membrane") && has("auditory tube"));
                    }
                    "VIII · Vestibulocochlear" => {
                        assert_eq!(ids.len(), 6);
                        assert!(
                            has("vestibulocochlear nerve")
                                && has(" cochlear nerve")
                                && has("vestibular nerve")
                        );
                    }
                    "Cochlear nuclei" => {
                        assert_eq!(ids.len(), 4);
                        assert!(
                            has("anterior cochlear nucleus") && has("posterior cochlear nucleus")
                        );
                    }
                    "Renal pelvis" => {
                        assert_eq!(ids.len(), 2);
                        assert!(has("Right renal pelvis") && has("Left renal pelvis"));
                    }
                    "Section view" => {
                        assert!(has("Right renal pelvis") && !has("Left renal pelvis"))
                    }
                    "Upper urinary tract" => assert!(has("Right ureter") && has("Left ureter")),
                    "Axillary"
                    | "Axilla"
                    | "Upper limb arteries"
                    | "Deep upper limb"
                    | "Terminal branches" => {
                        assert!(has(" axillary") && !has("maxillary"), "{name}");
                    }
                    "Coeliac trunk" => assert!(has(" gastric artery") && !has("epigastric")),
                    "Carpal tunnel" => assert!(has("retinaculum of wrist") && has("median nerve")),
                    "Tarsal tunnel" => assert!(has("retinaculum of ankle") && has("tibial nerve")),
                    "Thyroid and parathyroids" => {
                        assert!(has("Thyroid gland") && has("parathyroid"))
                    }
                    "Ventricles" => assert!(has("lateral ventricle") && !has("left ventricle")),
                    "Kidneys and vessels" => assert!(
                        has("Left kidney")
                            && has("Right kidney")
                            && has("renal vein")
                            && has("renal artery")
                            && !has("suprarenal")
                    ),
                    "Liver segments" => assert_eq!(ids.len(), 8),
                    "Lung segments" => assert_eq!(ids.len(), 19),
                    _ => {}
                }
            });
        }
    }
}

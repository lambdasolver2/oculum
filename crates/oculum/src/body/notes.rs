//! Inspector notes keyed to anatomical names in the two mesh catalogs.
use super::{Body, El, catalog, col, disclosure, lead};

type Note = &'static str;

pub(super) fn sections(b: &Body, i: usize) -> Option<El> {
    let part = catalog().parts.get(i)?;
    let name = part.name.to_ascii_lowercase();
    let paired = name
        .strip_prefix("left ")
        .or_else(|| name.strip_prefix("right "))
        .unwrap_or(&name);
    let mut list = col().w_full().gap(6.0);
    if part.layer == 0 {
        if let Some(notes) = fracture_notes(paired) {
            let titles = [
                "APPLIED ANATOMY",
                "FRACTURES",
                "PITFALLS",
                "ASSOCIATED INJURIES",
                "IMAGING",
                "CLINICAL PEARLS",
            ];
            for ((bit, title), text) in [1, 8, 16, 32, 64, 128].into_iter().zip(titles).zip(notes) {
                list = list.child(disclosure(b, bit, title, lead(text)));
            }
            return Some(list);
        }
    }

    let (titles, notes) = match part.layer {
        0 => (["LANDMARKS & RELATIONS", "CLINICAL PEARLS"], bone(paired)?),
        1 => (["ACTION", "INNERVATION"], muscle(paired)?),
        _ => (
            ["RELATIONS", "CLINICAL PEARLS"],
            organ(part.layer, &name, paired)?,
        ),
    };
    Some(
        list.child(disclosure(b, 1, "APPLIED ANATOMY", lead(notes[0])))
            .child(disclosure(b, 8, titles[0], lead(notes[1])))
            .child(disclosure(b, 128, titles[1], lead(notes[2]))),
    )
}

fn fracture_notes(name: &str) -> Option<[Note; 6]> {
    let (region, level) = match name {
        "atlas" | "atlas (c1)" => {
            return Some([
                "C1 supports the occipital condyles on two lateral masses joined by anterior and posterior arches. It has no vertebral body.",
                "Axial loading can drive the lateral masses apart and break the ring at several points.",
                "A congenital cleft in the posterior arch usually has smooth, corticated edges. An acute break typically has sharper, irregular margins.",
                "The transverse ligament restrains the dens against the anterior arch. Disruption can destabilise C1–C2.",
                "Axial CT shows both arches. Coronal views reveal how the lateral masses align with C2.",
                "Nodding occurs mainly between the skull and C1. Turning the head relies heavily on rotation of C1 around the dens.",
            ]);
        }
        "axis" | "axis (c2)" => {
            return Some([
                "The dens rises from C2 into the ring of C1. Its anterior surface forms a pivot joint with the anterior arch.",
                "A type II odontoid fracture crosses the base of the dens. A type III fracture extends into the body of C2.",
                "The disc below the axis is C2–C3. There is no disc between the atlas and axis.",
                "Bilateral fractures through the C2 pars can accompany disruption of the C2–C3 disc and ligaments.",
                "A midline sagittal CT view profiles the dens. Move laterally on each side to see the pars and facet joints.",
                "Fractures at the narrow base of the dens are particularly prone to nonunion.",
            ]);
        }
        "vertebra c3" | "third cervical vertebra" => (
            "C",
            "At C3 the body bears raised lateral lips called uncinate processes. The C3 nerve exits above this vertebra, between C2 and C3.",
        ),
        "vertebra c4" | "fourth cervical vertebra" => (
            "C",
            "The C4 nerve exits through the C3–C4 foramen. Its anterior ramus usually provides the largest contribution to the phrenic nerve.",
        ),
        "vertebra c5" | "fifth cervical vertebra" => (
            "C",
            "The C5 root exits above the C5 pedicle. It contributes to the axillary and musculocutaneous nerves, linking this level to shoulder abduction and elbow flexion.",
        ),
        "vertebra c6" | "sixth cervical vertebra" => (
            "C",
            "The vertebral artery usually enters the transverse foramen at C6. The prominent anterior tubercle lies behind the common carotid artery.",
        ),
        "vertebra c7" | "seventh cervical vertebra" => (
            "C",
            "C7 often has a long, undivided spinous process. The C7 nerve exits above it and the C8 nerve below it, between C7 and T1.",
        ),
        "vertebra t1" | "first thoracic vertebra" => (
            "T",
            "T1 has a full facet for the first rib and usually a lower demifacet for the second. Its nerve exits below the pedicle and contributes to the brachial plexus.",
        ),
        "vertebra t2" | "second thoracic vertebra" => (
            "T",
            "The second rib bridges T1 and T2 posteriorly and reaches the sternal angle anteriorly. The lateral cutaneous branch of T2 usually forms the intercostobrachial nerve.",
        ),
        "vertebra t3" | "third thoracic vertebra" => (
            "T",
            "The third rib head usually spans T2 and T3. Its tubercle meets the T3 transverse process. The root of the scapular spine lies roughly at this height with the arms relaxed.",
        ),
        "vertebra t4" | "fourth thoracic vertebra" => (
            "T",
            "The T4–T5 disc lies roughly in the plane of the sternal angle. This plane separates the superior and inferior mediastinum.",
        ),
        "vertebra t5" | "fifth thoracic vertebra" => (
            "T",
            "Near T5 the descending thoracic aorta lies to the left of the vertebral column. Follow the fifth transverse process laterally to the tubercle of rib five.",
        ),
        "vertebra t6" | "sixth thoracic vertebra" => (
            "T",
            "The T6 spinous process slopes steeply downwards. Its tip lies below the level of its own body. The sixth rib head usually spans T5 and T6.",
        ),
        "vertebra t7" | "seventh thoracic vertebra" => (
            "T",
            "The inferior angle of the scapula often lies near T7 with the arms at the sides. Moving the arm shifts this surface landmark relative to the spine.",
        ),
        "vertebra t8" | "eighth thoracic vertebra" => (
            "T",
            "The eighth rib meets the T8 transverse process. Anteriorly, the inferior vena cava passes through the central tendon of the diaphragm at roughly this vertebral height.",
        ),
        "vertebra t9" | "ninth thoracic vertebra" => (
            "T",
            "Look at the lower edge of the T9 body. The inferior demifacet may be absent when the tenth rib head articulates only with T10.",
        ),
        "vertebra t10" | "tenth thoracic vertebra" => (
            "T",
            "Rib ten often has a single facet on T10 and still meets its transverse process. The oesophagus passes through the diaphragm at about this height.",
        ),
        "vertebra t11" | "eleventh thoracic vertebra" => (
            "T",
            "Rib eleven meets a single facet near the T11 pedicle. It has no joint with the transverse process and no anterior attachment to the sternum.",
        ),
        "vertebra t12" | "twelfth thoracic vertebra" => (
            "T",
            "T12 carries the last rib pair in the usual spine. Its upper facets resemble thoracic facets, while its lower facets face laterally like those of lumbar vertebrae.",
        ),
        "vertebra l1" | "first lumbar vertebra" => (
            "L",
            "L1 sits at the transition from the rib cage to the mobile lumbar spine. The adult spinal cord typically tapers to the conus near L1–L2, with individual variation.",
        ),
        "vertebra l2" | "second lumbar vertebra" => (
            "L",
            "Psoas major runs beside the L2 body. Within the muscle, anterior rami from L2 to L4 contribute to both the femoral and obturator nerves.",
        ),
        "vertebra l3" | "third lumbar vertebra" => (
            "L",
            "The broad L3 body carries compressive load. Follow each pedicle back to the lamina, then locate the pars between the superior and inferior articular processes.",
        ),
        "vertebra l4" | "fourth lumbar vertebra" => (
            "L",
            "A line between the iliac crests often crosses L4 or the L4–L5 space. The aorta usually divides into the common iliac arteries anterior to L4.",
        ),
        "vertebra l5" | "fifth lumbar vertebra" => (
            "L",
            "The wedge-shaped L5 body rests on the inclined sacral base across the L5–S1 disc. The facet joints help resist forward shear at this junction.",
        ),
        "sacrum" => {
            return Some([
                "Five vertebrae usually fuse to form the sacrum. Load passes from the L5 body through the sacral wings to both sacroiliac joints.",
                "Insufficiency fractures often run vertically through the sacral wings. A transverse component can join them in an H pattern.",
                "The paired rows of anterior and posterior foramina transmit different branches of the same sacral nerves.",
                "Fractures extending into the foramina can affect nerve roots. Central injuries may disturb bladder and bowel control.",
                "Coronal CT shows the wings and sacroiliac joints together. MRI can reveal marrow oedema in an occult insufficiency fracture.",
                "Find the sacral hiatus below the median crest. It marks incomplete fusion of the lowest laminae.",
            ]);
        }
        "coccyx" => {
            return Some([
                "The coccyx anchors parts of the pelvic floor and the anococcygeal ligament. It commonly has four segments.",
                "A direct fall onto the buttocks may fracture a segment or displace the sacrococcygeal joint.",
                "The number, fusion and forward curvature of coccygeal segments vary considerably.",
                "Local bruising and strain of pelvic floor attachments can accompany a coccygeal injury.",
                "A lateral view profiles the curve and joint alignment. On a frontal view bowel contents may obscure the segments.",
                "Leaning backwards while seated increases pressure near the coccygeal tip and can aggravate local pain.",
            ]);
        }
        "femur" => {
            return Some([
                "The head fits into the acetabulum. Trace the neck to the trochanters and the shaft to the two condyles. The patellar surface faces forwards.",
                "A femoral neck fracture within the capsule may interrupt retinacular vessels from the medial circumflex femoral artery. Intertrochanteric fractures are usually outside the capsule.",
                "Hip disease can refer pain to the knee. An undisplaced neck fracture may be difficult to see on initial radiographs.",
                "A shaft fracture can coexist with a fracture of the neck on the same side or with knee ligament injuries.",
                "Frontal and lateral images profile different surfaces of the neck. MRI can show marrow oedema and an occult fracture line.",
                "The greater trochanter receives the hip abductors. The smaller, posteromedial lesser trochanter receives iliopsoas.",
            ]);
        }
        _ => return None,
    };
    Some(match region {
        "C" => [
            level,
            "Flexion with compression may detach a fragment from the anteroinferior body. Facet fractures affect the posterior joints that guide neck motion.",
            "The transverse foramina lie lateral to the canal. Their presence does not mean the vertebral artery occupies every one; it usually bypasses C7.",
            "A fracture extending into a transverse foramen can involve the vertebral artery. Facet displacement can narrow a nerve exit foramen.",
            "On sagittal CT trace the anterior and posterior body margins. Inspect the paired facet joints on slices to either side of the midline.",
            "The uncovertebral joints lie beside the discs. Bony enlargement here can narrow the front of a nerve exit foramen.",
        ],
        "T" => [
            level,
            "Compression can reduce anterior body height and accentuate thoracic kyphosis. A burst fracture also involves the posterior body wall.",
            "A spinous tip can project well below its own vertebral body. Trace the lamina back to the pedicle before assigning the level.",
            "A displaced rib head can accompany vertebral injury. Fragments projecting backwards from the body can compromise the spinal cord.",
            "Compare anterior and posterior heights on sagittal views. Axial CT shows the rib facets, pedicles and posterior body wall together.",
            "Thoracic spinal nerves exit below their matching vertebrae. The first eleven anterior rami contribute to intercostal nerves; T12 runs below the last rib.",
        ],
        _ => [
            level,
            "An anterior wedge fracture reduces the height of the front of the body. In a burst fracture, fragments of the posterior wall may enter the canal.",
            match name {
                "vertebra l1" | "first lumbar vertebra" => {
                    "A short last rib can resemble a lumbar transverse process. Counting down from the neck helps identify the thoracolumbar junction."
                }
                "vertebra l2" | "second lumbar vertebra" => {
                    "The tip of the spinal cord varies in height. A vertebral level alone cannot establish the exact position of the conus."
                }
                "vertebra l4" | "fourth lumbar vertebra" => {
                    "At L4–L5 a foraminal disc protrusion can affect the exiting L4 root, while a paracentral one usually affects the descending L5 root."
                }
                "vertebra l5" | "fifth lumbar vertebra" => {
                    "Partial fusion of L5 to the sacrum or separation of the upper sacral segment can make numbering from the sacrum unreliable."
                }
                _ => {
                    "At L3–L4 a foraminal disc protrusion can affect the exiting L3 root, while a paracentral one usually affects the descending L4 root."
                }
            },
            "A widened gap between spinous processes can accompany posterior ligament disruption. A displaced body fragment may compress neural tissue in the canal.",
            "On axial CT follow the cortex from the body around each pedicle to the lamina. Sagittal MRI shows the discs, marrow and contents of the canal.",
            match name {
                "vertebra l3" | "third lumbar vertebra" => {
                    "The L3 root leaves below the L3 pedicle. It contributes to knee extension and sensation near the medial knee. The patellar reflex tests L3–L4, chiefly L4."
                }
                "vertebra l5" | "fifth lumbar vertebra" => {
                    "L5 is the most common site of a stress defect in the pars. Bilateral defects may allow the body to slip forwards on the sacrum."
                }
                _ => {
                    "The pedicles form the upper and lower boundaries of each intervertebral foramen. The disc lies in front of the exiting root and the facet joint behind it."
                }
            },
        ],
    })
}

fn organ(layer: usize, full: &str, name: &str) -> Option<[Note; 3]> {
    // Keep laterality for the heart: the cerebral ventricles share these names.
    let key = if layer == 5 { full } else { name };
    Some(match (layer, key) {
        (5, "right atrium" | "cavity of right atrium" | "wall of right atrium") => [
            "The venae cavae and coronary sinus return blood to this chamber. It empties through the tricuspid valve.",
            "The smooth posterior wall meets the ridged anterior part at the crista terminalis.",
            "The sinoatrial node lies near the junction with the superior vena cava. Right atrial pressure influences the jugular venous pulse.",
        ],
        (5, "left atrium" | "cavity of left atrium" | "wall of left atrium") => [
            "Usually four pulmonary veins bring oxygenated blood to this posterior chamber. The mitral valve opens towards the left ventricle.",
            "The oesophagus passes immediately behind the atrium. The narrow appendage projects forwards.",
            "During atrial fibrillation blood can stagnate in the appendage, favouring thrombus formation.",
        ],
        (5, "right ventricle" | "cavity of right ventricle") => [
            "The right ventricle pumps blood through the pulmonary valve into the pulmonary trunk.",
            "It forms most of the anterior heart surface. The muscular inflow region leads into a smooth outflow tract.",
            "A rise in pulmonary vascular resistance increases the work of this relatively thin-walled chamber.",
        ],
        (5, "left ventricle" | "cavity of left ventricle") => [
            "Blood enters through the mitral valve and leaves through the aortic valve. The thick wall generates systemic arterial pressure.",
            "The chamber forms the apex. Two papillary muscle groups tether both mitral leaflets through tendon-like cords.",
            "Ischaemia affecting a papillary muscle can impair leaflet closure and allow systolic flow back into the left atrium.",
        ],
        (5, n)
            if n.contains("papillary muscle")
                || n.contains("atrioventricular valve")
                || n.contains("leaflet of mitral")
                || n.contains("leaflet of tricuspid") =>
        {
            [
                "During ventricular contraction, rising pressure closes the atrioventricular valve. Papillary muscles tighten its chordae to limit leaflet prolapse.",
                "Follow the chordae between the ventricular papillary muscles and the valve leaflets. The mitral valve is on the left and the tricuspid on the right.",
                "A ruptured chord can leave a leaflet edge unsupported, allowing blood to flow back into the atrium.",
            ]
        }
        (5, n) if n.contains("leaflet") || n.contains("cusp") => [
            "The semilunar cusps open during ventricular ejection. At the start of diastole a brief reversal of flow fills their pockets and closes the valve.",
            "The pulmonary valve sits anterior and left of the aortic valve. Neither valve needs papillary muscles or chordae.",
            "A narrowed outflow valve raises the pressure needed for ejection. Incomplete closure allows blood back into the ventricle during diastole.",
        ],
        (6, "medulla oblongata" | "pons" | "midbrain") => [
            "The midbrain, pons and medulla connect the cerebral hemispheres to the spinal cord. Long motor and sensory pathways run beside cranial nerve nuclei.",
            "The cerebral aqueduct traverses the midbrain. The fourth ventricle lies behind the pons and upper medulla.",
            "A focal brainstem lesion can cause a cranial nerve deficit on one side and limb weakness on the opposite side.",
        ],
        (6, "hippocampus") => [
            "The hippocampus helps form new episodic memories and supports spatial navigation.",
            "It curves along the floor of the temporal horn of the lateral ventricle. Its output fibres collect in the fimbria and fornix.",
            "Bilateral hippocampal injury can profoundly impair formation of new memories while leaving learned motor skills relatively intact.",
        ],
        (6, "thalamus") => [
            "Thalamic nuclei relay sensory, motor and association signals to different cortical areas.",
            "The paired thalami border the third ventricle. The posterior limb of the internal capsule lies lateral to each thalamus.",
            "Injury to the ventral posterior nuclei may alter sensation on the opposite side of the face or body.",
        ],
        (6, "hypothalamus") => [
            "The hypothalamus integrates temperature, thirst, appetite and hormonal control.",
            "It forms the floor and part of the walls of the third ventricle. The infundibulum connects it to the pituitary.",
            "Interruption of vasopressin transport to the posterior pituitary can cause excessive loss of dilute urine.",
        ],
        (7, "trachea" | "main bronchus" | "intermediate bronchus") => [
            "The trachea divides at the carina. The right main bronchus is usually shorter, wider and more vertical than the left.",
            "The aortic arch crosses the left main bronchus. On the right, the intermediate bronchus continues beyond the upper lobe branch.",
            "In adults, aspirated material more often enters the right bronchial tree. The segment reached depends partly on body position.",
        ],
        (7, "pleura") => [
            "Visceral pleura follows the lung into the fissures. Parietal pleura lines the chest wall, diaphragm and mediastinum.",
            "The layers meet at the lung root. Inferiorly, the costodiaphragmatic recess accommodates lung expansion.",
            "Fluid collects in dependent recesses and can blunt the costophrenic angle on an upright chest radiograph.",
        ],
        (7, n)
            if n.ends_with("lung") && !n.contains("bronchus")
                || n.contains(" segment of ")
                || n.contains("segmental bronchus")
                || n.contains("lobar bronchus") =>
        {
            [
                "The right lung usually has three lobes and the left two. Each lobe divides into bronchopulmonary segments supplied by segmental bronchi.",
                "A pulmonary artery branch accompanies each segmental bronchus. Pulmonary veins generally run between adjacent segments.",
                "An oblique fissure separates the lower lobe from the rest of each lung. Much of the lung against the lower posterior chest wall belongs to a lower lobe.",
            ]
        }
        (8, "oesophagus" | "esophagus") => [
            "Sequential contraction carries a swallowed bolus from the pharynx to the stomach.",
            "The oesophagus descends behind the trachea and left atrium before crossing the diaphragm near T10.",
            "Natural narrowings occur at the upper sphincter, near the aortic arch and left main bronchus, and at the diaphragm.",
        ],
        (8, "stomach") => [
            "The fundus rises above the entry of the oesophagus. The body narrows through the antrum to the pylorus, which controls emptying into the duodenum.",
            "The lesser curvature faces the liver. The pancreas lies behind the stomach across the lesser sac.",
            "The fundus often contains an air bubble below the left diaphragm on upright images.",
        ],
        (8, n)
            if n == "liver"
                || n.contains("segment of liver")
                || n.starts_with("hepatovenous segment") =>
        {
            [
                "Portal venous blood and hepatic arterial blood mix in sinusoids. Hepatic veins return blood directly to the inferior vena cava.",
                "Portal branches travel with hepatic arterial branches and bile ducts within functional segments. Major hepatic veins run between territories.",
                "The falciform ligament marks a surface division. The functional right–left plane runs roughly from the gallbladder fossa to the inferior vena cava.",
            ]
        }
        (8, "gallbladder" | "cystic duct" | "bile duct" | "common hepatic duct") => [
            "The gallbladder concentrates bile between meals. Its cystic duct joins the common hepatic duct to form the common bile duct.",
            "The common bile duct passes behind the first part of the duodenum and runs close to the pancreatic head.",
            "A stone confined to the cystic duct obstructs gallbladder drainage. A common duct stone can also obstruct bile flow from the liver.",
        ],
        (8, "pancreas" | "pancreatic duct" | "parenchyma of pancreas") => [
            "The head occupies the duodenal curve. The body crosses the posterior abdominal wall and the tail approaches the splenic hilum.",
            "The portal vein usually forms behind the pancreatic neck. The main duct usually joins the bile duct before entering the duodenum.",
            "Enlargement of the pancreatic head can compress the bile duct and produce obstructive jaundice.",
        ],
        (8, "duodenum") => [
            "This C-shaped first part of the small intestine receives gastric contents, bile and pancreatic secretions.",
            "The major papilla lies in the descending part. The horizontal part crosses anterior to the aorta and posterior to the superior mesenteric vessels.",
            "The gastroduodenal artery runs behind the first part. A posterior ulcer here can erode the vessel.",
        ],
        (8, "jejunum" | "ileum") => [
            "The jejunum and ileum form a continuous mobile loop between the duodenojejunal flexure and caecum.",
            "Prominent circular folds favour jejunum. More arterial arcades, shorter straight vessels and abundant lymphoid patches favour ileum.",
            "The terminal ileum absorbs bile salts and vitamin B12 bound to intrinsic factor. Disease here can impair both processes.",
        ],
        (8, "caecum" | "vermiform appendix" | "appendix") => [
            "The ileum joins the large bowel just above the blind end of the caecum. The appendix arises below that junction.",
            "The three longitudinal muscle bands converge at the appendix base. The tip may lie behind the caecum or extend into the pelvis.",
            "Early appendiceal pain can be felt near the umbilicus. Irritation of nearby parietal peritoneum can localise the pain to the right lower abdomen.",
        ],
        (8, "ascending colon" | "transverse colon" | "descending colon" | "sigmoid colon") => [
            "Trace the colon up to the liver, across to the spleen, then down into the sigmoid loop. Water absorption progressively concentrates its contents.",
            "The ascending and descending portions are usually fixed posteriorly. The transverse and sigmoid portions hang from mesocolons.",
            "The splenic flexure lies near the boundary of superior and inferior mesenteric arterial territories and can be vulnerable during low blood flow.",
        ],
        (8, "rectum" | "anal canal") => [
            "The rectum follows the sacral curve. At the anorectal junction the puborectalis sling maintains a bend that contributes to continence.",
            "The internal anal sphincter is smooth muscle. The external sphincter is skeletal muscle under voluntary control.",
            "Below the pectinate line somatic nerves convey sharp pain. Above it visceral sensation is more sensitive to distension.",
        ],
        (9, "kidney") => [
            "The kidneys lie behind the peritoneum. The right usually sits lower because of the liver. Urine drains through calyces into the renal pelvis.",
            "At the medial hilum, the usual order from front to back is renal vein, renal artery and renal pelvis.",
            "Segmental renal arteries have limited collateral supply. Occlusion of a branch can produce a wedge-shaped infarct.",
        ],
        (9, "ureter") => [
            "Smooth muscle propels urine from the renal pelvis to the bladder even against gravity.",
            "The ureter descends on psoas, crosses the iliac vessels and passes obliquely through the bladder wall.",
            "A stone can lodge near the renal pelvis or at the bladder entrance. Ureteric pain can radiate from flank to groin.",
        ],
        (9, "urinary bladder" | "urethra") => [
            "The detrusor stores urine at low pressure and contracts during voiding. The urethra begins at the bladder neck.",
            "The two ureteric openings and internal urethral opening mark the corners of the trigone.",
            "A full bladder rises above the pubic symphysis. Its peritoneum-covered dome is vulnerable to rupture when distended.",
        ],
        (10, "thyroid gland" | "superior parathyroid gland" | "inferior parathyroid gland") => [
            "The thyroid lobes flank the upper trachea. Small parathyroid glands on their posterior surfaces regulate blood calcium.",
            "The isthmus joins the lobes in front of the trachea. The recurrent laryngeal nerves ascend near the posterior gland.",
            "Recurrent laryngeal nerve injury can alter the voice. Loss of parathyroid function can lower blood calcium.",
        ],
        (10, "suprarenal gland") => [
            "The cortex produces steroid hormones. The central medulla releases catecholamines in response to sympathetic activity.",
            "Each gland sits superomedial to a kidney. The right lies by the inferior vena cava and the left near the aorta.",
            "The short right suprarenal vein usually drains directly into the inferior vena cava. The left usually drains into the left renal vein.",
        ],
        (10, "adenohypophysis" | "neurohypophysis" | "pituitary gland") => [
            "The anterior pituitary synthesises several hormones. The posterior lobe releases oxytocin and vasopressin made in the hypothalamus.",
            "The gland lies in the sella turcica, above the sphenoidal sinus and below the optic chiasm.",
            "Expansion upwards can compress crossing retinal fibres and cause loss of the temporal visual fields.",
        ],
        (11, "spleen") => [
            "Splenic red pulp removes ageing blood cells. White pulp supports immune responses to blood-borne antigens.",
            "The spleen lies deep to left ribs 9–11. The pancreatic tail approaches its hilum.",
            "A lower left rib fracture can accompany splenic injury. Blood irritating the diaphragm may cause referred left shoulder pain.",
        ],
        (13, "prostate") => [
            "The prostate surrounds the first portion of the urethra below the bladder and contributes fluid to semen.",
            "The base lies against the bladder neck. The posterior surface faces the rectum.",
            "Benign enlargement commonly begins in the transition zone around the urethra. Many carcinomas arise in the peripheral zone.",
        ],
        (13, "testis" | "epididymis" | "ductus deferens") => [
            "Sperm form in the seminiferous tubules, mature in the epididymis and travel through the ductus deferens.",
            "The epididymis curves along the posterior testis. Its tail continues into the ductus deferens within the spermatic cord.",
            "Testicular lymph follows the gonadal vessels to lumbar nodes. Scrotal skin drains mainly to superficial inguinal nodes.",
        ],
        _ => return None,
    })
}

fn muscle(name: &str) -> Option<[Note; 3]> {
    let m = name.strip_suffix(" muscle").unwrap_or(name);
    Some(match m {
        "sternocleidomastoid" => [
            "The sternal and clavicular heads converge towards the mastoid process. The muscle divides the side of the neck into anterior and posterior triangles.",
            "One side tilts the head towards the same shoulder and turns the face away. Both sides together can flex the lower neck.",
            "The accessory nerve supplies motor fibres. C2 and C3 carry proprioceptive information.",
        ],
        "deep part of masseter"
        | "superficial part of masseter"
        | "masseter"
        | "temporalis"
        | "medial pterygoid" => [
            "Masseter and medial pterygoid form a sling around the mandibular angle. Temporalis reaches the coronoid process deep to the zygomatic arch.",
            "All three elevate the mandible. Posterior temporalis fibres also retract the jaw after protrusion.",
            "Motor branches of the mandibular division of the trigeminal nerve (V3) supply these muscles of mastication.",
        ],
        "orbital part of orbicularis oculi" | "palpebral part of orbicularis oculi" => [
            "Circular fibres surround the orbital opening and extend into the eyelids.",
            "The palpebral part closes the lids gently during a blink. The orbital part squeezes them shut.",
            "Facial nerve (VII) weakness can prevent full closure and expose the cornea.",
        ],
        "diaphragm" => [
            "Muscle fibres from the lower ribs, sternum and lumbar spine converge on a central tendon. The right dome usually sits higher over the liver.",
            "Contraction lowers the domes and increases thoracic volume. The vena cava, oesophagus and aorta cross the diaphragm near T8, T10 and T12 respectively.",
            "The phrenic nerves arise from C3–C5. Irritation of the central diaphragmatic lining can refer pain to the shoulder.",
        ],
        "external intercostal muscles"
        | "internal intercostal muscles"
        | "innermost intercostal muscles" => [
            "Three muscle layers span the spaces between ribs. The main neurovascular bundle runs between the internal and innermost layers.",
            "External intercostals generally elevate the ribs. The interosseous internal fibres depress them, while the interchondral fibres can elevate them.",
            "Intercostal nerves are anterior rami of T1–T11. Each supplies muscles in its own space.",
        ],
        "rectus abdominis"
        | "external abdominal oblique"
        | "internal abdominal oblique"
        | "transversus abdominis" => [
            "The three flat abdominal muscles contribute aponeuroses to the rectus sheath. They meet at the midline linea alba.",
            "Rectus flexes the trunk. External oblique turns it away from the active side and internal oblique towards it. Transversus compresses the abdomen.",
            "Lower thoracic anterior rami supply the wall. L1 also contributes to internal oblique and transversus abdominis.",
        ],
        n if n.starts_with("iliocostalis ")
            || n.starts_with("longissimus ")
            || n.starts_with("spinalis ") =>
        {
            [
                "The erector spinae columns run from lateral to medial as iliocostalis, longissimus and spinalis.",
                "Together the columns extend the spine and control forward bending. Unilateral contraction contributes to side bending.",
                "Posterior rami of spinal nerves supply the intrinsic back muscles segment by segment.",
            ]
        }
        n if n.starts_with("multifidus ") || n.starts_with("semispinalis ") || n == "rotatores" => {
            [
                "The transversospinal muscles run upwards and medially from transverse processes towards higher spinous processes.",
                "They stabilise adjacent segments and assist extension. One side contributes to rotation towards the opposite side.",
                "Posterior rami of spinal nerves supply these deep intrinsic back muscles.",
            ]
        }
        "iliococcygeus" | "pubococcygeus" | "pubo-analis" => [
            "The levator ani forms most of the pelvic diaphragm. Its fibres surround openings for the urinary and digestive tracts.",
            "Tonic activity supports pelvic organs. Contraction counters rises in abdominal pressure; relaxation permits defecation.",
            "The nerve to levator ani usually arises from S3–S4. Pudendal branches can contribute to the medial fibres.",
        ],
        "trapezius"
        | "descending part of trapezius"
        | "ascending part of trapezius"
        | "transverse part of trapezius" => [
            "Trapezius spans the back of the neck and upper thorax to the clavicle, acromion and scapular spine.",
            "Upper fibres elevate, middle fibres retract and lower fibres depress the scapula. Upper and lower fibres cooperate in upward rotation.",
            "The accessory nerve supplies motor fibres. Injury can cause shoulder droop and difficulty raising the arm overhead.",
        ],
        "serratus anterior" => [
            "Slips from the upper ribs pass deep to the scapula and attach along its medial border.",
            "The muscle protracts the scapula and rotates the glenoid upwards, keeping the medial border against the ribs.",
            "The long thoracic nerve (C5–C7) runs on its surface. Weakness can produce medial winging when pushing forwards.",
        ],
        "latissimus dorsi" => [
            "This broad sheet sweeps from the lower back and iliac crest into the floor of the humeral intertubercular groove.",
            "It extends, adducts and internally rotates the arm. With the hands fixed it helps pull the trunk upwards.",
            "The thoracodorsal nerve (C6–C8) reaches the deep surface from the posterior cord of the brachial plexus.",
        ],
        n if n.ends_with("pectoralis major") => [
            "Clavicular and sternocostal fibres converge towards the lateral lip of the intertubercular groove and form the front axillary fold.",
            "The muscle adducts and internally rotates the arm. Clavicular fibres flex it; sternocostal fibres can extend it from flexion.",
            "The lateral and medial pectoral nerves supply the muscle.",
        ],
        n if n.ends_with("deltoid") => [
            "Fibres from the lateral clavicle, acromion and scapular spine converge on the deltoid tuberosity.",
            "Middle fibres abduct the arm. Anterior fibres flex and internally rotate it; posterior fibres extend and externally rotate it.",
            "The axillary nerve (C5–C6) passes around the surgical neck. Injury can weaken abduction and reduce sensation over the lateral shoulder.",
        ],
        "supraspinatus" | "infraspinatus" | "teres minor" | "subscapularis" => [
            "The four cuff tendons blend with the shoulder capsule. Subscapularis attaches to the lesser tubercle and the other three to the greater tubercle.",
            match m {
                "supraspinatus" => {
                    "Supraspinatus helps initiate abduction and compresses the humeral head into the glenoid as the deltoid lifts the arm."
                }
                "subscapularis" => {
                    "Subscapularis internally rotates the arm and reinforces the front of the joint."
                }
                _ => {
                    "Infraspinatus and teres minor externally rotate the arm and reinforce the back of the joint."
                }
            },
            match m {
                "teres minor" => "The axillary nerve supplies teres minor and deltoid.",
                "subscapularis" => {
                    "The upper and lower subscapular nerves arise from the posterior cord."
                }
                _ => {
                    "The suprascapular nerve supplies supraspinatus before it turns around the scapular spine to reach infraspinatus."
                }
            },
        ],
        n if n.ends_with("biceps brachii") => [
            "The long head crosses the shoulder from the supraglenoid region. The short head starts on the coracoid. Both pull on the radial tuberosity.",
            "Biceps flexes the elbow and strongly supinates the forearm, especially with the elbow bent.",
            "The musculocutaneous nerve supplies both heads. The biceps reflex tests mainly C5–C6.",
        ],
        n if n.ends_with("triceps brachii") => [
            "The long head starts on the scapula. The lateral and medial heads arise above and below the radial groove. Their tendon reaches the olecranon.",
            "All heads extend the elbow. Only the long head crosses the shoulder and helps extend and adduct the arm.",
            "The radial nerve supplies triceps. The tendon reflex chiefly tests C7.",
        ],
        "flexor digitorum profundus"
        | "flexor pollicis longus"
        | "humero-ulnar head of flexor digitorum superficialis"
        | "radial head of flexor digitorum superficialis" => [
            "Nine tendons pass through the carpal tunnel with the median nerve: four superficial finger flexors, four deep finger flexors and the long thumb flexor.",
            "Superficialis flexes the proximal interphalangeal joints. Profundus bends the fingertips. Flexor pollicis longus bends the thumb tip.",
            "Median nerve branches supply these muscles except the part of profundus for the ring and little fingers, usually supplied by the ulnar nerve.",
        ],
        "dorsal interossei muscles of hand" | "palmar interossei muscles" => [
            "The interossei occupy the spaces between metacarpals and attach to proximal phalanges and extensor expansions.",
            "Dorsal muscles spread the fingers away from the middle finger. Palmar muscles draw them towards it.",
            "The deep branch of the ulnar nerve supplies both sets. Weakness impairs spreading the fingers against resistance.",
        ],
        "iliacus" | "psoas major" => [
            "Iliacus fills the iliac fossa. Psoas major descends beside the lumbar spine. They pass under the inguinal ligament towards the lesser trochanter.",
            "Together they flex the hip. With the thighs fixed they can help bring the trunk forwards.",
            "The femoral nerve supplies iliacus. Psoas major receives direct branches from lumbar anterior rami.",
        ],
        "gluteus maximus" => [
            "Fibres from the posterior ilium, sacrum and coccyx reach the iliotibial tract and gluteal tuberosity.",
            "The muscle extends and externally rotates the hip. It is particularly active in rising from a low seat and climbing stairs.",
            "The inferior gluteal nerve (L5–S2) enters its deep surface below piriformis.",
        ],
        "gluteus medius" | "gluteus minimus" | "tensor fasciae latae" => [
            "Gluteus medius and minimus run from the outer ilium to the greater trochanter. Tensor fasciae latae tensions the iliotibial tract.",
            "During single-leg stance these abductors hold the pelvis level. Weakness allows the unsupported side to drop.",
            "The superior gluteal nerve (L4–S1) exits above piriformis and supplies all three muscles.",
        ],
        "adductor brevis" | "adductor longus" | "adductor magnus" | "gracilis" => [
            "The medial thigh muscles pull from the pubis or ischium towards the femur. Gracilis continues across the knee to the medial tibia.",
            "These muscles adduct the hip. The hamstring portion of adductor magnus also extends it.",
            "The obturator nerve supplies the adductor group. The hamstring portion of adductor magnus receives the tibial division of the sciatic nerve.",
        ],
        "rectus femoris" | "vastus lateralis" | "vastus medialis" | "vastus intermedius" => [
            "The quadriceps heads converge on the patella. The patellar ligament continues the pull to the tibial tuberosity.",
            "All four extend the knee. Rectus femoris also crosses the hip and helps flex it.",
            "The femoral nerve (L2–L4) supplies the group. The patellar reflex chiefly tests L4.",
        ],
        "long head of biceps femoris"
        | "short head of biceps femoris"
        | "semitendinosus"
        | "semimembranosus" => [
            "Biceps femoris reaches the fibular head laterally. Semitendinosus and semimembranosus attach to the medial tibia.",
            "All flex the knee. With the knee bent, biceps rotates the leg outwards and the medial pair rotate it inwards. The short head does not cross the hip.",
            "The tibial division of the sciatic nerve supplies the group except the short head of biceps, supplied by the common fibular division.",
        ],
        "tibialis anterior"
        | "extensor hallucis longus"
        | "extensor digitorum longus"
        | "fibularis tertius" => [
            "Anterior leg tendons cross the front of the ankle beneath the extensor retinacula.",
            "All assist dorsiflexion. Tibialis anterior also inverts the foot, the long extensors lift the toes and fibularis tertius assists eversion.",
            "The deep fibular nerve supplies the anterior compartment. Injury can impair toe clearance during walking.",
        ],
        "fibularis longus" | "fibularis brevis" => [
            "Both tendons turn behind the lateral malleolus. Brevis reaches the fifth metatarsal base; longus crosses the sole to the first ray.",
            "Both evert the foot and assist plantarflexion. Longus helps support the transverse arch.",
            "The superficial fibular nerve supplies both muscles in the lateral compartment.",
        ],
        "medial head of gastrocnemius"
        | "lateral head of gastrocnemius"
        | "soleus"
        | "gastrocnemius" => [
            "Gastrocnemius begins above the knee and soleus below it. Their shared calcaneal tendon attaches to the back of the heel.",
            "Both plantarflex the ankle. Bending the knee shortens gastrocnemius and gives soleus a greater share of the work.",
            "The tibial nerve supplies both muscles. The Achilles reflex tests mainly S1.",
        ],
        "tibialis posterior" | "flexor digitorum longus" | "flexor hallucis longus" => [
            "Behind the medial malleolus the tendons run from front to back as tibialis posterior, flexor digitorum longus and flexor hallucis longus.",
            "Tibialis posterior inverts the foot and supports the medial arch. The long toe flexors bend the lesser toes and great toe respectively.",
            "The tibial nerve supplies the deep posterior compartment and enters the sole between the two long toe flexor tendons.",
        ],
        _ => return None,
    })
}

fn bone(name: &str) -> Option<[Note; 3]> {
    Some(match name {
        "frontal bone" => [
            "The forehead curves backwards at the brow to form the orbital roofs and part of the floor of the anterior cranial fossa.",
            "The supraorbital nerve and vessels emerge through a notch or foramen in the upper orbital rim.",
            "The frontal sinuses vary in size and may be absent. Their posterior walls separate them from the cranial cavity.",
        ],
        "parietal bone" => [
            "The parietal bones meet along the sagittal suture. Each meets the frontal bone at the coronal suture and the occipital bone at the lambdoid suture.",
            "On the inner surface, branching grooves mark the course of the middle meningeal vessels.",
            "The thin anteroinferior corner contributes to the pterion. A fracture here can injure the underlying middle meningeal artery.",
        ],
        "temporal bone" => [
            "The petrous part houses the inner ear. The squamous part contributes to the side wall of the skull.",
            "The mandibular fossa lies in front of the external acoustic opening. The mastoid process projects behind it.",
            "The facial nerve traverses the temporal bone and exits at the stylomastoid foramen. A fracture along its canal can weaken facial movement.",
        ],
        "occipital bone" => [
            "The foramen magnum surrounds the transition from medulla to spinal cord. The condyles beside it rest on the atlas.",
            "Each hypoglossal canal passes through bone just above its condyle. The vertebral arteries enter through the foramen magnum.",
            "An occipital condyle fracture can affect the hypoglossal nerve and weaken the tongue on the same side.",
        ],
        "sphenoid bone" => [
            "The sphenoid spans the skull base. The pituitary fossa sits in its central body, between the cavernous sinuses.",
            "Find the optic canal in the lesser wing and the superior orbital fissure between the wings.",
            "The optic canal carries nerve II. The adjacent fissure carries III, IV, V1 and VI, so lesions of the two openings can produce different visual and eye movement deficits.",
        ],
        "ethmoid" | "ethmoid bone" => [
            "The horizontal cribriform plate forms the nasal roof. The perpendicular plate descends into the nasal septum.",
            "The thin orbital plate separates the ethmoidal air cells from the medial orbit.",
            "A fracture through the cribriform plate can disrupt olfactory fibres and open a route for cerebrospinal fluid to reach the nose.",
        ],
        "maxilla" => [
            "The maxilla supports the upper teeth, forms most of the orbital floor and contributes to the hard palate.",
            "The infraorbital nerve runs along the roof of the maxillary sinus before emerging below the orbit.",
            "An orbital floor fracture can affect sensation in the cheek and upper lip. Entrapped orbital tissue can restrict upward gaze.",
        ],
        "zygomatic bone" => [
            "The cheek prominence continues into the lateral orbital rim and floor.",
            "Its temporal process meets the zygomatic process of the temporal bone to complete the arch above the masseter.",
            "A depressed arch can obstruct movement of the mandibular coronoid process and limit mouth opening.",
        ],
        "mandible" => [
            "The body supports the lower teeth. Each ramus ends in an anterior coronoid process for temporalis and a posterior condyle for the jaw joint.",
            "The inferior alveolar nerve enters the medial ramus. Its mental branch emerges on the outer body near the premolars.",
            "A blow to the chin can transmit force to one or both condylar necks. A second fracture can lie far from the point of impact.",
        ],
        "lacrimal bone" => [
            "This small bone forms part of the anterior medial orbital wall.",
            "With the maxilla it forms a fossa for the lacrimal sac, which drains into the nasolacrimal duct.",
            "The duct empties beneath the inferior nasal concha. Obstruction along this route can cause tears to overflow onto the cheek.",
        ],
        "nasal bone" => [
            "The two nasal bones meet at the bridge and support the upper lateral nasal cartilages.",
            "They meet the frontal bone above and the frontal processes of the maxillae laterally.",
            "A nasal fracture can accompany a septal haematoma. The septal cartilage depends on its covering for nutrition.",
        ],
        "palatine bone" => [
            "The horizontal plates complete the back of the hard palate. The perpendicular plates rise along the lateral nasal walls.",
            "The greater palatine foramen opens near the posterior edge of the hard palate.",
            "The greater palatine nerve and artery turn forwards from this opening to supply the hard palate.",
        ],
        "vomer" => [
            "This midline plate forms the lower posterior portion of the nasal septum.",
            "Its free posterior border separates the two posterior nasal openings. Its upper wings embrace the sphenoidal rostrum.",
            "Septal deviation can involve the bony septum, the anterior cartilage or both.",
        ],
        "inferior nasal concha bone" | "inferior nasal concha" => [
            "The inferior concha is a separate bone. The middle and superior conchae belong to the ethmoid.",
            "The curved plate projects into the airway above the inferior meatus, where the nasolacrimal duct opens.",
            "Swelling of the vascular mucosa over this bone can markedly narrow the nasal passage.",
        ],
        "hyoid bone" => [
            "The hyoid suspends the tongue and larynx without forming a joint with another bone.",
            "The greater horns point backwards. Suprahyoid and infrahyoid muscles attach above and below the body.",
            "During swallowing the hyoid moves upwards and forwards, helping open the upper oesophageal sphincter.",
        ],
        "clavicle" => [
            "The clavicle braces the shoulder away from the trunk. Its sternal joint is the upper limb’s only bony connection to the axial skeleton.",
            "The broad medial end meets the manubrium. The flattened lateral end meets the acromion.",
            "The subclavian vessels and brachial plexus pass behind the shaft and can be affected by a displaced fracture.",
        ],
        "scapula" => [
            "Trace the posterior spine into the acromion. The coracoid curves forwards above the shallow glenoid socket.",
            "Supraspinatus lies above the spine, infraspinatus below it and subscapularis against the ribs.",
            "Serratus anterior holds the medial border against the chest wall. Weakness can make that border project backwards.",
        ],
        "humerus" => [
            "The rounded head faces medially. The greater and lesser tubercles flank the groove for the long biceps tendon.",
            "At the elbow the lateral capitulum meets the radius and the medial trochlea meets the ulna.",
            "The axillary nerve winds around the surgical neck, the radial nerve crosses the posterior shaft and the ulnar nerve passes behind the medial epicondyle.",
        ],
        "radius" => [
            "The radius lies on the thumb side in anatomical position. Its broad distal surface transfers load from the scaphoid and lunate.",
            "The radial head spins within the annular ligament while the distal radius swings around the ulnar head.",
            "A radial head fracture can limit forearm rotation even when elbow flexion is relatively preserved.",
        ],
        "ulna" => [
            "The olecranon and coronoid process frame the trochlear notch, which grips the humeral trochlea.",
            "The radial notch faces laterally. Distally an articular disc separates the ulnar head from the carpus.",
            "A proximal ulnar fracture with radial head dislocation forms a Monteggia injury.",
        ],
        "hip bone" => [
            "Ilium, ischium and pubis meet at the acetabulum. The two hip bones connect through the pubic symphysis and the sacrum.",
            "The iliac crest borders the wing above. The ischial tuberosity bears weight in sitting. The obturator foramen lies below the socket.",
            "A displaced break in the pelvic ring often has a second site of disruption, which may be ligamentous.",
        ],
        "tibia" => [
            "The tibia carries most of the load from the femoral condyles to the talus.",
            "The patellar ligament inserts on the anterior tuberosity. The shaft widens distally into the ankle plafond and medial malleolus.",
            "A depressed plateau fracture can alter knee alignment and damage the overlying meniscus.",
        ],
        "fibula" => [
            "The fibula provides muscle attachments and forms the lateral wall of the ankle mortise.",
            "Its head meets the tibia below the knee. Its lateral malleolus reaches farther down and back than the medial malleolus.",
            "The common fibular nerve winds around the neck. Injury can weaken dorsiflexion and eversion, producing foot drop.",
        ],
        "patella" => [
            "This sesamoid bone increases the leverage of the quadriceps by holding its tendon away from the knee axis.",
            "The broad base receives the quadriceps tendon. The apex connects to the tibial tuberosity through the patellar ligament.",
            "Lateral dislocation can injure the medial patellofemoral ligament and the cartilage of the patella or lateral femoral condyle.",
        ],
        "manubrium" | "manubrium of sternum" | "body of sternum" | "xiphoid process" => [
            "From above downwards, the sternum consists of the manubrium, body and xiphoid process.",
            "The clavicles meet the manubrium beside the jugular notch. The second costal cartilage meets the sternum at the manubriosternal angle.",
            "The sternal angle provides a starting point for counting ribs. The xiphoid varies in shape and can have a split tip.",
        ],
        "first rib" => [
            "The broad first rib curves around the root of the neck and joins the manubrium through its cartilage.",
            "Anterior scalene inserts between the grooves for the subclavian vein in front and the subclavian artery behind.",
            "The lower brachial plexus and subclavian artery cross the first rib together and can be compressed at the thoracic outlet.",
        ],
        n if n.ends_with(" rib") && !n.starts_with("costal cartilage") => [
            "Ribs 1–7 connect to the sternum through their own cartilages. Ribs 8–10 usually join the costal margin. Ribs 11 and 12 end freely.",
            "The head meets the vertebral column. In ribs 1–10 the tubercle also articulates with a transverse process.",
            "The main intercostal vein, artery and nerve run near the lower border of a typical rib. A displaced fracture may also damage the underlying pleura.",
        ],
        "scaphoid bone" => [
            "The scaphoid links the two carpal rows on the thumb side of the wrist.",
            "Its waist crosses the floor of the anatomical snuffbox. Its proximal pole meets the radius.",
            "Much of its blood supply enters distally. A waist fracture can compromise flow to the proximal pole.",
        ],
        "talus" => [
            "The talus distributes load from the tibia to the calcaneus and navicular. No muscle attaches directly to it.",
            "Its trochlea is wider in front, fitting tightly between the malleoli during dorsiflexion.",
            "A displaced neck fracture can interrupt the blood supply to the body and lead to osteonecrosis.",
        ],
        "calcaneus" => [
            "The heel bone supports the talus and meets the cuboid in front.",
            "The Achilles tendon inserts posteriorly. The medial shelf under the talus roofs a groove for flexor hallucis longus.",
            "An axial load through the heel can depress the posterior subtalar facet and also injure the thoracolumbar spine.",
        ],
        _ => return None,
    })
}

# Easy Anat: Explore → 3D view

Public English desktop interface at [Easy Anat](https://easyanat.com/), inspected 2026-12-16 after the guide. The initial scene was **Skeleton → Overview**. The principal navigation has **9 systems, 34 expandable second-level menus and 323 selectable paths**. The separate **Layers** panel has **18 switches**.

## Reading the inventory

### Screenshot index

Names in the local reference archive:

| Files | View |
|---|---|
| `skeleton.jpg`, `Muscles.jpg`, `Heart-and-vessels.jpg`, `CNS.jpg`, `PNS.jpg`, `Respiratory.jpg`, `Digestive.jpg`, `Urogenital.jpg`, `Endocrine.jpg` | System overviews |
| `bone-inspector.jpg`, `landmarks.jpg`, `isolation.jpg` | Femur selection, points and isolated view |
| `regions.jpg`, `layers.jpg`, `muscle-menu.jpg` | Navigation and system disclosures |
| `compare.jpg`, `tools.jpg`, `light.jpg`, `search.jpg` | Compare panel, scene tools, light theme, search |
| `eye-section.jpg`, `structure-list.jpg` | Eye section and scene contents |

Start at **Explore → 3D view → System**. Choose a system, then follow a row below. A **Direct** row lists choices immediately under the system. Otherwise select the row heading, then one of the semicolon-separated destinations. Bold labels within a row are additional disclosure groups. For example:

`Explore → 3D view → Heart and vessels → Arteries → Head and neck → Ophthalmic artery`

I expanded the system menus and counted destination buttons in the browser's accessibility tree, including those inside regional disclosures. I counted each system's direct buttons once, then the additional buttons exposed by each submenu. A disclosure itself is not a destination. An overview counts when it has its own button. Repeated names in different paths count separately. These are **navigation counts**, not counts of unique models, URLs or independently tested scenes.

| System | Direct | Expandable menus | Paths including direct |
|---|---:|---:|---:|
| Skeleton | 1 | 3 | 35 |
| Muscles | 2 | 6 | 48 |
| Heart and vessels | 2 | 4 | 40 |
| CNS | 3 | 5 | 55 |
| PNS | 4 | 6 | 68 |
| Respiratory | 4 | 3 | 19 |
| Digestive | 2 | 4 | 29 |
| Urogenital | 2 | 3 | 25 |
| Endocrine | 4 | 0 | 4 |
| **Total** | **24** | **34** | **323** |

## System and scene directory

### Skeleton — 35

| Menu | Paths | Destinations |
|---|---:|---|
| Direct | 1 | Overview |
| Bones by region | 13 | Skull; Teeth; Spine; Bony thorax; **Upper limb** → Overview, Shoulder girdle and arm, Elbow and forearm, Hand; Pelvis; **Lower limb** → Overview, Hip and thigh, Knee and leg, Foot |
| Joints | 15 | Overview; **Upper limb** → Overview, Shoulder, Elbow, Wrist and hand; **Lower limb** → Overview, Hip, Knee, Ankle and foot; **Spine and trunk** → Overview, Spine, Ribs, Pelvis; **Head and neck** → Overview, TMJ |
| Tooth structure | 6 | Section view; Whole tooth; Enamel, dentine, cementum; Pulp and canals; Vessels and nerves; Periodontium |

### Muscles — 48

| Menu | Paths | Destinations |
|---|---:|---|
| Direct | 2 | Overview; Attachments |
| Movements | 8 | Locomotion; Strength training; Shoulder; Elbow; Wrist; Hip; Knee; Ankle |
| Head and neck | 9 | Overview; Facial expression; Mastication; Suprahyoid muscles; Infrahyoid muscles; Eye; Neck; Larynx; Tongue and pharynx |
| Thorax and back | 5 | Overview; Superficial back; Erector spinae; Thoracic wall; Suboccipital muscles |
| Abdomen and pelvis | 5 | Overview; Anterolateral wall; Posterior wall; Diaphragm; Pelvic floor |
| Upper limb | 9 | Overview; Rotator cuff; Shoulder and girdle; **Arm** → Anterior arm, Posterior arm; **Forearm** → Anterior forearm, Posterior forearm; Palmar interossei and extensor hoods; Hand |
| Lower limb | 10 | Overview; Gluteals; **Thigh** → Anterior thigh, Adductors, Hamstrings; **Leg** → Anterior leg, Lateral leg, Posterior leg; Plantar aponeurosis; Foot |

### Heart and vessels — 40

| Menu | Paths | Destinations |
|---|---:|---|
| Direct | 2 | Overview; Mediastinum |
| Heart | 6 | Structure of the heart; Heart valves; Cardiac conduction; Coronary arteries; Veins of the heart; Great vessels |
| Arteries | 16 | Overview; Aortic arch; **Head and neck** → Carotids, External carotid, Ophthalmic artery, Subclavian and vertebral, Cerebral arterial circle, Cerebral arteries; Aorta; **Abdomen and pelvis** → Coeliac trunk, Mesenteric arteries, Iliacs and pelvis; **Upper limb** → Overview, Palmar arches; **Lower limb** → Overview, Arteries of the foot |
| Veins | 9 | Overview; Dural sinuses; Veins of the neck; Venae cavae and azygos; Portal system; Superficial upper limb; Deep upper limb; Saphenous veins; Deep lower limb |
| Lymphatic | 7 | Overview; Lymphoid organs; Head and neck lymph nodes; Axillary lymph nodes; Thoracic lymph nodes; Abdominopelvic lymph nodes; Inguinal lymph nodes |

### CNS — 55

| Menu | Paths | Destinations |
|---|---:|---|
| Direct | 3 | Overview; Cranial nerve nuclei; Spinal cord |
| Brain | 6 | Lobes; Gyri and sulci; Grey nuclei; Ventricles; Cerebellum; Blood supply |
| Brainstem and cranial nerves | 13 | Overview; I; II; III; IV; V; VI; VII; VIII; IX; X; XI; XII |
| Cavernous sinus | 9 | Overview; Lateral wall; Inside the sinus; Carotid siphon; Coronal section; Roof and oculomotor triangle; Superior orbital fissure; Tributaries and drainage; Inside the skull |
| Orbit and eye movements | 9 | Gaze; Muscles; Eye in section; Anterior segment; Fundus; Innervation; Vessels; Orbital walls; Lacrimal apparatus |
| Ear and hearing | 15 | From ear canal to cochlea; Ear canal and eardrum; Ossicles; Stapes and oval window; VII and VIII; Labyrinth; Vestibule and canals; Utricle and saccule; **Cochlea** → Cochlear scalae, Cochlear section, Cochlear duct, Organ of Corti, Hair cells, Cochlear innervation, Stereocilia |

### PNS — 68

| Menu | Paths | Destinations |
|---|---:|---|
| Direct | 4 | Overview; Trunk; Dermatomes; Sensory territories |
| Cranial nerves | 13 | Overview; I; II; III; IV; V; VI; VII; VIII; IX; X; XI; XII |
| Interactive brachial plexus | 3 | In situ; Terminal branches; Collateral branches |
| Skull base · foramina | 15 | Internal skull base; External skull base; **Openings** → Cribriform plate, Optic canal, Superior orbital fissure, Foramen rotundum, Foramen ovale, Foramen spinosum, Carotid canal, Foramen lacerum, Internal acoustic meatus, Stylomastoid foramen, Jugular foramen, Hypoglossal canal, Foramen magnum |
| Upper limb | 11 | Overview; Brachial plexus; Shoulder; Axillary; Musculocutaneous; Median; Ulnar; Radial; **Anatomical relations** → Axilla, Cubital fossa, Carpal tunnel |
| Lower limb | 11 | Overview; Lumbar plexus; Femoral; Obturator; Gluteal; Sciatic; Tibial; Common fibular; **Anatomical relations** → Femoral triangle, Popliteal fossa, Tarsal tunnel |
| Myotomes | 11 | C5; C6; C7; C8; T1; L2; L3; L4; L5; S1; S2 |

### Respiratory — 19

| Menu | Paths | Destinations |
|---|---:|---|
| Direct | 4 | Overview; Nasal mucosa; Nasal cartilages; Bronchial tree |
| Larynx and trachea | 2 | Overview; Vocal folds |
| Lungs | 3 | Overview; Pleura; Lung segments |
| Lobule and alveolus | 10 | Lobules; Centre of the lobule; Acinus; Air and blood; Septa and lymphatic vessels; Lobular pedicle; **Pulmonary alveoli** → Alveolar sac, Alveolar–capillary barrier, The three layers; In the lung |

### Digestive — 29

| Menu | Paths | Destinations |
|---|---:|---|
| Direct | 2 | Overview; Salivary glands |
| Digestive tract | 6 | Overview; Mouth and tongue; Pharynx; Oesophagus and stomach; Small intestine; Colon and appendix |
| Intestinal wall | 7 | Layers; Whole loop; Cross-section; Mucosa and circular folds; Muscularis and plexuses; Mesentery and vessels; Innervation |
| Liver and pancreas | 4 | Overview; Liver segments; Biliary tract; Liver, stomach, pancreas and vessels |
| Hepatic lobule | 10 | Lobules; Plates and sinusoids; Portal tract; Blood flow; Biliary tract; Classic lobule; Portal lobule; Acinus and zones; Hepatocyte and sinusoid; In the liver |

The **Layers** destination under Intestinal wall is a scene choice. The **Layers** disclosure at the bottom of the systems panel controls visibility.

### Urogenital — 25

| Menu | Paths | Destinations |
|---|---:|---|
| Direct | 2 | Overview; Genital |
| Kidneys and urinary tract | 4 | Overview; Kidney; Bladder and urethra; Kidneys and vessels |
| Female genital | 8 | Overview; Uterus and adnexa; Bladder, vagina, rectum; Vessels and ureters; Peritoneum and pouch of Douglas; Vulva and perineum; Perineal muscles; All |
| Kidney structure | 11 | Section view; Whole kidney; Cortex and medulla; Upper urinary tract; Blood supply; **Nephron** → Overview, Cortical nephron, Juxtamedullary nephron, Renal corpuscle, Tubule and loop, Nephron vessels |

### Endocrine — 4

All four choices are direct: Overview; Thyroid and parathyroids; Pituitary and pineal glands; Suprarenal glands.

## Layers and regional visibility

Open **Layers** below the system choices. The initial skeleton scene had only Skeleton switched on. The other 17 rows had chevrons. Opening a chevron on an inactive layer could enable and load it; the children sometimes appeared after the switch changed. A loaded group could stay expanded after switching it off. Child rows paired a named button and count with a separate visibility control.

The numbers below are **badges read from the expanded layer panel** during one desktop session. They describe the panel's groupings. They are not verified counts of distinct anatomical entities. For example, the Eye group showed 20 here, while the Eye in section preset showed 9 on its combined Eye and ear chip. Do not sum these badges to estimate atlas size.

| Layer switch | Child groups and displayed counts |
|---|---|
| Skeleton | No child disclosure observed. Bone opacity was available in mixed scenes. |
| Muscles | Head and neck 163; Thorax 79; Abdomen and pelvis 55; Upper limb 110; Lower limb 252 |
| Heart | Cavities 4; Papillary muscles 4; Valves 11 |
| Arteries | Coronary arteries 6; Pulmonary arteries 27; Cerebral arterial circle and meningeal arteries 30; Cerebral and meningeal arteries 28; Head and neck 98; Thorax 58; Abdomen and pelvis 64; Upper limb 44; Lower limb 70 |
| Veins | Veins of the heart 5; Pulmonary veins 20; Venous sinuses and veins of the brain 20; Head and neck 37; Thorax 40; Abdomen and pelvis 43; Upper limb 24; Lower limb 42 |
| Nerves | Cranial nerves 52; Brachial plexus and upper limb 100; Lumbosacral plexus and lower limb 78; Trunk nerves 25 |
| Brain and spinal cord | Brainstem 34; Spinal cord 20; Frontal lobe 46; Parietal lobe 18; Temporal lobe 24; Occipital lobe 24; Insula 2; Limbic lobe 12; Corpus callosum and other 7; Cerebellum 31; Grey nuclei 32; White matter 20; Ventricles and CSF 10; Meninges 3 |
| Eye and ear | Lacrimal apparatus 10; Ear 14; Eye 20 |
| Dermatomes | Trigeminal V1–V3 6; Cervical C2–C8 14; Thoracic T1–T12 24; Lumbar L1–L5 10; Sacral S1–S5 8 |
| Sensory territories | Head and neck 16; Upper limb 14; Trunk and perineum 18; Lower limb 24 |
| Respiratory | Nasal cartilages 5; Larynx, pharynx, trachea 6; Segmental bronchi 20; Main and lobar bronchi 8; Pleura 1; Lobes and segments 24 |
| Digestive | Mouth and pharynx 6; Salivary glands 12; Oesophagus and stomach 2; Intestines 15; Liver and segments 9; Biliary tract and pancreas 4; Peritoneum 4 |
| Urinary | Kidney 2; Renal pelvis 2; Ureter 2; Urethra 1; Bladder 1 |
| Genital | Corpus cavernosum of penis 1; Corpus spongiosum of penis 1; Vas deferens 2; Ejaculatory duct 2; Epididymis 2; Glans penis 1; Prostate 1; Seminal vesicle 2; Testis 2 |
| Female genital | Uterus, tubes, ovaries 14; Vagina 1; Perineal muscles 9; Vulva and clitoris 15; Bladder, urethra, ureters 4; Sigmoid colon 1; Rectum and anal canal 2; Arteries 5; Veins 16; Ligaments 8; Peritoneum and pouches 4; Bony pelvis 4 |
| Endocrine | Adenohypophysis 1; Inferior parathyroid gland 2; Neurohypophysis 1; Pineal gland 1; Superior parathyroid gland 2; Adrenal gland 2; Thyroid gland 1 |
| Lymphatic | Spleen, thymus, tonsils 5; Head and neck 36; Thorax 48; Abdomen and pelvis 52; Upper limb 4; Lower limb 13 |
| Joints | Head and neck 35; Thorax 79; Abdomen and pelvis 44; Upper limb 106; Lower limb 145 |

## Working in the viewport

### Navigation and camera

- The model occupies the dark canvas. The collapsible upper-left panel contains scene search, system chips, contextual choices and Layers. The selected branch stays visible above its children. Expanding a branch lets the user browse before choosing a destination.
- The floating scene bar names the current preset and offers color-coded layer chips, **Add**, **Compare** and a structure list. Some chips have a plus sign; active groups can show counts, a half-circle control and a dropdown. Labels differ between surfaces: the scene bar can say **Bones** or **Ligaments** where the left panel has **Skeleton** or **Joints**.
- The viewport advertises drag to rotate, wheel to zoom and right-button drag to pan. **Scene tools** offers front-view recentering, dissection, adding a structure and error reporting. Entering **Dissect** displayed a distinct removal mode and an exit control.

### Two different searches

| Entry point | What it searches | Observed example |
|---|---|---|
| Left panel → Search for a scene | Presets with parent paths. The field displays a `/` shortcut hint. | Typing `eye` surfaced both Muscles → Head and neck → Eye and several CNS choices. Choosing Eye in section opened that preset and marked its navigation button current. |
| Scene bar → Add or structure list | Named structures. The panel includes an All count, layer filters and per-row hide controls for current objects. | Searching `lens` offered a card and an add-to-scene action. Opening the Muscles dropdown in Gaze also exposed the structure-list panel. |

### Selection, removal and comparison

1. **Select:** Clicking the right femur brought the region closer, labelled it on the canvas and opened a right-hand card. The card offered isolation, deletion and landmark controls. Its landmark list had 28 entries. The lens card instead offered Isolate, Hide with a Del key hint, and Compare. Expandable topics varied by structure.
2. **Hide and restore:** The femur's **Delete** action removed it from view and produced a hidden-count button. Opening the count exposed an individual restore action, which returned the femur. A separate **Show everything again** control was available.
3. **Isolate:** Selecting the right lens and choosing **Isolate** left the lens alone in the viewport. The inspector retained its name and offered **Show everything again**. Isolation did not enlarge the lens to fill the screen.
4. **Compare:** The scene-bar action opened a collapsible panel with two structure searches, a swap button initially disabled, and close. This was a pair selection interface; the inspection stopped before submitting a pair.

## Eye-specific walkthrough

**CNS → Orbit and eye movements** contains nine presets. Two illustrate how a preset can change both the model and the available controls:

- **Eye in section:** A cutaway with the cornea to screen right and optic nerve to the left. Thin horizontal lines connect gold points on the model to labels at the sides. The scene bar showed Eye and ear 9, Brain and spinal cord 1 and Nerves 1. The left panel included Landmarks and a disclosure for sources and limitations. Selecting the lens exposed clinical, location, shape, composition, relations and blood-supply sections.
- **Gaze:** A front view of the right eye with a 3×3 directional pad, including primary position, plus separate intorsion and extorsion controls. Choosing elevation in abduction displayed superior rectus with III and lateral rectus with VI. The bone opacity readout was 8% in this view. The structure-list button showed 14.

For related routes outside this branch, see **Muscles → Head and neck → Eye**, **Heart and vessels → Arteries → Head and neck → Ophthalmic artery**, **PNS → Skull base · foramina → Openings → Optic canal** and **CNS → Cavernous sinus → Superior orbital fissure**. Both CNS and PNS also provide individual cranial nerve destinations.

## Coverage limits

The directory covers the visible public desktop system tree, including nested regional choices, and the layer groups exposed during inspection. Scene rendering and interactions were sampled, principally on Skeleton, Eye in section and Gaze. The inventory does not enumerate every mesh, landmark, card, search synonym, scene-specific tool, movement or possible layer combination. Controls described as hints or offered actions were visible but not necessarily exercised. Loading state, scene selection and site updates may change counts. Mobile layouts, signed-in features, other languages, slice view, imaging and learning modes are outside this inventory.

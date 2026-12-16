# Easy Anat: imaging, sections and plates

Public English-language interface checked **2026-12-16**, signed out. Start at [Easy Anat](https://easyanat.com/). Counts are what the menus and loaded viewers displayed on that date. Several choices stay at `/` and reopening a tab can restore the last exam. Use the menu paths below rather than assuming that copying the address preserves a slice.

## Which route to use

| From home | What it opens |
|---|---|
| Explore → Slice view | A movable cut through the current 3D scene, with its systems and layers |
| Imaging → Real sections | Head-to-foot specimen photographs with same-subject CT/MRI overlays |
| Imaging → CT / MRI / Chest X-ray | Annotated regional studies, plus an MRI sequence tutorial |
| Imaging → Normal exams | Unlabelled joint, limb and spine studies |
| [Library](https://easyanat.com/bibliotheque) | Find a structure first and follow its available views |
| Other → [Dissection](https://easyanat.com/dissection) | Historical photographs, drawings, sections and radiographs |
| Other → Plates | Landmark exercises from the anatomical model and brain MRI |
| Other → [Imaging / 3D](https://easyanat.com/scenes-radio) | A regional study beside a reconstruction or a separate anatomical model |
| Other → [Vue Pixel](https://easyanat.com/vue-pixel) | Six block-based models with layer, excavation and cut controls |

For continuous body coverage, start with **Real sections**. The other studies cover selected fields of view and different subjects. A knee in Normal exams, the annotated knee MRI and a knee reconstruction should not be treated as interchangeable.

## Two ways to move a section through the body

**Explore → Slice view.** Choose the scene with search or the systems panel: skeleton, muscles, heart and vessels, CNS, PNS, respiratory, digestive, urogenital or endocrine. Layers and the scene controls remain available, including arteries, veins, nerves, lymphatics, bones, transparency, Add and Compare. The plane determines the level readout: axial runs top to bottom with height above the floor; coronal runs front to back with a distance offset; sagittal runs left to right through the midline. Use the level slider, previous/next or ↑/↓; drag to rotate and click to identify. Return with **3D view**. This mode cuts the selected scene, so a skeleton-only scene will not reveal a complete soft-tissue section.

**Imaging → Real sections.** The axial viewer showed 1,288 levels at approximately 1.33 mm. **Go to…** jumps to head, neck, thorax, abdomen, pelvis, thighs, knees, legs or feet. The region selector disappears in reformatted planes. Coronal showed 247 levels; sagittal is also available. Both derive from the axial stack. Use orientation letters, previous/next, level slider, zoom and full screen. Toggle **Annotations** and **Outlines** independently; **On this slice** groups selectable structures by system.

Open **CT / MRI fusion** → CT, T1 MRI or T2 MRI. CT offers soft tissue, lung and bone windows. **Blend** adjusts the image mixture; **Curtain** moves the boundary. The slider follows the mode. **Toggle** or Space alternates between imaging and photograph. These are registered views of the Visible Human Female subject, including 1993 CT and 1.5 T MRI. Preparation gel can tint the tissue blue. Registration, smoothing and automatic segmentation introduce uncertainty; the viewer explicitly says the annotations have not been anatomically validated.

## Imaging toolbar

**Search** spans the annotated exams. The dialog reported 1,362 segmented structures and requires two characters. Choose an exam under a result: for example, liver segments offer **CAP CT** and **Real sections**. This index differs from the much larger Library.

In the annotated volume viewer, use **Axial / Sagittal / Coronal** (`A` / `S` / `C`), scroll or ↑/↓, the level slider or step buttons. Hover for names, click to select, or use the grouped list below the image. **Colours** controls segmentation colour; **Detailed** distinguishes subdivisions such as individual segments and lobes. Full screen and modifier-wheel zoom are available (the tested interface showed ⌘). Let the new exam finish loading before reading its windows or level count.

### CT

The totals below are axial viewer levels, not necessarily native acquisition counts. **Exam** is a second selector inside Facial skeleton and Brain.

| Region → exam | Coverage and acquisition | Windows / extras | Levels |
|---|---|---|---:|
| CAP | Contrast-enhanced chest, abdomen and pelvis | Mediastinum, bones | 470 |
| Parenchyma | Noncontrast photon-counting thorax, 0.4 mm | Mediastinum, parenchyma, bones | 356 |
| Facial skeleton → Cone beam CT | Orbital floor through mandible, 0.25 mm | Soft tissues, teeth, bones; 3D | 285 |
| Facial skeleton → Micro-CT | Whole head, 0.29 mm | Soft tissues, teeth, bones; 3D | 362 |
| Facial skeleton → Ear | Temporal bone specimen, 0.25 mm | Soft tissues, bones | 293 |
| Brain → Circle of Willis | CT angiography, 0.4 mm | Angio, bones; MIP and 3D | 324 |
| Brain → Contrast-enhanced CT | Delayed phase, 1 mm, same patient as circle of Willis | Brain, bones | 324 |
| Lower limb CTA | Arterial phase from aorta to toes | Soft tissues, angio, bones; MIP and 3D | 842 |

Angiography offers a single slice or a 10/30 mm maximum-intensity projection (MIP). In **Lower limb CTA → 3D view**, rotate by dragging, zoom with the wheel, pan with right-drag and click a vessel for its name. Controls include Colours, Arteries only, Face, Side, Top, Background and a return to **Slices**.

### MRI

- **Brain → T1**: 7 T, 293 axial levels. Switch the annotation set between Structures, Subdivisions, Tracts and Territories. **Brain → TOF angio** is a separate 3 T study with 160 axial levels, standard and enhanced display, slice or 10/30 mm MIP and 3D view.
- **Spine**: 3D T2; 51 sagittal levels. The list includes cord, CSF, cervical through lumbar vertebrae, sacrum and discs. **Knee**: left knee, 7 T 3D T2 DESS; 224 sagittal levels, including ligament, tendon, muscle, nerve and vessel labels. Both have three planes and Standard / Contrast-enhanced display choices.
- **Sequences**: choose T1, T1 gadolinium, T2, FLAIR, Diffusion, ADC, SWI or TOF. Each study pairs images with recognition cues. Expand **The 3-step method** for the comparison guide. Scroll or drag to step through the stack, right-drag for contrast, use zoom and reset or the slice controls. These are teaching examples, not eight registered channels of the annotated T1 brain.

### Chest X-ray

[PA view](https://easyanat.com/?imagerie=thorax-face) and **Lateral** offer 34 and 19 labels respectively in Explore. The numbered list includes descriptive notes. Switch markers, outlines and numbering; zoom or reset. **Fissures** changes the teaching overlay (seven PA entries, purple for schematic variants). **Quiz** asks for a named target and offers Skip; the lateral trial displayed 15 prompts, first-attempt successes and errors. The label count is not the quiz length.

### Normal exams

Choose a joint on the front-facing skeleton or a region in the list, then an exam card. The 15 cards across nine regions report **total slices across series**. Inside an exam the counter is per plane (ankle MRI: 30 axial versus 86 total). Use the region back button, modality and plane tabs, scroll/drag, previous/next, slider, zoom/reset and right-drag contrast.

| Region | MRI | CT arthrography | Series or qualification |
|---|---:|---:|---|
| Shoulder | 69 | 145 | Axial, coronal, sagittal |
| Elbow | 82 | 81 | Three planes; CT notes capitellar chondropathy |
| Wrist and hand | 66 | 64 | Wrist studies, three planes |
| Cervical spine | 165 | — | Axial and sagittal T2 |
| Lumbar spine | 175 | — | Axial and sagittal T2 |
| Hip | 84 | 102 | Three planes |
| Knee | 87 | 128 | Three planes; CT notes patellar chondropathy |
| Leg | 83 | — | Both legs, axial and coronal |
| Ankle and foot | 86 | 111 | Ankle studies, three planes |

These are anonymised, radiologist-reviewed RadioMSK examples without annotations. “Normal” includes near-normal studies. Paired left/right hotspots are navigation aids, not promises of two separate studies.

## Structure and plate indexes

### Library

[Library](https://easyanat.com/bibliotheque) → structure search → **Anatomical group** (29 choices plus All) → **Available view**. With all groups selected, the 5,665 entries yielded 2,977 for 3D, 1,183 for Osteology, 2,117 for Dissection, 1,111 for Slice and 721 for Radiograph. Filters overlap. Groups include systems, bony landmarks, sensory territories and detailed topics such as the hepatic lobule, tooth and cavernous sinus.

Use **Show more**, choose a result, then browse **Card**, **Views** or **Related structures**. The [Scapula example](https://easyanat.com/bibliotheque?id=os%3AScapula&onglet=vues) offered 23 views and 30 related structures. Its card includes an Imaging section and references. Destinations include right/left 3D models, [structure-based imaging search](https://easyanat.com/?imagerie=recherche&structure=os%3AScapula), individual Bassett plates and a PA radiograph. Some links carry a specific landmark or caption and language.

### Other → Dissection

[Labelled](https://easyanat.com/dissection?ea=1) opens a 472-plate subset. Select [All](https://easyanat.com/dissection?ea=0) for 1,505. Region buttons show head and neck 579, upper limb 196, thorax 139, abdomen and pelvis 262, lower limb 217, back and spine 112. Search by structure or choose a bone or bone group. The type buttons provide these alternative entry points:

| Filter | Plates |
|---|---:|
| [Annotated dissections](https://easyanat.com/dissection?ea=0&type=DissectionsAnnotees) | 154 |
| [Osteology](https://easyanat.com/dissection?ea=0&type=Os) | 201 |
| [Radiology](https://easyanat.com/dissection?ea=0&type=Radiographie) | 64 |
| [Sections](https://easyanat.com/dissection?ea=0&type=Coupe) | 80 |
| [Dissection](https://easyanat.com/dissection?ea=0&type=Dissection) | 1,185 |

Use the displayed counts independently; the filters do not partition the collection. Browse topic groups and **Show more**. In [35-1, right lateral skull](https://easyanat.com/dissection?ea=1&p=35-1), Explore links 36 landmarks to labels and notes. Quiz switches to numbered targets. Previous/next moves between plates; Close returns to the list. Expand **Numbered drawing** or follow the Stanford link for the original page and full legend. Landmark and quiz controls depend on plate annotation.

### Other → Plates

This is a separate home-page tool. **Bones** (26 plates) covers limbs, spine and pelvis; **Muscles** (19), **Arteries** (5) and **Nerves** (6) cover upper and lower limbs. Choose orientation or depth, then Discover or Hidden names. Hover over names for arrows; zoom in/out or reset.

**Brain** offers seven MRI-derived plates: lateral and medial surfaces; two axial levels through basal nuclei/internal capsule and midbrain/hippocampi; two coronal levels through anterior commissure/basal nuclei and thalamus/hippocampi; and a sagittal basal nuclei/hippocampus/amygdala view. The lateral surface offers Lobes, Gyri, Sulci and Labels. Use Discover, Name it or Find it; hover, select or step with ←/→.

## Other → Imaging / 3D

The [scene browser](https://easyanat.com/scenes-radio) reported **44 scenes and 6,794 sections**. Search by scene or structure, toggle **With anatomical model**, or filter by region. Cards identify modality, planes, section count and model availability.

| Region | Scenes | Topics |
|---|---:|---|
| Brain | 6 | Deep nuclei, ventricles, medial temporal lobe, brainstem, circle of Willis, internal carotids and M1 |
| Neck | 2 | Jugular/carotid vessels, left scalenes and carotids |
| Shoulder | 2 | Left girdle, sternoclavicular joints |
| Thorax | 6 | Carina and bronchi, great vessels, lobes, heart chambers, cervicothoracic outlet, pulmonary trunk division |
| Abdomen | 12 | Liver segments, pancreas/splenic vein, renal compartments, aortomesenteric junction, adrenals, spleen/stomach, hepatic veins, coeliac and mesenteric origins, portal confluence, renal hila, iliopsoas/quadratus lumborum, abdominal wall |
| Spine | 3 | Cervical, thoracic, lumbosacral |
| Pelvis | 4 | Iliac vessels, hips, gluteal layers and trochanters, bladder/prostate/seminal vesicles |
| Knee | 6 | Cruciates, menisci, patella, popliteal fossa, extensor mechanism, bony landmarks |
| Leg | 1 | Left lower-leg arterial tree |
| Ankle and foot | 2 | Ankle mortise, hindfoot and midfoot |

In [Deep nuclei](https://easyanat.com/scenes-radio#noyaux), use Scenes, previous/next scene, About and Quiz. Pick Auto or a plane, show/hide landmarks, zoom, enlarge either pane, scroll/drag or step through slices. Click the counter for the reference level; double-click to reset the field. Select a numbered landmark for its note and **Next landmark**.

**Reconstruction** comes from the displayed volume. The rectangle indicates the plane and a turquoise line shows the surface intersection. **Anatomical model** is independent: its marker identifies the structure without matching the patient's coordinates. Controls include Plane, Isolate, re-centre, 3D tracking and surrounding opacity. Reformat sharpness varies with spacing; surfaces are smoothed, colours illustrative and segmentation validation pending.

## Other → Vue Pixel

Use [Knee](https://easyanat.com/vue-pixel?m=genou) (7 T MRI), [Brain](https://easyanat.com/vue-pixel?m=cerveau) (7 T, 0.75 mm blocks), [Thorax](https://easyanat.com/vue-pixel?m=thorax-mediastin) (CAP CT), [Lungs](https://easyanat.com/vue-pixel?m=thorax-parenchyme) (photon-counting CT, 19 segments), [Abdomen](https://easyanat.com/vue-pixel?m=abdomen) (liver dome to lesser trochanters) or [Skeleton](https://easyanat.com/vue-pixel?m=squelette) (whole skeleton, 2 mm blocks and fracture cards).

Peel or toggle layers, restore/remove all and choose block size (abdomen: 1.25, 2.5 or 5 mm). **Explore** uses hover for names, click for a card, double-click to dive and wheel to zoom. **Dig** offers three pick sizes. **Cut** offers sagittal, frontal or axial, a slider, reverse and clear. **Tour** uses WASD, Space for jump/double jump, E or click to dig, V to fly, drag or arrows to turn, double-click to teleport and Esc to exit. Sound can be muted. Model assembly can take longer than the menus; the controls were inspected, not every rendered block or exercise.

## Screenshot index

Captured signed out on 2026-12-16. These JPEGs are temporary local references outside the repository. The specimen and dissection views include real anatomical photographs.

| Local path | View |
|---|---|
| `/tmp/opencode/easyanat-shots/explore-slice.jpg` | Explore → Slice view: axial cut through the skeleton with the systems panel |
| `/tmp/opencode/easyanat-shots/imaging-ct-cap.jpg` | CT → CAP: axial contrast-enhanced study with window and region selectors |
| `/tmp/opencode/easyanat-shots/imaging-mri-brain.jpg` | MRI → Brain: 7 T T1 anatomy and annotation sets |
| `/tmp/opencode/easyanat-shots/imaging-mri-sequences.jpg` | MRI → Sequences: T1 example and recognition guide |
| `/tmp/opencode/easyanat-shots/imaging-xray-pa.jpg` | Chest X-ray → PA: numbered landmarks and explanations |
| `/tmp/opencode/easyanat-shots/imaging-normal-exams.jpg` | Normal exams: joint map and region picker |
| `/tmp/opencode/easyanat-shots/imaging-normal-knee.jpg` | Normal exams → Knee MRI: unlabelled stack and plane tabs |
| `/tmp/opencode/easyanat-shots/imaging-real-sections.jpg` | Real sections: axial thoracic photograph with fusion off |
| `/tmp/opencode/easyanat-shots/imaging-fusion.jpg` | Same section with CT fusion and curtain controls |
| `/tmp/opencode/easyanat-shots/imaging-library-views.jpg` | Library → Scapula → Views: links to other atlas material |
| `/tmp/opencode/easyanat-shots/imaging-dissection-index.jpg` | Dissection: region and category filters above the plate browser |
| `/tmp/opencode/easyanat-shots/imaging-dissection-skull.jpg` | Bassett 35-1: right lateral skull and landmark list |
| `/tmp/opencode/easyanat-shots/imaging-dissection-brainstem.jpg` | Bassett 3-6: labelled brainstem and cranial nerves |
| `/tmp/opencode/easyanat-shots/imaging-brain-plate.jpg` | Plates → Brain: axial basal nuclei and internal capsule exercise |
| `/tmp/opencode/easyanat-shots/imaging-scenes-index.jpg` | Imaging / 3D: regional scene catalogue |
| `/tmp/opencode/easyanat-shots/imaging-scenes-deep-nuclei.jpg` | Deep nuclei: MRI section alongside the reconstruction |
| `/tmp/opencode/easyanat-shots/imaging-pixel-knee.jpg` | Vue Pixel → Knee: cut mode and block layers |

## Sources, dates and reuse

See [Credits and licences](https://easyanat.com/credits#imagerie), the expandable source panels under each viewer and **About the scene**. Dates below identify source material, not Easy Anat release dates. A licence on a model or segmentation tool does not confer rights to the underlying scan.

- **Plates and models:** Stanford's Lane Medical Library holds the Bassett/Gruber collection (1948–1962), © Stanford University. Drawings are credited to Ruth Ogren, Harriet O’Neill and Lorene Segal. Easy Anat credits Bassett adaptations and Z-Anatomy meshes under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); BodyParts3D separately under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Attribute creators and source, link the licence, describe changes and retain share-alike where required.
- **Real sections:** NLM photographs, CT and MRI are subject to [NLM terms](https://www.nlm.nih.gov/databases/download/terms_and_conditions.html). Credit the U.S. National Library of Medicine. The [Denver lower-limb masks](https://doi.org/10.56902/COB.vh.2022.0) (Andreassen et al., 2023) and [BoneHub skeleton](https://doi.org/10.57967/hf/10464) (Alavi & Asseln, 2026; 143 segmented bones) are credited CC BY 4.0. Easy Anat cropped, aligned and processed the images.
- **Brain and spine:** [Lüsebrink et al., 2021](https://openneuro.org/datasets/ds003563), [Lausanne TOF, 2022](https://doi.org/10.18112/openneuro.ds003949.v1.0.1) and [whole-spine MRI](https://openneuro.org/datasets/ds005616) are listed as CC0. The HCP1065 tract atlas (Yeh, 2022) and [arterial territories](https://doi.org/10.1038/s41597-022-01923-0) (2023) are CC BY-SA 4.0; [MASSP 2.0](https://doi.org/10.21942/uva.27291579) is CC BY 4.0. Sequence credits include OpenNeuro ds002785 (2021) and ds000221 (2019), both CC0, and Vestibular-Schwannoma-SEG (2021), CC BY 4.0.
- **Head:** [OpenEar ZETA](https://doi.org/10.5281/zenodo.1473724) (Sieber et al., 2019) and [STS-3D-Tooth, Integrity_L_003](https://doi.org/10.5281/zenodo.10597292) (Wang et al., 2025) are CC BY 4.0. [MorphoMuseuM M3#1152](https://morphomuseum.com/specimenfiles/view/1152) (Captier, Favier & Lebrun, 2023) is **noncommercial only**.
- **Chest and clinical material:** Both chest radiographs are credited to Mikael Häggström via Wikimedia Commons, CC0. The credits list cardiac HVSMR-2.0 case 12 (Pace et al., 2024) as CC BY 4.0. Easy Anat does **not** offer the anonymised clinical scans in its clinical credits under an open licence, including the manually segmented 7 T knee and RadioMSK studies.
- **Processing:** Credits distinguish TotalSegmentator open tasks (Wasserthal et al., 2023; Apache-2.0), CADS Open (Xu et al., 2025; CC BY-SA 4.0), TopBrain 2025 (CC BY 4.0) and SynthSeg 2.0 (Billot et al., 2023). Check the specific task, atlas and image terms separately. Public viewing and educational annotations alone do not establish redistribution permission.

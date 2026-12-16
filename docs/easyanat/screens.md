# Easy Anat navigation and screen evidence

**265 desktop and 14 phone reference captures.**
OCULUM QA supplied: **0 individual screenshot passes**, 0 failed,
0 blocked. The 10 archived OCULUM phone images are listed separately below.

The [3D directory](3d-atlas.md) has 323 selectable paths under Explore → 3D view:
**242 code matches, 81 partial matches and 0 gaps**.
Of the partial matches, **40 are illustrated sections**, not full 3D scenes.
The separate local catalog contains 13 CT studies, 3 MRI studies,
11 X-rays and 48 historical Gray figures.
58 of those paths have assigned reference photos.
The [48 muscle destinations](muscles.md) are included once in those 323.
[Motion tabs and steps](movements.md), disclosures, layer switches, [imaging](imaging.md)
and [learning](learning.md) have separate rows. A row is a named path or state, not necessarily
a distinct page. The counts in the other inventories alone do not identify individual
library entries, dissection plates or unnamed lesson nodes. No permutations of filters,
camera positions or slider values are inferred.

- **Reference**: actual file under `.tmp/reference/` (bare names under `desktop/`).
  A photo records a moment, possibly loading. Documented default muscle views, first
  motion tabs and first chapters can share a JPEG with their parent. These files count
  once in the headline. A dash means no assigned local capture.
- **Static**: `code` links to a corresponding local label, rule or handler; `partial` links
  to a related or narrower option. Follow the reference hierarchy unless a local label
  or route is given. Links are source evidence only, not rendering or equivalence checks.
  `gap` means no specific static match identified. General viewers and outbound links
  do not cover all their subjects. A chapter needs more than a generic scrubber.
- **OCULUM QA**: only the supplied result for that exact ID. A dash means unverified.
  No pass propagates to sibling paths, subviews, other captures or viewport sizes.
  The generator checks local image signatures and rejects duplicate pass images;
  the reviewer is responsible for identifying and judging the screen.

## Summary

| Inventory | Rows | Photographed rows | Code | Partial | Gap | Rows with a QA pass |
|---|---:|---:|---:|---:|---:|---:|
| 3D · Skeleton | 35 | 2 | 29 | 6 | 0 | 0 |
| 3D · Muscles | 48 | 48 | 48 | 0 | 0 | 0 |
| 3D · Heart and vessels | 40 | 1 | 39 | 1 | 0 | 0 |
| 3D · CNS | 55 | 2 | 40 | 15 | 0 | 0 |
| 3D · PNS | 68 | 1 | 44 | 24 | 0 | 0 |
| 3D · Respiratory | 19 | 1 | 9 | 10 | 0 | 0 |
| 3D · Digestive | 29 | 1 | 11 | 18 | 0 | 0 |
| 3D · Urogenital | 25 | 1 | 18 | 7 | 0 | 0 |
| 3D · Endocrine | 4 | 1 | 4 | 0 | 0 | 0 |
| Layer switches | 18 | 0 | 18 | 0 | 0 | 0 |
| Layer groups | 112 | 0 | 91 | 0 | 21 | 0 |
| Menu states | 11 | 11 | 11 | 0 | 0 | 0 |
| Muscle views | 53 | 27 | 51 | 2 | 0 | 0 |
| Motion tabs | 35 | 35 | 35 | 0 | 0 | 0 |
| Motion steps | 123 | 123 | 0 | 23 | 100 | 0 |
| Motion controls | 8 | 8 | 3 | 0 | 5 | 0 |
| Workspace | 73 | 22 | 25 | 8 | 40 | 0 |
| Imaging | 63 | 7 | 3 | 6 | 54 | 0 |
| Normal exams | 15 | 1 | 0 | 1 | 14 | 0 |
| Regional scenes | 49 | 2 | 0 | 10 | 39 | 0 |
| Dissection | 18 | 3 | 0 | 1 | 17 | 0 |
| Voxels | 25 | 2 | 4 | 7 | 14 | 0 |
| Plate controls | 13 | 0 | 0 | 3 | 10 | 0 |
| Plates | 63 | 3 | 0 | 16 | 47 | 0 |
| Quiz | 17 | 5 | 2 | 7 | 8 | 0 |
| Anatomy units | 25 | 0 | 0 | 24 | 1 | 0 |
| Quiz groups | 54 | 0 | 0 | 0 | 54 | 0 |
| Imaging units | 23 | 0 | 0 | 0 | 23 | 0 |

## Supplemental OCULUM studies and illustrations

These are local resources, separate from the reference inventory and individual QA.
Study captures use [imaging.mjs](../../scripts/imaging.mjs) pointer navigation, observed
labels and image variation checks. The importer checks catalog identity, recorded
measurements and screenshot hashes. Illustration captures use the supplied pass status,
exact group and title, and a local image file. Neither establishes visual parity.
Only a captured local item is linked from a corresponding reference row. A CT crop is
not the paired reconstruction; Gray figures are not Bassett plates. Shared studies
count once here. Study filenames are relative to the manifest; illustration paths
are repo-relative.

| Local catalog | Study | Expected viewer label | Supplemental capture |
|---|---|---|---|
| <a id="study-ct-0"></a>CT | [Abdomen & pelvis](../../crates/oculum/src/body/volumes/points.rs#L6) | CT · Abdomen & pelvis ▾ | — |
| <a id="study-ct-1"></a>CT | [Thorax](../../crates/oculum/src/body/volumes/points.rs#L27) | CT · Thorax ▾ | — |
| <a id="study-ct-2"></a>CT | [Heart & great vessels](../../crates/oculum/src/body/volumes/points.rs#L47) | CT · Heart & great vessels ▾ | — |
| <a id="study-ct-3"></a>CT | [Rib cage](../../crates/oculum/src/body/volumes/points.rs#L66) | CT · Rib cage ▾ | — |
| <a id="study-ct-4"></a>CT | [Cervical spine](../../crates/oculum/src/body/volumes/points.rs#L85) | CT · Cervical spine ▾ | — |
| <a id="study-ct-5"></a>CT | [Thoracolumbar spine](../../crates/oculum/src/body/volumes/points.rs#L104) | CT · Thoracolumbar spine ▾ | — |
| <a id="study-ct-6"></a>CT | [Left shoulder](../../crates/oculum/src/body/volumes/points.rs#L126) | CT · Left shoulder ▾ | — |
| <a id="study-ct-7"></a>CT | [Right upper arm](../../crates/oculum/src/body/volumes/points.rs#L142) | CT · Right upper arm ▾ | — |
| <a id="study-ct-8"></a>CT | [Kidneys & upper abdomen](../../crates/oculum/src/body/volumes/points.rs#L159) | CT · Kidneys & upper abdomen ▾ | — |
| <a id="study-ct-9"></a>CT | [Bony pelvis](../../crates/oculum/src/body/volumes/points.rs#L179) | CT · Bony pelvis ▾ | — |
| <a id="study-ct-10"></a>CT | [Hip replacement](../../crates/oculum/src/body/volumes/points.rs#L198) | CT · Hip replacement ▾ | — |
| <a id="study-ct-11"></a>CT | [Left hip](../../crates/oculum/src/body/volumes/points.rs#L216) | CT · Left hip ▾ | — |
| <a id="study-ct-12"></a>CT | [Thighs & fixation](../../crates/oculum/src/body/volumes/points.rs#L233) | CT · Thighs & fixation ▾ | — |
| <a id="study-mri-0"></a>MRI | [Brain](../../crates/oculum/src/body/scans.rs#L20) | MRI · R lateral ventricle | — |
| <a id="study-mri-1"></a>MRI | [Abdomen](../../crates/oculum/src/body/scans.rs#L33) | MRI · Liver | — |
| <a id="study-mri-2"></a>MRI | [Right hip](../../crates/oculum/src/body/scans.rs#L47) | MRI · Femoral head | — |
| <a id="study-xray-0"></a>X-ray | [Chest PA](../../crates/oculum/src/body/radiograph/collection.rs#L23) | Chest · PA | — |
| <a id="study-xray-1"></a>X-ray | [Chest Lateral](../../crates/oculum/src/body/radiograph/collection.rs#L34) | Chest · Lateral | — |
| <a id="study-xray-2"></a>X-ray | [Spine Flexion](../../crates/oculum/src/body/radiograph/collection.rs#L82) | Cervical · Flexion | — |
| <a id="study-xray-3"></a>X-ray | [Spine Extension](../../crates/oculum/src/body/radiograph/collection.rs#L118) | Cervical · Extension | — |
| <a id="study-xray-4"></a>X-ray | [Spine Lumbar](../../crates/oculum/src/body/radiograph/collection.rs#L154) | Lumbar · Lateral | — |
| <a id="study-xray-5"></a>X-ray | [Elbow AP](../../crates/oculum/src/body/radiograph/collection.rs#L190) | Elbow · AP | — |
| <a id="study-xray-6"></a>X-ray | [Elbow Lateral](../../crates/oculum/src/body/radiograph/collection.rs#L226) | Elbow · Lateral | — |
| <a id="study-xray-7"></a>X-ray | [Hand Frontal](../../crates/oculum/src/body/radiograph/collection.rs#L262) | Hand · Frontal | — |
| <a id="study-xray-8"></a>X-ray | [Hand Oblique](../../crates/oculum/src/body/radiograph/collection.rs#L304) | Hand · Oblique | — |
| <a id="study-xray-9"></a>X-ray | [Knee AP](../../crates/oculum/src/body/radiograph/collection.rs#L340) | Knee · AP | — |
| <a id="study-xray-10"></a>X-ray | [Knee Lateral](../../crates/oculum/src/body/radiograph/collection.rs#L382) | Knee · Lateral | — |
| <a id="study-plates-0"></a>Gray | [Skull from the front](../../crates/oculum/src/body/archive/catalog.rs#L17) | HEAD / FIG. 190 | — |
| <a id="study-plates-1"></a>Gray | [Skull in sagittal section](../../crates/oculum/src/body/archive/catalog.rs#L25) | HEAD / FIG. 194 | — |
| <a id="study-plates-2"></a>Gray | [Skull base from below](../../crates/oculum/src/body/archive/catalog.rs#L33) | HEAD / FIG. 187 | — |
| <a id="study-plates-3"></a>Gray | [Wings of the sphenoid](../../crates/oculum/src/body/archive/catalog.rs#L41) | HEAD / FIG. 145 | — |
| <a id="study-plates-4"></a>Gray | [Orbit and nasal cavity](../../crates/oculum/src/body/archive/catalog.rs#L49) | HEAD / FIG. 191 | — |
| <a id="study-plates-5"></a>Gray | [Muscles of facial expression](../../crates/oculum/src/body/archive/catalog.rs#L57) | HEAD / FIG. 378 | — |
| <a id="study-plates-6"></a>Gray | [Sensory map of the face](../../crates/oculum/src/body/archive/catalog.rs#L65) | HEAD / FIG. 784 | — |
| <a id="study-plates-7"></a>Gray | [Ear canal and middle ear](../../crates/oculum/src/body/archive/catalog.rs#L73) | HEAD / FIG. 907 | — |
| <a id="study-plates-8"></a>Gray | [Left cerebral hemisphere](../../crates/oculum/src/body/archive/catalog.rs#L81) | BRAIN / FIG. 726 | — |
| <a id="study-plates-9"></a>Gray | [Ventricles in projection](../../crates/oculum/src/body/archive/catalog.rs#L89) | BRAIN / FIG. 734 | — |
| <a id="study-plates-10"></a>Gray | [Association fibers](../../crates/oculum/src/body/archive/catalog.rs#L97) | BRAIN / FIG. 752 | — |
| <a id="study-plates-11"></a>Gray | [Globe in section](../../crates/oculum/src/body/archive/catalog.rs#L105) | EYE / FIG. 869 | — |
| <a id="study-plates-12"></a>Gray | [Ciliary processes](../../crates/oculum/src/body/archive/catalog.rs#L113) | EYE / FIG. 875 | — |
| <a id="study-plates-13"></a>Gray | [Oculomotor nerve](../../crates/oculum/src/body/archive/catalog.rs#L121) | EYE / FIG. 775 | — |
| <a id="study-plates-14"></a>Gray | [Visual pathways to the brain](../../crates/oculum/src/body/archive/catalog.rs#L129) | EYE / FIG. 722 | — |
| <a id="study-plates-15"></a>Gray | [Behind the jaw](../../crates/oculum/src/body/archive/catalog.rs#L137) | NECK / FIG. 385 | — |
| <a id="study-plates-16"></a>Gray | [Cervical vertebra](../../crates/oculum/src/body/archive/catalog.rs#L145) | NECK / FIG. 85 | — |
| <a id="study-plates-17"></a>Gray | [Carotid and vertebral arteries](../../crates/oculum/src/body/archive/catalog.rs#L153) | NECK / FIG. 513 | — |
| <a id="study-plates-18"></a>Gray | [Entrance to the larynx](../../crates/oculum/src/body/archive/catalog.rs#L161) | NECK / FIG. 955 | — |
| <a id="study-plates-19"></a>Gray | [Thoracic cage](../../crates/oculum/src/body/archive/catalog.rs#L169) | CHEST / FIG. 112 | — |
| <a id="study-plates-20"></a>Gray | [Trachea and bronchi](../../crates/oculum/src/body/archive/catalog.rs#L177) | CHEST / FIG. 961 | — |
| <a id="study-plates-21"></a>Gray | [Base of the heart](../../crates/oculum/src/body/archive/catalog.rs#L185) | CHEST / FIG. 494 | — |
| <a id="study-plates-22"></a>Gray | [Inside the rib cage](../../crates/oculum/src/body/archive/catalog.rs#L193) | CHEST / FIG. 530 | — |
| <a id="study-plates-23"></a>Gray | [Esophagus from behind](../../crates/oculum/src/body/archive/catalog.rs#L201) | CHEST / FIG. 1032 | — |
| <a id="study-plates-24"></a>Gray | [Two depths of dissection](../../crates/oculum/src/body/archive/catalog.rs#L209) | BACK / FIG. 409 | — |
| <a id="study-plates-25"></a>Gray | [Thoracic vertebra](../../crates/oculum/src/body/archive/catalog.rs#L217) | BACK / FIG. 90 | — |
| <a id="study-plates-26"></a>Gray | [External oblique muscle](../../crates/oculum/src/body/archive/catalog.rs#L225) | ABDOMEN / FIG. 392 | — |
| <a id="study-plates-27"></a>Gray | [Folds of the stomach](../../crates/oculum/src/body/archive/catalog.rs#L233) | ABDOMEN / FIG. 1050 | — |
| <a id="study-plates-28"></a>Gray | [Ileum and cecum](../../crates/oculum/src/body/archive/catalog.rs#L241) | ABDOMEN / FIG. 1075 | — |
| <a id="study-plates-29"></a>Gray | [Kidneys and great vessels](../../crates/oculum/src/body/archive/catalog.rs#L249) | ABDOMEN / FIG. 1120 | — |
| <a id="study-plates-30"></a>Gray | [Female pelvic ring](../../crates/oculum/src/body/archive/catalog.rs#L257) | PELVIS / FIG. 242 | — |
| <a id="study-plates-31"></a>Gray | [Iliopsoas across the hip](../../crates/oculum/src/body/archive/catalog.rs#L265) | PELVIS / FIG. 430 | — |
| <a id="study-plates-32"></a>Gray | [Seminal vesicles and prostate](../../crates/oculum/src/body/archive/catalog.rs#L273) | PELVIS / FIG. 1160 | — |
| <a id="study-plates-33"></a>Gray | [Spine of the scapula](../../crates/oculum/src/body/archive/catalog.rs#L281) | UPPER LIMB / FIG. 203 | — |
| <a id="study-plates-34"></a>Gray | [Shoulder ligaments](../../crates/oculum/src/body/archive/catalog.rs#L289) | UPPER LIMB / FIG. 326 | — |
| <a id="study-plates-35"></a>Gray | [Shoulder and triceps](../../crates/oculum/src/body/archive/catalog.rs#L297) | UPPER LIMB / FIG. 412 | — |
| <a id="study-plates-36"></a>Gray | [Shoulder nerves](../../crates/oculum/src/body/archive/catalog.rs#L305) | UPPER LIMB / FIG. 810 | — |
| <a id="study-plates-37"></a>Gray | [Axillary vein](../../crates/oculum/src/body/archive/catalog.rs#L313) | UPPER LIMB / FIG. 576 | — |
| <a id="study-plates-38"></a>Gray | [Forearm flexors](../../crates/oculum/src/body/archive/catalog.rs#L321) | UPPER LIMB / FIG. 414 | — |
| <a id="study-plates-39"></a>Gray | [Forearm in section](../../crates/oculum/src/body/archive/catalog.rs#L329) | UPPER LIMB / FIG. 417 | — |
| <a id="study-plates-40"></a>Gray | [Palm of the hand](../../crates/oculum/src/body/archive/catalog.rs#L337) | UPPER LIMB / FIG. 425 | — |
| <a id="study-plates-41"></a>Gray | [Open hip joint](../../crates/oculum/src/body/archive/catalog.rs#L345) | LOWER LIMB / FIG. 342 | — |
| <a id="study-plates-42"></a>Gray | [Thigh in section](../../crates/oculum/src/body/archive/catalog.rs#L353) | LOWER LIMB / FIG. 432 | — |
| <a id="study-plates-43"></a>Gray | [Tibia and fibula](../../crates/oculum/src/body/archive/catalog.rs#L361) | LOWER LIMB / FIG. 259 | — |
| <a id="study-plates-44"></a>Gray | [Front of the leg](../../crates/oculum/src/body/archive/catalog.rs#L369) | LOWER LIMB / FIG. 437 | — |
| <a id="study-plates-45"></a>Gray | [Deep calf muscles](../../crates/oculum/src/body/archive/catalog.rs#L377) | LOWER LIMB / FIG. 439 | — |
| <a id="study-plates-46"></a>Gray | [Ankle tendons](../../crates/oculum/src/body/archive/catalog.rs#L385) | LOWER LIMB / FIG. 441 | — |
| <a id="study-plates-47"></a>Gray | [Medial arch of the foot](../../crates/oculum/src/body/archive/catalog.rs#L393) | LOWER LIMB / FIG. 290 | — |

## Archived OCULUM phone captures

Observations about these files, independent of the QA column. The phone `.txt`
sidecars can differ from the JPEGs: Easy Anat `320-last.jpg` shows a skeleton
while its text mentions guide step 2; `375-last.jpg` shows step 1.

| File under `.tmp/reference/` | Captured state |
|---|---|
| `iphone-se/oculum/320-eye.jpg` | Preparing eye; no model yet |
| `iphone-se/oculum/320-home.jpg` | Controls; empty canvas |
| `iphone-se/oculum/320-last.jpg` | Startup failure |
| `iphone-se/oculum/320-slice.jpg` | Axial controls and skeleton |
| `iphone-se/oculum/320-systems.jpg` | Systems drawer over skeleton |
| `iphone-se/oculum/375-eye.jpg` | Preparing eye; no model yet |
| `iphone-se/oculum/375-home.jpg` | Controls; empty canvas |
| `iphone-se/oculum/375-last.jpg` | Startup failure |
| `iphone-se/oculum/375-slice.jpg` | Axial controls and skeleton |
| `iphone-se/oculum/375-systems.jpg` | Systems drawer over skeleton |

## Regeneration

Run `python3 scripts/screens.py --json` for IDs, paths and filenames. Generate with
`python3 scripts/screens.py > docs/easyanat/screens.md` or add `--qa results.json`
before the redirect for reviewed runs. QA uses an array of objects with `id`,
`status` (`pass`, `fail`, `blocked`), `screenshot` (required for pass; repo-relative
or absolute) and optional `note` for viewport, revision or findings. Repeat `--qa`
for additional batches. Use the same input files to reproduce the QA columns.
Optional local captures: `--imaging .tmp/imaging/manifest.json` and
`--illustrations .tmp/illustrations/results.json`.

The script parses the atlas, muscle, motion, layer and selected study tables;
prose routes, filename associations and local aliases are curated in
[`scripts/screens.py`](../../scripts/screens.py). Source links point into `crates/oculum/src/`.
See [preset limits](organ-system-coverage.md), [mesh audit](coverage.md) and
[desktop comparison](comparison.md) for limitations and historical observations.

## 3D · Skeleton

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Skeleton → Overview | `skeleton.jpg`<br>`iphone-se/easyanat/320-home.jpg`<br>`iphone-se/easyanat/320-last.jpg`<br>`iphone-se/easyanat/375-home.jpg` | [code](../../crates/oculum/src/body.rs#L997) · Skeleton → Overview | — |
| Skeleton → Bones by region → Skull | — | [code](../../crates/oculum/src/body/tree.rs#L15) · Skull | — |
| Skeleton → Bones by region → Teeth | — | [code](../../crates/oculum/src/body/tree.rs#L16) · Teeth | — |
| Skeleton → Bones by region → Spine | `tree-Spine.jpg` | [code](../../crates/oculum/src/body/tree.rs#L17) · Spine | — |
| Skeleton → Bones by region → Bony thorax | — | [code](../../crates/oculum/src/body/tree.rs#L18) · Bony thorax | — |
| Skeleton → Bones by region → Upper limb → Overview | — | [code](../../crates/oculum/src/body/tree.rs#L24) · Upper limb overview | — |
| Skeleton → Bones by region → Upper limb → Shoulder girdle and arm | — | [code](../../crates/oculum/src/body/tree.rs#L25) · Shoulder girdle and arm | — |
| Skeleton → Bones by region → Upper limb → Elbow and forearm | — | [code](../../crates/oculum/src/body/tree.rs#L26) · Elbow and forearm | — |
| Skeleton → Bones by region → Upper limb → Hand | — | [code](../../crates/oculum/src/body/tree.rs#L27) · Hand | — |
| Skeleton → Bones by region → Pelvis | — | [code](../../crates/oculum/src/body/tree.rs#L20) · Pelvis | — |
| Skeleton → Bones by region → Lower limb → Overview | — | [code](../../crates/oculum/src/body/tree.rs#L30) · Lower limb overview | — |
| Skeleton → Bones by region → Lower limb → Hip and thigh | — | [code](../../crates/oculum/src/body/tree.rs#L31) · Hip and thigh | — |
| Skeleton → Bones by region → Lower limb → Knee and leg | — | [code](../../crates/oculum/src/body/tree.rs#L32) · Knee and leg | — |
| Skeleton → Bones by region → Lower limb → Foot | — | [code](../../crates/oculum/src/body/tree.rs#L33) · Foot | — |
| Skeleton → Joints → Overview | — | [code](../../crates/oculum/src/body/tree.rs#L36) · Joints overview | — |
| Skeleton → Joints → Upper limb → Overview | — | [code](../../crates/oculum/src/body/tree.rs#L46) · Upper limb joints | — |
| Skeleton → Joints → Upper limb → Shoulder | — | [code](../../crates/oculum/src/body/tree.rs#L46) · Shoulder | — |
| Skeleton → Joints → Upper limb → Elbow | — | [code](../../crates/oculum/src/body/tree.rs#L46) · Elbow | — |
| Skeleton → Joints → Upper limb → Wrist and hand | — | [code](../../crates/oculum/src/body/tree.rs#L46) · Wrist and hand | — |
| Skeleton → Joints → Lower limb → Overview | — | [code](../../crates/oculum/src/body/tree.rs#L47) · Lower limb joints | — |
| Skeleton → Joints → Lower limb → Hip | — | [code](../../crates/oculum/src/body/tree.rs#L47) · Hip | — |
| Skeleton → Joints → Lower limb → Knee | — | [code](../../crates/oculum/src/body/tree.rs#L47) · Knee | — |
| Skeleton → Joints → Lower limb → Ankle and foot | — | [code](../../crates/oculum/src/body/tree.rs#L47) · Ankle and foot | — |
| Skeleton → Joints → Spine and trunk → Overview | — | [code](../../crates/oculum/src/body/tree.rs#L49) · Spine and trunk joints | — |
| Skeleton → Joints → Spine and trunk → Spine | — | [code](../../crates/oculum/src/body/tree.rs#L50) · Spinal joints | — |
| Skeleton → Joints → Spine and trunk → Ribs | — | [code](../../crates/oculum/src/body/tree.rs#L51) · Ribs | — |
| Skeleton → Joints → Spine and trunk → Pelvis | — | [code](../../crates/oculum/src/body/tree.rs#L52) · Pelvic joints | — |
| Skeleton → Joints → Head and neck → Overview | — | [code](../../crates/oculum/src/body/tree.rs#L54) · Head and neck joints | — |
| Skeleton → Joints → Head and neck → TMJ | — | [code](../../crates/oculum/src/body/tree.rs#L54) · TMJ | — |
| Skeleton → Tooth structure → Section view | — | [partial](../../crates/oculum/src/body/tree.rs#L59) · Section view | — |
| Skeleton → Tooth structure → Whole tooth | — | [partial](../../crates/oculum/src/body/tree.rs#L60) · Whole tooth | — |
| Skeleton → Tooth structure → Enamel, dentine, cementum | — | [partial](../../crates/oculum/src/body/micro/detail.rs#L4) · Illustrated sections → Tooth structure → Enamel, dentine, cementum | — |
| Skeleton → Tooth structure → Pulp and canals | — | [partial](../../crates/oculum/src/body/micro/detail.rs#L5) · Illustrated sections → Tooth structure → Pulp and canals | — |
| Skeleton → Tooth structure → Vessels and nerves | — | [partial](../../crates/oculum/src/body/tree.rs#L63) · Vessels and nerves | — |
| Skeleton → Tooth structure → Periodontium | — | [partial](../../crates/oculum/src/body/tree.rs#L64) · Periodontium | — |

## 3D · Muscles

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Muscles → Overview | `Muscles.jpg`<br>`muscles/01-overview.jpg`<br>`iphone-se/easyanat/320-muscles.jpg`<br>`iphone-se/easyanat/375-muscles.jpg` | [code](../../crates/oculum/src/body.rs#L48) · Muscles → Overview | — |
| Muscles → Attachments | `muscles/10-attachments.jpg` | [code](../../crates/oculum/src/body/muscles.rs#L121) · Attachments | — |
| Muscles → Movements → Locomotion | `muscles/02-locomotion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L6) · Locomotion | — |
| Muscles → Movements → Strength training | `muscles/03-strength-training.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L7) · Strength training | — |
| Muscles → Movements → Shoulder | `muscles/04-shoulder.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L8) · Shoulder | — |
| Muscles → Movements → Elbow | `muscles/05-elbow.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L9) · Elbow | — |
| Muscles → Movements → Wrist | `muscles/06-wrist.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L10) · Wrist | — |
| Muscles → Movements → Hip | `muscles/07-hip.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L11) · Hip | — |
| Muscles → Movements → Knee | `muscles/08-knee.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L12) · Knee | — |
| Muscles → Movements → Ankle | `muscles/09-ankle.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L13) · Ankle | — |
| Muscles → Head and neck → Overview | `muscles/11-head-and-neck.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Overview | — |
| Muscles → Head and neck → Facial expression | `muscles/12-facial-expression.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Facial expression | — |
| Muscles → Head and neck → Mastication | `muscles/13-mastication.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Mastication | — |
| Muscles → Head and neck → Suprahyoid muscles | `muscles/14-suprahyoid.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Suprahyoid muscles | — |
| Muscles → Head and neck → Infrahyoid muscles | `muscles/15-infrahyoid.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Infrahyoid muscles | — |
| Muscles → Head and neck → Eye | `muscles/16-eye.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Eye | — |
| Muscles → Head and neck → Neck | `muscles/17-neck.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Neck | — |
| Muscles → Head and neck → Larynx | `muscles/18-larynx.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Larynx | — |
| Muscles → Head and neck → Tongue and pharynx | `muscles/19-tongue-and-pharynx.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Tongue and pharynx | — |
| Muscles → Thorax and back → Overview | `muscles/20-thorax-and-back.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L36) · Overview | — |
| Muscles → Thorax and back → Superficial back | `muscles/21-superficial-back.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L36) · Superficial back | — |
| Muscles → Thorax and back → Erector spinae | `muscles/22-erector-spinae.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L36) · Erector spinae | — |
| Muscles → Thorax and back → Thoracic wall | `muscles/23-thoracic-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L36) · Thoracic wall | — |
| Muscles → Thorax and back → Suboccipital muscles | `muscles/24-suboccipital.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L36) · Suboccipital muscles | — |
| Muscles → Abdomen and pelvis → Overview | `muscles/25-abdomen-and-pelvis.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L58) · Overview | — |
| Muscles → Abdomen and pelvis → Anterolateral wall | `muscles/26-anterolateral-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L58) · Anterolateral wall | — |
| Muscles → Abdomen and pelvis → Posterior wall | `muscles/27-posterior-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L58) · Posterior wall | — |
| Muscles → Abdomen and pelvis → Diaphragm | `muscles/28-diaphragm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L58) · Diaphragm | — |
| Muscles → Abdomen and pelvis → Pelvic floor | `muscles/29-pelvic-floor.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L58) · Pelvic floor | — |
| Muscles → Upper limb → Overview | `muscles/30-upper-limb.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Overview | — |
| Muscles → Upper limb → Rotator cuff | `muscles/31-rotator-cuff.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Rotator cuff | — |
| Muscles → Upper limb → Shoulder and girdle | `muscles/32-shoulder-and-girdle.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Shoulder and girdle | — |
| Muscles → Upper limb → Arm → Anterior arm | `muscles/33-anterior-arm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Anterior arm | — |
| Muscles → Upper limb → Arm → Posterior arm | `muscles/34-posterior-arm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Posterior arm | — |
| Muscles → Upper limb → Forearm → Anterior forearm | `muscles/35-anterior-forearm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Anterior forearm | — |
| Muscles → Upper limb → Forearm → Posterior forearm | `muscles/36-posterior-forearm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Posterior forearm | — |
| Muscles → Upper limb → Palmar interossei and extensor hoods | `muscles/37-palmar-interossei.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Palmar interossei and extensor hoods | — |
| Muscles → Upper limb → Hand | `muscles/38-hand.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Hand | — |
| Muscles → Lower limb → Overview | `muscles/39-lower-limb.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Overview | — |
| Muscles → Lower limb → Gluteals | `muscles/40-gluteals.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Gluteals | — |
| Muscles → Lower limb → Thigh → Anterior thigh | `muscles/41-anterior-thigh.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Anterior thigh | — |
| Muscles → Lower limb → Thigh → Adductors | `muscles/42-adductors.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Adductors | — |
| Muscles → Lower limb → Thigh → Hamstrings | `muscles/43-hamstrings.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Hamstrings | — |
| Muscles → Lower limb → Leg → Anterior leg | `muscles/44-anterior-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Anterior leg | — |
| Muscles → Lower limb → Leg → Lateral leg | `muscles/45-lateral-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Lateral leg | — |
| Muscles → Lower limb → Leg → Posterior leg | `muscles/46-posterior-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Posterior leg | — |
| Muscles → Lower limb → Plantar aponeurosis | `muscles/47-plantar-aponeurosis.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Plantar aponeurosis | — |
| Muscles → Lower limb → Foot | `muscles/48-foot.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Foot | — |

## 3D · Heart and vessels

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Heart and vessels → Overview | `Heart-and-vessels.jpg` | [code](../../crates/oculum/src/body.rs#L1007) · Heart and vessels → Overview | — |
| Heart and vessels → Mediastinum | — | [code](../../crates/oculum/src/body/systems.rs#L53) · Mediastinum | — |
| Heart and vessels → Heart → Structure of the heart | — | [code](../../crates/oculum/src/body/systems.rs#L55) · Heart → Structure of the heart | — |
| Heart and vessels → Heart → Heart valves | — | [code](../../crates/oculum/src/body/systems.rs#L56) · Heart → Heart valves | — |
| Heart and vessels → Heart → Cardiac conduction | — | [partial](../../crates/oculum/src/body/micro/detail.rs#L6) · Illustrated sections → Heart → Cardiac conduction | — |
| Heart and vessels → Heart → Coronary arteries | — | [code](../../crates/oculum/src/body/systems.rs#L57) · Heart → Coronary arteries | — |
| Heart and vessels → Heart → Veins of the heart | — | [code](../../crates/oculum/src/body/systems.rs#L58) · Heart → Veins of the heart | — |
| Heart and vessels → Heart → Great vessels | — | [code](../../crates/oculum/src/body/systems.rs#L59) · Heart → Great vessels | — |
| Heart and vessels → Arteries → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L62) · Arteries → Arteries overview | — |
| Heart and vessels → Arteries → Aortic arch | — | [code](../../crates/oculum/src/body/systems.rs#L63) · Arteries → Aortic arch | — |
| Heart and vessels → Arteries → Head and neck → Carotids | — | [code](../../crates/oculum/src/body/systems.rs#L65) · Arteries → Head and neck → Carotids | — |
| Heart and vessels → Arteries → Head and neck → External carotid | — | [code](../../crates/oculum/src/body/systems.rs#L66) · Arteries → Head and neck → External carotid | — |
| Heart and vessels → Arteries → Head and neck → Ophthalmic artery | — | [code](../../crates/oculum/src/body/systems.rs#L67) · Arteries → Head and neck → Ophthalmic artery | — |
| Heart and vessels → Arteries → Head and neck → Subclavian and vertebral | — | [code](../../crates/oculum/src/body/systems.rs#L68) · Arteries → Head and neck → Subclavian and vertebral | — |
| Heart and vessels → Arteries → Head and neck → Cerebral arterial circle | — | [code](../../crates/oculum/src/body/systems.rs#L69) · Arteries → Head and neck → Cerebral arterial circle | — |
| Heart and vessels → Arteries → Head and neck → Cerebral arteries | — | [code](../../crates/oculum/src/body/systems.rs#L70) · Arteries → Head and neck → Cerebral arteries | — |
| Heart and vessels → Arteries → Aorta | — | [code](../../crates/oculum/src/body/systems.rs#L72) · Arteries → Aorta | — |
| Heart and vessels → Arteries → Abdomen and pelvis → Coeliac trunk | — | [code](../../crates/oculum/src/body/systems.rs#L74) · Arteries → Abdomen and pelvis → Coeliac trunk | — |
| Heart and vessels → Arteries → Abdomen and pelvis → Mesenteric arteries | — | [code](../../crates/oculum/src/body/systems.rs#L75) · Arteries → Abdomen and pelvis → Mesenteric arteries | — |
| Heart and vessels → Arteries → Abdomen and pelvis → Iliacs and pelvis | — | [code](../../crates/oculum/src/body/systems.rs#L76) · Arteries → Abdomen and pelvis → Iliacs and pelvis | — |
| Heart and vessels → Arteries → Upper limb → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L79) · Arteries → Upper limb → Upper limb arteries | — |
| Heart and vessels → Arteries → Upper limb → Palmar arches | — | [code](../../crates/oculum/src/body/systems.rs#L80) · Arteries → Upper limb → Palmar arches | — |
| Heart and vessels → Arteries → Lower limb → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L83) · Arteries → Lower limb → Lower limb arteries | — |
| Heart and vessels → Arteries → Lower limb → Arteries of the foot | — | [code](../../crates/oculum/src/body/systems.rs#L84) · Arteries → Lower limb → Arteries of the foot | — |
| Heart and vessels → Veins → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L88) · Veins → Veins overview | — |
| Heart and vessels → Veins → Dural sinuses | — | [code](../../crates/oculum/src/body/systems.rs#L89) · Veins → Dural sinuses | — |
| Heart and vessels → Veins → Veins of the neck | — | [code](../../crates/oculum/src/body/systems.rs#L90) · Veins → Veins of the neck | — |
| Heart and vessels → Veins → Venae cavae and azygos | — | [code](../../crates/oculum/src/body/systems.rs#L91) · Veins → Venae cavae and azygos | — |
| Heart and vessels → Veins → Portal system | — | [code](../../crates/oculum/src/body/systems.rs#L92) · Veins → Portal system | — |
| Heart and vessels → Veins → Superficial upper limb | — | [code](../../crates/oculum/src/body/systems.rs#L93) · Veins → Superficial upper limb | — |
| Heart and vessels → Veins → Deep upper limb | — | [code](../../crates/oculum/src/body/systems.rs#L94) · Veins → Deep upper limb | — |
| Heart and vessels → Veins → Saphenous veins | — | [code](../../crates/oculum/src/body/systems.rs#L95) · Veins → Saphenous veins | — |
| Heart and vessels → Veins → Deep lower limb | — | [code](../../crates/oculum/src/body/systems.rs#L96) · Veins → Deep lower limb | — |
| Heart and vessels → Lymphatic → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L99) · Lymphatic → Lymphatic overview | — |
| Heart and vessels → Lymphatic → Lymphoid organs | — | [code](../../crates/oculum/src/body/systems.rs#L100) · Lymphatic → Lymphoid organs | — |
| Heart and vessels → Lymphatic → Head and neck lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs#L101) · Lymphatic → Head and neck lymph nodes | — |
| Heart and vessels → Lymphatic → Axillary lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs#L102) · Lymphatic → Axillary lymph nodes | — |
| Heart and vessels → Lymphatic → Thoracic lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs#L103) · Lymphatic → Thoracic lymph nodes | — |
| Heart and vessels → Lymphatic → Abdominopelvic lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs#L104) · Lymphatic → Abdominopelvic lymph nodes | — |
| Heart and vessels → Lymphatic → Inguinal lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs#L105) · Lymphatic → Inguinal lymph nodes | — |

## 3D · CNS

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| CNS → Overview | `CNS.jpg` | [code](../../crates/oculum/src/body.rs#L1012) · CNS → Overview | — |
| CNS → Cranial nerve nuclei | — | [code](../../crates/oculum/src/body/systems.rs#L138) · Cranial nerve nuclei | — |
| CNS → Spinal cord | — | [code](../../crates/oculum/src/body/systems.rs#L139) · Spinal cord | — |
| CNS → Brain → Lobes | — | [code](../../crates/oculum/src/body/systems.rs#L141) · Brain → Lobes | — |
| CNS → Brain → Gyri and sulci | — | [code](../../crates/oculum/src/body/systems.rs#L142) · Brain → Gyri and sulci | — |
| CNS → Brain → Grey nuclei | — | [code](../../crates/oculum/src/body/systems.rs#L143) · Brain → Grey nuclei | — |
| CNS → Brain → Ventricles | — | [code](../../crates/oculum/src/body/systems.rs#L144) · Brain → Ventricles | — |
| CNS → Brain → Cerebellum | — | [code](../../crates/oculum/src/body/systems.rs#L145) · Brain → Cerebellum | — |
| CNS → Brain → Blood supply | — | [code](../../crates/oculum/src/body/systems.rs#L146) · Brain → Brain blood supply | — |
| CNS → Brainstem and cranial nerves → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L148) · Brainstem and cranial nerves → Brainstem overview | — |
| CNS → Brainstem and cranial nerves → I | — | [code](../../crates/oculum/src/body/systems.rs#L122) · Brainstem and cranial nerves → I · Olfactory | — |
| CNS → Brainstem and cranial nerves → II | — | [code](../../crates/oculum/src/body/systems.rs#L123) · Brainstem and cranial nerves → II · Optic | — |
| CNS → Brainstem and cranial nerves → III | — | [code](../../crates/oculum/src/body/systems.rs#L124) · Brainstem and cranial nerves → III · Oculomotor | — |
| CNS → Brainstem and cranial nerves → IV | — | [code](../../crates/oculum/src/body/systems.rs#L125) · Brainstem and cranial nerves → IV · Trochlear | — |
| CNS → Brainstem and cranial nerves → V | — | [code](../../crates/oculum/src/body/systems.rs#L126) · Brainstem and cranial nerves → V · Trigeminal | — |
| CNS → Brainstem and cranial nerves → VI | — | [code](../../crates/oculum/src/body/systems.rs#L127) · Brainstem and cranial nerves → VI · Abducens | — |
| CNS → Brainstem and cranial nerves → VII | — | [code](../../crates/oculum/src/body/systems.rs#L128) · Brainstem and cranial nerves → VII · Facial | — |
| CNS → Brainstem and cranial nerves → VIII | — | [code](../../crates/oculum/src/body/systems.rs#L129) · Brainstem and cranial nerves → VIII · Vestibulocochlear | — |
| CNS → Brainstem and cranial nerves → IX | — | [code](../../crates/oculum/src/body/systems.rs#L130) · Brainstem and cranial nerves → IX · Glossopharyngeal | — |
| CNS → Brainstem and cranial nerves → X | — | [code](../../crates/oculum/src/body/systems.rs#L131) · Brainstem and cranial nerves → X · Vagus | — |
| CNS → Brainstem and cranial nerves → XI | — | [code](../../crates/oculum/src/body/systems.rs#L132) · Brainstem and cranial nerves → XI · Accessory | — |
| CNS → Brainstem and cranial nerves → XII | — | [code](../../crates/oculum/src/body/systems.rs#L133) · Brainstem and cranial nerves → XII · Hypoglossal | — |
| CNS → Cavernous sinus → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L150) · Cavernous sinus → Cavernous sinus overview | — |
| CNS → Cavernous sinus → Lateral wall | — | [code](../../crates/oculum/src/body/systems.rs#L151) · Cavernous sinus → Lateral wall | — |
| CNS → Cavernous sinus → Inside the sinus | — | [code](../../crates/oculum/src/body/systems.rs#L152) · Cavernous sinus → Inside the sinus | — |
| CNS → Cavernous sinus → Carotid siphon | — | [code](../../crates/oculum/src/body/systems.rs#L153) · Cavernous sinus → Carotid siphon | — |
| CNS → Cavernous sinus → Coronal section | — | [code](../../crates/oculum/src/body/systems.rs#L154) · Cavernous sinus → Coronal section | — |
| CNS → Cavernous sinus → Roof and oculomotor triangle | — | [partial](../../crates/oculum/src/body/systems.rs#L155) · Cavernous sinus → Roof · oculomotor nerve | — |
| CNS → Cavernous sinus → Superior orbital fissure | — | [code](../../crates/oculum/src/body/systems.rs#L156) · Cavernous sinus → Superior orbital fissure | — |
| CNS → Cavernous sinus → Tributaries and drainage | — | [code](../../crates/oculum/src/body/systems.rs#L157) · Cavernous sinus → Tributaries and drainage | — |
| CNS → Cavernous sinus → Inside the skull | — | [code](../../crates/oculum/src/body/systems.rs#L158) · Cavernous sinus → Inside the skull | — |
| CNS → Orbit and eye movements → Gaze | — | [partial](../../crates/oculum/src/body/systems.rs#L161) · Orbit and eye movements → Gaze · orbit | — |
| CNS → Orbit and eye movements → Muscles | — | [code](../../crates/oculum/src/body/systems.rs#L162) · Orbit and eye movements → Eye muscles | — |
| CNS → Orbit and eye movements → Eye in section | `eye-section.jpg` | [code](../../crates/oculum/src/body/systems.rs#L163) · Orbit and eye movements → Eye in section | — |
| CNS → Orbit and eye movements → Anterior segment | — | [code](../../crates/oculum/src/body/systems.rs#L164) · Orbit and eye movements → Anterior segment | — |
| CNS → Orbit and eye movements → Fundus | — | [code](../../crates/oculum/src/body/systems.rs#L165) · Orbit and eye movements → Fundus | — |
| CNS → Orbit and eye movements → Innervation | — | [code](../../crates/oculum/src/body/systems.rs#L166) · Orbit and eye movements → Innervation | — |
| CNS → Orbit and eye movements → Vessels | — | [code](../../crates/oculum/src/body/systems.rs#L167) · Orbit and eye movements → Orbital vessels | — |
| CNS → Orbit and eye movements → Orbital walls | — | [code](../../crates/oculum/src/body/systems.rs#L168) · Orbit and eye movements → Orbital walls | — |
| CNS → Orbit and eye movements → Lacrimal apparatus | — | [code](../../crates/oculum/src/body/systems.rs#L169) · Orbit and eye movements → Lacrimal apparatus | — |
| CNS → Ear and hearing → From ear canal to cochlea | — | [partial](../../crates/oculum/src/body/systems.rs#L172) · Ear and hearing → Hearing overview | — |
| CNS → Ear and hearing → Ear canal and eardrum | — | [partial](../../crates/oculum/src/body/systems.rs#L174) · Ear and hearing → Right eardrum | — |
| CNS → Ear and hearing → Ossicles | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L4) · Illustrated sections → Ear and hearing → Ossicles | — |
| CNS → Ear and hearing → Stapes and oval window | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L5) · Illustrated sections → Ear and hearing → Stapes and oval window | — |
| CNS → Ear and hearing → VII and VIII | — | [code](../../crates/oculum/src/body/systems.rs#L176) · Ear and hearing → VII and VIII | — |
| CNS → Ear and hearing → Labyrinth | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L6) · Illustrated sections → Ear and hearing → Labyrinth | — |
| CNS → Ear and hearing → Vestibule and canals | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L7) · Illustrated sections → Ear and hearing → Vestibule and canals | — |
| CNS → Ear and hearing → Utricle and saccule | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L8) · Illustrated sections → Ear and hearing → Utricle and saccule | — |
| CNS → Ear and hearing → Cochlea → Cochlear scalae | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L9) · Illustrated sections → Ear and hearing → Cochlear scalae | — |
| CNS → Ear and hearing → Cochlea → Cochlear section | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L10) · Illustrated sections → Ear and hearing → Cochlear section | — |
| CNS → Ear and hearing → Cochlea → Cochlear duct | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L11) · Illustrated sections → Ear and hearing → Cochlear duct | — |
| CNS → Ear and hearing → Cochlea → Organ of Corti | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L12) · Illustrated sections → Ear and hearing → Organ of Corti | — |
| CNS → Ear and hearing → Cochlea → Hair cells | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L13) · Illustrated sections → Ear and hearing → Hair cells | — |
| CNS → Ear and hearing → Cochlea → Cochlear innervation | — | [code](../../crates/oculum/src/body/systems.rs#L177) · Ear and hearing → Cochlear innervation | — |
| CNS → Ear and hearing → Cochlea → Stereocilia | — | [partial](../../crates/oculum/src/body/micro/ear.rs#L14) · Illustrated sections → Ear and hearing → Stereocilia | — |

## 3D · PNS

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| PNS → Overview | `PNS.jpg` | [code](../../crates/oculum/src/body.rs#L1017) · PNS → Overview | — |
| PNS → Trunk | — | [code](../../crates/oculum/src/body/systems.rs#L192) · Trunk | — |
| PNS → Dermatomes | — | [code](../../crates/oculum/src/body/systems.rs#L193) · Dermatomes | — |
| PNS → Sensory territories | — | [code](../../crates/oculum/src/body/systems.rs#L194) · Sensory territories | — |
| PNS → Cranial nerves → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L196) · Cranial nerves → Cranial nerves overview | — |
| PNS → Cranial nerves → I | — | [code](../../crates/oculum/src/body/systems.rs#L122) · Cranial nerves → I · Olfactory | — |
| PNS → Cranial nerves → II | — | [code](../../crates/oculum/src/body/systems.rs#L123) · Cranial nerves → II · Optic | — |
| PNS → Cranial nerves → III | — | [code](../../crates/oculum/src/body/systems.rs#L124) · Cranial nerves → III · Oculomotor | — |
| PNS → Cranial nerves → IV | — | [code](../../crates/oculum/src/body/systems.rs#L125) · Cranial nerves → IV · Trochlear | — |
| PNS → Cranial nerves → V | — | [code](../../crates/oculum/src/body/systems.rs#L126) · Cranial nerves → V · Trigeminal | — |
| PNS → Cranial nerves → VI | — | [code](../../crates/oculum/src/body/systems.rs#L127) · Cranial nerves → VI · Abducens | — |
| PNS → Cranial nerves → VII | — | [code](../../crates/oculum/src/body/systems.rs#L128) · Cranial nerves → VII · Facial | — |
| PNS → Cranial nerves → VIII | — | [code](../../crates/oculum/src/body/systems.rs#L129) · Cranial nerves → VIII · Vestibulocochlear | — |
| PNS → Cranial nerves → IX | — | [code](../../crates/oculum/src/body/systems.rs#L130) · Cranial nerves → IX · Glossopharyngeal | — |
| PNS → Cranial nerves → X | — | [code](../../crates/oculum/src/body/systems.rs#L131) · Cranial nerves → X · Vagus | — |
| PNS → Cranial nerves → XI | — | [code](../../crates/oculum/src/body/systems.rs#L132) · Cranial nerves → XI · Accessory | — |
| PNS → Cranial nerves → XII | — | [code](../../crates/oculum/src/body/systems.rs#L133) · Cranial nerves → XII · Hypoglossal | — |
| PNS → Interactive brachial plexus → In situ | — | [code](../../crates/oculum/src/body/systems.rs#L198) · Interactive brachial plexus → In situ | — |
| PNS → Interactive brachial plexus → Terminal branches | — | [code](../../crates/oculum/src/body/systems.rs#L199) · Interactive brachial plexus → Terminal branches | — |
| PNS → Interactive brachial plexus → Collateral branches | — | [code](../../crates/oculum/src/body/systems.rs#L200) · Interactive brachial plexus → Collateral branches | — |
| PNS → Skull base · foramina → Internal skull base | — | [code](../../crates/oculum/src/body/systems.rs#L203) · Skull base · foramina → Internal skull base | — |
| PNS → Skull base · foramina → External skull base | — | [code](../../crates/oculum/src/body/systems.rs#L204) · Skull base · foramina → External skull base | — |
| PNS → Skull base · foramina → Openings → Cribriform plate | — | [partial](../../crates/oculum/src/body/systems.rs#L206) · Skull base · foramina → Openings → Cribriform plate | — |
| PNS → Skull base · foramina → Openings → Optic canal | — | [partial](../../crates/oculum/src/body/systems.rs#L207) · Skull base · foramina → Openings → Optic canal | — |
| PNS → Skull base · foramina → Openings → Superior orbital fissure | — | [partial](../../crates/oculum/src/body/systems.rs#L156) · Skull base · foramina → Openings → Superior orbital fissure | — |
| PNS → Skull base · foramina → Openings → Foramen rotundum | — | [partial](../../crates/oculum/src/body/systems.rs#L209) · Skull base · foramina → Openings → Foramen rotundum | — |
| PNS → Skull base · foramina → Openings → Foramen ovale | — | [partial](../../crates/oculum/src/body/systems.rs#L210) · Skull base · foramina → Openings → Foramen ovale | — |
| PNS → Skull base · foramina → Openings → Foramen spinosum | — | [partial](../../crates/oculum/src/body/systems.rs#L211) · Skull base · foramina → Openings → Foramen spinosum | — |
| PNS → Skull base · foramina → Openings → Carotid canal | — | [partial](../../crates/oculum/src/body/systems.rs#L212) · Skull base · foramina → Openings → Carotid canal | — |
| PNS → Skull base · foramina → Openings → Foramen lacerum | — | [partial](../../crates/oculum/src/body/systems.rs#L213) · Skull base · foramina → Openings → Foramen lacerum | — |
| PNS → Skull base · foramina → Openings → Internal acoustic meatus | — | [partial](../../crates/oculum/src/body/systems.rs#L214) · Skull base · foramina → Openings → Internal acoustic meatus | — |
| PNS → Skull base · foramina → Openings → Stylomastoid foramen | — | [partial](../../crates/oculum/src/body/systems.rs#L215) · Skull base · foramina → Openings → Stylomastoid foramen | — |
| PNS → Skull base · foramina → Openings → Jugular foramen | — | [partial](../../crates/oculum/src/body/systems.rs#L216) · Skull base · foramina → Openings → Jugular foramen | — |
| PNS → Skull base · foramina → Openings → Hypoglossal canal | — | [partial](../../crates/oculum/src/body/systems.rs#L217) · Skull base · foramina → Openings → Hypoglossal canal | — |
| PNS → Skull base · foramina → Openings → Foramen magnum | — | [partial](../../crates/oculum/src/body/systems.rs#L218) · Skull base · foramina → Openings → Foramen magnum | — |
| PNS → Upper limb → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L223) · Upper limb → Upper limb nerves | — |
| PNS → Upper limb → Brachial plexus | — | [code](../../crates/oculum/src/body/systems.rs#L224) · Upper limb → Brachial plexus | — |
| PNS → Upper limb → Shoulder | — | [code](../../crates/oculum/src/body/systems.rs#L225) · Upper limb → Shoulder | — |
| PNS → Upper limb → Axillary | — | [code](../../crates/oculum/src/body/systems.rs#L226) · Upper limb → Axillary | — |
| PNS → Upper limb → Musculocutaneous | — | [code](../../crates/oculum/src/body/systems.rs#L227) · Upper limb → Musculocutaneous | — |
| PNS → Upper limb → Median | — | [code](../../crates/oculum/src/body/systems.rs#L228) · Upper limb → Median | — |
| PNS → Upper limb → Ulnar | — | [code](../../crates/oculum/src/body/systems.rs#L229) · Upper limb → Ulnar | — |
| PNS → Upper limb → Radial | — | [code](../../crates/oculum/src/body/systems.rs#L230) · Upper limb → Radial | — |
| PNS → Upper limb → Anatomical relations → Axilla | — | [code](../../crates/oculum/src/body/systems.rs#L232) · Upper limb → Anatomical relations → Axilla | — |
| PNS → Upper limb → Anatomical relations → Cubital fossa | — | [code](../../crates/oculum/src/body/systems.rs#L233) · Upper limb → Anatomical relations → Cubital fossa | — |
| PNS → Upper limb → Anatomical relations → Carpal tunnel | — | [code](../../crates/oculum/src/body/systems.rs#L234) · Upper limb → Anatomical relations → Carpal tunnel | — |
| PNS → Lower limb → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L238) · Lower limb → Lower limb nerves | — |
| PNS → Lower limb → Lumbar plexus | — | [code](../../crates/oculum/src/body/systems.rs#L239) · Lower limb → Lumbar plexus | — |
| PNS → Lower limb → Femoral | — | [code](../../crates/oculum/src/body/systems.rs#L240) · Lower limb → Femoral | — |
| PNS → Lower limb → Obturator | — | [code](../../crates/oculum/src/body/systems.rs#L241) · Lower limb → Obturator | — |
| PNS → Lower limb → Gluteal | — | [code](../../crates/oculum/src/body/systems.rs#L242) · Lower limb → Gluteal | — |
| PNS → Lower limb → Sciatic | — | [code](../../crates/oculum/src/body/systems.rs#L243) · Lower limb → Sciatic | — |
| PNS → Lower limb → Tibial | — | [code](../../crates/oculum/src/body/systems.rs#L244) · Lower limb → Tibial | — |
| PNS → Lower limb → Common fibular | — | [code](../../crates/oculum/src/body/systems.rs#L245) · Lower limb → Common fibular | — |
| PNS → Lower limb → Anatomical relations → Femoral triangle | — | [code](../../crates/oculum/src/body/systems.rs#L247) · Lower limb → Anatomical relations → Femoral triangle | — |
| PNS → Lower limb → Anatomical relations → Popliteal fossa | — | [code](../../crates/oculum/src/body/systems.rs#L248) · Lower limb → Anatomical relations → Popliteal fossa | — |
| PNS → Lower limb → Anatomical relations → Tarsal tunnel | — | [code](../../crates/oculum/src/body/systems.rs#L249) · Lower limb → Anatomical relations → Tarsal tunnel | — |
| PNS → Myotomes → C5 | — | [partial](../../crates/oculum/src/body/systems.rs#L253) · Myotomes → C5 | — |
| PNS → Myotomes → C6 | — | [partial](../../crates/oculum/src/body/systems.rs#L254) · Myotomes → C6 | — |
| PNS → Myotomes → C7 | — | [partial](../../crates/oculum/src/body/systems.rs#L255) · Myotomes → C7 | — |
| PNS → Myotomes → C8 | — | [partial](../../crates/oculum/src/body/systems.rs#L256) · Myotomes → C8 | — |
| PNS → Myotomes → T1 | — | [partial](../../crates/oculum/src/body/systems.rs#L257) · Myotomes → T1 | — |
| PNS → Myotomes → L2 | — | [partial](../../crates/oculum/src/body/systems.rs#L258) · Myotomes → L2 | — |
| PNS → Myotomes → L3 | — | [partial](../../crates/oculum/src/body/systems.rs#L259) · Myotomes → L3 | — |
| PNS → Myotomes → L4 | — | [partial](../../crates/oculum/src/body/systems.rs#L260) · Myotomes → L4 | — |
| PNS → Myotomes → L5 | — | [partial](../../crates/oculum/src/body/systems.rs#L261) · Myotomes → L5 | — |
| PNS → Myotomes → S1 | — | [partial](../../crates/oculum/src/body/systems.rs#L262) · Myotomes → S1 | — |
| PNS → Myotomes → S2 | — | [partial](../../crates/oculum/src/body/systems.rs#L263) · Myotomes → S2 | — |

## 3D · Respiratory

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Respiratory → Overview | `Respiratory.jpg` | [code](../../crates/oculum/src/body.rs#L84) · Respiratory → Overview | — |
| Respiratory → Nasal mucosa | — | [code](../../crates/oculum/src/body/systems.rs#L277) · Nasal mucosa | — |
| Respiratory → Nasal cartilages | — | [code](../../crates/oculum/src/body/systems.rs#L278) · Nasal cartilages | — |
| Respiratory → Bronchial tree | — | [code](../../crates/oculum/src/body/systems.rs#L279) · Bronchial tree | — |
| Respiratory → Larynx and trachea → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L281) · Larynx and trachea → Larynx and trachea overview | — |
| Respiratory → Larynx and trachea → Vocal folds | — | [code](../../crates/oculum/src/body/systems.rs#L282) · Larynx and trachea → Vocal folds | — |
| Respiratory → Lungs → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L285) · Lungs → Lungs overview | — |
| Respiratory → Lungs → Pleura | — | [code](../../crates/oculum/src/body/systems.rs#L286) · Lungs → Pleura | — |
| Respiratory → Lungs → Lung segments | — | [code](../../crates/oculum/src/body/systems.rs#L287) · Lungs → Lung segments | — |
| Respiratory → Lobule and alveolus → Lobules | — | [partial](../../crates/oculum/src/body/micro/lung.rs#L4) · Illustrated sections → Lobule and alveolus → Lobules | — |
| Respiratory → Lobule and alveolus → Centre of the lobule | — | [partial](../../crates/oculum/src/body/micro/lung.rs#L5) · Illustrated sections → Lobule and alveolus → Centre of the lobule | — |
| Respiratory → Lobule and alveolus → Acinus | — | [partial](../../crates/oculum/src/body/micro/lung.rs#L6) · Illustrated sections → Lobule and alveolus → Acinus | — |
| Respiratory → Lobule and alveolus → Air and blood | — | [partial](../../crates/oculum/src/body/systems.rs#L290) · Lobule and alveolus → Air and blood · lung | — |
| Respiratory → Lobule and alveolus → Septa and lymphatic vessels | — | [partial](../../crates/oculum/src/body/micro/lung.rs#L7) · Illustrated sections → Lobule and alveolus → Septa and lymphatic vessels | — |
| Respiratory → Lobule and alveolus → Lobular pedicle | — | [partial](../../crates/oculum/src/body/micro/lung.rs#L8) · Illustrated sections → Lobule and alveolus → Lobular pedicle | — |
| Respiratory → Lobule and alveolus → Pulmonary alveoli → Alveolar sac | — | [partial](../../crates/oculum/src/body/micro/lung.rs#L9) · Illustrated sections → Lobule and alveolus → Alveolar sac | — |
| Respiratory → Lobule and alveolus → Pulmonary alveoli → Alveolar–capillary barrier | — | [partial](../../crates/oculum/src/body/micro/lung.rs#L10) · Illustrated sections → Lobule and alveolus → Alveolar–capillary barrier | — |
| Respiratory → Lobule and alveolus → Pulmonary alveoli → The three layers | — | [partial](../../crates/oculum/src/body/micro/lung.rs#L11) · Illustrated sections → Lobule and alveolus → The three layers | — |
| Respiratory → Lobule and alveolus → In the lung | — | [partial](../../crates/oculum/src/body/systems.rs#L291) · Lobule and alveolus → In the lung | — |

## 3D · Digestive

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Digestive → Overview | `Digestive.jpg` | [code](../../crates/oculum/src/body.rs#L90) · Digestive → Overview | — |
| Digestive → Salivary glands | — | [code](../../crates/oculum/src/body/systems.rs#L297) · Salivary glands | — |
| Digestive → Digestive tract → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L299) · Digestive tract → Digestive tract overview | — |
| Digestive → Digestive tract → Mouth and tongue | — | [code](../../crates/oculum/src/body/systems.rs#L300) · Digestive tract → Mouth and tongue | — |
| Digestive → Digestive tract → Pharynx | — | [code](../../crates/oculum/src/body/systems.rs#L301) · Digestive tract → Pharynx | — |
| Digestive → Digestive tract → Oesophagus and stomach | — | [code](../../crates/oculum/src/body/systems.rs#L302) · Digestive tract → Oesophagus and stomach | — |
| Digestive → Digestive tract → Small intestine | — | [code](../../crates/oculum/src/body/systems.rs#L303) · Digestive tract → Small intestine | — |
| Digestive → Digestive tract → Colon and appendix | — | [code](../../crates/oculum/src/body/systems.rs#L304) · Digestive tract → Colon and appendix | — |
| Digestive → Intestinal wall → Layers | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L4) · Illustrated sections → Intestinal wall → Layers | — |
| Digestive → Intestinal wall → Whole loop | — | [partial](../../crates/oculum/src/body/systems.rs#L307) · Intestinal wall → Whole loop · jejunum | — |
| Digestive → Intestinal wall → Cross-section | — | [partial](../../crates/oculum/src/body/systems.rs#L308) · Intestinal wall → Cross-section | — |
| Digestive → Intestinal wall → Mucosa and circular folds | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L5) · Illustrated sections → Intestinal wall → Mucosa and circular folds | — |
| Digestive → Intestinal wall → Muscularis and plexuses | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L6) · Illustrated sections → Intestinal wall → Muscularis and plexuses | — |
| Digestive → Intestinal wall → Mesentery and vessels | — | [partial](../../crates/oculum/src/body/systems.rs#L309) · Intestinal wall → Mesentery and vessels | — |
| Digestive → Intestinal wall → Innervation | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L7) · Illustrated sections → Intestinal wall → Innervation | — |
| Digestive → Liver and pancreas → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L312) · Liver and pancreas → Liver and pancreas overview | — |
| Digestive → Liver and pancreas → Liver segments | — | [code](../../crates/oculum/src/body/systems.rs#L313) · Liver and pancreas → Liver segments | — |
| Digestive → Liver and pancreas → Biliary tract | — | [code](../../crates/oculum/src/body/systems.rs#L314) · Liver and pancreas → Biliary tract | — |
| Digestive → Liver and pancreas → Liver, stomach, pancreas and vessels | — | [partial](../../crates/oculum/src/body/systems.rs#L315) · Liver and pancreas → Liver, stomach and vessels | — |
| Digestive → Hepatic lobule → Lobules | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L8) · Illustrated sections → Hepatic lobule → Lobules | — |
| Digestive → Hepatic lobule → Plates and sinusoids | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L9) · Illustrated sections → Hepatic lobule → Plates and sinusoids | — |
| Digestive → Hepatic lobule → Portal tract | — | [partial](../../crates/oculum/src/body/systems.rs#L318) · Hepatic lobule → Portal tract · vessels and ducts | — |
| Digestive → Hepatic lobule → Blood flow | — | [partial](../../crates/oculum/src/body/systems.rs#L319) · Hepatic lobule → Blood flow · hepatic vessels | — |
| Digestive → Hepatic lobule → Biliary tract | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L10) · Illustrated sections → Hepatic lobule → Biliary tract | — |
| Digestive → Hepatic lobule → Classic lobule | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L11) · Illustrated sections → Hepatic lobule → Classic lobule | — |
| Digestive → Hepatic lobule → Portal lobule | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L12) · Illustrated sections → Hepatic lobule → Portal lobule | — |
| Digestive → Hepatic lobule → Acinus and zones | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L13) · Illustrated sections → Hepatic lobule → Acinus and zones | — |
| Digestive → Hepatic lobule → Hepatocyte and sinusoid | — | [partial](../../crates/oculum/src/body/micro/digestive.rs#L14) · Illustrated sections → Hepatic lobule → Hepatocyte and sinusoid | — |
| Digestive → Hepatic lobule → In the liver | — | [partial](../../crates/oculum/src/body/systems.rs#L320) · Hepatic lobule → In the liver | — |

## 3D · Urogenital

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Urogenital → Overview | `Urogenital.jpg` | [code](../../crates/oculum/src/body.rs#L1032) · Urogenital → Overview | — |
| Urogenital → Genital | — | [code](../../crates/oculum/src/body/systems.rs#L346) · Genital · male | — |
| Urogenital → Kidneys and urinary tract → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L348) · Kidneys and urinary tract → Urinary tract overview | — |
| Urogenital → Kidneys and urinary tract → Kidney | — | [code](../../crates/oculum/src/body/systems.rs#L349) · Kidneys and urinary tract → Kidney | — |
| Urogenital → Kidneys and urinary tract → Bladder and urethra | — | [code](../../crates/oculum/src/body/systems.rs#L350) · Kidneys and urinary tract → Bladder and urethra | — |
| Urogenital → Kidneys and urinary tract → Kidneys and vessels | — | [code](../../crates/oculum/src/body/systems.rs#L351) · Kidneys and urinary tract → Kidneys and vessels | — |
| Urogenital → Female genital → Overview | — | [code](../../crates/oculum/src/body/systems.rs#L334) · Female genital → Female genital overview | — |
| Urogenital → Female genital → Uterus and adnexa | — | [code](../../crates/oculum/src/body/systems.rs#L335) · Female genital → Uterus and adnexa | — |
| Urogenital → Female genital → Bladder, vagina, rectum | — | [code](../../crates/oculum/src/body/systems.rs#L336) · Female genital → Bladder, vagina, rectum | — |
| Urogenital → Female genital → Vessels and ureters | — | [code](../../crates/oculum/src/body/systems.rs#L337) · Female genital → Vessels and ureters | — |
| Urogenital → Female genital → Peritoneum and pouch of Douglas | — | [code](../../crates/oculum/src/body/systems.rs#L338) · Female genital → Peritoneum and pouch of Douglas | — |
| Urogenital → Female genital → Vulva and perineum | — | [code](../../crates/oculum/src/body/systems.rs#L339) · Female genital → Vulva and perineum | — |
| Urogenital → Female genital → Perineal muscles | — | [code](../../crates/oculum/src/body/systems.rs#L340) · Female genital → Perineal muscles | — |
| Urogenital → Female genital → All | — | [code](../../crates/oculum/src/body/systems.rs#L341) · Female genital → All | — |
| Urogenital → Kidney structure → Section view | — | [code](../../crates/oculum/src/body/systems.rs#L355) · Kidney structure → Section view | — |
| Urogenital → Kidney structure → Whole kidney | — | [code](../../crates/oculum/src/body/systems.rs#L356) · Kidney structure → Whole kidney | — |
| Urogenital → Kidney structure → Cortex and medulla | — | [partial](../../crates/oculum/src/body/micro/kidney.rs#L4) · Illustrated sections → Kidney structure → Cortex and medulla | — |
| Urogenital → Kidney structure → Upper urinary tract | — | [code](../../crates/oculum/src/body/systems.rs#L359) · Kidney structure → Upper urinary tract | — |
| Urogenital → Kidney structure → Blood supply | — | [code](../../crates/oculum/src/body/systems.rs#L360) · Kidney structure → Blood supply | — |
| Urogenital → Kidney structure → Nephron → Overview | — | [partial](../../crates/oculum/src/body/micro/kidney.rs#L5) · Illustrated sections → Kidney structure → Overview | — |
| Urogenital → Kidney structure → Nephron → Cortical nephron | — | [partial](../../crates/oculum/src/body/micro/kidney.rs#L6) · Illustrated sections → Kidney structure → Cortical nephron | — |
| Urogenital → Kidney structure → Nephron → Juxtamedullary nephron | — | [partial](../../crates/oculum/src/body/micro/kidney.rs#L7) · Illustrated sections → Kidney structure → Juxtamedullary nephron | — |
| Urogenital → Kidney structure → Nephron → Renal corpuscle | — | [partial](../../crates/oculum/src/body/micro/kidney.rs#L8) · Illustrated sections → Kidney structure → Renal corpuscle | — |
| Urogenital → Kidney structure → Nephron → Tubule and loop | — | [partial](../../crates/oculum/src/body/micro/kidney.rs#L9) · Illustrated sections → Kidney structure → Tubule and loop | — |
| Urogenital → Kidney structure → Nephron → Nephron vessels | — | [partial](../../crates/oculum/src/body/micro/kidney.rs#L10) · Illustrated sections → Kidney structure → Nephron vessels | — |

## 3D · Endocrine

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Endocrine → Overview | `Endocrine.jpg` | [code](../../crates/oculum/src/body.rs#L102) · Endocrine → Overview | — |
| Endocrine → Thyroid and parathyroids | — | [code](../../crates/oculum/src/body/systems.rs#L366) · Thyroid and parathyroids | — |
| Endocrine → Pituitary and pineal glands | — | [code](../../crates/oculum/src/body/systems.rs#L367) · Pituitary and pineal glands | — |
| Endocrine → Suprarenal glands | — | [code](../../crates/oculum/src/body/systems.rs#L368) · Suprarenal glands | — |

## Layer switches

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Layers → Skeleton | — | [code](../../crates/oculum/src/body/tree.rs#L907) · Skeleton | — |
| Layers → Muscles | — | [code](../../crates/oculum/src/body.rs#L48) · Muscles | — |
| Layers → Heart | — | [code](../../crates/oculum/src/body.rs#L72) · Heart | — |
| Layers → Arteries | — | [code](../../crates/oculum/src/body.rs#L60) · Arteries | — |
| Layers → Veins | — | [code](../../crates/oculum/src/body.rs#L66) · Veins | — |
| Layers → Nerves | — | [code](../../crates/oculum/src/body/tree.rs#L911) · Nerves | — |
| Layers → Brain and spinal cord | — | [code](../../crates/oculum/src/body/tree.rs#L908) · Brain and spinal cord | — |
| Layers → Eye and ear | — | [code](../../crates/oculum/src/body/tree.rs#L909) · Eye and ear | — |
| Layers → Dermatomes | — | [code](../../crates/oculum/src/body.rs#L138) · Dermatomes | — |
| Layers → Sensory territories | — | [code](../../crates/oculum/src/body.rs#L144) · Sensory territories | — |
| Layers → Respiratory | — | [code](../../crates/oculum/src/body.rs#L84) · Respiratory | — |
| Layers → Digestive | — | [code](../../crates/oculum/src/body.rs#L90) · Digestive | — |
| Layers → Urinary | — | [code](../../crates/oculum/src/body.rs#L96) · Urinary | — |
| Layers → Genital | — | [code](../../crates/oculum/src/body/tree.rs#L910) · Genital | — |
| Layers → Female genital | — | [code](../../crates/oculum/src/body.rs#L150) · Female genital | — |
| Layers → Endocrine | — | [code](../../crates/oculum/src/body.rs#L102) · Endocrine | — |
| Layers → Lymphatic | — | [code](../../crates/oculum/src/body.rs#L108) · Lymphatic | — |
| Layers → Joints | — | [code](../../crates/oculum/src/body/tree.rs#L912) · Joints | — |

## Layer groups

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Layers → Muscles → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs#L67) · Head and neck | — |
| Layers → Muscles → Thorax | — | [code](../../crates/oculum/src/body/tree.rs#L68) · Thorax | — |
| Layers → Muscles → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs#L69) · Abdomen and pelvis | — |
| Layers → Muscles → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs#L70) · Upper limb | — |
| Layers → Muscles → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs#L71) · Lower limb | — |
| Layers → Heart → Cavities | — | [code](../../crates/oculum/src/body/tree.rs#L738) · Cavities | — |
| Layers → Heart → Papillary muscles | — | [code](../../crates/oculum/src/body/tree.rs#L736) · Papillary muscles | — |
| Layers → Heart → Valves | — | [code](../../crates/oculum/src/body/tree.rs#L737) · Valves | — |
| Layers → Arteries → Coronary arteries | — | [code](../../crates/oculum/src/body/tree.rs#L719) · Coronary arteries | — |
| Layers → Arteries → Pulmonary arteries | — | [code](../../crates/oculum/src/body/tree.rs#L720) · Pulmonary arteries | — |
| Layers → Arteries → Cerebral arterial circle and meningeal arteries | — | [code](../../crates/oculum/src/body/tree.rs#L725) · Cerebral arterial circle and meningeal arteries | — |
| Layers → Arteries → Cerebral and meningeal arteries | — | [code](../../crates/oculum/src/body/tree.rs#L731) · Cerebral and meningeal arteries | — |
| Layers → Arteries → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs#L67) · Head and neck | — |
| Layers → Arteries → Thorax | — | [code](../../crates/oculum/src/body/tree.rs#L68) · Thorax | — |
| Layers → Arteries → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs#L69) · Abdomen and pelvis | — |
| Layers → Arteries → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs#L70) · Upper limb | — |
| Layers → Arteries → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs#L71) · Lower limb | — |
| Layers → Veins → Veins of the heart | — | [code](../../crates/oculum/src/body/tree.rs#L733) · Veins of the heart | — |
| Layers → Veins → Pulmonary veins | — | [code](../../crates/oculum/src/body/tree.rs#L734) · Pulmonary veins | — |
| Layers → Veins → Venous sinuses and veins of the brain | — | [code](../../crates/oculum/src/body/tree.rs#L735) · Venous sinuses and veins of the brain | — |
| Layers → Veins → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs#L67) · Head and neck | — |
| Layers → Veins → Thorax | — | [code](../../crates/oculum/src/body/tree.rs#L68) · Thorax | — |
| Layers → Veins → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs#L69) · Abdomen and pelvis | — |
| Layers → Veins → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs#L70) · Upper limb | — |
| Layers → Veins → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs#L71) · Lower limb | — |
| Layers → Nerves → Cranial nerves | — | [code](../../crates/oculum/src/body/tree.rs#L93) · Cranial nerves | — |
| Layers → Nerves → Brachial plexus and upper limb | — | [code](../../crates/oculum/src/body/tree.rs#L94) · Brachial plexus and upper limb | — |
| Layers → Nerves → Lumbosacral plexus and lower limb | — | [code](../../crates/oculum/src/body/tree.rs#L95) · Lumbosacral plexus and lower limb | — |
| Layers → Nerves → Trunk nerves | — | [code](../../crates/oculum/src/body/tree.rs#L161) · Trunk nerves | — |
| Layers → Brain and spinal cord → Brainstem | — | [code](../../crates/oculum/src/body/tree.rs#L758) · Brainstem | — |
| Layers → Brain and spinal cord → Spinal cord | — | [code](../../crates/oculum/src/body/tree.rs#L745) · Spinal cord | — |
| Layers → Brain and spinal cord → Frontal lobe | — | [code](../../crates/oculum/src/body/tree.rs#L772) · Frontal lobe | — |
| Layers → Brain and spinal cord → Parietal lobe | — | [code](../../crates/oculum/src/body/tree.rs#L775) · Parietal lobe | — |
| Layers → Brain and spinal cord → Temporal lobe | — | [code](../../crates/oculum/src/body/tree.rs#L777) · Temporal lobe | — |
| Layers → Brain and spinal cord → Occipital lobe | — | [code](../../crates/oculum/src/body/tree.rs#L778) · Occipital lobe | — |
| Layers → Brain and spinal cord → Insula | — | [code](../../crates/oculum/src/body/tree.rs#L766) · Insula | — |
| Layers → Brain and spinal cord → Limbic lobe | — | [code](../../crates/oculum/src/body/tree.rs#L767) · Limbic lobe | — |
| Layers → Brain and spinal cord → Corpus callosum and other | — | [code](../../crates/oculum/src/body/tree.rs#L779) · Corpus callosum and other | — |
| Layers → Brain and spinal cord → Cerebellum | — | [code](../../crates/oculum/src/body/tree.rs#L752) · Cerebellum | — |
| Layers → Brain and spinal cord → Grey nuclei | — | [code](../../crates/oculum/src/body/tree.rs#L764) · Grey nuclei | — |
| Layers → Brain and spinal cord → White matter | — | [code](../../crates/oculum/src/body/tree.rs#L747) · White matter | — |
| Layers → Brain and spinal cord → Ventricles and CSF | — | [code](../../crates/oculum/src/body/tree.rs#L740) · Ventricles and CSF | — |
| Layers → Brain and spinal cord → Meninges | — | [code](../../crates/oculum/src/body/tree.rs#L739) · Meninges | — |
| Layers → Eye and ear → Lacrimal apparatus | — | [code](../../crates/oculum/src/body/tree.rs#L805) · Lacrimal apparatus | — |
| Layers → Eye and ear → Ear | — | [code](../../crates/oculum/src/body/tree.rs#L711) · Ear | — |
| Layers → Eye and ear → Eye | — | [code](../../crates/oculum/src/body/tree.rs#L806) · Eye | — |
| Layers → Dermatomes → Trigeminal V1–V3 | — | gap | — |
| Layers → Dermatomes → Cervical C2–C8 | — | gap | — |
| Layers → Dermatomes → Thoracic T1–T12 | — | gap | — |
| Layers → Dermatomes → Lumbar L1–L5 | — | gap | — |
| Layers → Dermatomes → Sacral S1–S5 | — | gap | — |
| Layers → Sensory territories → Head and neck | — | gap | — |
| Layers → Sensory territories → Upper limb | — | gap | — |
| Layers → Sensory territories → Trunk and perineum | — | gap | — |
| Layers → Sensory territories → Lower limb | — | gap | — |
| Layers → Respiratory → Nasal cartilages | — | [code](../../crates/oculum/src/body/tree.rs#L780) · Nasal cartilages | — |
| Layers → Respiratory → Larynx, pharynx, trachea | — | [code](../../crates/oculum/src/body/tree.rs#L785) · Larynx, pharynx, trachea | — |
| Layers → Respiratory → Segmental bronchi | — | [code](../../crates/oculum/src/body/tree.rs#L781) · Segmental bronchi | — |
| Layers → Respiratory → Main and lobar bronchi | — | [code](../../crates/oculum/src/body/tree.rs#L782) · Main and lobar bronchi | — |
| Layers → Respiratory → Pleura | — | [code](../../crates/oculum/src/body/tree.rs#L783) · Pleura | — |
| Layers → Respiratory → Lobes and segments | — | [code](../../crates/oculum/src/body/tree.rs#L784) · Lobes and segments | — |
| Layers → Digestive → Mouth and pharynx | — | [code](../../crates/oculum/src/body/tree.rs#L787) · Mouth and pharynx | — |
| Layers → Digestive → Salivary glands | — | [code](../../crates/oculum/src/body/tree.rs#L786) · Salivary glands | — |
| Layers → Digestive → Oesophagus and stomach | — | [code](../../crates/oculum/src/body/tree.rs#L788) · Oesophagus and stomach | — |
| Layers → Digestive → Intestines | — | [code](../../crates/oculum/src/body/tree.rs#L792) · Intestines | — |
| Layers → Digestive → Liver and segments | — | [code](../../crates/oculum/src/body/tree.rs#L789) · Liver and segments | — |
| Layers → Digestive → Biliary tract and pancreas | — | [code](../../crates/oculum/src/body/tree.rs#L790) · Biliary tract and pancreas | — |
| Layers → Digestive → Peritoneum | — | [code](../../crates/oculum/src/body/tree.rs#L791) · Peritoneum | — |
| Layers → Urinary → Kidney | — | [code](../../crates/oculum/src/body/tree.rs#L793) · Kidney | — |
| Layers → Urinary → Renal pelvis | — | [code](../../crates/oculum/src/body/tree.rs#L714) · Renal pelvis | — |
| Layers → Urinary → Ureter | — | [code](../../crates/oculum/src/body/tree.rs#L794) · Ureter | — |
| Layers → Urinary → Urethra | — | [code](../../crates/oculum/src/body/tree.rs#L795) · Urethra | — |
| Layers → Urinary → Bladder | — | [code](../../crates/oculum/src/body/tree.rs#L796) · Bladder | — |
| Layers → Genital → Corpus cavernosum of penis | — | [code](../../crates/oculum/src/body/tree.rs#L807) · Corpus cavernosum of penis | — |
| Layers → Genital → Corpus spongiosum of penis | — | [code](../../crates/oculum/src/body/tree.rs#L808) · Corpus spongiosum of penis | — |
| Layers → Genital → Vas deferens | — | [code](../../crates/oculum/src/body/tree.rs#L809) · Vas deferens | — |
| Layers → Genital → Ejaculatory duct | — | [code](../../crates/oculum/src/body/tree.rs#L810) · Ejaculatory duct | — |
| Layers → Genital → Epididymis | — | [code](../../crates/oculum/src/body/tree.rs#L811) · Epididymis | — |
| Layers → Genital → Glans penis | — | [code](../../crates/oculum/src/body/tree.rs#L812) · Glans penis | — |
| Layers → Genital → Prostate | — | [code](../../crates/oculum/src/body/tree.rs#L813) · Prostate | — |
| Layers → Genital → Seminal vesicle | — | [code](../../crates/oculum/src/body/tree.rs#L814) · Seminal vesicle | — |
| Layers → Genital → Testis | — | [code](../../crates/oculum/src/body/tree.rs#L815) · Testis | — |
| Layers → Female genital → Uterus, tubes, ovaries | — | gap | — |
| Layers → Female genital → Vagina | — | gap | — |
| Layers → Female genital → Perineal muscles | — | gap | — |
| Layers → Female genital → Vulva and clitoris | — | gap | — |
| Layers → Female genital → Bladder, urethra, ureters | — | gap | — |
| Layers → Female genital → Sigmoid colon | — | gap | — |
| Layers → Female genital → Rectum and anal canal | — | gap | — |
| Layers → Female genital → Arteries | — | gap | — |
| Layers → Female genital → Veins | — | gap | — |
| Layers → Female genital → Ligaments | — | gap | — |
| Layers → Female genital → Peritoneum and pouches | — | gap | — |
| Layers → Female genital → Bony pelvis | — | gap | — |
| Layers → Endocrine → Adenohypophysis | — | [code](../../crates/oculum/src/body/tree.rs#L800) · Adenohypophysis | — |
| Layers → Endocrine → Inferior parathyroid gland | — | [code](../../crates/oculum/src/body/tree.rs#L797) · Inferior parathyroid gland | — |
| Layers → Endocrine → Neurohypophysis | — | [code](../../crates/oculum/src/body/tree.rs#L801) · Neurohypophysis | — |
| Layers → Endocrine → Pineal gland | — | [code](../../crates/oculum/src/body/tree.rs#L802) · Pineal gland | — |
| Layers → Endocrine → Superior parathyroid gland | — | [code](../../crates/oculum/src/body/tree.rs#L798) · Superior parathyroid gland | — |
| Layers → Endocrine → Adrenal gland | — | [code](../../crates/oculum/src/body/tree.rs#L799) · Adrenal gland | — |
| Layers → Endocrine → Thyroid gland | — | [code](../../crates/oculum/src/body/tree.rs#L803) · Thyroid gland | — |
| Layers → Lymphatic → Spleen, thymus, tonsils | — | [code](../../crates/oculum/src/body/tree.rs#L804) · Spleen, thymus, tonsils | — |
| Layers → Lymphatic → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs#L67) · Head and neck | — |
| Layers → Lymphatic → Thorax | — | [code](../../crates/oculum/src/body/tree.rs#L68) · Thorax | — |
| Layers → Lymphatic → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs#L69) · Abdomen and pelvis | — |
| Layers → Lymphatic → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs#L70) · Upper limb | — |
| Layers → Lymphatic → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs#L71) · Lower limb | — |
| Layers → Joints → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs#L67) · Head and neck | — |
| Layers → Joints → Thorax | — | [code](../../crates/oculum/src/body/tree.rs#L68) · Thorax | — |
| Layers → Joints → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs#L69) · Abdomen and pelvis | — |
| Layers → Joints → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs#L70) · Upper limb | — |
| Layers → Joints → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs#L71) · Lower limb | — |

## Menu states

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Menu → Muscles | `muscle-menu.jpg`<br>`muscles/00-menu.jpg`<br>`iphone-se/easyanat/320-muscle-menu.jpg`<br>`iphone-se/easyanat/375-muscle-menu.jpg` | [code](../../crates/oculum/src/body.rs#L48) · Muscles | — |
| Menu → Muscles → Movements | `muscles/01a-movements.jpg` | [code](../../crates/oculum/src/body/muscles.rs#L188) · Movements | — |
| Menu → Muscles → Head and neck | `muscles/10a-head-and-neck.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L4) · Head and neck | — |
| Menu → Muscles → Thorax and back | `muscles/19a-thorax-and-back.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L36) · Thorax and back | — |
| Menu → Muscles → Abdomen and pelvis | `muscles/24a-abdomen-and-pelvis.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L58) · Abdomen and pelvis | — |
| Menu → Muscles → Upper limb | `muscles/29a-upper-limb.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L74) · Upper limb | — |
| Menu → Muscles → Upper limb → Arm | `muscles/32a-arm.jpg` | [code](../../crates/oculum/src/body/muscles.rs#L88) · Arm | — |
| Menu → Muscles → Upper limb → Forearm | `muscles/34a-forearm.jpg` | [code](../../crates/oculum/src/body/muscles.rs#L89) · Forearm | — |
| Menu → Muscles → Lower limb | `muscles/38a-lower-limb.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L106) · Lower limb | — |
| Menu → Muscles → Lower limb → Thigh | `muscles/40a-thigh.jpg` | [code](../../crates/oculum/src/body/muscles.rs#L90) · Thigh | — |
| Menu → Muscles → Lower limb → Leg | `muscles/43a-leg.jpg` | [code](../../crates/oculum/src/body/muscles.rs#L91) · Leg | — |

## Muscle views

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Muscles → Head and neck → Mastication → Lateral | `muscles/13-mastication.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L148) · Lateral | — |
| Muscles → Head and neck → Mastication → Pterygoids | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L148) · Pterygoids | — |
| Muscles → Head and neck → Eye → Lateral | `muscles/16-eye.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L149) · Lateral | — |
| Muscles → Head and neck → Eye → Medial | `muscles/16a-medial.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L149) · Medial | — |
| Muscles → Head and neck → Neck → Overview | `muscles/17-neck.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Overview | — |
| Muscles → Head and neck → Neck → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Deep plane | — |
| Muscles → Head and neck → Larynx → Posterior | `muscles/18-larynx.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L152) · Posterior | — |
| Muscles → Head and neck → Larynx → Lateral | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L152) · Lateral | — |
| Muscles → Thorax and back → Superficial back → Overview | `muscles/21-superficial-back.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L153) · Overview | — |
| Muscles → Thorax and back → Superficial back → Under trapezius | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L153) · Under trapezius | — |
| Muscles → Thorax and back → Erector spinae → Overview | `muscles/22-erector-spinae.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L154) · Overview | — |
| Muscles → Thorax and back → Erector spinae → Erectors | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L154) · Erectors | — |
| Muscles → Thorax and back → Thoracic wall → Overview | `muscles/23-thoracic-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L155) · Overview | — |
| Muscles → Thorax and back → Thoracic wall → Intercostals | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L155) · Intercostals | — |
| Muscles → Abdomen and pelvis → Anterolateral wall → Superficial | `muscles/26-anterolateral-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L156) · Superficial | — |
| Muscles → Abdomen and pelvis → Anterolateral wall → Internal | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L156) · Internal | — |
| Muscles → Abdomen and pelvis → Anterolateral wall → Transverse | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L156) · Transverse | — |
| Muscles → Abdomen and pelvis → Diaphragm → Inferior | `muscles/28-diaphragm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L157) · Inferior | — |
| Muscles → Abdomen and pelvis → Diaphragm → Passages | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L157) · Passages | — |
| Muscles → Abdomen and pelvis → Pelvic floor → Superior | `muscles/29-pelvic-floor.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L158) · Superior | — |
| Muscles → Abdomen and pelvis → Pelvic floor → Inferior | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L158) · Inferior | — |
| Muscles → Upper limb → Rotator cuff → Posterior | `muscles/31-rotator-cuff.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L159) · Posterior | — |
| Muscles → Upper limb → Rotator cuff → Anterior | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L159) · Anterior | — |
| Muscles → Upper limb → Shoulder and girdle → Anterior | `muscles/32-shoulder-and-girdle.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L160) · Anterior | — |
| Muscles → Upper limb → Shoulder and girdle → Posterior | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L160) · Posterior | — |
| Muscles → Upper limb → Arm → Anterior arm → Overview | `muscles/33-anterior-arm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Overview | — |
| Muscles → Upper limb → Arm → Anterior arm → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Deep plane | — |
| Muscles → Upper limb → Forearm → Anterior forearm → Overview | `muscles/35-anterior-forearm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Overview | — |
| Muscles → Upper limb → Forearm → Anterior forearm → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Deep plane | — |
| Muscles → Upper limb → Forearm → Posterior forearm → Overview | `muscles/36-posterior-forearm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Overview | — |
| Muscles → Upper limb → Forearm → Posterior forearm → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Deep plane | — |
| Muscles → Upper limb → Hand → Palm | `muscles/38-hand.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L161) · Palm | — |
| Muscles → Upper limb → Hand → Dorsum | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L161) · Dorsum | — |
| Muscles → Lower limb → Gluteals → Overview | `muscles/40-gluteals.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Overview | — |
| Muscles → Lower limb → Gluteals → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L150) · Deep plane | — |
| Muscles → Lower limb → Thigh → Anterior thigh → Overview | `muscles/41-anterior-thigh.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L162) · Overview | — |
| Muscles → Lower limb → Thigh → Anterior thigh → Quadriceps | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L162) · Quadriceps | — |
| Muscles → Lower limb → Thigh → Adductors → Overview | `muscles/42-adductors.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L151) · Overview | — |
| Muscles → Lower limb → Thigh → Adductors → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L151) · Deep plane | — |
| Muscles → Lower limb → Leg → Anterior leg → Anterior | `muscles/44-anterior-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L163) · Anterior | — |
| Muscles → Lower limb → Leg → Anterior leg → Ankle | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L163) · Ankle | — |
| Muscles → Lower limb → Leg → Lateral leg → Lateral | `muscles/45-lateral-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L164) · Lateral | — |
| Muscles → Lower limb → Leg → Lateral leg → Ankle | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L164) · Ankle | — |
| Muscles → Lower limb → Leg → Posterior leg → Overview | `muscles/46-posterior-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L165) · Overview | — |
| Muscles → Lower limb → Leg → Posterior leg → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L165) · Deep plane | — |
| Muscles → Lower limb → Leg → Posterior leg → Ankle | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L165) · Ankle | — |
| Muscles → Lower limb → Foot → Sole | `muscles/48-foot.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs#L166) · Sole | — |
| Muscles → Lower limb → Foot → Deep | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L166) · Deep | — |
| Muscles → Lower limb → Foot → Dorsum | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L166) · Dorsum | — |
| Muscles → Lower limb → Foot → Sheaths | — | [code](../../crates/oculum/src/body/muscles/regions.rs#L166) · Sheaths | — |
| Muscles → Attachments → Vastus intermedius origin | `muscles/10b-origin.jpg` | [partial](../../crates/oculum/src/body/muscles.rs#L121) · Attachments | — |
| Muscles → Attachments → Pronator quadratus insertion | `muscles/10c-insertion.jpg` | [partial](../../crates/oculum/src/body/muscles.rs#L121) · Attachments | — |
| Muscles → Head and neck → Eye → Medial → Labels off | `muscles/16b-labels-off.jpg` | [code](../../crates/oculum/src/body/muscles.rs#L286) · Labels | — |

## Motion tabs

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Muscles → Movements → Locomotion → Walking | `movements/01-walking.jpg`<br>`muscles/02-locomotion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L18) · Walking | — |
| Muscles → Movements → Locomotion → Running | `movements/02-running.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L19) · Running | — |
| Muscles → Movements → Locomotion → Vertical jump | `movements/03-jump.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L20) · Vertical jump | — |
| Muscles → Movements → Strength training → Squat | `movements/04-squat.jpg`<br>`muscles/03-strength-training.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L26) · Squat | — |
| Muscles → Movements → Strength training → Push-ups | `movements/05-push-ups.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L32) · Push-ups | — |
| Muscles → Movements → Strength training → Dips | `movements/06-dips.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L38) · Dips | — |
| Muscles → Movements → Shoulder → Abduction | `movements/07-shoulder-abduction.jpg`<br>`muscles/04-shoulder.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L39) · Abduction | — |
| Muscles → Movements → Shoulder → Adduction | `movements/08-shoulder-adduction.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L45) · Adduction | — |
| Muscles → Movements → Shoulder → Flexion (antepulsion) | `movements/09-shoulder-flexion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L51) · Flexion | — |
| Muscles → Movements → Shoulder → Extension (retropulsion) | `movements/10-shoulder-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L57) · Extension | — |
| Muscles → Movements → Shoulder → Lateral rotation | `movements/11-shoulder-lateral.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L63) · Lateral rotation | — |
| Muscles → Movements → Shoulder → Medial rotation | `movements/12-shoulder-medial.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L64) · Medial rotation | — |
| Muscles → Movements → Elbow → Flexion | `movements/13-elbow-flexion.jpg`<br>`muscles/05-elbow.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L70) · Flexion | — |
| Muscles → Movements → Elbow → Extension | `movements/14-elbow-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L76) · Extension | — |
| Muscles → Movements → Elbow → Pronation | `movements/15-elbow-pronation.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L77) · Pronation | — |
| Muscles → Movements → Elbow → Supination | `movements/16-elbow-supination.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L78) · Supination | — |
| Muscles → Movements → Elbow → Dumbbell curl | `movements/17-elbow-curl.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L79) · Dumbbell curl | — |
| Muscles → Movements → Wrist → Palmar flexion | `movements/18-wrist-flexion.jpg`<br>`muscles/06-wrist.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L85) · Palmar flexion | — |
| Muscles → Movements → Wrist → Dorsal extension | `movements/19-wrist-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L91) · Dorsal extension | — |
| Muscles → Movements → Wrist → Radial deviation | `movements/20-wrist-radial.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L92) · Radial deviation | — |
| Muscles → Movements → Wrist → Ulnar deviation | `movements/21-wrist-ulnar.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L93) · Ulnar deviation | — |
| Muscles → Movements → Hip → Flexion | `learning-movement.jpg`<br>`movements/22-hip-flexion.jpg`<br>`muscles/07-hip.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L94) · Flexion | — |
| Muscles → Movements → Hip → Extension | `movements/23-hip-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L100) · Extension | — |
| Muscles → Movements → Hip → Abduction | `movements/24-hip-abduction.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L106) · Abduction | — |
| Muscles → Movements → Hip → Adduction | `movements/25-hip-adduction.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L112) · Adduction | — |
| Muscles → Movements → Hip → Lateral rotation | `movements/26-hip-lateral.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L118) · Lateral rotation | — |
| Muscles → Movements → Hip → Medial rotation | `movements/27-hip-medial.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L124) · Medial rotation | — |
| Muscles → Movements → Knee → Flexion | `movements/28-knee-flexion.jpg`<br>`muscles/08-knee.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L125) · Flexion | — |
| Muscles → Movements → Knee → Extension | `movements/29-knee-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L131) · Extension | — |
| Muscles → Movements → Knee → Lateral rotation | `movements/30-knee-lateral.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L132) · Lateral rotation | — |
| Muscles → Movements → Knee → Medial rotation | `movements/31-knee-medial.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L133) · Medial rotation | — |
| Muscles → Movements → Ankle → Dorsiflexion | `movements/32-ankle-dorsiflexion.jpg`<br>`muscles/09-ankle.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L139) · Dorsiflexion | — |
| Muscles → Movements → Ankle → Plantar flexion | `movements/33-ankle-plantar.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L145) · Plantar flexion | — |
| Muscles → Movements → Ankle → Inversion | `movements/34-ankle-inversion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L146) · Inversion | — |
| Muscles → Movements → Ankle → Eversion | `movements/35-ankle-eversion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L147) · Eversion | — |

## Motion steps

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Muscles → Movements → Locomotion → Walking → phase 01 · Heel contact 0 | `movements/01-phase-01.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L260) · Initial contact | — |
| Muscles → Movements → Locomotion → Walking → phase 02 · loading 2 | `movements/01-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L265) · Loading response | — |
| Muscles → Movements → Locomotion → Walking → phase 03 · midstance 10 | `movements/01-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L270) · Midstance | — |
| Muscles → Movements → Locomotion → Walking → phase 04 · late stance 30 | `movements/01-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L275) · Terminal stance | — |
| Muscles → Movements → Locomotion → Walking → phase 05 · pre-swing 50 | `movements/01-phase-05.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L280) · Pre-swing | — |
| Muscles → Movements → Locomotion → Walking → phase 06 · early swing 60 | `movements/01-phase-06.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L285) · Initial swing | — |
| Muscles → Movements → Locomotion → Walking → phase 07 · mid-swing 73 | `movements/01-phase-07.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L290) · Mid-swing | — |
| Muscles → Movements → Locomotion → Walking → phase 08 · late swing 87 | `movements/01-phase-08.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L295) · Terminal swing | — |
| Muscles → Movements → Locomotion → Running → phase 01 · Impact absorption 0 | `movements/02-phase-01.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L300) · Contact | — |
| Muscles → Movements → Locomotion → Running → phase 02 · propulsion 16 | `movements/02-phase-02.jpg` | gap | — |
| Muscles → Movements → Locomotion → Running → phase 03 · first flight 36 | `movements/02-phase-03.jpg` | gap | — |
| Muscles → Movements → Locomotion → Running → phase 04 · recovery 50 | `movements/02-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L309) · Recovery | — |
| Muscles → Movements → Locomotion → Running → phase 05 · second flight 86 | `movements/02-phase-05.jpg` | gap | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 01 · Dip 0 | `movements/03-phase-01.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L315) · Countermovement | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 02 · take-off 24 | `movements/03-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L318) · Take-off | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 03 · airborne 38 | `movements/03-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L321) · Flight | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 04 · landing 62 | `movements/03-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L322) · Landing | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 05 · recovery 73 | `movements/03-phase-05.jpg` | gap | — |
| Muscles → Movements → Strength training → Squat → phase 01 · Descent 0 | `movements/04-phase-01.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L327) · Descent | — |
| Muscles → Movements → Strength training → Squat → phase 02 · bottom 42 | `movements/04-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L332) · Bottom position | — |
| Muscles → Movements → Strength training → Squat → phase 03 · ascent 58 | `movements/04-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L335) · Ascent | — |
| Muscles → Movements → Strength training → Push-ups → phase 01 · Hand support 0 | `movements/05-phase-01.jpg` | gap | — |
| Muscles → Movements → Strength training → Push-ups → phase 02 · lowering 8 | `movements/05-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L327) · Descent | — |
| Muscles → Movements → Strength training → Push-ups → phase 03 · bottom 45 | `movements/05-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L332) · Bottom position | — |
| Muscles → Movements → Strength training → Push-ups → phase 04 · press 55 | `movements/05-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L335) · Ascent | — |
| Muscles → Movements → Strength training → Push-ups → phase 05 · finish 88 | `movements/05-phase-05.jpg` | gap | — |
| Muscles → Movements → Strength training → Dips → phase 01 · Bar support 0 | `movements/06-phase-01.jpg` | gap | — |
| Muscles → Movements → Strength training → Dips → phase 02 · lowering 9 | `movements/06-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L327) · Descent | — |
| Muscles → Movements → Strength training → Dips → phase 03 · bottom 45 | `movements/06-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L332) · Bottom position | — |
| Muscles → Movements → Strength training → Dips → phase 04 · ascent 55 | `movements/06-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs#L335) · Ascent | — |
| Muscles → Movements → Elbow → Flexion → chapter 01 · Flexor group | `movements/13-elbow-flexion.jpg` | gap | — |
| Muscles → Movements → Elbow → Flexion → chapter 02 · brachialis | `movements/13-chapter-02.jpg` | gap | — |
| Muscles → Movements → Elbow → Flexion → chapter 03 · biceps and forearm position | `movements/13-chapter-03.jpg` | gap | — |
| Muscles → Movements → Elbow → Flexion → chapter 04 · brachioradialis | `movements/13-chapter-04.jpg` | gap | — |
| Muscles → Movements → Elbow → Flexion → chapter 05 · opposing triceps | `movements/13-chapter-05.jpg` | gap | — |
| Muscles → Movements → Elbow → Flexion → chapter 06 · leverage | `movements/13-chapter-06.jpg` | gap | — |
| Muscles → Movements → Elbow → Extension → chapter 01 · Straightening | `movements/14-elbow-extension.jpg` | gap | — |
| Muscles → Movements → Elbow → Extension → chapter 02 · triceps tendon | `movements/14-chapter-02.jpg` | gap | — |
| Muscles → Movements → Elbow → Extension → chapter 03 · anconeus | `movements/14-chapter-03.jpg` | gap | — |
| Muscles → Movements → Elbow → Pronation → chapter 01 · Pair overview | `movements/15-elbow-pronation.jpg` | gap | — |
| Muscles → Movements → Elbow → Pronation → chapter 02 · pronator teres | `movements/15-chapter-02.jpg` | gap | — |
| Muscles → Movements → Elbow → Pronation → chapter 03 · pronator quadratus | `movements/15-chapter-03.jpg` | gap | — |
| Muscles → Movements → Elbow → Supination → chapter 01 · Pair overview | `movements/16-elbow-supination.jpg` | gap | — |
| Muscles → Movements → Elbow → Supination → chapter 02 · supinator | `movements/16-chapter-02.jpg` | gap | — |
| Muscles → Movements → Elbow → Supination → chapter 03 · biceps | `movements/16-chapter-03.jpg` | gap | — |
| Muscles → Movements → Elbow → Dumbbell curl → chapter 01 · Palm-up curl | `movements/17-elbow-curl.jpg` | gap | — |
| Muscles → Movements → Elbow → Dumbbell curl → chapter 02 · hammer grip | `movements/17-chapter-02.jpg` | gap | — |
| Muscles → Movements → Elbow → Dumbbell curl → chapter 03 · reverse grip | `movements/17-chapter-03.jpg` | gap | — |
| Muscles → Movements → Elbow → Dumbbell curl → chapter 04 · interactive comparison | `movements/17-chapter-04.jpg` | gap | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 01 · Flexors | `movements/18-wrist-flexion.jpg` | gap | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 02 · radial flexor | `movements/18-chapter-02.jpg` | gap | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 03 · ulnar flexor | `movements/18-chapter-03.jpg` | gap | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 04 · palmaris longus | `movements/18-chapter-04.jpg` | gap | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 05 · finger flexors | `movements/18-chapter-05.jpg` | gap | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 06 · two joint levels | `movements/18-chapter-06.jpg` | gap | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 07 · leverage | `movements/18-chapter-07.jpg` | gap | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 01 · Extensors | `movements/19-wrist-extension.jpg` | gap | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 02 · radial pair | `movements/19-chapter-02.jpg` | gap | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 03 · ulnar extensor | `movements/19-chapter-03.jpg` | gap | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 04 · finger extensors | `movements/19-chapter-04.jpg` | gap | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 05 · finger coordination | `movements/19-chapter-05.jpg` | gap | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 06 · leverage | `movements/19-chapter-06.jpg` | gap | — |
| Muscles → Movements → Wrist → Radial deviation → chapter 01 · Radial muscle pair | `movements/20-wrist-radial.jpg` | gap | — |
| Muscles → Movements → Wrist → Radial deviation → chapter 02 · thumb muscles | `movements/20-chapter-02.jpg` | gap | — |
| Muscles → Movements → Wrist → Radial deviation → chapter 03 · limiting factors | `movements/20-chapter-03.jpg` | gap | — |
| Muscles → Movements → Wrist → Ulnar deviation → chapter 01 · Ulnar pair | `movements/21-wrist-ulnar.jpg` | gap | — |
| Muscles → Movements → Wrist → Ulnar deviation → chapter 02 · dart-throwing arc | `movements/21-chapter-02.jpg` | gap | — |
| Muscles → Movements → Wrist → Ulnar deviation → chapter 03 · range comparison | `movements/21-chapter-03.jpg` | gap | — |
| Muscles → Movements → Hip → Flexion → chapter 01 · Flexors | `movements/22-hip-flexion.jpg` | gap | — |
| Muscles → Movements → Hip → Flexion → chapter 02 · iliopsoas | `movements/22-chapter-02.jpg` | gap | — |
| Muscles → Movements → Hip → Flexion → chapter 03 · two-joint muscles | `movements/22-chapter-03.jpg` | gap | — |
| Muscles → Movements → Hip → Flexion → chapter 04 · tensor fasciae latae | `movements/22-chapter-04.jpg` | gap | — |
| Muscles → Movements → Hip → Flexion → chapter 05 · antagonists | `movements/22-chapter-05.jpg` | gap | — |
| Muscles → Movements → Hip → Flexion → chapter 06 · leverage | `movements/22-chapter-06.jpg` | gap | — |
| Muscles → Movements → Hip → Extension → chapter 01 · Extensors | `movements/23-hip-extension.jpg` | gap | — |
| Muscles → Movements → Hip → Extension → chapter 02 · gluteus maximus | `movements/23-chapter-02.jpg` | gap | — |
| Muscles → Movements → Hip → Extension → chapter 03 · hamstrings | `movements/23-chapter-03.jpg` | gap | — |
| Muscles → Movements → Hip → Abduction → chapter 01 · Abductors | `movements/24-hip-abduction.jpg` | gap | — |
| Muscles → Movements → Hip → Abduction → chapter 02 · pelvic stabilization | `movements/24-chapter-02.jpg` | gap | — |
| Muscles → Movements → Hip → Abduction → chapter 03 · gluteus minimus and tensor fasciae latae | `movements/24-chapter-03.jpg` | gap | — |
| Muscles → Movements → Hip → Abduction → chapter 04 · leverage | `movements/24-chapter-04.jpg` | gap | — |
| Muscles → Movements → Hip → Adduction → chapter 01 · Adductors | `movements/25-hip-adduction.jpg` | gap | — |
| Muscles → Movements → Hip → Adduction → chapter 02 · layers and nerve supply | `movements/25-chapter-02.jpg` | gap | — |
| Muscles → Movements → Hip → Adduction → chapter 03 · gracilis | `movements/25-chapter-03.jpg` | gap | — |
| Muscles → Movements → Hip → Lateral rotation → chapter 01 · Rotators | `movements/26-hip-lateral.jpg` | gap | — |
| Muscles → Movements → Hip → Lateral rotation → chapter 02 · deep group | `movements/26-chapter-02.jpg` | gap | — |
| Muscles → Movements → Hip → Lateral rotation → chapter 03 · effect of hip flexion | `movements/26-chapter-03.jpg` | gap | — |
| Muscles → Movements → Hip → Medial rotation → chapter 01 · Shared muscle roles | `movements/27-hip-medial.jpg` | gap | — |
| Muscles → Movements → Hip → Medial rotation → chapter 02 · leverage in flexion | `movements/27-chapter-02.jpg` | gap | — |
| Muscles → Movements → Knee → Flexion → chapter 01 · Flexors | `movements/28-knee-flexion.jpg` | gap | — |
| Muscles → Movements → Knee → Flexion → chapter 02 · hamstrings | `movements/28-chapter-02.jpg` | gap | — |
| Muscles → Movements → Knee → Flexion → chapter 03 · pes anserinus | `movements/28-chapter-03.jpg` | gap | — |
| Muscles → Movements → Knee → Flexion → chapter 04 · gastrocnemius and popliteus | `movements/28-chapter-04.jpg` | gap | — |
| Muscles → Movements → Knee → Flexion → chapter 05 · quadriceps | `movements/28-chapter-05.jpg` | gap | — |
| Muscles → Movements → Knee → Flexion → chapter 06 · patella | `movements/28-chapter-06.jpg` | gap | — |
| Muscles → Movements → Knee → Flexion → chapter 07 · leverage | `movements/28-chapter-07.jpg` | gap | — |
| Muscles → Movements → Knee → Extension → chapter 01 · Quadriceps | `movements/29-knee-extension.jpg` | gap | — |
| Muscles → Movements → Knee → Extension → chapter 02 · rectus femoris | `movements/29-chapter-02.jpg` | gap | — |
| Muscles → Movements → Knee → Extension → chapter 03 · vasti | `movements/29-chapter-03.jpg` | gap | — |
| Muscles → Movements → Knee → Extension → chapter 04 · extensor mechanism | `movements/29-chapter-04.jpg` | gap | — |
| Muscles → Movements → Knee → Extension → chapter 05 · terminal extension | `movements/29-chapter-05.jpg` | gap | — |
| Muscles → Movements → Knee → Lateral rotation → chapter 01 · Flexed-knee setup | `movements/30-knee-lateral.jpg` | gap | — |
| Muscles → Movements → Knee → Lateral rotation → chapter 02 · biceps femoris | `movements/30-chapter-02.jpg` | gap | — |
| Muscles → Movements → Knee → Medial rotation → chapter 01 · Medial rotators | `movements/31-knee-medial.jpg` | gap | — |
| Muscles → Movements → Knee → Medial rotation → chapter 02 · popliteus | `movements/31-chapter-02.jpg` | gap | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 01 · Dorsiflexors | `movements/32-ankle-dorsiflexion.jpg` | gap | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 02 · tibialis anterior | `movements/32-chapter-02.jpg` | gap | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 03 · toe extensors | `movements/32-chapter-03.jpg` | gap | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 04 · calf resistance | `movements/32-chapter-04.jpg` | gap | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 05 · leverage | `movements/32-chapter-05.jpg` | gap | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 01 · Plantar flexors | `movements/33-ankle-plantar.jpg` | gap | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 02 · calf pair | `movements/33-chapter-02.jpg` | gap | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 03 · Achilles tendon | `movements/33-chapter-03.jpg` | gap | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 04 · bent-knee soleus | `movements/33-chapter-04.jpg` | gap | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 05 · helpers | `movements/33-chapter-05.jpg` | gap | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 06 · leverage | `movements/33-chapter-06.jpg` | gap | — |
| Muscles → Movements → Ankle → Inversion → chapter 01 · Subtalar axis | `movements/34-ankle-inversion.jpg` | gap | — |
| Muscles → Movements → Ankle → Inversion → chapter 02 · tibialis posterior | `movements/34-chapter-02.jpg` | gap | — |
| Muscles → Movements → Ankle → Inversion → chapter 03 · other invertors | `movements/34-chapter-03.jpg` | gap | — |
| Muscles → Movements → Ankle → Inversion → chapter 04 · lateral sprain | `movements/34-chapter-04.jpg` | gap | — |
| Muscles → Movements → Ankle → Eversion → chapter 01 · Evertors | `movements/35-ankle-eversion.jpg` | gap | — |
| Muscles → Movements → Ankle → Eversion → chapter 02 · fibularis longus and brevis | `movements/35-chapter-02.jpg` | gap | — |
| Muscles → Movements → Ankle → Eversion → chapter 03 · supporting muscles | `movements/35-chapter-03.jpg` | gap | — |

## Motion controls

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Muscles → Movements → Locomotion → Walking → Play | `movements/01-walking-playing.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L643) · Play | — |
| Muscles → Movements → Strength training → Dips → Both sides | `movements/06-both-sides.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L672) · Both sides | — |
| Muscles → Movements → Elbow → Flexion → Palm up | `movements/13-palm-up.jpg` | gap | — |
| Muscles → Movements → Elbow → Flexion → Neutral | `movements/13-neutral.jpg` | gap | — |
| Muscles → Movements → Elbow → Flexion → Palm down | `movements/13-palm-down.jpg` | gap | — |
| Muscles → Movements → Elbow → Dumbbell curl → Grip comparison | `movements/17-expanded.jpg` | gap | — |
| Muscles → Movements → Hip → Flexion → All muscles | `movements/22-all-muscles.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs#L677) · All muscles | — |
| Muscles → Movements → Hip → Flexion → Going further | `movements/22-expanded.jpg` | gap | — |

## Workspace

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Explore → 3D view | — | [code](../../crates/oculum/src/body.rs#L2472) · 3D view | — |
| Explore → Slice view | `explore-slice.jpg`<br>`iphone-se/easyanat/320-slice.jpg`<br>`iphone-se/easyanat/375-slice.jpg` | [code](../../crates/oculum/src/body.rs#L2476) · Slice view | — |
| Menu → Skeleton → Bones by region | `regions.jpg`<br>`tree-Bones.jpg` | [code](../../crates/oculum/src/body/tree.rs#L605) · Bones by region | — |
| Menu → Layers | `layers.jpg`<br>`tree-Layers.jpg` | [code](../../crates/oculum/src/body/tree.rs#L697) · Layers | — |
| Menu → Layers → Muscles expanded | `tree-scopes.jpg` | [partial](../../crates/oculum/src/body.rs#L48) · Muscles | — |
| Menu → Search for a scene | `search.jpg` | [code](../../crates/oculum/src/body.rs#L1331) · Search for a scene | — |
| Scene tools | `tools.jpg`<br>`iphone-se/easyanat/320-tools.jpg`<br>`iphone-se/easyanat/375-tools.jpg` | [code](../../crates/oculum/src/body.rs#L2807) · Scene tools | — |
| Scene tools → Dissect | — | [code](../../crates/oculum/src/body/menu.rs#L89) · Dissect | — |
| Scene tools → Recentre | — | [code](../../crates/oculum/src/body/menu.rs#L98) · Recentre on the front view | — |
| Scene bar → Add | `tree-add.jpg` | [code](../../crates/oculum/src/body.rs#L1329) · Add a structure | — |
| Scene bar → Compare | `compare.jpg` | [code](../../crates/oculum/src/body.rs#L1826) · Compare | — |
| Scene bar → Structures | `structure-list.jpg`<br>`tree-structures.jpg` | [code](../../crates/oculum/src/body.rs#L1842) · Structures in the scene | — |
| Scene bar → Layer dropdown | `tree-layer-dropdown.jpg` | [partial](../../crates/oculum/src/body.rs#L1842) · Structures in the scene | — |
| Light theme | `light.jpg` | gap | — |
| Inspector → Femur | `bone-inspector.jpg` | [partial](../../crates/oculum/src/body.rs#L1979) · Isolate the bone | — |
| Inspector → Femur → Landmarks | `landmarks.jpg` | [partial](../../crates/oculum/src/body.rs#L2022) · Landmarks in colour | — |
| Inspector → Isolate | `isolation.jpg` | [code](../../crates/oculum/src/body.rs#L1981) · Isolate | — |
| Inspector → L3 | — | [partial](../../crates/oculum/src/body.rs#L1979) · Isolate the bone | — |
| Inspector → Delete | — | [code](../../crates/oculum/src/body.rs#L1991) · Delete | — |
| Inspector → Hidden list | — | gap | — |
| Inspector → Right scapula → Fractures | `learning-pathology.jpg` | gap | — |
| Other | — | [code](../../crates/oculum/src/body.rs#L2501) · Other | — |
| Other → Credits and licences | — | [code](../../crates/oculum/src/body/menu.rs#L42) · Credits and licences | — |
| Offline | — | [code](../../crates/oculum/src/body/menu.rs#L36) · Offline | — |
| Sign in | — | gap | — |
| Library | — | [code](../../crates/oculum/src/body.rs#L2500) · Library | — |
| Library → Search | — | [code](../../crates/oculum/src/body/library.rs#L547) · Search the anatomy library | — |
| Library → Scapula → Card | — | [partial](../../crates/oculum/src/body/library.rs#L416) · 3D MODEL | — |
| Library → Scapula → Views | `imaging-library-views.jpg` | [partial](../../crates/oculum/src/body/library.rs#L420) · View in 3D | — |
| Library → Scapula → Related structures | — | [partial](../../crates/oculum/src/body/library.rs#L490) · RELATED ANATOMY | — |
| Layers → Scope → Scene | `tree-Scene.jpg` | [code](../../crates/oculum/src/body/tree.rs#L1057) · Scene | — |
| Layers → Scope → Region | `tree-Region.jpg` | [code](../../crates/oculum/src/body/tree.rs#L1057) · Region | — |
| Layers → Scope → Whole body | `tree-Whole-body.jpg` | [code](../../crates/oculum/src/body/tree.rs#L1057) · Whole body | — |
| Library → Available view → 3D | — | gap | — |
| Library → Available view → Osteology | — | gap | — |
| Library → Available view → Dissection | — | gap | — |
| Library → Available view → Slice | — | gap | — |
| Library → Available view → Radiograph | — | gap | — |
| Library → Scapula → Card → Clinical pearls | — | gap | — |
| Library → Scapula → Card → Applied anatomy | — | gap | — |
| Library → Scapula → Card → Fractures | — | gap | — |
| Library → Scapula → Card → Pitfalls | — | gap | — |
| Library → Scapula → Card → Associated injuries | — | gap | — |
| Library → Scapula → Card → Imaging | — | gap | — |
| Library → Scapula → Card → Landmarks | — | gap | — |
| Library → Scapula → Card → References | — | gap | — |
| Library → Scapula → Views → Left 3D | — | gap | — |
| Library → Scapula → Views → Right 3D | — | gap | — |
| Library → Scapula → Views → Imaging search | — | gap | — |
| Library → Scapula → Views → Bassett | — | gap | — |
| Library → Scapula → Views → PA radiograph | — | gap | — |
| Scene tools → Report an error | — | gap | — |
| Scene tools → Scene quiz | — | gap | — |
| Explore → Slice view → Axial | `explore-slice.jpg` | [code](../../crates/oculum/src/body/slice.rs#L56) · Axial | — |
| Explore → Slice view → Coronal | — | [code](../../crates/oculum/src/body/slice.rs#L56) · Coronal | — |
| Explore → Slice view → Sagittal | — | [code](../../crates/oculum/src/body/slice.rs#L56) · Sagittal | — |
| Other → Credits and licences → Model attribution | — | gap | — |
| Other → Credits and licences → Imaging sources | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Primary | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Elevation | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Depression | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Abduction | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Adduction | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Elevation in abduction | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Elevation in adduction | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Depression in abduction | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Depression in adduction | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Intorsion | — | gap | — |
| CNS → Orbit and eye movements → Gaze → Extorsion | — | gap | — |
| Menu → Systems | `iphone-se/easyanat/320-systems.jpg`<br>`iphone-se/easyanat/375-systems.jpg` | [code](../../crates/oculum/src/body/phone.rs#L482) · Systems | — |
| Guide → Tap a bone | `iphone-se/easyanat/375-last.jpg` | gap | — |
| Guide → Test yourself with quizzes | — | gap | — |
| Choose language | — | gap | — |

## Imaging

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Imaging | — | [code](../../crates/oculum/src/body.rs#L2495) · Imaging | — |
| Imaging → CT | — | [partial](../../crates/oculum/src/body.rs#L2193) · CT · regional studies | — |
| Imaging → CT → CAP | `imaging-ct-cap.jpg` | [partial](../../crates/oculum/src/body/volumes/points.rs#L6) · CT crop → Abdomen & pelvis | — |
| Imaging → CT → Parenchyma | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L27) · CT crop → Thorax | — |
| Imaging → CT → Facial skeleton → Cone beam CT | — | gap | — |
| Imaging → CT → Facial skeleton → Micro-CT | — | gap | — |
| Imaging → CT → Facial skeleton → Ear | — | gap | — |
| Imaging → CT → Brain → Circle of Willis | — | gap | — |
| Imaging → CT → Brain → Contrast-enhanced CT | — | gap | — |
| Imaging → CT → Lower limb CTA | — | gap | — |
| Imaging → MRI | — | [partial](../../crates/oculum/src/body.rs#L2194) · MRI · brain, abdomen and hip | — |
| Imaging → Chest X-ray | — | [partial](../../crates/oculum/src/body.rs#L2195) · X-ray · regional studies | — |
| Imaging → Search | — | gap | — |
| Imaging → Real sections | `imaging-real-sections.jpg` | gap | — |
| Imaging → Normal exams | `imaging-normal-exams.jpg` | gap | — |
| Imaging → Real sections → Axial | — | gap | — |
| Imaging → Real sections → Coronal | — | gap | — |
| Imaging → Real sections → Sagittal | — | gap | — |
| Imaging → Real sections → Fusion | — | gap | — |
| Imaging → Real sections → Fusion → Blend | — | gap | — |
| Imaging → Real sections → Fusion → Curtain | — | gap | — |
| Imaging → Real sections → Fusion → Toggle | — | gap | — |
| Imaging → MRI → Brain → T1 → Structures | — | gap | — |
| Imaging → MRI → Brain → T1 → Subdivisions | — | gap | — |
| Imaging → MRI → Brain → T1 → Tracts | — | gap | — |
| Imaging → MRI → Brain → T1 → Territories | — | gap | — |
| Imaging → CT → Facial skeleton → Cone beam CT → 3D view | — | gap | — |
| Imaging → CT → Facial skeleton → Micro-CT → 3D view | — | gap | — |
| Imaging → CT → Brain → Circle of Willis → 3D view | — | gap | — |
| Imaging → CT → Lower limb CTA → 3D view | — | gap | — |
| Imaging → MRI → Brain → TOF angio → 3D view | — | gap | — |
| Imaging → Real sections → Go to → Head | — | gap | — |
| Imaging → Real sections → Go to → Neck | — | gap | — |
| Imaging → Real sections → Go to → Thorax | — | gap | — |
| Imaging → Real sections → Go to → Abdomen | — | gap | — |
| Imaging → Real sections → Go to → Pelvis | — | gap | — |
| Imaging → Real sections → Go to → Thighs | — | gap | — |
| Imaging → Real sections → Go to → Knees | — | gap | — |
| Imaging → Real sections → Go to → Legs | — | gap | — |
| Imaging → Real sections → Go to → Feet | — | gap | — |
| Imaging → Real sections → Fusion → CT | `imaging-fusion.jpg` | gap | — |
| Imaging → Real sections → Fusion → T1 MRI | — | gap | — |
| Imaging → Real sections → Fusion → T2 MRI | — | gap | — |
| Imaging → MRI → Brain → T1 | `imaging-mri-brain.jpg` | [partial](../../crates/oculum/src/body/scans.rs#L20) · MRI → Brain (OASIS T1 template) | — |
| Imaging → MRI → Brain → TOF angio | — | gap | — |
| Imaging → MRI → Spine | — | gap | — |
| Imaging → MRI → Knee | — | gap | — |
| Imaging → MRI → Sequences | — | gap | — |
| Imaging → MRI → Sequences → T1 | `imaging-mri-sequences.jpg` | gap | — |
| Imaging → MRI → Sequences → T1 gadolinium | — | gap | — |
| Imaging → MRI → Sequences → T2 | — | gap | — |
| Imaging → MRI → Sequences → FLAIR | — | gap | — |
| Imaging → MRI → Sequences → Diffusion | — | gap | — |
| Imaging → MRI → Sequences → ADC | — | gap | — |
| Imaging → MRI → Sequences → SWI | — | gap | — |
| Imaging → MRI → Sequences → TOF | — | gap | — |
| Imaging → MRI → Sequences → The 3-step method | — | gap | — |
| Imaging → Chest X-ray → PA | `imaging-xray-pa.jpg` | [code](../../crates/oculum/src/body/radiograph/collection.rs#L23) · X-ray · regional studies → Chest → PA | — |
| Imaging → Chest X-ray → PA → Fissures | — | gap | — |
| Imaging → Chest X-ray → PA → Quiz | — | gap | — |
| Imaging → Chest X-ray → Lateral | — | [code](../../crates/oculum/src/body/radiograph/collection.rs#L34) · X-ray · regional studies → Chest → Lateral | — |
| Imaging → Chest X-ray → Lateral → Fissures | — | gap | — |
| Imaging → Chest X-ray → Lateral → Quiz | — | gap | — |

## Normal exams

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Imaging → Normal exams → Shoulder → MRI | — | gap | — |
| Imaging → Normal exams → Shoulder → CT arthrography | — | gap | — |
| Imaging → Normal exams → Elbow → MRI | — | gap | — |
| Imaging → Normal exams → Elbow → CT arthrography | — | gap | — |
| Imaging → Normal exams → Wrist and hand → MRI | — | gap | — |
| Imaging → Normal exams → Wrist and hand → CT arthrography | — | gap | — |
| Imaging → Normal exams → Cervical spine → MRI | — | gap | — |
| Imaging → Normal exams → Lumbar spine → MRI | — | gap | — |
| Imaging → Normal exams → Hip → MRI | — | [partial](../../crates/oculum/src/body/scans.rs#L47) · MRI → Right hip (regional example; normality not established) | — |
| Imaging → Normal exams → Hip → CT arthrography | — | gap | — |
| Imaging → Normal exams → Knee → MRI | `imaging-normal-knee.jpg` | gap | — |
| Imaging → Normal exams → Knee → CT arthrography | — | gap | — |
| Imaging → Normal exams → Leg → MRI | — | gap | — |
| Imaging → Normal exams → Ankle and foot → MRI | — | gap | — |
| Imaging → Normal exams → Ankle and foot → CT arthrography | — | gap | — |

## Regional scenes

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Imaging / 3D | `imaging-scenes-index.jpg` | [partial](../../crates/oculum/src/body/menu.rs#L34) · Other → Imaging / 3D (MR-Eye) | — |
| Other → Imaging / 3D → Brain → Deep nuclei | `imaging-scenes-deep-nuclei.jpg` | gap | — |
| Other → Imaging / 3D → Brain → ventricles | — | gap | — |
| Other → Imaging / 3D → Brain → medial temporal lobe | — | gap | — |
| Other → Imaging / 3D → Brain → brainstem | — | gap | — |
| Other → Imaging / 3D → Brain → circle of Willis | — | gap | — |
| Other → Imaging / 3D → Brain → internal carotids and M1 | — | gap | — |
| Other → Imaging / 3D → Neck → Jugular/carotid vessels | — | gap | — |
| Other → Imaging / 3D → Neck → left scalenes and carotids | — | gap | — |
| Other → Imaging / 3D → Shoulder → Left girdle | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L126) · CT crop only → Left shoulder | — |
| Other → Imaging / 3D → Shoulder → sternoclavicular joints | — | gap | — |
| Other → Imaging / 3D → Thorax → Carina and bronchi | — | gap | — |
| Other → Imaging / 3D → Thorax → great vessels | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L47) · CT crop only → Heart & great vessels | — |
| Other → Imaging / 3D → Thorax → lobes | — | gap | — |
| Other → Imaging / 3D → Thorax → heart chambers | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L47) · CT crop only → Heart & great vessels | — |
| Other → Imaging / 3D → Thorax → cervicothoracic outlet | — | gap | — |
| Other → Imaging / 3D → Thorax → pulmonary trunk division | — | gap | — |
| Other → Imaging / 3D → Abdomen → Liver segments | — | gap | — |
| Other → Imaging / 3D → Abdomen → pancreas/splenic vein | — | gap | — |
| Other → Imaging / 3D → Abdomen → renal compartments | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L159) · CT crop only → Kidneys & upper abdomen | — |
| Other → Imaging / 3D → Abdomen → aortomesenteric junction | — | gap | — |
| Other → Imaging / 3D → Abdomen → adrenals | — | gap | — |
| Other → Imaging / 3D → Abdomen → spleen/stomach | — | gap | — |
| Other → Imaging / 3D → Abdomen → hepatic veins | — | gap | — |
| Other → Imaging / 3D → Abdomen → coeliac and mesenteric origins | — | gap | — |
| Other → Imaging / 3D → Abdomen → portal confluence | — | gap | — |
| Other → Imaging / 3D → Abdomen → renal hila | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L159) · CT crop only → Kidneys & upper abdomen | — |
| Other → Imaging / 3D → Abdomen → iliopsoas/quadratus lumborum | — | gap | — |
| Other → Imaging / 3D → Abdomen → abdominal wall | — | gap | — |
| Other → Imaging / 3D → Spine → Cervical | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L85) · CT crop only → Cervical spine | — |
| Other → Imaging / 3D → Spine → thoracic | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L104) · CT crop only → Thoracolumbar spine | — |
| Other → Imaging / 3D → Spine → lumbosacral | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L104) · CT crop only → Thoracolumbar spine | — |
| Other → Imaging / 3D → Pelvis → Iliac vessels | — | gap | — |
| Other → Imaging / 3D → Pelvis → hips | — | [partial](../../crates/oculum/src/body/volumes/points.rs#L216) · CT crop only → Left hip | — |
| Other → Imaging / 3D → Pelvis → gluteal layers and trochanters | — | gap | — |
| Other → Imaging / 3D → Pelvis → bladder/prostate/seminal vesicles | — | gap | — |
| Other → Imaging / 3D → Knee → Cruciates | — | gap | — |
| Other → Imaging / 3D → Knee → menisci | — | gap | — |
| Other → Imaging / 3D → Knee → patella | — | gap | — |
| Other → Imaging / 3D → Knee → popliteal fossa | — | gap | — |
| Other → Imaging / 3D → Knee → extensor mechanism | — | gap | — |
| Other → Imaging / 3D → Knee → bony landmarks | — | gap | — |
| Other → Imaging / 3D → Leg → Left lower-leg arterial tree | — | gap | — |
| Other → Imaging / 3D → Ankle and foot → Ankle mortise | — | gap | — |
| Other → Imaging / 3D → Ankle and foot → hindfoot and midfoot | — | gap | — |
| Other → Imaging / 3D → Brain → Deep nuclei → About | — | gap | — |
| Other → Imaging / 3D → Brain → Deep nuclei → Quiz | — | gap | — |
| Other → Imaging / 3D → Brain → Deep nuclei → Reconstruction | — | gap | — |
| Other → Imaging / 3D → Brain → Deep nuclei → Anatomical model | — | gap | — |

## Dissection

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Dissection | `imaging-dissection-index.jpg` | [partial](../../crates/oculum/src/body.rs#L2199) · Historical atlas · Gray’s Anatomy | — |
| Other → Dissection → Labelled | — | gap | — |
| Other → Dissection → All | — | gap | — |
| Other → Dissection → Head and neck | — | gap | — |
| Other → Dissection → Upper limb | — | gap | — |
| Other → Dissection → Thorax | — | gap | — |
| Other → Dissection → Abdomen and pelvis | — | gap | — |
| Other → Dissection → Lower limb | — | gap | — |
| Other → Dissection → Back and spine | — | gap | — |
| Other → Dissection → Bassett 35-1 | `imaging-dissection-skull.jpg` | gap | — |
| Other → Dissection → Bassett 3-6 | `imaging-dissection-brainstem.jpg` | gap | — |
| Other → Dissection → Bassett 35-1 → Quiz | — | gap | — |
| Other → Dissection → Bassett 35-1 → Numbered drawing | — | gap | — |
| Other → Dissection → Filter → Annotated dissections | — | gap | — |
| Other → Dissection → Filter → Osteology | — | gap | — |
| Other → Dissection → Filter → Radiology | — | gap | — |
| Other → Dissection → Filter → Sections | — | gap | — |
| Other → Dissection → Filter → Dissection | — | gap | — |

## Voxels

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Vue Pixel | — | [code](../../crates/oculum/src/body/menu.rs#L35) · Voxel anatomy | — |
| Other → Vue Pixel → Knee | — | [partial](../../crates/oculum/src/body/voxels.rs#L23) · Left knee | — |
| Other → Vue Pixel → Brain | — | [partial](../../crates/oculum/src/body/voxels.rs#L22) · Brain | — |
| Other → Vue Pixel → Thorax | — | [partial](../../crates/oculum/src/body/voxels.rs#L20) · Thorax | — |
| Other → Vue Pixel → Lungs | — | [partial](../../crates/oculum/src/body/voxels.rs#L21) · Lungs | — |
| Other → Vue Pixel → Abdomen | — | [partial](../../crates/oculum/src/body/voxels.rs#L19) · Abdomen | — |
| Other → Vue Pixel → Skeleton | — | [partial](../../crates/oculum/src/body/voxels.rs#L24) · Skeleton | — |
| Other → Vue Pixel → Explore | — | [code](../../crates/oculum/src/body/voxels/ui.rs#L112) · Inspect | — |
| Other → Vue Pixel → Dig | — | [code](../../crates/oculum/src/body/voxels/ui.rs#L113) · Dig | — |
| Other → Vue Pixel → Cut | — | [code](../../crates/oculum/src/body/voxels/ui.rs#L114) · Cut | — |
| Other → Vue Pixel → Tour | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom | `learning-pixel-skeleton.jpg` | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Head and neck | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Chest | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Lumbar spine and pelvis | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Left → Shoulder and arm | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Left → Forearm and hand | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Left → Hip and thigh | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Left → Leg and foot | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Right → Shoulder and arm | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Right → Forearm and hand | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Right → Hip and thigh | — | gap | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Right → Leg and foot | — | gap | — |
| Other → Vue Pixel → Skeleton → Fractures | — | gap | — |
| Other → Vue Pixel → Knee → Cut | `imaging-pixel-knee.jpg`<br>`learning-pixel.jpg` | [partial](../../crates/oculum/src/body/voxels/ui.rs#L114) · Cut | — |

## Plate controls

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Plates | — | [partial](../../crates/oculum/src/body/menu.rs#L31) · Plates | — |
| Other → Plates → Discover | — | [partial](../../crates/oculum/src/body/plates.rs#L663) · Show labels | — |
| Other → Plates → Hidden names | — | [partial](../../crates/oculum/src/body/plates.rs#L665) · Hide labels | — |
| Other → Plates → Brain → Discover | — | gap | — |
| Other → Plates → Brain → Name it | — | gap | — |
| Other → Plates → Brain → Find it | — | gap | — |
| Other → Plates → Brain → Lobes | — | gap | — |
| Other → Plates → Brain → Gyri | — | gap | — |
| Other → Plates → Brain → Sulci | — | gap | — |
| Other → Plates → Brain → Essential | — | gap | — |
| Other → Plates → Brain → Detailed | — | gap | — |
| Other → Plates → Brain → MRI | — | gap | — |
| Other → Plates → Brain → Labels | — | gap | — |

## Plates

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Plates → Bones → Scapula anterior | `learning-bone-plate.jpg` | [partial](../../crates/oculum/src/body/plates.rs#L157) · Left arm bones | — |
| Other → Plates → Bones → Scapula posterior | — | [partial](../../crates/oculum/src/body/plates.rs#L157) · Left arm bones | — |
| Other → Plates → Bones → Scapula lateral | — | [partial](../../crates/oculum/src/body/plates.rs#L157) · Left arm bones | — |
| Other → Plates → Bones → Clavicle superior | — | gap | — |
| Other → Plates → Bones → Clavicle inferior | — | gap | — |
| Other → Plates → Bones → Humerus anterior | — | [partial](../../crates/oculum/src/body/plates.rs#L157) · Left arm bones | — |
| Other → Plates → Bones → Humerus posterior | — | [partial](../../crates/oculum/src/body/plates.rs#L157) · Left arm bones | — |
| Other → Plates → Bones → Forearm bones anterior | — | [partial](../../crates/oculum/src/body/plates.rs#L157) · Left arm bones | — |
| Other → Plates → Bones → Forearm bones posterior | — | [partial](../../crates/oculum/src/body/plates.rs#L157) · Left arm bones | — |
| Other → Plates → Bones → Hip bone lateral | — | gap | — |
| Other → Plates → Bones → Hip bone medial | — | gap | — |
| Other → Plates → Bones → Femur anterior | — | [partial](../../crates/oculum/src/body/plates.rs#L189) · Left leg bones | — |
| Other → Plates → Bones → Femur posterior | — | [partial](../../crates/oculum/src/body/plates.rs#L189) · Left leg bones | — |
| Other → Plates → Bones → Leg bones anterior | — | [partial](../../crates/oculum/src/body/plates.rs#L189) · Left leg bones | — |
| Other → Plates → Bones → Leg bones posterior | — | [partial](../../crates/oculum/src/body/plates.rs#L189) · Left leg bones | — |
| Other → Plates → Bones → Tibial plateau superior | — | gap | — |
| Other → Plates → Bones → Talus and calcaneus lateral | — | gap | — |
| Other → Plates → Bones → Talus and calcaneus medial | — | gap | — |
| Other → Plates → Bones → C1 superior | — | gap | — |
| Other → Plates → Bones → C5 superior | — | gap | — |
| Other → Plates → Bones → C2 left lateral | — | gap | — |
| Other → Plates → Bones → T8 left lateral | — | gap | — |
| Other → Plates → Bones → L3 superior | — | gap | — |
| Other → Plates → Bones → L3 left lateral | — | gap | — |
| Other → Plates → Bones → Sacrum anterior | — | gap | — |
| Other → Plates → Bones → Sacrum posterior | — | gap | — |
| Other → Plates → Muscles → Shoulder and axilla anterior 1 | — | gap | — |
| Other → Plates → Muscles → Shoulder and axilla anterior 2 | — | gap | — |
| Other → Plates → Muscles → Shoulder posterior | — | gap | — |
| Other → Plates → Muscles → Arm anterior | — | gap | — |
| Other → Plates → Muscles → Arm posterior | — | gap | — |
| Other → Plates → Muscles → Forearm anterior 1 | — | gap | — |
| Other → Plates → Muscles → Forearm anterior 2 | — | gap | — |
| Other → Plates → Muscles → Forearm posterior 1 | — | gap | — |
| Other → Plates → Muscles → Forearm posterior 2 | — | gap | — |
| Other → Plates → Muscles → Hip and thigh anterior 1 | — | [partial](../../crates/oculum/src/body/plates.rs#L196) · Anterior thigh | — |
| Other → Plates → Muscles → Hip and thigh anterior 2 | — | [partial](../../crates/oculum/src/body/plates.rs#L196) · Anterior thigh | — |
| Other → Plates → Muscles → Hip and thigh lateral | — | [partial](../../crates/oculum/src/body/plates.rs#L196) · Anterior thigh | — |
| Other → Plates → Muscles → Buttock and thigh posterior 1 | — | gap | — |
| Other → Plates → Muscles → Buttock and thigh posterior 2 | — | gap | — |
| Other → Plates → Muscles → Leg with dorsal foot anterior | — | gap | — |
| Other → Plates → Muscles → Leg lateral | — | gap | — |
| Other → Plates → Muscles → Leg posterior 1 | — | gap | — |
| Other → Plates → Muscles → Leg posterior 2 | — | gap | — |
| Other → Plates → Muscles → Sole | — | gap | — |
| Other → Plates → Arteries → Shoulder and arm anterior | — | [partial](../../crates/oculum/src/body/plates.rs#L170) · Left arm arteries | — |
| Other → Plates → Arteries → Forearm and hand anterior | — | gap | — |
| Other → Plates → Arteries → Hip and thigh anterior | — | gap | — |
| Other → Plates → Arteries → Leg and foot anterior | — | gap | — |
| Other → Plates → Arteries → Knee and leg posterior | — | gap | — |
| Other → Plates → Nerves → Shoulder and arm anterior | — | [partial](../../crates/oculum/src/body/plates.rs#L182) · Left arm nerves | — |
| Other → Plates → Nerves → Forearm and hand anterior | — | gap | — |
| Other → Plates → Nerves → Thigh and lumbar plexus anterior | — | gap | — |
| Other → Plates → Nerves → Buttock and sacral plexus posterior | — | gap | — |
| Other → Plates → Nerves → Leg and foot posterior | — | gap | — |
| Other → Plates → Nerves → Leg and foot anterior | — | gap | — |
| Other → Plates → Brain → Left lateral | `learning-brain-plate.jpg` | gap | — |
| Other → Plates → Brain → Right medial | — | gap | — |
| Other → Plates → Brain → Axial basal nuclei and internal capsule | `imaging-brain-plate.jpg` | gap | — |
| Other → Plates → Brain → Axial midbrain and hippocampi | — | gap | — |
| Other → Plates → Brain → Coronal anterior commissure and basal nuclei | — | gap | — |
| Other → Plates → Brain → Coronal thalamus and hippocampi | — | gap | — |
| Other → Plates → Brain → Sagittal basal nuclei hippocampus and amygdala | — | gap | — |

## Quiz

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Quiz | — | [code](../../crates/oculum/src/body/menu.rs#L29) · Quiz | — |
| Other → Quiz → Anatomy | — | [code](../../crates/oculum/src/body/menu.rs#L29) · Quiz | — |
| Other → Quiz → Imaging | — | [partial](../../crates/oculum/src/body/menu.rs#L30) · Other → Imaging quiz (orbital MRI) | — |
| Other → Quiz → Anatomy → Path | `learning-quiz-path.jpg` | [partial](../../crates/oculum/src/body/learning.rs#L1134) · Path | — |
| Other → Quiz → Anatomy → Daily | `learning-quiz-daily.jpg` | gap | — |
| Other → Quiz → Anatomy → Timed | `learning-quiz-timed.jpg` | gap | — |
| Other → Quiz → Anatomy → Free play | `learning-quiz-free.jpg` | [partial](../../crates/oculum/src/body/learning.rs#L671) · Free practice | — |
| Other → Quiz → Anatomy → Free play → Point to it | — | [partial](../../crates/oculum/src/body/learning.rs#L204) · Point to it | — |
| Other → Quiz → Anatomy → Free play → Type it | — | gap | — |
| Other → Quiz → Anatomy → Path → Discover | — | [partial](../../crates/oculum/src/body/learning.rs#L202) · Discover | — |
| Other → Quiz → Anatomy → Path → Practise | — | [partial](../../crates/oculum/src/body/learning.rs#L1101) · Practise · Name it | — |
| Other → Quiz → Anatomy → Path → Master | — | [partial](../../crates/oculum/src/body/learning.rs#L1106) · Master · Point to it | — |
| Other → Quiz → Anatomy → Path → Unit test | — | gap | — |
| Other → Quiz → Imaging → Path | `learning-quiz-imaging.jpg` | gap | — |
| Other → Quiz → Imaging → Free play | — | gap | — |
| Other → Quiz → Imaging → Free play → Name it | — | gap | — |
| Other → Quiz → Imaging → Free play → Find it | — | gap | — |

## Anatomy units

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Quiz → Anatomy → Path → Foundations → Major bones | — | gap | — |
| Other → Quiz → Anatomy → Path → Foundations → Upper limb | — | [partial](../../crates/oculum/src/body/learning/path.txt#L18) · Upper limb skeleton | — |
| Other → Quiz → Anatomy → Path → Foundations → Lower limb | — | [partial](../../crates/oculum/src/body/learning/path.txt#L26) · Pelvis & lower limb | — |
| Other → Quiz → Anatomy → Path → Foundations → Thorax and spine | — | [partial](../../crates/oculum/src/body/learning/path.txt#L13) · Rib cage | — |
| Other → Quiz → Anatomy → Path → Foundations → Individual vertebrae | — | [partial](../../crates/oculum/src/body/learning/path.txt#L6) · Vertebral column | — |
| Other → Quiz → Anatomy → Path → Foundations → Skull | — | [partial](../../crates/oculum/src/body/learning/path.txt#L1) · Skull & face | — |
| Other → Quiz → Anatomy → Path → Muscles → Upper limb | — | [partial](../../crates/oculum/src/body/learning/path.txt#L38) · Shoulder & arm muscles | — |
| Other → Quiz → Anatomy → Path → Muscles → Thigh and hip | — | [partial](../../crates/oculum/src/body/learning/path.txt#L55) · Hip, thigh & leg muscles | — |
| Other → Quiz → Anatomy → Path → Muscles → Leg and foot | — | [partial](../../crates/oculum/src/body/learning/path.txt#L55) · Hip, thigh & leg muscles | — |
| Other → Quiz → Anatomy → Path → Muscles → Trunk | — | [partial](../../crates/oculum/src/body/learning/path.txt#L66) · Trunk & pelvic floor | — |
| Other → Quiz → Anatomy → Path → Muscles → Head and neck | — | [partial](../../crates/oculum/src/body/learning/path.txt#L74) · Head & neck muscles | — |
| Other → Quiz → Anatomy → Path → Bone detail → Shoulder to arm | — | [partial](../../crates/oculum/src/body/learning/path.txt#L84) · Upper limb joints | — |
| Other → Quiz → Anatomy → Path → Bone detail → Elbow to hand | — | [partial](../../crates/oculum/src/body/learning/path.txt#L84) · Upper limb joints | — |
| Other → Quiz → Anatomy → Path → Bone detail → Pelvis to femur | — | [partial](../../crates/oculum/src/body/learning/path.txt#L100) · Hip, knee & ankle joints | — |
| Other → Quiz → Anatomy → Path → Bone detail → Knee to foot | — | [partial](../../crates/oculum/src/body/learning/path.txt#L100) · Hip, knee & ankle joints | — |
| Other → Quiz → Anatomy → Path → Bone detail → Spine and thorax | — | [partial](../../crates/oculum/src/body/learning/path.txt#L93) · Spine & pelvic ring | — |
| Other → Quiz → Anatomy → Path → Bone detail → Joints and ligaments | — | [partial](../../crates/oculum/src/body/learning/path.txt#L84) · Upper limb joints | — |
| Other → Quiz → Anatomy → Path → Vessels and nerves → Heart and central vessels | — | [partial](../../crates/oculum/src/body/learning/path.txt#L110) · Heart & central vessels | — |
| Other → Quiz → Anatomy → Path → Vessels and nerves → Limb vessels | — | [partial](../../crates/oculum/src/body/learning/path.txt#L118) · Arterial routes | — |
| Other → Quiz → Anatomy → Path → Vessels and nerves → Head/neck vessels | — | [partial](../../crates/oculum/src/body/learning/path.txt#L137) · Head & neck circulation | — |
| Other → Quiz → Anatomy → Path → Vessels and nerves → Limb and trunk nerves | — | [partial](../../crates/oculum/src/body/learning/path.txt#L158) · Peripheral nerve routes | — |
| Other → Quiz → Anatomy → Path → Neuro and organs → Brain | — | [partial](../../crates/oculum/src/body/learning/path.txt#L145) · Brain & spinal cord | — |
| Other → Quiz → Anatomy → Path → Neuro and organs → Cranial nerves and senses | — | [partial](../../crates/oculum/src/body/learning/path.txt#L171) · Cranial nerves & senses | — |
| Other → Quiz → Anatomy → Path → Neuro and organs → Thoracic and abdominal contents | — | [partial](../../crates/oculum/src/body/learning/path.txt#L179) · Breathing & lung segments | — |
| Other → Quiz → Anatomy → Path → Neuro and organs → Urinary/endocrine/lymphatic structures | — | [partial](../../crates/oculum/src/body/learning/path.txt#L196) · Urinary & reproductive systems | — |

## Quiz groups

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Quiz → Anatomy → Free play → Head/neck | — | gap | — |
| Other → Quiz → Anatomy → Free play → Spine/back | — | gap | — |
| Other → Quiz → Anatomy → Free play → Thorax/abdomen | — | gap | — |
| Other → Quiz → Anatomy → Free play → Shoulder/arm/elbow | — | gap | — |
| Other → Quiz → Anatomy → Free play → Forearm/wrist/hand | — | gap | — |
| Other → Quiz → Anatomy → Free play → Pelvis/hip | — | gap | — |
| Other → Quiz → Anatomy → Free play → Thigh/knee | — | gap | — |
| Other → Quiz → Anatomy → Free play → Leg/ankle/foot | — | gap | — |
| Other → Quiz → Anatomy → Free play → Whole skeleton | — | gap | — |
| Other → Quiz → Anatomy → Free play → Arteries | — | gap | — |
| Other → Quiz → Anatomy → Free play → Veins | — | gap | — |
| Other → Quiz → Anatomy → Free play → Nerves | — | gap | — |
| Other → Quiz → Anatomy → Free play → Brain/spinal cord | — | gap | — |
| Other → Quiz → Anatomy → Free play → Eye/ear | — | gap | — |
| Other → Quiz → Anatomy → Free play → Respiratory | — | gap | — |
| Other → Quiz → Anatomy → Free play → Digestive | — | gap | — |
| Other → Quiz → Anatomy → Free play → Urinary/genital | — | gap | — |
| Other → Quiz → Anatomy → Free play → Endocrine | — | gap | — |
| Other → Quiz → Anatomy → Free play → Lymphatic | — | gap | — |
| Other → Quiz → Anatomy → Free play → Joints/ligaments | — | gap | — |
| Other → Quiz → Anatomy → Timed → Bones | — | gap | — |
| Other → Quiz → Anatomy → Timed → Bony landmarks | — | gap | — |
| Other → Quiz → Anatomy → Timed → Muscles | — | gap | — |
| Other → Quiz → Anatomy → Timed → Heart/vessels | — | gap | — |
| Other → Quiz → Anatomy → Timed → Nervous system | — | gap | — |
| Other → Quiz → Anatomy → Timed → Organs | — | gap | — |
| Other → Quiz → Anatomy → Timed → Joints | — | gap | — |
| Other → Quiz → Imaging → Free play → CT | — | gap | — |
| Other → Quiz → Imaging → Free play → T1 MRI | — | gap | — |
| Other → Quiz → Imaging → Free play → TOF angiography | — | gap | — |
| Other → Quiz → Imaging → Free play → Spine MRI | — | gap | — |
| Other → Quiz → Imaging → Free play → Knee MRI | — | gap | — |
| Other → Quiz → Imaging → Free play → Shuffle all | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → Skeleton | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → Lung parenchyma | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → Cone beam CT | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → Micro-CT | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → Ear | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → Circle of Willis | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → Contrast CT | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → Lower-limb CTA | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Airways | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Lung segments | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Heart/mediastinum | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Arteries | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Veins | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Digestive tract | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Hepatopancreatic and splenic anatomy | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Kidneys/pelvis | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Glands | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Bones | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Spine | — | gap | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Muscles | — | gap | — |

## Imaging units

| Reference path or state | Reference | Static OCULUM | OCULUM QA |
|---|---|---|---|
| Other → Quiz → Imaging → Path → CAP CT → Heart and great vessels | — | gap | — |
| Other → Quiz → Imaging → Path → CAP CT → thoracic and neck veins | — | gap | — |
| Other → Quiz → Imaging → Path → CAP CT → lungs, bronchi and lobes | — | gap | — |
| Other → Quiz → Imaging → Path → CAP CT → lung segments | — | gap | — |
| Other → Quiz → Imaging → Path → CAP CT → chest wall | — | gap | — |
| Other → Quiz → Imaging → Path → CAP CT → solid organs | — | gap | — |
| Other → Quiz → Imaging → Path → CAP CT → digestive tract | — | gap | — |
| Other → Quiz → Imaging → Path → CAP CT → abdominal vessels | — | gap | — |
| Other → Quiz → Imaging → Path → CAP CT → pelvis, spine and muscles | — | gap | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → Axial skeleton and pelvis | — | gap | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → limb bones | — | gap | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → spine MRI | — | gap | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → knee MRI hard tissues | — | gap | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → knee MRI stabilizers | — | gap | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → knee MRI neurovascular/muscle anatomy | — | gap | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → lower-limb arteries | — | gap | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → petrous temporal bone and ear | — | gap | — |
| Other → Quiz → Imaging → Path → Brain MRI → Ventricles, brainstem and cerebellum | — | gap | — |
| Other → Quiz → Imaging → Path → Brain MRI → deep grey matter and diencephalon | — | gap | — |
| Other → Quiz → Imaging → Path → Brain MRI → lobes and gyri | — | gap | — |
| Other → Quiz → Imaging → Path → Brain MRI → arterial circle | — | gap | — |
| Other → Quiz → Imaging → Path → Brain MRI → white matter pathways | — | gap | — |
| Other → Quiz → Imaging → Path → Brain MRI → nuclear subdivisions | — | gap | — |

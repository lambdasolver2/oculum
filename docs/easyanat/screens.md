# Easy Anat navigation and screen evidence

**265 desktop and 14 phone reference captures.**
The 10 archived OCULUM phone images are listed separately below.

- GPU captures (prior build): 424 mapped, 298 unmapped.
- Imaging manifest: 72 of 75 studies passed, 3 failed.
- Separate reviewer QA: 0 passed, 0 failed, 0 blocked.

The [3D directory](3d-atlas.md) has 323 selectable paths under Explore → 3D view:
**242 code matches, 81 partial matches and 0 unmatched paths** in the static inventory.
Of the partial matches, **40 are illustrated sections**, not full 3D scenes.
58 of the 323 paths have assigned reference photos.
The separate local catalog contains 13 CT studies, 3 MRI studies,
11 X-rays and 48 historical Gray figures.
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

| Inventory | Rows | Photographed rows | Code | Partial | Gap | Rows with a QA pass | Rows with GPU captures (prior build) |
|---|---:|---:|---:|---:|---:|---:|---:|
| 3D · Skeleton | 35 | 2 | 29 | 6 | 0 | 0 | 33 |
| 3D · Muscles | 48 | 48 | 48 | 0 | 0 | 0 | 48 |
| 3D · Heart and vessels | 40 | 1 | 39 | 1 | 0 | 0 | 39 |
| 3D · CNS | 55 | 2 | 40 | 15 | 0 | 0 | 40 |
| 3D · PNS | 68 | 1 | 44 | 24 | 0 | 0 | 68 |
| 3D · Respiratory | 19 | 1 | 9 | 10 | 0 | 0 | 11 |
| 3D · Digestive | 29 | 1 | 11 | 18 | 0 | 0 | 18 |
| 3D · Urogenital | 25 | 1 | 18 | 7 | 0 | 0 | 18 |
| 3D · Endocrine | 4 | 1 | 4 | 0 | 0 | 0 | 4 |
| Layer switches | 18 | 0 | 18 | 0 | 0 | 0 | 18 |
| Layer groups | 112 | 0 | 91 | 0 | 21 | 0 | 0 |
| Menu states | 11 | 11 | 11 | 0 | 0 | 0 | 0 |
| Muscle views | 53 | 27 | 51 | 2 | 0 | 0 | 50 |
| Motion tabs | 35 | 35 | 35 | 0 | 0 | 0 | 35 |
| Motion steps | 123 | 123 | 0 | 23 | 100 | 0 | 0 |
| Motion controls | 8 | 8 | 3 | 0 | 5 | 0 | 0 |
| Workspace | 73 | 22 | 25 | 8 | 40 | 0 | 2 |
| Imaging | 63 | 7 | 3 | 18 | 42 | 0 | 0 |
| Normal exams | 15 | 1 | 0 | 2 | 13 | 0 | 0 |
| Regional scenes | 49 | 2 | 0 | 10 | 39 | 0 | 0 |
| Dissection | 18 | 3 | 0 | 1 | 17 | 0 | 0 |
| Voxels | 25 | 2 | 4 | 7 | 14 | 0 | 0 |
| Plate controls | 13 | 0 | 0 | 3 | 10 | 0 | 0 |
| Plates | 63 | 3 | 0 | 16 | 47 | 0 | 0 |
| Quiz | 17 | 5 | 2 | 7 | 8 | 0 | 0 |
| Anatomy units | 25 | 0 | 0 | 24 | 1 | 0 | 0 |
| Quiz groups | 54 | 0 | 0 | 0 | 54 | 0 | 0 |
| Imaging units | 23 | 0 | 0 | 0 | 23 | 0 | 0 |

## Direct GPU captures (prior build)

`--sweep .tmp/review/results.json` · 1024 × 640.
**722 validated captures**: 424 mapped to 384 rows;
298 valid but unmapped, 0 rejected,
0 failed, 0 pending.
279 of the 323 system paths have associated captures,
including 14 mapped using earlier titles.

The [driver](../../scripts/review.mjs) commands the [Rust scene loader](../../crates/oculum/src/body/review.rs)
directly. A filename means the loader reported a nonempty GPU ID buffer without unexpected
IDs and the screenshot matched its recorded SHA-256. These captures do **not** verify the
current build, click path, visual quality or parity with Easy Anat. The shared
[system tree](../../crates/oculum/src/body.rs) uses [skeleton](../../crates/oculum/src/body/tree.rs),
[muscle](../../crates/oculum/src/body/muscles.rs) and [organ](../../crates/oculum/src/body/systems.rs)
menus. Mappings use group and path, including explicit earlier titles shown beside
changed entries. Earlier titles may cover only part of the current topic.
Default muscle views share a capture with their scene. A category shares its first
motion's start pose, never an inferred chapter or phase. Both right-femur landmark
records are retained. Filenames are relative to the sweep manifest.

| Loader group | Mapped captures | No specific reference match |
|---|---:|---:|
| overview | 9 | 0 |
| skeleton | 32 | 0 |
| systems | 191 | 5 |
| muscles | 66 | 0 |
| movements | 105 | 0 |
| plates | 0 | 17 |
| orbit | 0 | 6 |
| regions | 0 | 8 |
| layers | 18 | 1 |
| concepts | 0 | 60 |
| landmarks | 3 | 201 |

<details><summary>Unmapped captures (no reference credit)</summary>

| Group | Recorded title | File |
|---|---|---|
| systems | CNS / Ear and hearing / External ear | `0115-systems-cns-ear-and-hearing-external-ear.jpg` |
| systems | CNS / Ear and hearing / Auditory tubes | `0117-systems-cns-ear-and-hearing-auditory-tubes.jpg` |
| systems | CNS / Ear and hearing / Cochlear nuclei | `0120-systems-cns-ear-and-hearing-cochlear-nuclei.jpg` |
| systems | PNS / Cutaneous nerves | `0124-systems-pns-cutaneous-nerves.jpg` |
| systems | Urogenital / Kidney structure / Renal pelvis | `0231-systems-urogenital-kidney-structure-renal-pelvis.jpg` |
| plates | Head & neck / Facial skeleton | `0408-plates-head-neck-facial-skeleton.jpg` |
| plates | Head & neck / Muscles of chewing | `0409-plates-head-neck-muscles-of-chewing.jpg` |
| plates | Head & neck / Left brainstem | `0410-plates-head-neck-left-brainstem.jpg` |
| plates | Thorax / Heart & outflow | `0411-plates-thorax-heart-outflow.jpg` |
| plates | Thorax / Aortic arch | `0412-plates-thorax-aortic-arch.jpg` |
| plates | Thorax / Lung lobes | `0413-plates-thorax-lung-lobes.jpg` |
| plates | Thorax / Airway branches | `0414-plates-thorax-airway-branches.jpg` |
| plates | Abdomen & pelvis / Upper digestion | `0415-plates-abdomen-pelvis-upper-digestion.jpg` |
| plates | Abdomen & pelvis / Large intestine | `0416-plates-abdomen-pelvis-large-intestine.jpg` |
| plates | Abdomen & pelvis / Urinary tract | `0417-plates-abdomen-pelvis-urinary-tract.jpg` |
| plates | Abdomen & pelvis / Pelvic ring | `0418-plates-abdomen-pelvis-pelvic-ring.jpg` |
| plates | Upper limb / Left arm bones | `0419-plates-upper-limb-left-arm-bones.jpg` |
| plates | Upper limb / Left arm arteries | `0420-plates-upper-limb-left-arm-arteries.jpg` |
| plates | Upper limb / Left arm nerves | `0421-plates-upper-limb-left-arm-nerves.jpg` |
| plates | Lower limb / Left leg bones | `0422-plates-lower-limb-left-leg-bones.jpg` |
| plates | Lower limb / Anterior thigh | `0423-plates-lower-limb-anterior-thigh.jpg` |
| plates | Lower limb / Left foot | `0424-plates-lower-limb-left-foot.jpg` |
| orbit | Eye muscles | `0425-orbit-eye-muscles.jpg` |
| orbit | Orbital blood supply | `0426-orbit-orbital-blood-supply.jpg` |
| orbit | Motor & sensory nerves | `0427-orbit-motor-sensory-nerves.jpg` |
| orbit | Both eyes → chiasm | `0428-orbit-both-eyes-chiasm.jpg` |
| orbit | MR male | `0429-orbit-mr-male.jpg` |
| orbit | MR female | `0430-orbit-mr-female.jpg` |
| regions | Whole body | `0431-regions-whole-body.jpg` |
| regions | Head | `0432-regions-head.jpg` |
| regions | Neck | `0433-regions-neck.jpg` |
| regions | Thorax | `0434-regions-thorax.jpg` |
| regions | Abdomen | `0435-regions-abdomen.jpg` |
| regions | Pelvis | `0436-regions-pelvis.jpg` |
| regions | Upper limbs | `0437-regions-upper-limbs.jpg` |
| regions | Lower limbs | `0438-regions-lower-limbs.jpg` |
| layers | Surface | `0453-layers-surface.jpg` |
| concepts | adrenal gland | `0458-concepts-adrenal-gland.jpg` |
| concepts | arterial trunk | `0459-concepts-arterial-trunk.jpg` |
| concepts | basilar artery | `0460-concepts-basilar-artery.jpg` |
| concepts | brain | `0461-concepts-brain.jpg` |
| concepts | brainstem | `0462-concepts-brainstem.jpg` |
| concepts | branch of cranial nerve | `0463-concepts-branch-of-cranial-nerve.jpg` |
| concepts | branch of ophthalmic nerve | `0464-concepts-branch-of-ophthalmic-nerve.jpg` |
| concepts | branch of trigeminal nerve | `0465-concepts-branch-of-trigeminal-nerve.jpg` |
| concepts | cardiac vein | `0466-concepts-cardiac-vein.jpg` |
| concepts | carpal bone | `0467-concepts-carpal-bone.jpg` |
| concepts | celiac artery | `0468-concepts-celiac-artery.jpg` |
| concepts | cerebellum | `0469-concepts-cerebellum.jpg` |
| concepts | ciliary ganglion | `0470-concepts-ciliary-ganglion.jpg` |
| concepts | coronary artery | `0471-concepts-coronary-artery.jpg` |
| concepts | extra-ocular muscle | `0472-concepts-extra-ocular-muscle.jpg` |
| concepts | gluteal muscle | `0473-concepts-gluteal-muscle.jpg` |
| concepts | heart | `0474-concepts-heart.jpg` |
| concepts | hepatic portal vein | `0475-concepts-hepatic-portal-vein.jpg` |
| concepts | hip bone | `0476-concepts-hip-bone.jpg` |
| concepts | hypothalamus | `0477-concepts-hypothalamus.jpg` |
| concepts | intervertebral disk | `0478-concepts-intervertebral-disk.jpg` |
| concepts | kidney | `0479-concepts-kidney.jpg` |
| concepts | left lung | `0480-concepts-left-lung.jpg` |
| concepts | left side of heart | `0481-concepts-left-side-of-heart.jpg` |
| concepts | liver | `0482-concepts-liver.jpg` |
| concepts | muscle of foot | `0483-concepts-muscle-of-foot.jpg` |
| concepts | muscle of forearm | `0484-concepts-muscle-of-forearm.jpg` |
| concepts | muscle of hand | `0485-concepts-muscle-of-hand.jpg` |
| concepts | muscle of head | `0486-concepts-muscle-of-head.jpg` |
| concepts | muscle of leg | `0487-concepts-muscle-of-leg.jpg` |
| concepts | muscle of neck | `0488-concepts-muscle-of-neck.jpg` |
| concepts | muscle of shoulder | `0489-concepts-muscle-of-shoulder.jpg` |
| concepts | muscle of thigh | `0490-concepts-muscle-of-thigh.jpg` |
| concepts | muscle of vertebral column | `0491-concepts-muscle-of-vertebral-column.jpg` |
| concepts | optic chiasm | `0492-concepts-optic-chiasm.jpg` |
| concepts | pancreas | `0493-concepts-pancreas.jpg` |
| concepts | pelvis | `0494-concepts-pelvis.jpg` |
| concepts | pineal body | `0495-concepts-pineal-body.jpg` |
| concepts | pituitary gland | `0496-concepts-pituitary-gland.jpg` |
| concepts | prostate | `0497-concepts-prostate.jpg` |
| concepts | respiratory system | `0498-concepts-respiratory-system.jpg` |
| concepts | rib cage | `0499-concepts-rib-cage.jpg` |
| concepts | right lung | `0500-concepts-right-lung.jpg` |
| concepts | right side of heart | `0501-concepts-right-side-of-heart.jpg` |
| concepts | segment of bronchial tree | `0502-concepts-segment-of-bronchial-tree.jpg` |
| concepts | segment of cerebral hemisphere | `0503-concepts-segment-of-cerebral-hemisphere.jpg` |
| concepts | skull | `0504-concepts-skull.jpg` |
| concepts | spleen | `0505-concepts-spleen.jpg` |
| concepts | stomach | `0506-concepts-stomach.jpg` |
| concepts | superior mesenteric artery | `0507-concepts-superior-mesenteric-artery.jpg` |
| concepts | tarsal bone | `0508-concepts-tarsal-bone.jpg` |
| concepts | testis | `0509-concepts-testis.jpg` |
| concepts | thymus | `0510-concepts-thymus.jpg` |
| concepts | tooth | `0511-concepts-tooth.jpg` |
| concepts | trachea | `0512-concepts-trachea.jpg` |
| concepts | ureter | `0513-concepts-ureter.jpg` |
| concepts | urinary bladder | `0514-concepts-urinary-bladder.jpg` |
| concepts | venous trunk | `0515-concepts-venous-trunk.jpg` |
| concepts | vertebral column | `0516-concepts-vertebral-column.jpg` |
| concepts | zone of small intestine | `0517-concepts-zone-of-small-intestine.jpg` |
| landmarks | Left femur | `0518-landmarks-left-femur.jpg` |
| landmarks | Left fifth metatarsal bone | `0520-landmarks-left-fifth-metatarsal-bone.jpg` |
| landmarks | Right fifth metatarsal bone | `0521-landmarks-right-fifth-metatarsal-bone.jpg` |
| landmarks | Left first metatarsal bone | `0522-landmarks-left-first-metatarsal-bone.jpg` |
| landmarks | Right first metatarsal bone | `0523-landmarks-right-first-metatarsal-bone.jpg` |
| landmarks | Left fourth metatarsal bone | `0524-landmarks-left-fourth-metatarsal-bone.jpg` |
| landmarks | Right fourth metatarsal bone | `0525-landmarks-right-fourth-metatarsal-bone.jpg` |
| landmarks | Left second metatarsal bone | `0526-landmarks-left-second-metatarsal-bone.jpg` |
| landmarks | Right second metatarsal bone | `0527-landmarks-right-second-metatarsal-bone.jpg` |
| landmarks | Left third metatarsal bone | `0528-landmarks-left-third-metatarsal-bone.jpg` |
| landmarks | Right third metatarsal bone | `0529-landmarks-right-third-metatarsal-bone.jpg` |
| landmarks | Left distal phalanx of fifth finger of foot | `0530-landmarks-left-distal-phalanx-of-fifth-finger-of-foot.jpg` |
| landmarks | Right distal phalanx of fifth finger of foot | `0531-landmarks-right-distal-phalanx-of-fifth-finger-of-foot.jpg` |
| landmarks | Left distal phalanx of first finger of foot | `0532-landmarks-left-distal-phalanx-of-first-finger-of-foot.jpg` |
| landmarks | Right distal phalanx of first finger of foot | `0533-landmarks-right-distal-phalanx-of-first-finger-of-foot.jpg` |
| landmarks | Left distal phalanx of fourth finger of foot | `0534-landmarks-left-distal-phalanx-of-fourth-finger-of-foot.jpg` |
| landmarks | Right distal phalanx of fourth finger of foot | `0535-landmarks-right-distal-phalanx-of-fourth-finger-of-foot.jpg` |
| landmarks | Left distal phalanx of second finger of foot | `0536-landmarks-left-distal-phalanx-of-second-finger-of-foot.jpg` |
| landmarks | Right distal phalanx of second finger of foot | `0537-landmarks-right-distal-phalanx-of-second-finger-of-foot.jpg` |
| landmarks | Left distal phalanx of third finger of foot | `0538-landmarks-left-distal-phalanx-of-third-finger-of-foot.jpg` |
| landmarks | Right distal phalanx of third finger of foot | `0539-landmarks-right-distal-phalanx-of-third-finger-of-foot.jpg` |
| landmarks | Left middle phalanx of fifth finger of foot | `0540-landmarks-left-middle-phalanx-of-fifth-finger-of-foot.jpg` |
| landmarks | Right middle phalanx of fifth finger of foot | `0541-landmarks-right-middle-phalanx-of-fifth-finger-of-foot.jpg` |
| landmarks | Left middle phalanx of fourth finger of foot | `0542-landmarks-left-middle-phalanx-of-fourth-finger-of-foot.jpg` |
| landmarks | Right middle phalanx of fourth finger of foot | `0543-landmarks-right-middle-phalanx-of-fourth-finger-of-foot.jpg` |
| landmarks | Left middle phalanx of second finger of foot | `0544-landmarks-left-middle-phalanx-of-second-finger-of-foot.jpg` |
| landmarks | Right middle phalanx of second finger of foot | `0545-landmarks-right-middle-phalanx-of-second-finger-of-foot.jpg` |
| landmarks | Left middle phalanx of third finger of foot | `0546-landmarks-left-middle-phalanx-of-third-finger-of-foot.jpg` |
| landmarks | Right middle phalanx of third finger of foot | `0547-landmarks-right-middle-phalanx-of-third-finger-of-foot.jpg` |
| landmarks | Left proximal phalanx of fifth finger of foot | `0548-landmarks-left-proximal-phalanx-of-fifth-finger-of-foot.jpg` |
| landmarks | Right proximal phalanx of fifth finger of foot | `0549-landmarks-right-proximal-phalanx-of-fifth-finger-of-foot.jpg` |
| landmarks | Left proximal phalanx of first finger of foot | `0550-landmarks-left-proximal-phalanx-of-first-finger-of-foot.jpg` |
| landmarks | Right proximal phalanx of first finger of foot | `0551-landmarks-right-proximal-phalanx-of-first-finger-of-foot.jpg` |
| landmarks | Left proximal phalanx of fourth finger of foot | `0552-landmarks-left-proximal-phalanx-of-fourth-finger-of-foot.jpg` |
| landmarks | Right proximal phalanx of fourth finger of foot | `0553-landmarks-right-proximal-phalanx-of-fourth-finger-of-foot.jpg` |
| landmarks | Left proximal phalanx of second finger of foot | `0554-landmarks-left-proximal-phalanx-of-second-finger-of-foot.jpg` |
| landmarks | Right proximal phalanx of second finger of foot | `0555-landmarks-right-proximal-phalanx-of-second-finger-of-foot.jpg` |
| landmarks | Left proximal phalanx of third finger of foot | `0556-landmarks-left-proximal-phalanx-of-third-finger-of-foot.jpg` |
| landmarks | Right proximal phalanx of third finger of foot | `0557-landmarks-right-proximal-phalanx-of-third-finger-of-foot.jpg` |
| landmarks | Left sesamoid bones of foot | `0558-landmarks-left-sesamoid-bones-of-foot.jpg` |
| landmarks | Right sesamoid bones of foot | `0559-landmarks-right-sesamoid-bones-of-foot.jpg` |
| landmarks | Left calcaneus | `0560-landmarks-left-calcaneus.jpg` |
| landmarks | Right calcaneus | `0561-landmarks-right-calcaneus.jpg` |
| landmarks | Left cuboid bone | `0562-landmarks-left-cuboid-bone.jpg` |
| landmarks | Right cuboid bone | `0563-landmarks-right-cuboid-bone.jpg` |
| landmarks | Left intermediate cuneiform bone | `0564-landmarks-left-intermediate-cuneiform-bone.jpg` |
| landmarks | Right intermediate cuneiform bone | `0565-landmarks-right-intermediate-cuneiform-bone.jpg` |
| landmarks | Left lateral cuneiform bone | `0566-landmarks-left-lateral-cuneiform-bone.jpg` |
| landmarks | Right lateral cuneiform bone | `0567-landmarks-right-lateral-cuneiform-bone.jpg` |
| landmarks | Left medial cuneiform bone | `0568-landmarks-left-medial-cuneiform-bone.jpg` |
| landmarks | Right medial cuneiform bone | `0569-landmarks-right-medial-cuneiform-bone.jpg` |
| landmarks | Left navicular bone | `0570-landmarks-left-navicular-bone.jpg` |
| landmarks | Right navicular bone | `0571-landmarks-right-navicular-bone.jpg` |
| landmarks | Left talus | `0572-landmarks-left-talus.jpg` |
| landmarks | Right talus | `0573-landmarks-right-talus.jpg` |
| landmarks | Left femur | `0574-landmarks-left-femur.jpg` |
| landmarks | Left fibula | `0576-landmarks-left-fibula.jpg` |
| landmarks | Right fibula | `0577-landmarks-right-fibula.jpg` |
| landmarks | Left patella | `0578-landmarks-left-patella.jpg` |
| landmarks | Right patella | `0579-landmarks-right-patella.jpg` |
| landmarks | Left tibia | `0580-landmarks-left-tibia.jpg` |
| landmarks | Right tibia | `0581-landmarks-right-tibia.jpg` |
| landmarks | Left hip bone | `0582-landmarks-left-hip-bone.jpg` |
| landmarks | Right hip bone | `0583-landmarks-right-hip-bone.jpg` |
| landmarks | Left capitate bone | `0584-landmarks-left-capitate-bone.jpg` |
| landmarks | Right capitate bone | `0585-landmarks-right-capitate-bone.jpg` |
| landmarks | Left distal phalanx of fifth finger of hand | `0586-landmarks-left-distal-phalanx-of-fifth-finger-of-hand.jpg` |
| landmarks | Right distal phalanx of fifth finger of hand | `0587-landmarks-right-distal-phalanx-of-fifth-finger-of-hand.jpg` |
| landmarks | Left distal phalanx of first finger of hand | `0588-landmarks-left-distal-phalanx-of-first-finger-of-hand.jpg` |
| landmarks | Right distal phalanx of first finger of hand | `0589-landmarks-right-distal-phalanx-of-first-finger-of-hand.jpg` |
| landmarks | Left distal phalanx of fourth finger of hand | `0590-landmarks-left-distal-phalanx-of-fourth-finger-of-hand.jpg` |
| landmarks | Right distal phalanx of fourth finger of hand | `0591-landmarks-right-distal-phalanx-of-fourth-finger-of-hand.jpg` |
| landmarks | Left distal phalanx of second finger of hand | `0592-landmarks-left-distal-phalanx-of-second-finger-of-hand.jpg` |
| landmarks | Right distal phalanx of second finger of hand | `0593-landmarks-right-distal-phalanx-of-second-finger-of-hand.jpg` |
| landmarks | Left distal phalanx of third finger of hand | `0594-landmarks-left-distal-phalanx-of-third-finger-of-hand.jpg` |
| landmarks | Right distal phalanx of third finger of hand | `0595-landmarks-right-distal-phalanx-of-third-finger-of-hand.jpg` |
| landmarks | Left fifth metacarpal bone | `0596-landmarks-left-fifth-metacarpal-bone.jpg` |
| landmarks | Right fifth metacarpal bone | `0597-landmarks-right-fifth-metacarpal-bone.jpg` |
| landmarks | Left first metacarpal bone | `0598-landmarks-left-first-metacarpal-bone.jpg` |
| landmarks | Right first metacarpal bone | `0599-landmarks-right-first-metacarpal-bone.jpg` |
| landmarks | Left fourth metacarpal bone | `0600-landmarks-left-fourth-metacarpal-bone.jpg` |
| landmarks | Right fourth metacarpal bone | `0601-landmarks-right-fourth-metacarpal-bone.jpg` |
| landmarks | Left hamate bone | `0602-landmarks-left-hamate-bone.jpg` |
| landmarks | Right hamate bone | `0603-landmarks-right-hamate-bone.jpg` |
| landmarks | Left humerus | `0604-landmarks-left-humerus.jpg` |
| landmarks | Right humerus | `0605-landmarks-right-humerus.jpg` |
| landmarks | Left lunate bone | `0606-landmarks-left-lunate-bone.jpg` |
| landmarks | Right lunate bone | `0607-landmarks-right-lunate-bone.jpg` |
| landmarks | Left middle phalanx of fifth finger of hand | `0608-landmarks-left-middle-phalanx-of-fifth-finger-of-hand.jpg` |
| landmarks | Right middle phalanx of fifth finger of hand | `0609-landmarks-right-middle-phalanx-of-fifth-finger-of-hand.jpg` |
| landmarks | Left middle phalanx of fourth finger of hand | `0610-landmarks-left-middle-phalanx-of-fourth-finger-of-hand.jpg` |
| landmarks | Right middle phalanx of fourth finger of hand | `0611-landmarks-right-middle-phalanx-of-fourth-finger-of-hand.jpg` |
| landmarks | Left middle phalanx of second finger of hand | `0612-landmarks-left-middle-phalanx-of-second-finger-of-hand.jpg` |
| landmarks | Right middle phalanx of second finger of hand | `0613-landmarks-right-middle-phalanx-of-second-finger-of-hand.jpg` |
| landmarks | Left middle phalanx of third finger of hand | `0614-landmarks-left-middle-phalanx-of-third-finger-of-hand.jpg` |
| landmarks | Right middle phalanx of third finger of hand | `0615-landmarks-right-middle-phalanx-of-third-finger-of-hand.jpg` |
| landmarks | Left pisiform bone | `0616-landmarks-left-pisiform-bone.jpg` |
| landmarks | Right pisiform bone | `0617-landmarks-right-pisiform-bone.jpg` |
| landmarks | Left proximal phalanx of fifth finger of hand | `0618-landmarks-left-proximal-phalanx-of-fifth-finger-of-hand.jpg` |
| landmarks | Right proximal phalanx of fifth finger of hand | `0619-landmarks-right-proximal-phalanx-of-fifth-finger-of-hand.jpg` |
| landmarks | Left proximal phalanx of first finger of hand | `0620-landmarks-left-proximal-phalanx-of-first-finger-of-hand.jpg` |
| landmarks | Right proximal phalanx of first finger of hand | `0621-landmarks-right-proximal-phalanx-of-first-finger-of-hand.jpg` |
| landmarks | Left proximal phalanx of fourth finger of hand | `0622-landmarks-left-proximal-phalanx-of-fourth-finger-of-hand.jpg` |
| landmarks | Right proximal phalanx of fourth finger of hand | `0623-landmarks-right-proximal-phalanx-of-fourth-finger-of-hand.jpg` |
| landmarks | Left proximal phalanx of second finger of hand | `0624-landmarks-left-proximal-phalanx-of-second-finger-of-hand.jpg` |
| landmarks | Right proximal phalanx of second finger of hand | `0625-landmarks-right-proximal-phalanx-of-second-finger-of-hand.jpg` |
| landmarks | Left proximal phalanx of third finger of hand | `0626-landmarks-left-proximal-phalanx-of-third-finger-of-hand.jpg` |
| landmarks | Right proximal phalanx of third finger of hand | `0627-landmarks-right-proximal-phalanx-of-third-finger-of-hand.jpg` |
| landmarks | Left radius | `0628-landmarks-left-radius.jpg` |
| landmarks | Right radius | `0629-landmarks-right-radius.jpg` |
| landmarks | Left scaphoid bone | `0630-landmarks-left-scaphoid-bone.jpg` |
| landmarks | Right scaphoid bone | `0631-landmarks-right-scaphoid-bone.jpg` |
| landmarks | Left second metacarpal bone | `0632-landmarks-left-second-metacarpal-bone.jpg` |
| landmarks | Right second metacarpal bone | `0633-landmarks-right-second-metacarpal-bone.jpg` |
| landmarks | Left third metacarpal bone | `0634-landmarks-left-third-metacarpal-bone.jpg` |
| landmarks | Right third metacarpal bone | `0635-landmarks-right-third-metacarpal-bone.jpg` |
| landmarks | Left trapezium bone | `0636-landmarks-left-trapezium-bone.jpg` |
| landmarks | Right trapezium bone | `0637-landmarks-right-trapezium-bone.jpg` |
| landmarks | Left trapezoid bone | `0638-landmarks-left-trapezoid-bone.jpg` |
| landmarks | Right trapezoid bone | `0639-landmarks-right-trapezoid-bone.jpg` |
| landmarks | Left triquetrum bone | `0640-landmarks-left-triquetrum-bone.jpg` |
| landmarks | Right triquetrum bone | `0641-landmarks-right-triquetrum-bone.jpg` |
| landmarks | Left ulna | `0642-landmarks-left-ulna.jpg` |
| landmarks | Right ulna | `0643-landmarks-right-ulna.jpg` |
| landmarks | Left clavicle | `0644-landmarks-left-clavicle.jpg` |
| landmarks | Right clavicle | `0645-landmarks-right-clavicle.jpg` |
| landmarks | Left scapula | `0646-landmarks-left-scapula.jpg` |
| landmarks | Right scapula | `0647-landmarks-right-scapula.jpg` |
| landmarks | Frontal bone | `0648-landmarks-frontal-bone.jpg` |
| landmarks | Left inferior nasal concha bone | `0649-landmarks-left-inferior-nasal-concha-bone.jpg` |
| landmarks | Right inferior nasal concha bone | `0650-landmarks-right-inferior-nasal-concha-bone.jpg` |
| landmarks | Left lacrimal bone | `0651-landmarks-left-lacrimal-bone.jpg` |
| landmarks | Right lacrimal bone | `0652-landmarks-right-lacrimal-bone.jpg` |
| landmarks | Left maxilla | `0653-landmarks-left-maxilla.jpg` |
| landmarks | Right maxilla | `0654-landmarks-right-maxilla.jpg` |
| landmarks | Left nasal bone | `0655-landmarks-left-nasal-bone.jpg` |
| landmarks | Right nasal bone | `0656-landmarks-right-nasal-bone.jpg` |
| landmarks | Occipital bone | `0657-landmarks-occipital-bone.jpg` |
| landmarks | Left palatine bone | `0658-landmarks-left-palatine-bone.jpg` |
| landmarks | Right palatine bone | `0659-landmarks-right-palatine-bone.jpg` |
| landmarks | Left parietal bone | `0660-landmarks-left-parietal-bone.jpg` |
| landmarks | Right parietal bone | `0661-landmarks-right-parietal-bone.jpg` |
| landmarks | Sphenoid bone | `0662-landmarks-sphenoid-bone.jpg` |
| landmarks | Left temporal bone | `0663-landmarks-left-temporal-bone.jpg` |
| landmarks | Right temporal bone | `0664-landmarks-right-temporal-bone.jpg` |
| landmarks | Vomer | `0665-landmarks-vomer.jpg` |
| landmarks | Left zygomatic bone | `0666-landmarks-left-zygomatic-bone.jpg` |
| landmarks | Right zygomatic bone | `0667-landmarks-right-zygomatic-bone.jpg` |
| landmarks | Mandible | `0668-landmarks-mandible.jpg` |
| landmarks | Left eighth rib | `0669-landmarks-left-eighth-rib.jpg` |
| landmarks | Right eighth rib | `0670-landmarks-right-eighth-rib.jpg` |
| landmarks | Left eleventh rib | `0671-landmarks-left-eleventh-rib.jpg` |
| landmarks | Right eleventh rib | `0672-landmarks-right-eleventh-rib.jpg` |
| landmarks | Left twelfth rib | `0673-landmarks-left-twelfth-rib.jpg` |
| landmarks | Right twelfth rib | `0674-landmarks-right-twelfth-rib.jpg` |
| landmarks | Left ninth rib | `0675-landmarks-left-ninth-rib.jpg` |
| landmarks | Right ninth rib | `0676-landmarks-right-ninth-rib.jpg` |
| landmarks | Left tenth rib | `0677-landmarks-left-tenth-rib.jpg` |
| landmarks | Right tenth rib | `0678-landmarks-right-tenth-rib.jpg` |
| landmarks | Left fifth rib | `0679-landmarks-left-fifth-rib.jpg` |
| landmarks | Right fifth rib | `0680-landmarks-right-fifth-rib.jpg` |
| landmarks | Left first rib | `0681-landmarks-left-first-rib.jpg` |
| landmarks | Right first rib | `0682-landmarks-right-first-rib.jpg` |
| landmarks | Left fourth rib | `0683-landmarks-left-fourth-rib.jpg` |
| landmarks | Right fourth rib | `0684-landmarks-right-fourth-rib.jpg` |
| landmarks | Left second rib | `0685-landmarks-left-second-rib.jpg` |
| landmarks | Right second rib | `0686-landmarks-right-second-rib.jpg` |
| landmarks | Left seventh rib | `0687-landmarks-left-seventh-rib.jpg` |
| landmarks | Right seventh rib | `0688-landmarks-right-seventh-rib.jpg` |
| landmarks | Left sixth rib | `0689-landmarks-left-sixth-rib.jpg` |
| landmarks | Right sixth rib | `0690-landmarks-right-sixth-rib.jpg` |
| landmarks | Left third rib | `0691-landmarks-left-third-rib.jpg` |
| landmarks | Right third rib | `0692-landmarks-right-third-rib.jpg` |
| landmarks | Body of sternum | `0693-landmarks-body-of-sternum.jpg` |
| landmarks | Manubrium of sternum | `0694-landmarks-manubrium-of-sternum.jpg` |
| landmarks | Xiphoid process | `0695-landmarks-xiphoid-process.jpg` |
| landmarks | Atlas (C1) | `0696-landmarks-atlas-c1.jpg` |
| landmarks | Axis (C2) | `0697-landmarks-axis-c2.jpg` |
| landmarks | Vertebra C3 | `0698-landmarks-vertebra-c3.jpg` |
| landmarks | Vertebra C4 | `0699-landmarks-vertebra-c4.jpg` |
| landmarks | Vertebra C5 | `0700-landmarks-vertebra-c5.jpg` |
| landmarks | Vertebra C6 | `0701-landmarks-vertebra-c6.jpg` |
| landmarks | Vertebra C7 | `0702-landmarks-vertebra-c7.jpg` |
| landmarks | Coccyx | `0703-landmarks-coccyx.jpg` |
| landmarks | Vertebra L1 | `0704-landmarks-vertebra-l1.jpg` |
| landmarks | Vertebra L2 | `0705-landmarks-vertebra-l2.jpg` |
| landmarks | Vertebra L4 | `0707-landmarks-vertebra-l4.jpg` |
| landmarks | Vertebra L5 | `0708-landmarks-vertebra-l5.jpg` |
| landmarks | Sacrum | `0709-landmarks-sacrum.jpg` |
| landmarks | Vertebra T1 | `0710-landmarks-vertebra-t1.jpg` |
| landmarks | Vertebra T2 | `0711-landmarks-vertebra-t2.jpg` |
| landmarks | Vertebra T3 | `0712-landmarks-vertebra-t3.jpg` |
| landmarks | Vertebra T4 | `0713-landmarks-vertebra-t4.jpg` |
| landmarks | Vertebra T5 | `0714-landmarks-vertebra-t5.jpg` |
| landmarks | Vertebra T6 | `0715-landmarks-vertebra-t6.jpg` |
| landmarks | Vertebra T7 | `0716-landmarks-vertebra-t7.jpg` |
| landmarks | Vertebra T8 | `0717-landmarks-vertebra-t8.jpg` |
| landmarks | Vertebra T9 | `0718-landmarks-vertebra-t9.jpg` |
| landmarks | Vertebra T10 | `0719-landmarks-vertebra-t10.jpg` |
| landmarks | Vertebra T11 | `0720-landmarks-vertebra-t11.jpg` |
| landmarks | Vertebra T12 | `0721-landmarks-vertebra-t12.jpg` |

</details>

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

`--imaging .tmp/imaging/manifest.json`: 3 failed, 72 passed.

The shared [Imaging workspace](../../crates/oculum/src/body/imaging.rs) now has CT,
MRI, Chest X-ray, Normal exams and Real sections tabs. Gray figures open from
Other → Dissection. The 75-study manifest covers CT, MRI, films and Gray figures,
not the knee teaching exam or the separate cryosections. Resumed runs can reuse
prior-build captures. The recorded label is shown separately from the current
title or selector. Matching text alone does not date a capture.

| Local catalog | Study | Current title / selector | Observed in capture | Supplemental capture |
|---|---|---|---|---|
| <a id="study-ct-0"></a>CT | [Abdomen & pelvis](../../crates/oculum/src/body/volumes/points.rs) | CT · Abdomen & pelvis ▾ | CT · Abdomen & pelvis ▾ | `ct-00-abdomen-pelvis.png` |
| <a id="study-ct-1"></a>CT | [Thorax](../../crates/oculum/src/body/volumes/points.rs) | CT · Thorax ▾ | CT · Thorax ▾ | `ct-01-thorax.png` |
| <a id="study-ct-2"></a>CT | [Heart & great vessels](../../crates/oculum/src/body/volumes/points.rs) | CT · Heart & great vessels ▾ | CT · Heart & great vessels ▾ | `ct-02-heart-great-vessels.png` |
| <a id="study-ct-3"></a>CT | [Rib cage](../../crates/oculum/src/body/volumes/points.rs) | CT · Rib cage ▾ | CT · Rib cage ▾ | `ct-03-rib-cage.png` |
| <a id="study-ct-4"></a>CT | [Cervical spine](../../crates/oculum/src/body/volumes/points.rs) | CT · Cervical spine ▾ | CT · Cervical spine ▾ | `ct-04-cervical-spine.png` |
| <a id="study-ct-5"></a>CT | [Thoracolumbar spine](../../crates/oculum/src/body/volumes/points.rs) | CT · Thoracolumbar spine ▾ | CT · Thoracolumbar spine ▾ | `ct-05-thoracolumbar-spine.png` |
| <a id="study-ct-6"></a>CT | [Left shoulder](../../crates/oculum/src/body/volumes/points.rs) | CT · Left shoulder ▾ | CT · Left shoulder ▾ | `ct-06-left-shoulder.png` |
| <a id="study-ct-7"></a>CT | [Right upper arm](../../crates/oculum/src/body/volumes/points.rs) | CT · Right upper arm ▾ | CT · Right upper arm ▾ | `ct-07-right-upper-arm.png` |
| <a id="study-ct-8"></a>CT | [Kidneys & upper abdomen](../../crates/oculum/src/body/volumes/points.rs) | CT · Kidneys & upper abdomen ▾ | CT · Kidneys & upper abdomen ▾ | `ct-08-kidneys-upper-abdomen.png` |
| <a id="study-ct-9"></a>CT | [Bony pelvis](../../crates/oculum/src/body/volumes/points.rs) | CT · Bony pelvis ▾ | CT · Bony pelvis ▾ | `ct-09-bony-pelvis.png` |
| <a id="study-ct-10"></a>CT | [Hip replacement](../../crates/oculum/src/body/volumes/points.rs) | CT · Hip replacement ▾ | CT · Hip replacement ▾ | `ct-10-hip-replacement.png` |
| <a id="study-ct-11"></a>CT | [Left hip](../../crates/oculum/src/body/volumes/points.rs) | CT · Left hip ▾ | CT · Left hip ▾ | `ct-11-left-hip.png` |
| <a id="study-ct-12"></a>CT | [Thighs & fixation](../../crates/oculum/src/body/volumes/points.rs) | CT · Thighs & fixation ▾ | CT · Thighs & fixation ▾ | `ct-12-thighs-fixation.png` |
| <a id="study-mri-0"></a>MRI | [Brain](../../crates/oculum/src/body/scans.rs) | Brain MRI | MRI · R lateral ventricle (prior caption) | `mri-00-brain.png` |
| <a id="study-mri-1"></a>MRI | [Abdomen](../../crates/oculum/src/body/scans.rs) | Abdomen MRI | MRI · Liver (prior caption) | `mri-01-abdomen.png` |
| <a id="study-mri-2"></a>MRI | [Right hip](../../crates/oculum/src/body/scans.rs) | Right hip MRI | MRI · Femoral head (prior caption) | `mri-02-right-hip.png` |
| <a id="study-xray-0"></a>X-ray | [Chest PA](../../crates/oculum/src/body/radiograph/collection.rs) | Chest radiograph, posteroanterior view | Chest · PA (prior caption) | `xray-00-chest-pa.png` |
| <a id="study-xray-1"></a>X-ray | [Chest Lateral](../../crates/oculum/src/body/radiograph/collection.rs) | Chest radiograph, Lateral view | Chest · Lateral (prior caption) | `xray-01-chest-lateral.png` |
| <a id="study-xray-2"></a>X-ray | [Spine Flexion](../../crates/oculum/src/body/radiograph/collection.rs) | Cervical spine, flexion | Cervical · Flexion (prior caption) | `xray-02-spine-flexion.png` |
| <a id="study-xray-3"></a>X-ray | [Spine Extension](../../crates/oculum/src/body/radiograph/collection.rs) | Cervical spine, extension | Cervical · Extension (prior caption) | `xray-03-spine-extension.png` |
| <a id="study-xray-4"></a>X-ray | [Spine Lumbar](../../crates/oculum/src/body/radiograph/collection.rs) | Lumbar spine, lateral view | Lumbar · Lateral (prior caption) | `xray-04-spine-lumbar.png` |
| <a id="study-xray-5"></a>X-ray | [Elbow AP](../../crates/oculum/src/body/radiograph/collection.rs) | Elbow radiograph, AP view | Elbow · AP (prior caption) | `xray-05-elbow-ap.png` |
| <a id="study-xray-6"></a>X-ray | [Elbow Lateral](../../crates/oculum/src/body/radiograph/collection.rs) | Elbow radiograph, Lateral view | Elbow · Lateral (prior caption) | `xray-06-elbow-lateral.png` |
| <a id="study-xray-7"></a>X-ray | [Hand Frontal](../../crates/oculum/src/body/radiograph/collection.rs) | Hand radiograph, Frontal view | Hand · Frontal (prior caption) | `xray-07-hand-frontal.png` |
| <a id="study-xray-8"></a>X-ray | [Hand Oblique](../../crates/oculum/src/body/radiograph/collection.rs) | Hand radiograph, Oblique view | Hand · Oblique (prior caption) | `xray-08-hand-oblique.png` |
| <a id="study-xray-9"></a>X-ray | [Knee AP](../../crates/oculum/src/body/radiograph/collection.rs) | Knee radiograph, AP view | Knee · AP (prior caption) | `xray-09-knee-ap.png` |
| <a id="study-xray-10"></a>X-ray | [Knee Lateral](../../crates/oculum/src/body/radiograph/collection.rs) | Knee radiograph, Lateral view | — | failed · page.screenshot: Timeout 45000ms exceeded. |
| <a id="study-plates-0"></a>Gray | [Skull from the front](../../crates/oculum/src/body/archive/catalog.rs) | HEAD / FIG. 190 | HEAD / FIG. 190 | `plates-00-skull-from-the-front.png` |
| <a id="study-plates-1"></a>Gray | [Skull in sagittal section](../../crates/oculum/src/body/archive/catalog.rs) | HEAD / FIG. 194 | HEAD / FIG. 194 | `plates-01-skull-in-sagittal-section.png` |
| <a id="study-plates-2"></a>Gray | [Skull base from below](../../crates/oculum/src/body/archive/catalog.rs) | HEAD / FIG. 187 | HEAD / FIG. 187 | `plates-02-skull-base-from-below.png` |
| <a id="study-plates-3"></a>Gray | [Wings of the sphenoid](../../crates/oculum/src/body/archive/catalog.rs) | HEAD / FIG. 145 | HEAD / FIG. 145 | `plates-03-wings-of-the-sphenoid.png` |
| <a id="study-plates-4"></a>Gray | [Orbit and nasal cavity](../../crates/oculum/src/body/archive/catalog.rs) | HEAD / FIG. 191 | HEAD / FIG. 191 | `plates-04-orbit-and-nasal-cavity.png` |
| <a id="study-plates-5"></a>Gray | [Muscles of facial expression](../../crates/oculum/src/body/archive/catalog.rs) | HEAD / FIG. 378 | HEAD / FIG. 378 | `plates-05-muscles-of-facial-expression.png` |
| <a id="study-plates-6"></a>Gray | [Sensory map of the face](../../crates/oculum/src/body/archive/catalog.rs) | HEAD / FIG. 784 | HEAD / FIG. 784 | `plates-06-sensory-map-of-the-face.png` |
| <a id="study-plates-7"></a>Gray | [Ear canal and middle ear](../../crates/oculum/src/body/archive/catalog.rs) | HEAD / FIG. 907 | HEAD / FIG. 907 | `plates-07-ear-canal-and-middle-ear.png` |
| <a id="study-plates-8"></a>Gray | [Left cerebral hemisphere](../../crates/oculum/src/body/archive/catalog.rs) | BRAIN / FIG. 726 | BRAIN / FIG. 726 | `plates-08-left-cerebral-hemisphere.png` |
| <a id="study-plates-9"></a>Gray | [Ventricles in projection](../../crates/oculum/src/body/archive/catalog.rs) | BRAIN / FIG. 734 | BRAIN / FIG. 734 | `plates-09-ventricles-in-projection.png` |
| <a id="study-plates-10"></a>Gray | [Association fibers](../../crates/oculum/src/body/archive/catalog.rs) | BRAIN / FIG. 752 | BRAIN / FIG. 752 | `plates-10-association-fibers.png` |
| <a id="study-plates-11"></a>Gray | [Globe in section](../../crates/oculum/src/body/archive/catalog.rs) | EYE / FIG. 869 | EYE / FIG. 869 | `plates-11-globe-in-section.png` |
| <a id="study-plates-12"></a>Gray | [Ciliary processes](../../crates/oculum/src/body/archive/catalog.rs) | EYE / FIG. 875 | EYE / FIG. 875 | `plates-12-ciliary-processes.png` |
| <a id="study-plates-13"></a>Gray | [Oculomotor nerve](../../crates/oculum/src/body/archive/catalog.rs) | EYE / FIG. 775 | EYE / FIG. 775 | `plates-13-oculomotor-nerve.png` |
| <a id="study-plates-14"></a>Gray | [Visual pathways to the brain](../../crates/oculum/src/body/archive/catalog.rs) | EYE / FIG. 722 | EYE / FIG. 722 | `plates-14-visual-pathways-to-the-brain.png` |
| <a id="study-plates-15"></a>Gray | [Behind the jaw](../../crates/oculum/src/body/archive/catalog.rs) | NECK / FIG. 385 | NECK / FIG. 385 | `plates-15-behind-the-jaw.png` |
| <a id="study-plates-16"></a>Gray | [Cervical vertebra](../../crates/oculum/src/body/archive/catalog.rs) | NECK / FIG. 85 | NECK / FIG. 85 | `plates-16-cervical-vertebra.png` |
| <a id="study-plates-17"></a>Gray | [Carotid and vertebral arteries](../../crates/oculum/src/body/archive/catalog.rs) | NECK / FIG. 513 | NECK / FIG. 513 | `plates-17-carotid-and-vertebral-arteries.png` |
| <a id="study-plates-18"></a>Gray | [Entrance to the larynx](../../crates/oculum/src/body/archive/catalog.rs) | NECK / FIG. 955 | NECK / FIG. 955 | `plates-18-entrance-to-the-larynx.png` |
| <a id="study-plates-19"></a>Gray | [Thoracic cage](../../crates/oculum/src/body/archive/catalog.rs) | CHEST / FIG. 112 | CHEST / FIG. 112 | `plates-19-thoracic-cage.png` |
| <a id="study-plates-20"></a>Gray | [Trachea and bronchi](../../crates/oculum/src/body/archive/catalog.rs) | CHEST / FIG. 961 | CHEST / FIG. 961 | `plates-20-trachea-and-bronchi.png` |
| <a id="study-plates-21"></a>Gray | [Base of the heart](../../crates/oculum/src/body/archive/catalog.rs) | CHEST / FIG. 494 | CHEST / FIG. 494 | `plates-21-base-of-the-heart.png` |
| <a id="study-plates-22"></a>Gray | [Inside the rib cage](../../crates/oculum/src/body/archive/catalog.rs) | CHEST / FIG. 530 | CHEST / FIG. 530 | `plates-22-inside-the-rib-cage.png` |
| <a id="study-plates-23"></a>Gray | [Esophagus from behind](../../crates/oculum/src/body/archive/catalog.rs) | CHEST / FIG. 1032 | CHEST / FIG. 1032 | `plates-23-esophagus-from-behind.png` |
| <a id="study-plates-24"></a>Gray | [Two depths of dissection](../../crates/oculum/src/body/archive/catalog.rs) | BACK / FIG. 409 | BACK / FIG. 409 | `plates-24-two-depths-of-dissection.png` |
| <a id="study-plates-25"></a>Gray | [Thoracic vertebra](../../crates/oculum/src/body/archive/catalog.rs) | BACK / FIG. 90 | BACK / FIG. 90 | `plates-25-thoracic-vertebra.png` |
| <a id="study-plates-26"></a>Gray | [External oblique muscle](../../crates/oculum/src/body/archive/catalog.rs) | ABDOMEN / FIG. 392 | ABDOMEN / FIG. 392 | `plates-26-external-oblique-muscle.png` |
| <a id="study-plates-27"></a>Gray | [Folds of the stomach](../../crates/oculum/src/body/archive/catalog.rs) | ABDOMEN / FIG. 1050 | ABDOMEN / FIG. 1050 | `plates-27-folds-of-the-stomach.png` |
| <a id="study-plates-28"></a>Gray | [Ileum and cecum](../../crates/oculum/src/body/archive/catalog.rs) | ABDOMEN / FIG. 1075 | ABDOMEN / FIG. 1075 | `plates-28-ileum-and-cecum.png` |
| <a id="study-plates-29"></a>Gray | [Kidneys and great vessels](../../crates/oculum/src/body/archive/catalog.rs) | ABDOMEN / FIG. 1120 | ABDOMEN / FIG. 1120 | `plates-29-kidneys-and-great-vessels.png` |
| <a id="study-plates-30"></a>Gray | [Female pelvic ring](../../crates/oculum/src/body/archive/catalog.rs) | PELVIS / FIG. 242 | PELVIS / FIG. 242 | `plates-30-female-pelvic-ring.png` |
| <a id="study-plates-31"></a>Gray | [Iliopsoas across the hip](../../crates/oculum/src/body/archive/catalog.rs) | PELVIS / FIG. 430 | PELVIS / FIG. 430 | `plates-31-iliopsoas-across-the-hip.png` |
| <a id="study-plates-32"></a>Gray | [Seminal vesicles and prostate](../../crates/oculum/src/body/archive/catalog.rs) | PELVIS / FIG. 1160 | PELVIS / FIG. 1160 | `plates-32-seminal-vesicles-and-prostate.png` |
| <a id="study-plates-33"></a>Gray | [Spine of the scapula](../../crates/oculum/src/body/archive/catalog.rs) | UPPER LIMB / FIG. 203 | UPPER LIMB / FIG. 203 | `plates-33-spine-of-the-scapula.png` |
| <a id="study-plates-34"></a>Gray | [Shoulder ligaments](../../crates/oculum/src/body/archive/catalog.rs) | UPPER LIMB / FIG. 326 | UPPER LIMB / FIG. 326 | `plates-34-shoulder-ligaments.png` |
| <a id="study-plates-35"></a>Gray | [Shoulder and triceps](../../crates/oculum/src/body/archive/catalog.rs) | UPPER LIMB / FIG. 412 | UPPER LIMB / FIG. 412 | `plates-35-shoulder-and-triceps.png` |
| <a id="study-plates-36"></a>Gray | [Shoulder nerves](../../crates/oculum/src/body/archive/catalog.rs) | UPPER LIMB / FIG. 810 | UPPER LIMB / FIG. 810 | `plates-36-shoulder-nerves.png` |
| <a id="study-plates-37"></a>Gray | [Axillary vein](../../crates/oculum/src/body/archive/catalog.rs) | UPPER LIMB / FIG. 576 | UPPER LIMB / FIG. 576 | `plates-37-axillary-vein.png` |
| <a id="study-plates-38"></a>Gray | [Forearm flexors](../../crates/oculum/src/body/archive/catalog.rs) | UPPER LIMB / FIG. 414 | UPPER LIMB / FIG. 414 | `plates-38-forearm-flexors.png` |
| <a id="study-plates-39"></a>Gray | [Forearm in section](../../crates/oculum/src/body/archive/catalog.rs) | UPPER LIMB / FIG. 417 | UPPER LIMB / FIG. 417 | `plates-39-forearm-in-section.png` |
| <a id="study-plates-40"></a>Gray | [Palm of the hand](../../crates/oculum/src/body/archive/catalog.rs) | UPPER LIMB / FIG. 425 | UPPER LIMB / FIG. 425 | `plates-40-palm-of-the-hand.png` |
| <a id="study-plates-41"></a>Gray | [Open hip joint](../../crates/oculum/src/body/archive/catalog.rs) | LOWER LIMB / FIG. 342 | LOWER LIMB / FIG. 342 | `plates-41-open-hip-joint.png` |
| <a id="study-plates-42"></a>Gray | [Thigh in section](../../crates/oculum/src/body/archive/catalog.rs) | LOWER LIMB / FIG. 432 | LOWER LIMB / FIG. 432 | `plates-42-thigh-in-section.png` |
| <a id="study-plates-43"></a>Gray | [Tibia and fibula](../../crates/oculum/src/body/archive/catalog.rs) | LOWER LIMB / FIG. 259 | LOWER LIMB / FIG. 259 | `plates-43-tibia-and-fibula.png` |
| <a id="study-plates-44"></a>Gray | [Front of the leg](../../crates/oculum/src/body/archive/catalog.rs) | LOWER LIMB / FIG. 437 | LOWER LIMB / FIG. 437 | `plates-44-front-of-the-leg.png` |
| <a id="study-plates-45"></a>Gray | [Deep calf muscles](../../crates/oculum/src/body/archive/catalog.rs) | LOWER LIMB / FIG. 439 | LOWER LIMB / FIG. 439 | `plates-45-deep-calf-muscles.png` |
| <a id="study-plates-46"></a>Gray | [Ankle tendons](../../crates/oculum/src/body/archive/catalog.rs) | LOWER LIMB / FIG. 441 | — | failed · locator.boundingBox: Timeout 45000ms exceeded. |
| <a id="study-plates-47"></a>Gray | [Medial arch of the foot](../../crates/oculum/src/body/archive/catalog.rs) | LOWER LIMB / FIG. 290 | — | failed · locator.boundingBox: Timeout 45000ms exceeded. |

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
Optional local captures: `--sweep .tmp/review/results.json`, `--imaging .tmp/imaging/manifest.json` and
`--illustrations .tmp/illustrations/results.json`.

The script parses the atlas, muscle, motion, layer and selected study tables;
prose routes, filename associations and local aliases are curated in
[`scripts/screens.py`](../../scripts/screens.py). Source links point into `crates/oculum/src/`.
See [preset limits](organ-system-coverage.md), [mesh audit](coverage.md) and
[desktop comparison](comparison.md) for limitations and historical observations.

## 3D · Skeleton

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Skeleton → Overview | `skeleton.jpg`<br>`iphone-se/easyanat/320-home.jpg`<br>`iphone-se/easyanat/320-last.jpg`<br>`iphone-se/easyanat/375-home.jpg` | [code](../../crates/oculum/src/body.rs) · Skeleton → Overview | — | `0000-overview-skeleton.jpg` | — |
| Skeleton → Bones by region → Skull | — | [code](../../crates/oculum/src/body/tree.rs) · Skull | — | `0009-skeleton-skull.jpg` | — |
| Skeleton → Bones by region → Teeth | — | [code](../../crates/oculum/src/body/tree.rs) · Teeth | — | `0010-skeleton-teeth.jpg` | — |
| Skeleton → Bones by region → Spine | `tree-Spine.jpg` | [code](../../crates/oculum/src/body/tree.rs) · Spine | — | `0011-skeleton-spine.jpg` | — |
| Skeleton → Bones by region → Bony thorax | — | [code](../../crates/oculum/src/body/tree.rs) · Bony thorax | — | `0012-skeleton-bony-thorax.jpg` | — |
| Skeleton → Bones by region → Upper limb → Overview | — | [code](../../crates/oculum/src/body/tree.rs) · Upper limb overview | — | `0013-skeleton-upper-limb-overview.jpg` | — |
| Skeleton → Bones by region → Upper limb → Shoulder girdle and arm | — | [code](../../crates/oculum/src/body/tree.rs) · Shoulder girdle and arm | — | `0014-skeleton-shoulder-girdle-and-arm.jpg` | — |
| Skeleton → Bones by region → Upper limb → Elbow and forearm | — | [code](../../crates/oculum/src/body/tree.rs) · Elbow and forearm | — | `0015-skeleton-elbow-and-forearm.jpg` | — |
| Skeleton → Bones by region → Upper limb → Hand | — | [code](../../crates/oculum/src/body/tree.rs) · Hand | — | `0016-skeleton-hand.jpg` | — |
| Skeleton → Bones by region → Pelvis | — | [code](../../crates/oculum/src/body/tree.rs) · Pelvis | — | `0017-skeleton-pelvis.jpg` | — |
| Skeleton → Bones by region → Lower limb → Overview | — | [code](../../crates/oculum/src/body/tree.rs) · Lower limb overview | — | `0018-skeleton-lower-limb-overview.jpg` | — |
| Skeleton → Bones by region → Lower limb → Hip and thigh | — | [code](../../crates/oculum/src/body/tree.rs) · Hip and thigh | — | `0019-skeleton-hip-and-thigh.jpg` | — |
| Skeleton → Bones by region → Lower limb → Knee and leg | — | [code](../../crates/oculum/src/body/tree.rs) · Knee and leg | — | `0020-skeleton-knee-and-leg.jpg` | — |
| Skeleton → Bones by region → Lower limb → Foot | — | [code](../../crates/oculum/src/body/tree.rs) · Foot | — | `0021-skeleton-foot.jpg` | — |
| Skeleton → Joints → Overview | — | [code](../../crates/oculum/src/body/tree.rs) · Joints overview | — | `0022-skeleton-joints-overview.jpg` | — |
| Skeleton → Joints → Upper limb → Overview | — | [code](../../crates/oculum/src/body/tree.rs) · Upper limb joints | — | `0023-skeleton-upper-limb-joints.jpg` | — |
| Skeleton → Joints → Upper limb → Shoulder | — | [code](../../crates/oculum/src/body/tree.rs) · Shoulder | — | `0024-skeleton-shoulder.jpg` | — |
| Skeleton → Joints → Upper limb → Elbow | — | [code](../../crates/oculum/src/body/tree.rs) · Elbow | — | `0025-skeleton-elbow.jpg` | — |
| Skeleton → Joints → Upper limb → Wrist and hand | — | [code](../../crates/oculum/src/body/tree.rs) · Wrist and hand | — | `0026-skeleton-wrist-and-hand.jpg` | — |
| Skeleton → Joints → Lower limb → Overview | — | [code](../../crates/oculum/src/body/tree.rs) · Lower limb joints | — | `0027-skeleton-lower-limb-joints.jpg` | — |
| Skeleton → Joints → Lower limb → Hip | — | [code](../../crates/oculum/src/body/tree.rs) · Hip | — | `0028-skeleton-hip.jpg` | — |
| Skeleton → Joints → Lower limb → Knee | — | [code](../../crates/oculum/src/body/tree.rs) · Knee | — | `0029-skeleton-knee.jpg` | — |
| Skeleton → Joints → Lower limb → Ankle and foot | — | [code](../../crates/oculum/src/body/tree.rs) · Ankle and foot | — | `0030-skeleton-ankle-and-foot.jpg` | — |
| Skeleton → Joints → Spine and trunk → Overview | — | [code](../../crates/oculum/src/body/tree.rs) · Spine and trunk joints | — | `0031-skeleton-spine-and-trunk-joints.jpg` | — |
| Skeleton → Joints → Spine and trunk → Spine | — | [code](../../crates/oculum/src/body/tree.rs) · Spinal joints | — | `0032-skeleton-spinal-joints.jpg` | — |
| Skeleton → Joints → Spine and trunk → Ribs | — | [code](../../crates/oculum/src/body/tree.rs) · Ribs | — | `0033-skeleton-ribs.jpg` | — |
| Skeleton → Joints → Spine and trunk → Pelvis | — | [code](../../crates/oculum/src/body/tree.rs) · Pelvic joints | — | `0034-skeleton-pelvic-joints.jpg` | — |
| Skeleton → Joints → Head and neck → Overview | — | [code](../../crates/oculum/src/body/tree.rs) · Head and neck joints | — | `0035-skeleton-head-and-neck-joints.jpg` | — |
| Skeleton → Joints → Head and neck → TMJ | — | [code](../../crates/oculum/src/body/tree.rs) · TMJ | — | `0036-skeleton-tmj.jpg` | — |
| Skeleton → Tooth structure → Section view | — | [partial](../../crates/oculum/src/body/tree.rs) · Section view | — | `0037-skeleton-section-view.jpg` | — |
| Skeleton → Tooth structure → Whole tooth | — | [partial](../../crates/oculum/src/body/tree.rs) · Whole tooth | — | `0038-skeleton-whole-tooth.jpg` | — |
| Skeleton → Tooth structure → Enamel, dentine, cementum | — | [partial](../../crates/oculum/src/body/micro/detail.rs) · Illustrated sections → Tooth structure → Enamel, dentine, cementum | — | — | — |
| Skeleton → Tooth structure → Pulp and canals | — | [partial](../../crates/oculum/src/body/micro/detail.rs) · Illustrated sections → Tooth structure → Pulp and canals | — | — | — |
| Skeleton → Tooth structure → Vessels and nerves | — | [partial](../../crates/oculum/src/body/tree.rs) · Vessels and nerves | — | `0039-skeleton-vessels-and-nerves.jpg` | — |
| Skeleton → Tooth structure → Periodontium | — | [partial](../../crates/oculum/src/body/tree.rs) · Periodontium | — | `0040-skeleton-periodontium.jpg` | — |

## 3D · Muscles

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Muscles → Overview | `Muscles.jpg`<br>`muscles/01-overview.jpg`<br>`iphone-se/easyanat/320-muscles.jpg`<br>`iphone-se/easyanat/375-muscles.jpg` | [code](../../crates/oculum/src/body.rs) · Muscles → Overview | — | `0001-overview-muscles.jpg` | — |
| Muscles → Attachments | `muscles/10-attachments.jpg` | [code](../../crates/oculum/src/body/muscles.rs) · Attachments | — | `0237-muscles-attachments.jpg` | — |
| Muscles → Movements → Locomotion | `muscles/02-locomotion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Locomotion | — | `0303-movements-locomotion-walking-start.jpg` | — |
| Muscles → Movements → Strength training | `muscles/03-strength-training.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Strength training | — | `0312-movements-strength-training-squat-start.jpg` | — |
| Muscles → Movements → Shoulder | `muscles/04-shoulder.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Shoulder | — | `0321-movements-shoulder-abduction-start.jpg` | — |
| Muscles → Movements → Elbow | `muscles/05-elbow.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Elbow | — | `0339-movements-elbow-flexion-start.jpg` | — |
| Muscles → Movements → Wrist | `muscles/06-wrist.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Wrist | — | `0354-movements-wrist-palmar-flexion-start.jpg` | — |
| Muscles → Movements → Hip | `muscles/07-hip.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Hip | — | `0366-movements-hip-flexion-start.jpg` | — |
| Muscles → Movements → Knee | `muscles/08-knee.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Knee | — | `0384-movements-knee-flexion-start.jpg` | — |
| Muscles → Movements → Ankle | `muscles/09-ankle.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Ankle | — | `0396-movements-ankle-dorsiflexion-start.jpg` | — |
| Muscles → Head and neck → Overview | `muscles/11-head-and-neck.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0238-muscles-head-and-neck-overview.jpg` | — |
| Muscles → Head and neck → Facial expression | `muscles/12-facial-expression.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Facial expression | — | `0239-muscles-head-and-neck-facial-expression.jpg` | — |
| Muscles → Head and neck → Mastication | `muscles/13-mastication.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Mastication | — | `0240-muscles-head-and-neck-mastication-lateral.jpg` | — |
| Muscles → Head and neck → Suprahyoid muscles | `muscles/14-suprahyoid.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Suprahyoid muscles | — | `0242-muscles-head-and-neck-suprahyoid-muscles.jpg` | — |
| Muscles → Head and neck → Infrahyoid muscles | `muscles/15-infrahyoid.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Infrahyoid muscles | — | `0243-muscles-head-and-neck-infrahyoid-muscles.jpg` | — |
| Muscles → Head and neck → Eye | `muscles/16-eye.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Eye | — | `0244-muscles-head-and-neck-eye-lateral.jpg` | — |
| Muscles → Head and neck → Neck | `muscles/17-neck.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Neck | — | `0246-muscles-head-and-neck-neck-overview.jpg` | — |
| Muscles → Head and neck → Larynx | `muscles/18-larynx.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Larynx | — | `0248-muscles-head-and-neck-larynx-posterior.jpg` | — |
| Muscles → Head and neck → Tongue and pharynx | `muscles/19-tongue-and-pharynx.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Tongue and pharynx | — | `0250-muscles-head-and-neck-tongue-and-pharynx.jpg` | — |
| Muscles → Thorax and back → Overview | `muscles/20-thorax-and-back.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0251-muscles-thorax-and-back-overview.jpg` | — |
| Muscles → Thorax and back → Superficial back | `muscles/21-superficial-back.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Superficial back | — | `0252-muscles-thorax-and-back-superficial-back-overview.jpg` | — |
| Muscles → Thorax and back → Erector spinae | `muscles/22-erector-spinae.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Erector spinae | — | `0254-muscles-thorax-and-back-erector-spinae-overview.jpg` | — |
| Muscles → Thorax and back → Thoracic wall | `muscles/23-thoracic-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Thoracic wall | — | `0256-muscles-thorax-and-back-thoracic-wall-overview.jpg` | — |
| Muscles → Thorax and back → Suboccipital muscles | `muscles/24-suboccipital.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Suboccipital muscles | — | `0258-muscles-thorax-and-back-suboccipital-muscles.jpg` | — |
| Muscles → Abdomen and pelvis → Overview | `muscles/25-abdomen-and-pelvis.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0259-muscles-abdomen-and-pelvis-overview.jpg` | — |
| Muscles → Abdomen and pelvis → Anterolateral wall | `muscles/26-anterolateral-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Anterolateral wall | — | `0260-muscles-abdomen-and-pelvis-anterolateral-wall-superficial.jpg` | — |
| Muscles → Abdomen and pelvis → Posterior wall | `muscles/27-posterior-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Posterior wall | — | `0263-muscles-abdomen-and-pelvis-posterior-wall.jpg` | — |
| Muscles → Abdomen and pelvis → Diaphragm | `muscles/28-diaphragm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Diaphragm | — | `0264-muscles-abdomen-and-pelvis-diaphragm-inferior.jpg` | — |
| Muscles → Abdomen and pelvis → Pelvic floor | `muscles/29-pelvic-floor.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Pelvic floor | — | `0266-muscles-abdomen-and-pelvis-pelvic-floor-superior.jpg` | — |
| Muscles → Upper limb → Overview | `muscles/30-upper-limb.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0268-muscles-upper-limb-overview.jpg` | — |
| Muscles → Upper limb → Rotator cuff | `muscles/31-rotator-cuff.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Rotator cuff | — | `0269-muscles-upper-limb-rotator-cuff-posterior.jpg` | — |
| Muscles → Upper limb → Shoulder and girdle | `muscles/32-shoulder-and-girdle.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Shoulder and girdle | — | `0271-muscles-upper-limb-shoulder-and-girdle-anterior.jpg` | — |
| Muscles → Upper limb → Arm → Anterior arm | `muscles/33-anterior-arm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Anterior arm | — | `0273-muscles-upper-limb-anterior-arm-overview.jpg` | — |
| Muscles → Upper limb → Arm → Posterior arm | `muscles/34-posterior-arm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Posterior arm | — | `0275-muscles-upper-limb-posterior-arm.jpg` | — |
| Muscles → Upper limb → Forearm → Anterior forearm | `muscles/35-anterior-forearm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Anterior forearm | — | `0276-muscles-upper-limb-anterior-forearm-overview.jpg` | — |
| Muscles → Upper limb → Forearm → Posterior forearm | `muscles/36-posterior-forearm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Posterior forearm | — | `0278-muscles-upper-limb-posterior-forearm-overview.jpg` | — |
| Muscles → Upper limb → Palmar interossei and extensor hoods | `muscles/37-palmar-interossei.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Palmar interossei and extensor hoods | — | `0280-muscles-upper-limb-palmar-interossei-and-extensor-hoods.jpg` | — |
| Muscles → Upper limb → Hand | `muscles/38-hand.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Hand | — | `0281-muscles-upper-limb-hand-palm.jpg` | — |
| Muscles → Lower limb → Overview | `muscles/39-lower-limb.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0283-muscles-lower-limb-overview.jpg` | — |
| Muscles → Lower limb → Gluteals | `muscles/40-gluteals.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Gluteals | — | `0284-muscles-lower-limb-gluteals-overview.jpg` | — |
| Muscles → Lower limb → Thigh → Anterior thigh | `muscles/41-anterior-thigh.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Anterior thigh | — | `0286-muscles-lower-limb-anterior-thigh-overview.jpg` | — |
| Muscles → Lower limb → Thigh → Adductors | `muscles/42-adductors.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Adductors | — | `0288-muscles-lower-limb-adductors-overview.jpg` | — |
| Muscles → Lower limb → Thigh → Hamstrings | `muscles/43-hamstrings.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Hamstrings | — | `0290-muscles-lower-limb-hamstrings.jpg` | — |
| Muscles → Lower limb → Leg → Anterior leg | `muscles/44-anterior-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Anterior leg | — | `0291-muscles-lower-limb-anterior-leg-anterior.jpg` | — |
| Muscles → Lower limb → Leg → Lateral leg | `muscles/45-lateral-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Lateral leg | — | `0293-muscles-lower-limb-lateral-leg-lateral.jpg` | — |
| Muscles → Lower limb → Leg → Posterior leg | `muscles/46-posterior-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Posterior leg | — | `0295-muscles-lower-limb-posterior-leg-overview.jpg` | — |
| Muscles → Lower limb → Plantar aponeurosis | `muscles/47-plantar-aponeurosis.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Plantar aponeurosis | — | `0298-muscles-lower-limb-plantar-aponeurosis.jpg` | — |
| Muscles → Lower limb → Foot | `muscles/48-foot.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Foot | — | `0299-muscles-lower-limb-foot-sole.jpg` | — |

## 3D · Heart and vessels

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Heart and vessels → Overview | `Heart-and-vessels.jpg` | [code](../../crates/oculum/src/body.rs) · Heart and vessels → Overview | — | `0002-overview-heart-and-vessels.jpg` | — |
| Heart and vessels → Mediastinum | — | [code](../../crates/oculum/src/body/systems.rs) · Mediastinum | — | `0041-systems-heart-and-vessels-mediastinum.jpg` | — |
| Heart and vessels → Heart → Structure of the heart | — | [code](../../crates/oculum/src/body/systems.rs) · Heart → Structure of the heart | — | `0042-systems-heart-and-vessels-heart-structure-of-the-heart.jpg` | — |
| Heart and vessels → Heart → Heart valves | — | [code](../../crates/oculum/src/body/systems.rs) · Heart → Heart valves | — | `0043-systems-heart-and-vessels-heart-heart-valves.jpg` | — |
| Heart and vessels → Heart → Cardiac conduction | — | [partial](../../crates/oculum/src/body/micro/detail.rs) · Illustrated sections → Heart → Cardiac conduction | — | — | — |
| Heart and vessels → Heart → Coronary arteries | — | [code](../../crates/oculum/src/body/systems.rs) · Heart → Coronary arteries | — | `0044-systems-heart-and-vessels-heart-coronary-arteries.jpg` | — |
| Heart and vessels → Heart → Veins of the heart | — | [code](../../crates/oculum/src/body/systems.rs) · Heart → Veins of the heart | — | `0045-systems-heart-and-vessels-heart-veins-of-the-heart.jpg` | — |
| Heart and vessels → Heart → Great vessels | — | [code](../../crates/oculum/src/body/systems.rs) · Heart → Great vessels | — | `0046-systems-heart-and-vessels-heart-great-vessels.jpg` | — |
| Heart and vessels → Arteries → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Arteries overview | — | `0047-systems-heart-and-vessels-arteries-arteries-overview.jpg` | — |
| Heart and vessels → Arteries → Aortic arch | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Aortic arch | — | `0048-systems-heart-and-vessels-arteries-aortic-arch.jpg` | — |
| Heart and vessels → Arteries → Head and neck → Carotids | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Head and neck → Carotids | — | `0049-systems-heart-and-vessels-arteries-head-and-neck-carotids.jpg` | — |
| Heart and vessels → Arteries → Head and neck → External carotid | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Head and neck → External carotid | — | `0050-systems-heart-and-vessels-arteries-head-and-neck-external-carotid.jpg` | — |
| Heart and vessels → Arteries → Head and neck → Ophthalmic artery | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Head and neck → Ophthalmic artery | — | `0051-systems-heart-and-vessels-arteries-head-and-neck-ophthalmic-artery.jpg` | — |
| Heart and vessels → Arteries → Head and neck → Subclavian and vertebral | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Head and neck → Subclavian and vertebral | — | `0052-systems-heart-and-vessels-arteries-head-and-neck-subclavian-and-vertebral.jpg` | — |
| Heart and vessels → Arteries → Head and neck → Cerebral arterial circle | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Head and neck → Cerebral arterial circle | — | `0053-systems-heart-and-vessels-arteries-head-and-neck-cerebral-arterial-circle.jpg` | — |
| Heart and vessels → Arteries → Head and neck → Cerebral arteries | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Head and neck → Cerebral arteries | — | `0054-systems-heart-and-vessels-arteries-head-and-neck-cerebral-arteries.jpg` | — |
| Heart and vessels → Arteries → Aorta | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Aorta | — | `0055-systems-heart-and-vessels-arteries-aorta.jpg` | — |
| Heart and vessels → Arteries → Abdomen and pelvis → Coeliac trunk | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Abdomen and pelvis → Coeliac trunk | — | `0056-systems-heart-and-vessels-arteries-abdomen-and-pelvis-coeliac-trunk.jpg` | — |
| Heart and vessels → Arteries → Abdomen and pelvis → Mesenteric arteries | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Abdomen and pelvis → Mesenteric arteries | — | `0057-systems-heart-and-vessels-arteries-abdomen-and-pelvis-mesenteric-arteries.jpg` | — |
| Heart and vessels → Arteries → Abdomen and pelvis → Iliacs and pelvis | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Abdomen and pelvis → Iliacs and pelvis | — | `0058-systems-heart-and-vessels-arteries-abdomen-and-pelvis-iliacs-and-pelvis.jpg` | — |
| Heart and vessels → Arteries → Upper limb → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Upper limb → Upper limb arteries | — | `0059-systems-heart-and-vessels-arteries-upper-limb-upper-limb-arteries.jpg` | — |
| Heart and vessels → Arteries → Upper limb → Palmar arches | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Upper limb → Palmar arches | — | `0060-systems-heart-and-vessels-arteries-upper-limb-palmar-arches.jpg` | — |
| Heart and vessels → Arteries → Lower limb → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Lower limb → Lower limb arteries | — | `0061-systems-heart-and-vessels-arteries-lower-limb-lower-limb-arteries.jpg` | — |
| Heart and vessels → Arteries → Lower limb → Arteries of the foot | — | [code](../../crates/oculum/src/body/systems.rs) · Arteries → Lower limb → Arteries of the foot | — | `0062-systems-heart-and-vessels-arteries-lower-limb-arteries-of-the-foot.jpg` | — |
| Heart and vessels → Veins → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Veins overview | — | `0063-systems-heart-and-vessels-veins-veins-overview.jpg` | — |
| Heart and vessels → Veins → Dural sinuses | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Dural sinuses | — | `0064-systems-heart-and-vessels-veins-dural-sinuses.jpg` | — |
| Heart and vessels → Veins → Veins of the neck | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Veins of the neck | — | `0065-systems-heart-and-vessels-veins-veins-of-the-neck.jpg` | — |
| Heart and vessels → Veins → Venae cavae and azygos | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Venae cavae and azygos | — | `0066-systems-heart-and-vessels-veins-venae-cavae-and-azygos.jpg` | — |
| Heart and vessels → Veins → Portal system | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Portal system | — | `0067-systems-heart-and-vessels-veins-portal-system.jpg` | — |
| Heart and vessels → Veins → Superficial upper limb | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Superficial upper limb | — | `0068-systems-heart-and-vessels-veins-superficial-upper-limb.jpg` | — |
| Heart and vessels → Veins → Deep upper limb | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Deep upper limb | — | `0069-systems-heart-and-vessels-veins-deep-upper-limb.jpg` | — |
| Heart and vessels → Veins → Saphenous veins | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Saphenous veins | — | `0070-systems-heart-and-vessels-veins-saphenous-veins.jpg` | — |
| Heart and vessels → Veins → Deep lower limb | — | [code](../../crates/oculum/src/body/systems.rs) · Veins → Deep lower limb | — | `0071-systems-heart-and-vessels-veins-deep-lower-limb.jpg` | — |
| Heart and vessels → Lymphatic → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Lymphatic → Lymphatic overview | — | `0072-systems-heart-and-vessels-lymphatic-lymphatic-overview.jpg` | — |
| Heart and vessels → Lymphatic → Lymphoid organs | — | [code](../../crates/oculum/src/body/systems.rs) · Lymphatic → Lymphoid organs | — | `0073-systems-heart-and-vessels-lymphatic-lymphoid-organs.jpg` | — |
| Heart and vessels → Lymphatic → Head and neck lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs) · Lymphatic → Head and neck lymph nodes | — | `0074-systems-heart-and-vessels-lymphatic-head-and-neck-lymph-nodes.jpg` | — |
| Heart and vessels → Lymphatic → Axillary lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs) · Lymphatic → Axillary lymph nodes | — | `0075-systems-heart-and-vessels-lymphatic-axillary-lymph-nodes.jpg` | — |
| Heart and vessels → Lymphatic → Thoracic lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs) · Lymphatic → Thoracic lymph nodes | — | `0076-systems-heart-and-vessels-lymphatic-thoracic-lymph-nodes.jpg` | — |
| Heart and vessels → Lymphatic → Abdominopelvic lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs) · Lymphatic → Abdominopelvic lymph nodes | — | `0077-systems-heart-and-vessels-lymphatic-abdominopelvic-lymph-nodes.jpg` | — |
| Heart and vessels → Lymphatic → Inguinal lymph nodes | — | [code](../../crates/oculum/src/body/systems.rs) · Lymphatic → Inguinal lymph nodes | — | `0078-systems-heart-and-vessels-lymphatic-inguinal-lymph-nodes.jpg` | — |

## 3D · CNS

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| CNS → Overview | `CNS.jpg` | [code](../../crates/oculum/src/body.rs) · CNS → Overview | — | `0003-overview-cns.jpg` | — |
| CNS → Cranial nerve nuclei | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerve nuclei | — | `0079-systems-cns-cranial-nerve-nuclei.jpg` | — |
| CNS → Spinal cord | — | [code](../../crates/oculum/src/body/systems.rs) · Spinal cord | — | `0080-systems-cns-spinal-cord.jpg` | — |
| CNS → Brain → Lobes | — | [code](../../crates/oculum/src/body/systems.rs) · Brain → Lobes | — | `0081-systems-cns-brain-lobes.jpg` | — |
| CNS → Brain → Gyri and sulci | — | [code](../../crates/oculum/src/body/systems.rs) · Brain → Gyri and sulci | — | `0082-systems-cns-brain-gyri-and-sulci.jpg` | — |
| CNS → Brain → Grey nuclei | — | [code](../../crates/oculum/src/body/systems.rs) · Brain → Grey nuclei | — | `0083-systems-cns-brain-grey-nuclei.jpg` | — |
| CNS → Brain → Ventricles | — | [code](../../crates/oculum/src/body/systems.rs) · Brain → Ventricles | — | `0084-systems-cns-brain-ventricles.jpg` | — |
| CNS → Brain → Cerebellum | — | [code](../../crates/oculum/src/body/systems.rs) · Brain → Cerebellum | — | `0085-systems-cns-brain-cerebellum.jpg` | — |
| CNS → Brain → Blood supply | — | [code](../../crates/oculum/src/body/systems.rs) · Brain → Blood supply | — | CNS / Brain / Brain blood supply · `0086-systems-cns-brain-brain-blood-supply.jpg` | — |
| CNS → Brainstem and cranial nerves → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → Overview · Brainstem and cranial nerves | — | CNS / Brainstem and cranial nerves / Brainstem overview · `0087-systems-cns-brainstem-and-cranial-nerves-brainstem-overview.jpg` | — |
| CNS → Brainstem and cranial nerves → I | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → I · Olfactory | — | `0088-systems-cns-brainstem-and-cranial-nerves-i-olfactory.jpg` | — |
| CNS → Brainstem and cranial nerves → II | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → II · Optic | — | `0089-systems-cns-brainstem-and-cranial-nerves-ii-optic.jpg` | — |
| CNS → Brainstem and cranial nerves → III | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → III · Oculomotor | — | `0090-systems-cns-brainstem-and-cranial-nerves-iii-oculomotor.jpg` | — |
| CNS → Brainstem and cranial nerves → IV | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → IV · Trochlear | — | `0091-systems-cns-brainstem-and-cranial-nerves-iv-trochlear.jpg` | — |
| CNS → Brainstem and cranial nerves → V | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → V · Trigeminal | — | `0092-systems-cns-brainstem-and-cranial-nerves-v-trigeminal.jpg` | — |
| CNS → Brainstem and cranial nerves → VI | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → VI · Abducens | — | `0093-systems-cns-brainstem-and-cranial-nerves-vi-abducens.jpg` | — |
| CNS → Brainstem and cranial nerves → VII | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → VII · Facial | — | `0094-systems-cns-brainstem-and-cranial-nerves-vii-facial.jpg` | — |
| CNS → Brainstem and cranial nerves → VIII | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → VIII · Vestibulocochlear | — | `0095-systems-cns-brainstem-and-cranial-nerves-viii-vestibulocochlear.jpg` | — |
| CNS → Brainstem and cranial nerves → IX | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → IX · Glossopharyngeal | — | `0096-systems-cns-brainstem-and-cranial-nerves-ix-glossopharyngeal.jpg` | — |
| CNS → Brainstem and cranial nerves → X | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → X · Vagus | — | `0097-systems-cns-brainstem-and-cranial-nerves-x-vagus.jpg` | — |
| CNS → Brainstem and cranial nerves → XI | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → XI · Accessory | — | `0098-systems-cns-brainstem-and-cranial-nerves-xi-accessory.jpg` | — |
| CNS → Brainstem and cranial nerves → XII | — | [code](../../crates/oculum/src/body/systems.rs) · Brainstem and cranial nerves → XII · Hypoglossal | — | `0099-systems-cns-brainstem-and-cranial-nerves-xii-hypoglossal.jpg` | — |
| CNS → Cavernous sinus → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Cavernous sinus overview | — | `0100-systems-cns-cavernous-sinus-cavernous-sinus-overview.jpg` | — |
| CNS → Cavernous sinus → Lateral wall | — | [code](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Lateral wall | — | `0101-systems-cns-cavernous-sinus-lateral-wall.jpg` | — |
| CNS → Cavernous sinus → Inside the sinus | — | [code](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Inside the sinus | — | `0102-systems-cns-cavernous-sinus-inside-the-sinus.jpg` | — |
| CNS → Cavernous sinus → Carotid siphon | — | [code](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Carotid siphon | — | `0103-systems-cns-cavernous-sinus-carotid-siphon.jpg` | — |
| CNS → Cavernous sinus → Coronal section | — | [code](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Coronal section | — | `0104-systems-cns-cavernous-sinus-coronal-section.jpg` | — |
| CNS → Cavernous sinus → Roof and oculomotor triangle | — | [partial](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Roof and oculomotor triangle | — | CNS / Cavernous sinus / Roof · oculomotor nerve · `0105-systems-cns-cavernous-sinus-roof-oculomotor-nerve.jpg` | — |
| CNS → Cavernous sinus → Superior orbital fissure | — | [code](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Superior orbital fissure | — | `0106-systems-cns-cavernous-sinus-superior-orbital-fissure.jpg` | — |
| CNS → Cavernous sinus → Tributaries and drainage | — | [code](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Tributaries and drainage | — | `0107-systems-cns-cavernous-sinus-tributaries-and-drainage.jpg` | — |
| CNS → Cavernous sinus → Inside the skull | — | [code](../../crates/oculum/src/body/systems.rs) · Cavernous sinus → Inside the skull | — | `0108-systems-cns-cavernous-sinus-inside-the-skull.jpg` | — |
| CNS → Orbit and eye movements → Gaze | — | [partial](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Gaze | — | — | — |
| CNS → Orbit and eye movements → Muscles | — | [code](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Muscles | — | CNS / Orbit and eye movements / Eye muscles · `0109-systems-cns-orbit-and-eye-movements-eye-muscles.jpg` | — |
| CNS → Orbit and eye movements → Eye in section | `eye-section.jpg` | [code](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Eye in section | — | — | — |
| CNS → Orbit and eye movements → Anterior segment | — | [code](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Anterior segment | — | — | — |
| CNS → Orbit and eye movements → Fundus | — | [code](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Fundus | — | — | — |
| CNS → Orbit and eye movements → Innervation | — | [code](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Innervation | — | `0110-systems-cns-orbit-and-eye-movements-innervation.jpg` | — |
| CNS → Orbit and eye movements → Vessels | — | [code](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Vessels | — | CNS / Orbit and eye movements / Orbital vessels · `0111-systems-cns-orbit-and-eye-movements-orbital-vessels.jpg` | — |
| CNS → Orbit and eye movements → Orbital walls | — | [code](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Orbital walls | — | `0112-systems-cns-orbit-and-eye-movements-orbital-walls.jpg` | — |
| CNS → Orbit and eye movements → Lacrimal apparatus | — | [code](../../crates/oculum/src/body/systems.rs) · Orbit and eye movements → Lacrimal apparatus | — | `0113-systems-cns-orbit-and-eye-movements-lacrimal-apparatus.jpg` | — |
| CNS → Ear and hearing → From ear canal to cochlea | — | [partial](../../crates/oculum/src/body/systems.rs) · Ear and hearing → From ear canal to cochlea | — | CNS / Ear and hearing / Hearing overview · `0114-systems-cns-ear-and-hearing-hearing-overview.jpg` | — |
| CNS → Ear and hearing → Ear canal and eardrum | — | [partial](../../crates/oculum/src/body/systems.rs) · Ear and hearing → Ear canal and eardrum | — | CNS / Ear and hearing / Right eardrum · `0116-systems-cns-ear-and-hearing-right-eardrum.jpg` | — |
| CNS → Ear and hearing → Ossicles | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Ossicles | — | — | — |
| CNS → Ear and hearing → Stapes and oval window | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Stapes and oval window | — | — | — |
| CNS → Ear and hearing → VII and VIII | — | [code](../../crates/oculum/src/body/systems.rs) · Ear and hearing → VII and VIII | — | `0118-systems-cns-ear-and-hearing-vii-and-viii.jpg` | — |
| CNS → Ear and hearing → Labyrinth | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Labyrinth | — | — | — |
| CNS → Ear and hearing → Vestibule and canals | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Vestibule and canals | — | — | — |
| CNS → Ear and hearing → Utricle and saccule | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Utricle and saccule | — | — | — |
| CNS → Ear and hearing → Cochlea → Cochlear scalae | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Cochlear scalae | — | — | — |
| CNS → Ear and hearing → Cochlea → Cochlear section | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Cochlear section | — | — | — |
| CNS → Ear and hearing → Cochlea → Cochlear duct | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Cochlear duct | — | — | — |
| CNS → Ear and hearing → Cochlea → Organ of Corti | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Organ of Corti | — | — | — |
| CNS → Ear and hearing → Cochlea → Hair cells | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Hair cells | — | — | — |
| CNS → Ear and hearing → Cochlea → Cochlear innervation | — | [code](../../crates/oculum/src/body/systems.rs) · Ear and hearing → cochlea → Cochlear innervation | — | CNS / Ear and hearing / Cochlear innervation · `0119-systems-cns-ear-and-hearing-cochlear-innervation.jpg` | — |
| CNS → Ear and hearing → Cochlea → Stereocilia | — | [partial](../../crates/oculum/src/body/micro/ear.rs) · Illustrated sections → Ear and hearing → Stereocilia | — | — | — |

## 3D · PNS

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| PNS → Overview | `PNS.jpg` | [code](../../crates/oculum/src/body.rs) · PNS → Overview | — | `0004-overview-pns.jpg` | — |
| PNS → Trunk | — | [code](../../crates/oculum/src/body/systems.rs) · Trunk | — | `0121-systems-pns-trunk.jpg` | — |
| PNS → Dermatomes | — | [code](../../crates/oculum/src/body/systems.rs) · Dermatomes | — | `0122-systems-pns-dermatomes.jpg` | — |
| PNS → Sensory territories | — | [code](../../crates/oculum/src/body/systems.rs) · Sensory territories | — | `0123-systems-pns-sensory-territories.jpg` | — |
| PNS → Cranial nerves → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → Cranial nerves overview | — | `0125-systems-pns-cranial-nerves-cranial-nerves-overview.jpg` | — |
| PNS → Cranial nerves → I | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → I · Olfactory | — | `0126-systems-pns-cranial-nerves-i-olfactory.jpg` | — |
| PNS → Cranial nerves → II | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → II · Optic | — | `0127-systems-pns-cranial-nerves-ii-optic.jpg` | — |
| PNS → Cranial nerves → III | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → III · Oculomotor | — | `0128-systems-pns-cranial-nerves-iii-oculomotor.jpg` | — |
| PNS → Cranial nerves → IV | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → IV · Trochlear | — | `0129-systems-pns-cranial-nerves-iv-trochlear.jpg` | — |
| PNS → Cranial nerves → V | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → V · Trigeminal | — | `0130-systems-pns-cranial-nerves-v-trigeminal.jpg` | — |
| PNS → Cranial nerves → VI | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → VI · Abducens | — | `0131-systems-pns-cranial-nerves-vi-abducens.jpg` | — |
| PNS → Cranial nerves → VII | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → VII · Facial | — | `0132-systems-pns-cranial-nerves-vii-facial.jpg` | — |
| PNS → Cranial nerves → VIII | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → VIII · Vestibulocochlear | — | `0133-systems-pns-cranial-nerves-viii-vestibulocochlear.jpg` | — |
| PNS → Cranial nerves → IX | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → IX · Glossopharyngeal | — | `0134-systems-pns-cranial-nerves-ix-glossopharyngeal.jpg` | — |
| PNS → Cranial nerves → X | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → X · Vagus | — | `0135-systems-pns-cranial-nerves-x-vagus.jpg` | — |
| PNS → Cranial nerves → XI | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → XI · Accessory | — | `0136-systems-pns-cranial-nerves-xi-accessory.jpg` | — |
| PNS → Cranial nerves → XII | — | [code](../../crates/oculum/src/body/systems.rs) · Cranial nerves → XII · Hypoglossal | — | `0137-systems-pns-cranial-nerves-xii-hypoglossal.jpg` | — |
| PNS → Interactive brachial plexus → In situ | — | [code](../../crates/oculum/src/body/systems.rs) · Interactive brachial plexus → In situ | — | `0138-systems-pns-interactive-brachial-plexus-in-situ.jpg` | — |
| PNS → Interactive brachial plexus → Terminal branches | — | [code](../../crates/oculum/src/body/systems.rs) · Interactive brachial plexus → Terminal branches | — | `0139-systems-pns-interactive-brachial-plexus-terminal-branches.jpg` | — |
| PNS → Interactive brachial plexus → Collateral branches | — | [code](../../crates/oculum/src/body/systems.rs) · Interactive brachial plexus → Collateral branches | — | `0140-systems-pns-interactive-brachial-plexus-collateral-branches.jpg` | — |
| PNS → Skull base · foramina → Internal skull base | — | [code](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Internal skull base | — | `0141-systems-pns-skull-base-foramina-internal-skull-base.jpg` | — |
| PNS → Skull base · foramina → External skull base | — | [code](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → External skull base | — | `0142-systems-pns-skull-base-foramina-external-skull-base.jpg` | — |
| PNS → Skull base · foramina → Openings → Cribriform plate | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Cribriform plate | — | `0143-systems-pns-skull-base-foramina-openings-cribriform-plate.jpg` | — |
| PNS → Skull base · foramina → Openings → Optic canal | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Optic canal | — | `0144-systems-pns-skull-base-foramina-openings-optic-canal.jpg` | — |
| PNS → Skull base · foramina → Openings → Superior orbital fissure | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Superior orbital fissure | — | `0145-systems-pns-skull-base-foramina-openings-superior-orbital-fissure.jpg` | — |
| PNS → Skull base · foramina → Openings → Foramen rotundum | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Foramen rotundum | — | `0146-systems-pns-skull-base-foramina-openings-foramen-rotundum.jpg` | — |
| PNS → Skull base · foramina → Openings → Foramen ovale | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Foramen ovale | — | `0147-systems-pns-skull-base-foramina-openings-foramen-ovale.jpg` | — |
| PNS → Skull base · foramina → Openings → Foramen spinosum | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Foramen spinosum | — | `0148-systems-pns-skull-base-foramina-openings-foramen-spinosum.jpg` | — |
| PNS → Skull base · foramina → Openings → Carotid canal | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Carotid canal | — | `0149-systems-pns-skull-base-foramina-openings-carotid-canal.jpg` | — |
| PNS → Skull base · foramina → Openings → Foramen lacerum | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Foramen lacerum | — | `0150-systems-pns-skull-base-foramina-openings-foramen-lacerum.jpg` | — |
| PNS → Skull base · foramina → Openings → Internal acoustic meatus | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Internal acoustic meatus | — | `0151-systems-pns-skull-base-foramina-openings-internal-acoustic-meatus.jpg` | — |
| PNS → Skull base · foramina → Openings → Stylomastoid foramen | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Stylomastoid foramen | — | `0152-systems-pns-skull-base-foramina-openings-stylomastoid-foramen.jpg` | — |
| PNS → Skull base · foramina → Openings → Jugular foramen | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Jugular foramen | — | `0153-systems-pns-skull-base-foramina-openings-jugular-foramen.jpg` | — |
| PNS → Skull base · foramina → Openings → Hypoglossal canal | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Hypoglossal canal | — | `0154-systems-pns-skull-base-foramina-openings-hypoglossal-canal.jpg` | — |
| PNS → Skull base · foramina → Openings → Foramen magnum | — | [partial](../../crates/oculum/src/body/systems.rs) · Skull base · foramina → Openings → Foramen magnum | — | `0155-systems-pns-skull-base-foramina-openings-foramen-magnum.jpg` | — |
| PNS → Upper limb → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Upper limb nerves | — | `0156-systems-pns-upper-limb-upper-limb-nerves.jpg` | — |
| PNS → Upper limb → Brachial plexus | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Brachial plexus | — | `0157-systems-pns-upper-limb-brachial-plexus.jpg` | — |
| PNS → Upper limb → Shoulder | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Shoulder | — | `0158-systems-pns-upper-limb-shoulder.jpg` | — |
| PNS → Upper limb → Axillary | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Axillary | — | `0159-systems-pns-upper-limb-axillary.jpg` | — |
| PNS → Upper limb → Musculocutaneous | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Musculocutaneous | — | `0160-systems-pns-upper-limb-musculocutaneous.jpg` | — |
| PNS → Upper limb → Median | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Median | — | `0161-systems-pns-upper-limb-median.jpg` | — |
| PNS → Upper limb → Ulnar | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Ulnar | — | `0162-systems-pns-upper-limb-ulnar.jpg` | — |
| PNS → Upper limb → Radial | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Radial | — | `0163-systems-pns-upper-limb-radial.jpg` | — |
| PNS → Upper limb → Anatomical relations → Axilla | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Anatomical relations → Axilla | — | `0164-systems-pns-upper-limb-anatomical-relations-axilla.jpg` | — |
| PNS → Upper limb → Anatomical relations → Cubital fossa | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Anatomical relations → Cubital fossa | — | `0165-systems-pns-upper-limb-anatomical-relations-cubital-fossa.jpg` | — |
| PNS → Upper limb → Anatomical relations → Carpal tunnel | — | [code](../../crates/oculum/src/body/systems.rs) · Upper limb → Anatomical relations → Carpal tunnel | — | `0166-systems-pns-upper-limb-anatomical-relations-carpal-tunnel.jpg` | — |
| PNS → Lower limb → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Lower limb nerves | — | `0167-systems-pns-lower-limb-lower-limb-nerves.jpg` | — |
| PNS → Lower limb → Lumbar plexus | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Lumbar plexus | — | `0168-systems-pns-lower-limb-lumbar-plexus.jpg` | — |
| PNS → Lower limb → Femoral | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Femoral | — | `0169-systems-pns-lower-limb-femoral.jpg` | — |
| PNS → Lower limb → Obturator | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Obturator | — | `0170-systems-pns-lower-limb-obturator.jpg` | — |
| PNS → Lower limb → Gluteal | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Gluteal | — | `0171-systems-pns-lower-limb-gluteal.jpg` | — |
| PNS → Lower limb → Sciatic | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Sciatic | — | `0172-systems-pns-lower-limb-sciatic.jpg` | — |
| PNS → Lower limb → Tibial | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Tibial | — | `0173-systems-pns-lower-limb-tibial.jpg` | — |
| PNS → Lower limb → Common fibular | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Common fibular | — | `0174-systems-pns-lower-limb-common-fibular.jpg` | — |
| PNS → Lower limb → Anatomical relations → Femoral triangle | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Anatomical relations → Femoral triangle | — | `0175-systems-pns-lower-limb-anatomical-relations-femoral-triangle.jpg` | — |
| PNS → Lower limb → Anatomical relations → Popliteal fossa | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Anatomical relations → Popliteal fossa | — | `0176-systems-pns-lower-limb-anatomical-relations-popliteal-fossa.jpg` | — |
| PNS → Lower limb → Anatomical relations → Tarsal tunnel | — | [code](../../crates/oculum/src/body/systems.rs) · Lower limb → Anatomical relations → Tarsal tunnel | — | `0177-systems-pns-lower-limb-anatomical-relations-tarsal-tunnel.jpg` | — |
| PNS → Myotomes → C5 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → C5 | — | `0178-systems-pns-myotomes-c5.jpg` | — |
| PNS → Myotomes → C6 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → C6 | — | `0179-systems-pns-myotomes-c6.jpg` | — |
| PNS → Myotomes → C7 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → C7 | — | `0180-systems-pns-myotomes-c7.jpg` | — |
| PNS → Myotomes → C8 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → C8 | — | `0181-systems-pns-myotomes-c8.jpg` | — |
| PNS → Myotomes → T1 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → T1 | — | `0182-systems-pns-myotomes-t1.jpg` | — |
| PNS → Myotomes → L2 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → L2 | — | `0183-systems-pns-myotomes-l2.jpg` | — |
| PNS → Myotomes → L3 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → L3 | — | `0184-systems-pns-myotomes-l3.jpg` | — |
| PNS → Myotomes → L4 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → L4 | — | `0185-systems-pns-myotomes-l4.jpg` | — |
| PNS → Myotomes → L5 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → L5 | — | `0186-systems-pns-myotomes-l5.jpg` | — |
| PNS → Myotomes → S1 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → S1 | — | `0187-systems-pns-myotomes-s1.jpg` | — |
| PNS → Myotomes → S2 | — | [partial](../../crates/oculum/src/body/systems.rs) · Myotomes → S2 | — | `0188-systems-pns-myotomes-s2.jpg` | — |

## 3D · Respiratory

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Respiratory → Overview | `Respiratory.jpg` | [code](../../crates/oculum/src/body.rs) · Respiratory → Overview | — | `0005-overview-respiratory.jpg` | — |
| Respiratory → Nasal mucosa | — | [code](../../crates/oculum/src/body/systems.rs) · Nasal mucosa | — | `0189-systems-respiratory-nasal-mucosa.jpg` | — |
| Respiratory → Nasal cartilages | — | [code](../../crates/oculum/src/body/systems.rs) · Nasal cartilages | — | `0190-systems-respiratory-nasal-cartilages.jpg` | — |
| Respiratory → Bronchial tree | — | [code](../../crates/oculum/src/body/systems.rs) · Bronchial tree | — | `0191-systems-respiratory-bronchial-tree.jpg` | — |
| Respiratory → Larynx and trachea → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Larynx and trachea → Larynx and trachea overview | — | `0192-systems-respiratory-larynx-and-trachea-larynx-and-trachea-overview.jpg` | — |
| Respiratory → Larynx and trachea → Vocal folds | — | [code](../../crates/oculum/src/body/systems.rs) · Larynx and trachea → Vocal folds | — | `0193-systems-respiratory-larynx-and-trachea-vocal-folds.jpg` | — |
| Respiratory → Lungs → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Lungs → Lungs overview | — | `0194-systems-respiratory-lungs-lungs-overview.jpg` | — |
| Respiratory → Lungs → Pleura | — | [code](../../crates/oculum/src/body/systems.rs) · Lungs → Pleura | — | `0195-systems-respiratory-lungs-pleura.jpg` | — |
| Respiratory → Lungs → Lung segments | — | [code](../../crates/oculum/src/body/systems.rs) · Lungs → Lung segments | — | `0196-systems-respiratory-lungs-lung-segments.jpg` | — |
| Respiratory → Lobule and alveolus → Lobules | — | [partial](../../crates/oculum/src/body/micro/lung.rs) · Illustrated sections → Lobule and alveolus → Lobules | — | — | — |
| Respiratory → Lobule and alveolus → Centre of the lobule | — | [partial](../../crates/oculum/src/body/micro/lung.rs) · Illustrated sections → Lobule and alveolus → Centre of the lobule | — | — | — |
| Respiratory → Lobule and alveolus → Acinus | — | [partial](../../crates/oculum/src/body/micro/lung.rs) · Illustrated sections → Lobule and alveolus → Acinus | — | — | — |
| Respiratory → Lobule and alveolus → Air and blood | — | [partial](../../crates/oculum/src/body/systems.rs) · Lobule and alveolus → Air and blood | — | Respiratory / Lobule and alveolus / Air and blood · lung · `0197-systems-respiratory-lobule-and-alveolus-air-and-blood-lung.jpg` | — |
| Respiratory → Lobule and alveolus → Septa and lymphatic vessels | — | [partial](../../crates/oculum/src/body/micro/lung.rs) · Illustrated sections → Lobule and alveolus → Septa and lymphatic vessels | — | — | — |
| Respiratory → Lobule and alveolus → Lobular pedicle | — | [partial](../../crates/oculum/src/body/micro/lung.rs) · Illustrated sections → Lobule and alveolus → Lobular pedicle | — | — | — |
| Respiratory → Lobule and alveolus → Pulmonary alveoli → Alveolar sac | — | [partial](../../crates/oculum/src/body/micro/lung.rs) · Illustrated sections → Lobule and alveolus → Alveolar sac | — | — | — |
| Respiratory → Lobule and alveolus → Pulmonary alveoli → Alveolar–capillary barrier | — | [partial](../../crates/oculum/src/body/micro/lung.rs) · Illustrated sections → Lobule and alveolus → Alveolar–capillary barrier | — | — | — |
| Respiratory → Lobule and alveolus → Pulmonary alveoli → The three layers | — | [partial](../../crates/oculum/src/body/micro/lung.rs) · Illustrated sections → Lobule and alveolus → The three layers | — | — | — |
| Respiratory → Lobule and alveolus → In the lung | — | [partial](../../crates/oculum/src/body/systems.rs) · Lobule and alveolus → In the lung | — | `0198-systems-respiratory-lobule-and-alveolus-in-the-lung.jpg` | — |

## 3D · Digestive

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Digestive → Overview | `Digestive.jpg` | [code](../../crates/oculum/src/body.rs) · Digestive → Overview | — | `0006-overview-digestive.jpg` | — |
| Digestive → Salivary glands | — | [code](../../crates/oculum/src/body/systems.rs) · Salivary glands | — | `0199-systems-digestive-salivary-glands.jpg` | — |
| Digestive → Digestive tract → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Digestive tract → Digestive tract overview | — | `0200-systems-digestive-digestive-tract-digestive-tract-overview.jpg` | — |
| Digestive → Digestive tract → Mouth and tongue | — | [code](../../crates/oculum/src/body/systems.rs) · Digestive tract → Mouth and tongue | — | `0201-systems-digestive-digestive-tract-mouth-and-tongue.jpg` | — |
| Digestive → Digestive tract → Pharynx | — | [code](../../crates/oculum/src/body/systems.rs) · Digestive tract → Pharynx | — | `0202-systems-digestive-digestive-tract-pharynx.jpg` | — |
| Digestive → Digestive tract → Oesophagus and stomach | — | [code](../../crates/oculum/src/body/systems.rs) · Digestive tract → Oesophagus and stomach | — | `0203-systems-digestive-digestive-tract-oesophagus-and-stomach.jpg` | — |
| Digestive → Digestive tract → Small intestine | — | [code](../../crates/oculum/src/body/systems.rs) · Digestive tract → Small intestine | — | `0204-systems-digestive-digestive-tract-small-intestine.jpg` | — |
| Digestive → Digestive tract → Colon and appendix | — | [code](../../crates/oculum/src/body/systems.rs) · Digestive tract → Colon and appendix | — | `0205-systems-digestive-digestive-tract-colon-and-appendix.jpg` | — |
| Digestive → Intestinal wall → Layers | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Intestinal wall → Layers | — | — | — |
| Digestive → Intestinal wall → Whole loop | — | [partial](../../crates/oculum/src/body/systems.rs) · Intestinal wall → Whole loop | — | Digestive / Intestinal wall / Whole loop · jejunum · `0206-systems-digestive-intestinal-wall-whole-loop-jejunum.jpg` | — |
| Digestive → Intestinal wall → Cross-section | — | [partial](../../crates/oculum/src/body/systems.rs) · Intestinal wall → Cross-section | — | `0207-systems-digestive-intestinal-wall-cross-section.jpg` | — |
| Digestive → Intestinal wall → Mucosa and circular folds | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Intestinal wall → Mucosa and circular folds | — | — | — |
| Digestive → Intestinal wall → Muscularis and plexuses | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Intestinal wall → Muscularis and plexuses | — | — | — |
| Digestive → Intestinal wall → Mesentery and vessels | — | [partial](../../crates/oculum/src/body/systems.rs) · Intestinal wall → Mesentery and vessels | — | `0208-systems-digestive-intestinal-wall-mesentery-and-vessels.jpg` | — |
| Digestive → Intestinal wall → Innervation | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Intestinal wall → Innervation | — | — | — |
| Digestive → Liver and pancreas → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Liver and pancreas → Liver and pancreas overview | — | `0209-systems-digestive-liver-and-pancreas-liver-and-pancreas-overview.jpg` | — |
| Digestive → Liver and pancreas → Liver segments | — | [code](../../crates/oculum/src/body/systems.rs) · Liver and pancreas → Liver segments | — | `0210-systems-digestive-liver-and-pancreas-liver-segments.jpg` | — |
| Digestive → Liver and pancreas → Biliary tract | — | [code](../../crates/oculum/src/body/systems.rs) · Liver and pancreas → Biliary tract | — | `0211-systems-digestive-liver-and-pancreas-biliary-tract.jpg` | — |
| Digestive → Liver and pancreas → Liver, stomach, pancreas and vessels | — | [partial](../../crates/oculum/src/body/systems.rs) · Liver and pancreas → Liver, stomach, pancreas and vessels | — | Digestive / Liver and pancreas / Liver, stomach and vessels · `0212-systems-digestive-liver-and-pancreas-liver-stomach-and-vessels.jpg` | — |
| Digestive → Hepatic lobule → Lobules | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Hepatic lobule → Lobules | — | — | — |
| Digestive → Hepatic lobule → Plates and sinusoids | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Hepatic lobule → Plates and sinusoids | — | — | — |
| Digestive → Hepatic lobule → Portal tract | — | [partial](../../crates/oculum/src/body/systems.rs) · Hepatic lobule → Portal tract | — | Digestive / Hepatic lobule / Portal tract · vessels and ducts · `0213-systems-digestive-hepatic-lobule-portal-tract-vessels-and-ducts.jpg` | — |
| Digestive → Hepatic lobule → Blood flow | — | [partial](../../crates/oculum/src/body/systems.rs) · Hepatic lobule → Blood flow | — | Digestive / Hepatic lobule / Blood flow · hepatic vessels · `0214-systems-digestive-hepatic-lobule-blood-flow-hepatic-vessels.jpg` | — |
| Digestive → Hepatic lobule → Biliary tract | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Hepatic lobule → Biliary tract | — | — | — |
| Digestive → Hepatic lobule → Classic lobule | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Hepatic lobule → Classic lobule | — | — | — |
| Digestive → Hepatic lobule → Portal lobule | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Hepatic lobule → Portal lobule | — | — | — |
| Digestive → Hepatic lobule → Acinus and zones | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Hepatic lobule → Acinus and zones | — | — | — |
| Digestive → Hepatic lobule → Hepatocyte and sinusoid | — | [partial](../../crates/oculum/src/body/micro/digestive.rs) · Illustrated sections → Hepatic lobule → Hepatocyte and sinusoid | — | — | — |
| Digestive → Hepatic lobule → In the liver | — | [partial](../../crates/oculum/src/body/systems.rs) · Hepatic lobule → In the liver | — | `0215-systems-digestive-hepatic-lobule-in-the-liver.jpg` | — |

## 3D · Urogenital

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Urogenital → Overview | `Urogenital.jpg` | [code](../../crates/oculum/src/body.rs) · Urogenital → Overview | — | `0007-overview-urogenital.jpg` | — |
| Urogenital → Genital | — | [code](../../crates/oculum/src/body/systems.rs) · Genital | — | Urogenital / Genital · male · `0216-systems-urogenital-genital-male.jpg` | — |
| Urogenital → Kidneys and urinary tract → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Kidneys and urinary tract → Urinary tract overview | — | `0217-systems-urogenital-kidneys-and-urinary-tract-urinary-tract-overview.jpg` | — |
| Urogenital → Kidneys and urinary tract → Kidney | — | [code](../../crates/oculum/src/body/systems.rs) · Kidneys and urinary tract → Kidney | — | `0218-systems-urogenital-kidneys-and-urinary-tract-kidney.jpg` | — |
| Urogenital → Kidneys and urinary tract → Bladder and urethra | — | [code](../../crates/oculum/src/body/systems.rs) · Kidneys and urinary tract → Bladder and urethra | — | `0219-systems-urogenital-kidneys-and-urinary-tract-bladder-and-urethra.jpg` | — |
| Urogenital → Kidneys and urinary tract → Kidneys and vessels | — | [code](../../crates/oculum/src/body/systems.rs) · Kidneys and urinary tract → Kidneys and vessels | — | `0220-systems-urogenital-kidneys-and-urinary-tract-kidneys-and-vessels.jpg` | — |
| Urogenital → Female genital → Overview | — | [code](../../crates/oculum/src/body/systems.rs) · Female genital → Female genital overview | — | `0221-systems-urogenital-female-genital-female-genital-overview.jpg` | — |
| Urogenital → Female genital → Uterus and adnexa | — | [code](../../crates/oculum/src/body/systems.rs) · Female genital → Uterus and adnexa | — | `0222-systems-urogenital-female-genital-uterus-and-adnexa.jpg` | — |
| Urogenital → Female genital → Bladder, vagina, rectum | — | [code](../../crates/oculum/src/body/systems.rs) · Female genital → Bladder, vagina, rectum | — | `0223-systems-urogenital-female-genital-bladder-vagina-rectum.jpg` | — |
| Urogenital → Female genital → Vessels and ureters | — | [code](../../crates/oculum/src/body/systems.rs) · Female genital → Vessels and ureters | — | `0224-systems-urogenital-female-genital-vessels-and-ureters.jpg` | — |
| Urogenital → Female genital → Peritoneum and pouch of Douglas | — | [code](../../crates/oculum/src/body/systems.rs) · Female genital → Peritoneum and pouch of Douglas | — | `0225-systems-urogenital-female-genital-peritoneum-and-pouch-of-douglas.jpg` | — |
| Urogenital → Female genital → Vulva and perineum | — | [code](../../crates/oculum/src/body/systems.rs) · Female genital → Vulva and perineum | — | `0226-systems-urogenital-female-genital-vulva-and-perineum.jpg` | — |
| Urogenital → Female genital → Perineal muscles | — | [code](../../crates/oculum/src/body/systems.rs) · Female genital → Perineal muscles | — | `0227-systems-urogenital-female-genital-perineal-muscles.jpg` | — |
| Urogenital → Female genital → All | — | [code](../../crates/oculum/src/body/systems.rs) · Female genital → All | — | `0228-systems-urogenital-female-genital-all.jpg` | — |
| Urogenital → Kidney structure → Section view | — | [code](../../crates/oculum/src/body/systems.rs) · Kidney structure → Section view | — | `0229-systems-urogenital-kidney-structure-section-view.jpg` | — |
| Urogenital → Kidney structure → Whole kidney | — | [code](../../crates/oculum/src/body/systems.rs) · Kidney structure → Whole kidney | — | `0230-systems-urogenital-kidney-structure-whole-kidney.jpg` | — |
| Urogenital → Kidney structure → Cortex and medulla | — | [partial](../../crates/oculum/src/body/micro/kidney.rs) · Illustrated sections → Kidney structure → Cortex and medulla | — | — | — |
| Urogenital → Kidney structure → Upper urinary tract | — | [code](../../crates/oculum/src/body/systems.rs) · Kidney structure → Upper urinary tract | — | `0232-systems-urogenital-kidney-structure-upper-urinary-tract.jpg` | — |
| Urogenital → Kidney structure → Blood supply | — | [code](../../crates/oculum/src/body/systems.rs) · Kidney structure → Blood supply | — | `0233-systems-urogenital-kidney-structure-blood-supply.jpg` | — |
| Urogenital → Kidney structure → Nephron → Overview | — | [partial](../../crates/oculum/src/body/micro/kidney.rs) · Illustrated sections → Kidney structure → Overview | — | — | — |
| Urogenital → Kidney structure → Nephron → Cortical nephron | — | [partial](../../crates/oculum/src/body/micro/kidney.rs) · Illustrated sections → Kidney structure → Cortical nephron | — | — | — |
| Urogenital → Kidney structure → Nephron → Juxtamedullary nephron | — | [partial](../../crates/oculum/src/body/micro/kidney.rs) · Illustrated sections → Kidney structure → Juxtamedullary nephron | — | — | — |
| Urogenital → Kidney structure → Nephron → Renal corpuscle | — | [partial](../../crates/oculum/src/body/micro/kidney.rs) · Illustrated sections → Kidney structure → Renal corpuscle | — | — | — |
| Urogenital → Kidney structure → Nephron → Tubule and loop | — | [partial](../../crates/oculum/src/body/micro/kidney.rs) · Illustrated sections → Kidney structure → Tubule and loop | — | — | — |
| Urogenital → Kidney structure → Nephron → Nephron vessels | — | [partial](../../crates/oculum/src/body/micro/kidney.rs) · Illustrated sections → Kidney structure → Nephron vessels | — | — | — |

## 3D · Endocrine

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Endocrine → Overview | `Endocrine.jpg` | [code](../../crates/oculum/src/body.rs) · Endocrine → Overview | — | `0008-overview-endocrine.jpg` | — |
| Endocrine → Thyroid and parathyroids | — | [code](../../crates/oculum/src/body/systems.rs) · Thyroid and parathyroids | — | `0234-systems-endocrine-thyroid-and-parathyroids.jpg` | — |
| Endocrine → Pituitary and pineal glands | — | [code](../../crates/oculum/src/body/systems.rs) · Pituitary and pineal glands | — | `0235-systems-endocrine-pituitary-and-pineal-glands.jpg` | — |
| Endocrine → Suprarenal glands | — | [code](../../crates/oculum/src/body/systems.rs) · Suprarenal glands | — | `0236-systems-endocrine-suprarenal-glands.jpg` | — |

## Layer switches

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Layers → Skeleton | — | [code](../../crates/oculum/src/body/tree.rs) · Skeleton | — | `0439-layers-bones.jpg` | — |
| Layers → Muscles | — | [code](../../crates/oculum/src/body.rs) · Muscles | — | `0440-layers-muscles.jpg` | — |
| Layers → Heart | — | [code](../../crates/oculum/src/body.rs) · Heart | — | `0444-layers-heart.jpg` | — |
| Layers → Arteries | — | [code](../../crates/oculum/src/body.rs) · Arteries | — | `0442-layers-arteries.jpg` | — |
| Layers → Veins | — | [code](../../crates/oculum/src/body.rs) · Veins | — | `0443-layers-veins.jpg` | — |
| Layers → Nerves | — | [code](../../crates/oculum/src/body/tree.rs) · Nerves | — | `0454-layers-peripheral-nerves.jpg` | — |
| Layers → Brain and spinal cord | — | [code](../../crates/oculum/src/body/tree.rs) · Brain and spinal cord | — | `0445-layers-nerves-brain.jpg` | — |
| Layers → Eye and ear | — | [code](../../crates/oculum/src/body/tree.rs) · Eye and ear | — | `0451-layers-special-senses.jpg` | — |
| Layers → Dermatomes | — | [code](../../crates/oculum/src/body.rs) · Dermatomes | — | `0455-layers-dermatomes.jpg` | — |
| Layers → Sensory territories | — | [code](../../crates/oculum/src/body.rs) · Sensory territories | — | `0456-layers-sensory-territories.jpg` | — |
| Layers → Respiratory | — | [code](../../crates/oculum/src/body.rs) · Respiratory | — | `0446-layers-respiratory.jpg` | — |
| Layers → Digestive | — | [code](../../crates/oculum/src/body.rs) · Digestive | — | `0447-layers-digestive.jpg` | — |
| Layers → Urinary | — | [code](../../crates/oculum/src/body.rs) · Urinary | — | `0448-layers-urinary.jpg` | — |
| Layers → Genital | — | [code](../../crates/oculum/src/body/tree.rs) · Genital | — | `0452-layers-reproductive.jpg` | — |
| Layers → Female genital | — | [code](../../crates/oculum/src/body.rs) · Female genital | — | `0457-layers-female-genital.jpg` | — |
| Layers → Endocrine | — | [code](../../crates/oculum/src/body.rs) · Endocrine | — | `0449-layers-endocrine.jpg` | — |
| Layers → Lymphatic | — | [code](../../crates/oculum/src/body.rs) · Lymphatic | — | `0450-layers-lymphatic.jpg` | — |
| Layers → Joints | — | [code](../../crates/oculum/src/body/tree.rs) · Joints | — | `0441-layers-connective-tissue.jpg` | — |

## Layer groups

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Layers → Muscles → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs) · Head and neck | — | — | — |
| Layers → Muscles → Thorax | — | [code](../../crates/oculum/src/body/tree.rs) · Thorax | — | — | — |
| Layers → Muscles → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs) · Abdomen and pelvis | — | — | — |
| Layers → Muscles → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs) · Upper limb | — | — | — |
| Layers → Muscles → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs) · Lower limb | — | — | — |
| Layers → Heart → Cavities | — | [code](../../crates/oculum/src/body/tree.rs) · Cavities | — | — | — |
| Layers → Heart → Papillary muscles | — | [code](../../crates/oculum/src/body/tree.rs) · Papillary muscles | — | — | — |
| Layers → Heart → Valves | — | [code](../../crates/oculum/src/body/tree.rs) · Valves | — | — | — |
| Layers → Arteries → Coronary arteries | — | [code](../../crates/oculum/src/body/tree.rs) · Coronary arteries | — | — | — |
| Layers → Arteries → Pulmonary arteries | — | [code](../../crates/oculum/src/body/tree.rs) · Pulmonary arteries | — | — | — |
| Layers → Arteries → Cerebral arterial circle and meningeal arteries | — | [code](../../crates/oculum/src/body/tree.rs) · Cerebral arterial circle and meningeal arteries | — | — | — |
| Layers → Arteries → Cerebral and meningeal arteries | — | [code](../../crates/oculum/src/body/tree.rs) · Cerebral and meningeal arteries | — | — | — |
| Layers → Arteries → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs) · Head and neck | — | — | — |
| Layers → Arteries → Thorax | — | [code](../../crates/oculum/src/body/tree.rs) · Thorax | — | — | — |
| Layers → Arteries → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs) · Abdomen and pelvis | — | — | — |
| Layers → Arteries → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs) · Upper limb | — | — | — |
| Layers → Arteries → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs) · Lower limb | — | — | — |
| Layers → Veins → Veins of the heart | — | [code](../../crates/oculum/src/body/tree.rs) · Veins of the heart | — | — | — |
| Layers → Veins → Pulmonary veins | — | [code](../../crates/oculum/src/body/tree.rs) · Pulmonary veins | — | — | — |
| Layers → Veins → Venous sinuses and veins of the brain | — | [code](../../crates/oculum/src/body/tree.rs) · Venous sinuses and veins of the brain | — | — | — |
| Layers → Veins → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs) · Head and neck | — | — | — |
| Layers → Veins → Thorax | — | [code](../../crates/oculum/src/body/tree.rs) · Thorax | — | — | — |
| Layers → Veins → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs) · Abdomen and pelvis | — | — | — |
| Layers → Veins → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs) · Upper limb | — | — | — |
| Layers → Veins → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs) · Lower limb | — | — | — |
| Layers → Nerves → Cranial nerves | — | [code](../../crates/oculum/src/body/tree.rs) · Cranial nerves | — | — | — |
| Layers → Nerves → Brachial plexus and upper limb | — | [code](../../crates/oculum/src/body/tree.rs) · Brachial plexus and upper limb | — | — | — |
| Layers → Nerves → Lumbosacral plexus and lower limb | — | [code](../../crates/oculum/src/body/tree.rs) · Lumbosacral plexus and lower limb | — | — | — |
| Layers → Nerves → Trunk nerves | — | [code](../../crates/oculum/src/body/tree.rs) · Trunk nerves | — | — | — |
| Layers → Brain and spinal cord → Brainstem | — | [code](../../crates/oculum/src/body/tree.rs) · Brainstem | — | — | — |
| Layers → Brain and spinal cord → Spinal cord | — | [code](../../crates/oculum/src/body/tree.rs) · Spinal cord | — | — | — |
| Layers → Brain and spinal cord → Frontal lobe | — | [code](../../crates/oculum/src/body/tree.rs) · Frontal lobe | — | — | — |
| Layers → Brain and spinal cord → Parietal lobe | — | [code](../../crates/oculum/src/body/tree.rs) · Parietal lobe | — | — | — |
| Layers → Brain and spinal cord → Temporal lobe | — | [code](../../crates/oculum/src/body/tree.rs) · Temporal lobe | — | — | — |
| Layers → Brain and spinal cord → Occipital lobe | — | [code](../../crates/oculum/src/body/tree.rs) · Occipital lobe | — | — | — |
| Layers → Brain and spinal cord → Insula | — | [code](../../crates/oculum/src/body/tree.rs) · Insula | — | — | — |
| Layers → Brain and spinal cord → Limbic lobe | — | [code](../../crates/oculum/src/body/tree.rs) · Limbic lobe | — | — | — |
| Layers → Brain and spinal cord → Corpus callosum and other | — | [code](../../crates/oculum/src/body/tree.rs) · Corpus callosum and other | — | — | — |
| Layers → Brain and spinal cord → Cerebellum | — | [code](../../crates/oculum/src/body/tree.rs) · Cerebellum | — | — | — |
| Layers → Brain and spinal cord → Grey nuclei | — | [code](../../crates/oculum/src/body/tree.rs) · Grey nuclei | — | — | — |
| Layers → Brain and spinal cord → White matter | — | [code](../../crates/oculum/src/body/tree.rs) · White matter | — | — | — |
| Layers → Brain and spinal cord → Ventricles and CSF | — | [code](../../crates/oculum/src/body/tree.rs) · Ventricles and CSF | — | — | — |
| Layers → Brain and spinal cord → Meninges | — | [code](../../crates/oculum/src/body/tree.rs) · Meninges | — | — | — |
| Layers → Eye and ear → Lacrimal apparatus | — | [code](../../crates/oculum/src/body/tree.rs) · Lacrimal apparatus | — | — | — |
| Layers → Eye and ear → Ear | — | [code](../../crates/oculum/src/body/tree.rs) · Ear | — | — | — |
| Layers → Eye and ear → Eye | — | [code](../../crates/oculum/src/body/tree.rs) · Eye | — | — | — |
| Layers → Dermatomes → Trigeminal V1–V3 | — | gap | — | — | — |
| Layers → Dermatomes → Cervical C2–C8 | — | gap | — | — | — |
| Layers → Dermatomes → Thoracic T1–T12 | — | gap | — | — | — |
| Layers → Dermatomes → Lumbar L1–L5 | — | gap | — | — | — |
| Layers → Dermatomes → Sacral S1–S5 | — | gap | — | — | — |
| Layers → Sensory territories → Head and neck | — | gap | — | — | — |
| Layers → Sensory territories → Upper limb | — | gap | — | — | — |
| Layers → Sensory territories → Trunk and perineum | — | gap | — | — | — |
| Layers → Sensory territories → Lower limb | — | gap | — | — | — |
| Layers → Respiratory → Nasal cartilages | — | [code](../../crates/oculum/src/body/tree.rs) · Nasal cartilages | — | — | — |
| Layers → Respiratory → Larynx, pharynx, trachea | — | [code](../../crates/oculum/src/body/tree.rs) · Larynx, pharynx, trachea | — | — | — |
| Layers → Respiratory → Segmental bronchi | — | [code](../../crates/oculum/src/body/tree.rs) · Segmental bronchi | — | — | — |
| Layers → Respiratory → Main and lobar bronchi | — | [code](../../crates/oculum/src/body/tree.rs) · Main and lobar bronchi | — | — | — |
| Layers → Respiratory → Pleura | — | [code](../../crates/oculum/src/body/tree.rs) · Pleura | — | — | — |
| Layers → Respiratory → Lobes and segments | — | [code](../../crates/oculum/src/body/tree.rs) · Lobes and segments | — | — | — |
| Layers → Digestive → Mouth and pharynx | — | [code](../../crates/oculum/src/body/tree.rs) · Mouth and pharynx | — | — | — |
| Layers → Digestive → Salivary glands | — | [code](../../crates/oculum/src/body/tree.rs) · Salivary glands | — | — | — |
| Layers → Digestive → Oesophagus and stomach | — | [code](../../crates/oculum/src/body/tree.rs) · Oesophagus and stomach | — | — | — |
| Layers → Digestive → Intestines | — | [code](../../crates/oculum/src/body/tree.rs) · Intestines | — | — | — |
| Layers → Digestive → Liver and segments | — | [code](../../crates/oculum/src/body/tree.rs) · Liver and segments | — | — | — |
| Layers → Digestive → Biliary tract and pancreas | — | [code](../../crates/oculum/src/body/tree.rs) · Biliary tract and pancreas | — | — | — |
| Layers → Digestive → Peritoneum | — | [code](../../crates/oculum/src/body/tree.rs) · Peritoneum | — | — | — |
| Layers → Urinary → Kidney | — | [code](../../crates/oculum/src/body/tree.rs) · Kidney | — | — | — |
| Layers → Urinary → Renal pelvis | — | [code](../../crates/oculum/src/body/tree.rs) · Renal pelvis | — | — | — |
| Layers → Urinary → Ureter | — | [code](../../crates/oculum/src/body/tree.rs) · Ureter | — | — | — |
| Layers → Urinary → Urethra | — | [code](../../crates/oculum/src/body/tree.rs) · Urethra | — | — | — |
| Layers → Urinary → Bladder | — | [code](../../crates/oculum/src/body/tree.rs) · Bladder | — | — | — |
| Layers → Genital → Corpus cavernosum of penis | — | [code](../../crates/oculum/src/body/tree.rs) · Corpus cavernosum of penis | — | — | — |
| Layers → Genital → Corpus spongiosum of penis | — | [code](../../crates/oculum/src/body/tree.rs) · Corpus spongiosum of penis | — | — | — |
| Layers → Genital → Vas deferens | — | [code](../../crates/oculum/src/body/tree.rs) · Vas deferens | — | — | — |
| Layers → Genital → Ejaculatory duct | — | [code](../../crates/oculum/src/body/tree.rs) · Ejaculatory duct | — | — | — |
| Layers → Genital → Epididymis | — | [code](../../crates/oculum/src/body/tree.rs) · Epididymis | — | — | — |
| Layers → Genital → Glans penis | — | [code](../../crates/oculum/src/body/tree.rs) · Glans penis | — | — | — |
| Layers → Genital → Prostate | — | [code](../../crates/oculum/src/body/tree.rs) · Prostate | — | — | — |
| Layers → Genital → Seminal vesicle | — | [code](../../crates/oculum/src/body/tree.rs) · Seminal vesicle | — | — | — |
| Layers → Genital → Testis | — | [code](../../crates/oculum/src/body/tree.rs) · Testis | — | — | — |
| Layers → Female genital → Uterus, tubes, ovaries | — | gap | — | — | — |
| Layers → Female genital → Vagina | — | gap | — | — | — |
| Layers → Female genital → Perineal muscles | — | gap | — | — | — |
| Layers → Female genital → Vulva and clitoris | — | gap | — | — | — |
| Layers → Female genital → Bladder, urethra, ureters | — | gap | — | — | — |
| Layers → Female genital → Sigmoid colon | — | gap | — | — | — |
| Layers → Female genital → Rectum and anal canal | — | gap | — | — | — |
| Layers → Female genital → Arteries | — | gap | — | — | — |
| Layers → Female genital → Veins | — | gap | — | — | — |
| Layers → Female genital → Ligaments | — | gap | — | — | — |
| Layers → Female genital → Peritoneum and pouches | — | gap | — | — | — |
| Layers → Female genital → Bony pelvis | — | gap | — | — | — |
| Layers → Endocrine → Adenohypophysis | — | [code](../../crates/oculum/src/body/tree.rs) · Adenohypophysis | — | — | — |
| Layers → Endocrine → Inferior parathyroid gland | — | [code](../../crates/oculum/src/body/tree.rs) · Inferior parathyroid gland | — | — | — |
| Layers → Endocrine → Neurohypophysis | — | [code](../../crates/oculum/src/body/tree.rs) · Neurohypophysis | — | — | — |
| Layers → Endocrine → Pineal gland | — | [code](../../crates/oculum/src/body/tree.rs) · Pineal gland | — | — | — |
| Layers → Endocrine → Superior parathyroid gland | — | [code](../../crates/oculum/src/body/tree.rs) · Superior parathyroid gland | — | — | — |
| Layers → Endocrine → Adrenal gland | — | [code](../../crates/oculum/src/body/tree.rs) · Adrenal gland | — | — | — |
| Layers → Endocrine → Thyroid gland | — | [code](../../crates/oculum/src/body/tree.rs) · Thyroid gland | — | — | — |
| Layers → Lymphatic → Spleen, thymus, tonsils | — | [code](../../crates/oculum/src/body/tree.rs) · Spleen, thymus, tonsils | — | — | — |
| Layers → Lymphatic → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs) · Head and neck | — | — | — |
| Layers → Lymphatic → Thorax | — | [code](../../crates/oculum/src/body/tree.rs) · Thorax | — | — | — |
| Layers → Lymphatic → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs) · Abdomen and pelvis | — | — | — |
| Layers → Lymphatic → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs) · Upper limb | — | — | — |
| Layers → Lymphatic → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs) · Lower limb | — | — | — |
| Layers → Joints → Head and neck | — | [code](../../crates/oculum/src/body/tree.rs) · Head and neck | — | — | — |
| Layers → Joints → Thorax | — | [code](../../crates/oculum/src/body/tree.rs) · Thorax | — | — | — |
| Layers → Joints → Abdomen and pelvis | — | [code](../../crates/oculum/src/body/tree.rs) · Abdomen and pelvis | — | — | — |
| Layers → Joints → Upper limb | — | [code](../../crates/oculum/src/body/tree.rs) · Upper limb | — | — | — |
| Layers → Joints → Lower limb | — | [code](../../crates/oculum/src/body/tree.rs) · Lower limb | — | — | — |

## Menu states

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Menu → Muscles | `muscle-menu.jpg`<br>`muscles/00-menu.jpg`<br>`iphone-se/easyanat/320-muscle-menu.jpg`<br>`iphone-se/easyanat/375-muscle-menu.jpg` | [code](../../crates/oculum/src/body.rs) · Muscles | — | — | — |
| Menu → Muscles → Movements | `muscles/01a-movements.jpg` | [code](../../crates/oculum/src/body/muscles.rs) · Movements | — | — | — |
| Menu → Muscles → Head and neck | `muscles/10a-head-and-neck.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Head and neck | — | — | — |
| Menu → Muscles → Thorax and back | `muscles/19a-thorax-and-back.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Thorax and back | — | — | — |
| Menu → Muscles → Abdomen and pelvis | `muscles/24a-abdomen-and-pelvis.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Abdomen and pelvis | — | — | — |
| Menu → Muscles → Upper limb | `muscles/29a-upper-limb.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Upper limb | — | — | — |
| Menu → Muscles → Upper limb → Arm | `muscles/32a-arm.jpg` | [code](../../crates/oculum/src/body/muscles.rs) · Arm | — | — | — |
| Menu → Muscles → Upper limb → Forearm | `muscles/34a-forearm.jpg` | [code](../../crates/oculum/src/body/muscles.rs) · Forearm | — | — | — |
| Menu → Muscles → Lower limb | `muscles/38a-lower-limb.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Lower limb | — | — | — |
| Menu → Muscles → Lower limb → Thigh | `muscles/40a-thigh.jpg` | [code](../../crates/oculum/src/body/muscles.rs) · Thigh | — | — | — |
| Menu → Muscles → Lower limb → Leg | `muscles/43a-leg.jpg` | [code](../../crates/oculum/src/body/muscles.rs) · Leg | — | — | — |

## Muscle views

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Muscles → Head and neck → Mastication → Lateral | `muscles/13-mastication.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Lateral | — | `0240-muscles-head-and-neck-mastication-lateral.jpg` | — |
| Muscles → Head and neck → Mastication → Pterygoids | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Pterygoids | — | `0241-muscles-head-and-neck-mastication-pterygoids.jpg` | — |
| Muscles → Head and neck → Eye → Lateral | `muscles/16-eye.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Lateral | — | `0244-muscles-head-and-neck-eye-lateral.jpg` | — |
| Muscles → Head and neck → Eye → Medial | `muscles/16a-medial.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Medial | — | `0245-muscles-head-and-neck-eye-medial.jpg` | — |
| Muscles → Head and neck → Neck → Overview | `muscles/17-neck.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0246-muscles-head-and-neck-neck-overview.jpg` | — |
| Muscles → Head and neck → Neck → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Deep plane | — | `0247-muscles-head-and-neck-neck-deep-plane.jpg` | — |
| Muscles → Head and neck → Larynx → Posterior | `muscles/18-larynx.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Posterior | — | `0248-muscles-head-and-neck-larynx-posterior.jpg` | — |
| Muscles → Head and neck → Larynx → Lateral | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Lateral | — | `0249-muscles-head-and-neck-larynx-lateral.jpg` | — |
| Muscles → Thorax and back → Superficial back → Overview | `muscles/21-superficial-back.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0252-muscles-thorax-and-back-superficial-back-overview.jpg` | — |
| Muscles → Thorax and back → Superficial back → Under trapezius | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Under trapezius | — | `0253-muscles-thorax-and-back-superficial-back-under-trapezius.jpg` | — |
| Muscles → Thorax and back → Erector spinae → Overview | `muscles/22-erector-spinae.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0254-muscles-thorax-and-back-erector-spinae-overview.jpg` | — |
| Muscles → Thorax and back → Erector spinae → Erectors | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Erectors | — | `0255-muscles-thorax-and-back-erector-spinae-erectors.jpg` | — |
| Muscles → Thorax and back → Thoracic wall → Overview | `muscles/23-thoracic-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0256-muscles-thorax-and-back-thoracic-wall-overview.jpg` | — |
| Muscles → Thorax and back → Thoracic wall → Intercostals | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Intercostals | — | `0257-muscles-thorax-and-back-thoracic-wall-intercostals.jpg` | — |
| Muscles → Abdomen and pelvis → Anterolateral wall → Superficial | `muscles/26-anterolateral-wall.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Superficial | — | `0260-muscles-abdomen-and-pelvis-anterolateral-wall-superficial.jpg` | — |
| Muscles → Abdomen and pelvis → Anterolateral wall → Internal | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Internal | — | `0261-muscles-abdomen-and-pelvis-anterolateral-wall-internal.jpg` | — |
| Muscles → Abdomen and pelvis → Anterolateral wall → Transverse | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Transverse | — | `0262-muscles-abdomen-and-pelvis-anterolateral-wall-transverse.jpg` | — |
| Muscles → Abdomen and pelvis → Diaphragm → Inferior | `muscles/28-diaphragm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Inferior | — | `0264-muscles-abdomen-and-pelvis-diaphragm-inferior.jpg` | — |
| Muscles → Abdomen and pelvis → Diaphragm → Passages | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Passages | — | `0265-muscles-abdomen-and-pelvis-diaphragm-passages.jpg` | — |
| Muscles → Abdomen and pelvis → Pelvic floor → Superior | `muscles/29-pelvic-floor.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Superior | — | `0266-muscles-abdomen-and-pelvis-pelvic-floor-superior.jpg` | — |
| Muscles → Abdomen and pelvis → Pelvic floor → Inferior | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Inferior | — | `0267-muscles-abdomen-and-pelvis-pelvic-floor-inferior.jpg` | — |
| Muscles → Upper limb → Rotator cuff → Posterior | `muscles/31-rotator-cuff.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Posterior | — | `0269-muscles-upper-limb-rotator-cuff-posterior.jpg` | — |
| Muscles → Upper limb → Rotator cuff → Anterior | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Anterior | — | `0270-muscles-upper-limb-rotator-cuff-anterior.jpg` | — |
| Muscles → Upper limb → Shoulder and girdle → Anterior | `muscles/32-shoulder-and-girdle.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Anterior | — | `0271-muscles-upper-limb-shoulder-and-girdle-anterior.jpg` | — |
| Muscles → Upper limb → Shoulder and girdle → Posterior | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Posterior | — | `0272-muscles-upper-limb-shoulder-and-girdle-posterior.jpg` | — |
| Muscles → Upper limb → Arm → Anterior arm → Overview | `muscles/33-anterior-arm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0273-muscles-upper-limb-anterior-arm-overview.jpg` | — |
| Muscles → Upper limb → Arm → Anterior arm → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Deep plane | — | `0274-muscles-upper-limb-anterior-arm-deep-plane.jpg` | — |
| Muscles → Upper limb → Forearm → Anterior forearm → Overview | `muscles/35-anterior-forearm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0276-muscles-upper-limb-anterior-forearm-overview.jpg` | — |
| Muscles → Upper limb → Forearm → Anterior forearm → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Deep plane | — | `0277-muscles-upper-limb-anterior-forearm-deep-plane.jpg` | — |
| Muscles → Upper limb → Forearm → Posterior forearm → Overview | `muscles/36-posterior-forearm.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0278-muscles-upper-limb-posterior-forearm-overview.jpg` | — |
| Muscles → Upper limb → Forearm → Posterior forearm → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Deep plane | — | `0279-muscles-upper-limb-posterior-forearm-deep-plane.jpg` | — |
| Muscles → Upper limb → Hand → Palm | `muscles/38-hand.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Palm | — | `0281-muscles-upper-limb-hand-palm.jpg` | — |
| Muscles → Upper limb → Hand → Dorsum | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Dorsum | — | `0282-muscles-upper-limb-hand-dorsum.jpg` | — |
| Muscles → Lower limb → Gluteals → Overview | `muscles/40-gluteals.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0284-muscles-lower-limb-gluteals-overview.jpg` | — |
| Muscles → Lower limb → Gluteals → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Deep plane | — | `0285-muscles-lower-limb-gluteals-deep-plane.jpg` | — |
| Muscles → Lower limb → Thigh → Anterior thigh → Overview | `muscles/41-anterior-thigh.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0286-muscles-lower-limb-anterior-thigh-overview.jpg` | — |
| Muscles → Lower limb → Thigh → Anterior thigh → Quadriceps | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Quadriceps | — | `0287-muscles-lower-limb-anterior-thigh-quadriceps.jpg` | — |
| Muscles → Lower limb → Thigh → Adductors → Overview | `muscles/42-adductors.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0288-muscles-lower-limb-adductors-overview.jpg` | — |
| Muscles → Lower limb → Thigh → Adductors → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Deep plane | — | `0289-muscles-lower-limb-adductors-deep-plane.jpg` | — |
| Muscles → Lower limb → Leg → Anterior leg → Anterior | `muscles/44-anterior-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Anterior | — | `0291-muscles-lower-limb-anterior-leg-anterior.jpg` | — |
| Muscles → Lower limb → Leg → Anterior leg → Ankle | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Ankle | — | `0292-muscles-lower-limb-anterior-leg-ankle.jpg` | — |
| Muscles → Lower limb → Leg → Lateral leg → Lateral | `muscles/45-lateral-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Lateral | — | `0293-muscles-lower-limb-lateral-leg-lateral.jpg` | — |
| Muscles → Lower limb → Leg → Lateral leg → Ankle | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Ankle | — | `0294-muscles-lower-limb-lateral-leg-ankle.jpg` | — |
| Muscles → Lower limb → Leg → Posterior leg → Overview | `muscles/46-posterior-leg.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Overview | — | `0295-muscles-lower-limb-posterior-leg-overview.jpg` | — |
| Muscles → Lower limb → Leg → Posterior leg → Deep plane | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Deep plane | — | `0296-muscles-lower-limb-posterior-leg-deep-plane.jpg` | — |
| Muscles → Lower limb → Leg → Posterior leg → Ankle | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Ankle | — | `0297-muscles-lower-limb-posterior-leg-ankle.jpg` | — |
| Muscles → Lower limb → Foot → Sole | `muscles/48-foot.jpg` | [code](../../crates/oculum/src/body/muscles/regions.rs) · Sole | — | `0299-muscles-lower-limb-foot-sole.jpg` | — |
| Muscles → Lower limb → Foot → Deep | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Deep | — | `0300-muscles-lower-limb-foot-deep.jpg` | — |
| Muscles → Lower limb → Foot → Dorsum | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Dorsum | — | `0301-muscles-lower-limb-foot-dorsum.jpg` | — |
| Muscles → Lower limb → Foot → Sheaths | — | [code](../../crates/oculum/src/body/muscles/regions.rs) · Sheaths | — | `0302-muscles-lower-limb-foot-sheaths.jpg` | — |
| Muscles → Attachments → Vastus intermedius origin | `muscles/10b-origin.jpg` | [partial](../../crates/oculum/src/body/muscles.rs) · Attachments | — | — | — |
| Muscles → Attachments → Pronator quadratus insertion | `muscles/10c-insertion.jpg` | [partial](../../crates/oculum/src/body/muscles.rs) · Attachments | — | — | — |
| Muscles → Head and neck → Eye → Medial → Labels off | `muscles/16b-labels-off.jpg` | [code](../../crates/oculum/src/body/muscles.rs) · Labels | — | — | — |

## Motion tabs

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Muscles → Movements → Locomotion → Walking | `movements/01-walking.jpg`<br>`muscles/02-locomotion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Walking | — | `0303-movements-locomotion-walking-start.jpg`<br>`0304-movements-locomotion-walking-mid.jpg`<br>`0305-movements-locomotion-walking-end.jpg` | — |
| Muscles → Movements → Locomotion → Running | `movements/02-running.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Running | — | `0306-movements-locomotion-running-start.jpg`<br>`0307-movements-locomotion-running-mid.jpg`<br>`0308-movements-locomotion-running-end.jpg` | — |
| Muscles → Movements → Locomotion → Vertical jump | `movements/03-jump.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Vertical jump | — | `0309-movements-locomotion-vertical-jump-start.jpg`<br>`0310-movements-locomotion-vertical-jump-mid.jpg`<br>`0311-movements-locomotion-vertical-jump-end.jpg` | — |
| Muscles → Movements → Strength training → Squat | `movements/04-squat.jpg`<br>`muscles/03-strength-training.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Squat | — | `0312-movements-strength-training-squat-start.jpg`<br>`0313-movements-strength-training-squat-mid.jpg`<br>`0314-movements-strength-training-squat-end.jpg` | — |
| Muscles → Movements → Strength training → Push-ups | `movements/05-push-ups.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Push-ups | — | `0315-movements-strength-training-push-ups-start.jpg`<br>`0316-movements-strength-training-push-ups-mid.jpg`<br>`0317-movements-strength-training-push-ups-end.jpg` | — |
| Muscles → Movements → Strength training → Dips | `movements/06-dips.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Dips | — | `0318-movements-strength-training-dips-start.jpg`<br>`0319-movements-strength-training-dips-mid.jpg`<br>`0320-movements-strength-training-dips-end.jpg` | — |
| Muscles → Movements → Shoulder → Abduction | `movements/07-shoulder-abduction.jpg`<br>`muscles/04-shoulder.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Abduction | — | `0321-movements-shoulder-abduction-start.jpg`<br>`0322-movements-shoulder-abduction-mid.jpg`<br>`0323-movements-shoulder-abduction-end.jpg` | — |
| Muscles → Movements → Shoulder → Adduction | `movements/08-shoulder-adduction.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Adduction | — | `0324-movements-shoulder-adduction-start.jpg`<br>`0325-movements-shoulder-adduction-mid.jpg`<br>`0326-movements-shoulder-adduction-end.jpg` | — |
| Muscles → Movements → Shoulder → Flexion (antepulsion) | `movements/09-shoulder-flexion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Flexion | — | `0327-movements-shoulder-flexion-start.jpg`<br>`0328-movements-shoulder-flexion-mid.jpg`<br>`0329-movements-shoulder-flexion-end.jpg` | — |
| Muscles → Movements → Shoulder → Extension (retropulsion) | `movements/10-shoulder-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Extension | — | `0330-movements-shoulder-extension-start.jpg`<br>`0331-movements-shoulder-extension-mid.jpg`<br>`0332-movements-shoulder-extension-end.jpg` | — |
| Muscles → Movements → Shoulder → Lateral rotation | `movements/11-shoulder-lateral.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Lateral rotation | — | `0333-movements-shoulder-lateral-rotation-start.jpg`<br>`0334-movements-shoulder-lateral-rotation-mid.jpg`<br>`0335-movements-shoulder-lateral-rotation-end.jpg` | — |
| Muscles → Movements → Shoulder → Medial rotation | `movements/12-shoulder-medial.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Medial rotation | — | `0336-movements-shoulder-medial-rotation-start.jpg`<br>`0337-movements-shoulder-medial-rotation-mid.jpg`<br>`0338-movements-shoulder-medial-rotation-end.jpg` | — |
| Muscles → Movements → Elbow → Flexion | `movements/13-elbow-flexion.jpg`<br>`muscles/05-elbow.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Flexion | — | `0339-movements-elbow-flexion-start.jpg`<br>`0340-movements-elbow-flexion-mid.jpg`<br>`0341-movements-elbow-flexion-end.jpg` | — |
| Muscles → Movements → Elbow → Extension | `movements/14-elbow-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Extension | — | `0342-movements-elbow-extension-start.jpg`<br>`0343-movements-elbow-extension-mid.jpg`<br>`0344-movements-elbow-extension-end.jpg` | — |
| Muscles → Movements → Elbow → Pronation | `movements/15-elbow-pronation.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Pronation | — | `0345-movements-elbow-pronation-start.jpg`<br>`0346-movements-elbow-pronation-mid.jpg`<br>`0347-movements-elbow-pronation-end.jpg` | — |
| Muscles → Movements → Elbow → Supination | `movements/16-elbow-supination.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Supination | — | `0348-movements-elbow-supination-start.jpg`<br>`0349-movements-elbow-supination-mid.jpg`<br>`0350-movements-elbow-supination-end.jpg` | — |
| Muscles → Movements → Elbow → Dumbbell curl | `movements/17-elbow-curl.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Dumbbell curl | — | `0351-movements-elbow-dumbbell-curl-start.jpg`<br>`0352-movements-elbow-dumbbell-curl-mid.jpg`<br>`0353-movements-elbow-dumbbell-curl-end.jpg` | — |
| Muscles → Movements → Wrist → Palmar flexion | `movements/18-wrist-flexion.jpg`<br>`muscles/06-wrist.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Palmar flexion | — | `0354-movements-wrist-palmar-flexion-start.jpg`<br>`0355-movements-wrist-palmar-flexion-mid.jpg`<br>`0356-movements-wrist-palmar-flexion-end.jpg` | — |
| Muscles → Movements → Wrist → Dorsal extension | `movements/19-wrist-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Dorsal extension | — | `0357-movements-wrist-dorsal-extension-start.jpg`<br>`0358-movements-wrist-dorsal-extension-mid.jpg`<br>`0359-movements-wrist-dorsal-extension-end.jpg` | — |
| Muscles → Movements → Wrist → Radial deviation | `movements/20-wrist-radial.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Radial deviation | — | `0360-movements-wrist-radial-deviation-start.jpg`<br>`0361-movements-wrist-radial-deviation-mid.jpg`<br>`0362-movements-wrist-radial-deviation-end.jpg` | — |
| Muscles → Movements → Wrist → Ulnar deviation | `movements/21-wrist-ulnar.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Ulnar deviation | — | `0363-movements-wrist-ulnar-deviation-start.jpg`<br>`0364-movements-wrist-ulnar-deviation-mid.jpg`<br>`0365-movements-wrist-ulnar-deviation-end.jpg` | — |
| Muscles → Movements → Hip → Flexion | `learning-movement.jpg`<br>`movements/22-hip-flexion.jpg`<br>`muscles/07-hip.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Flexion | — | `0366-movements-hip-flexion-start.jpg`<br>`0367-movements-hip-flexion-mid.jpg`<br>`0368-movements-hip-flexion-end.jpg` | — |
| Muscles → Movements → Hip → Extension | `movements/23-hip-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Extension | — | `0369-movements-hip-extension-start.jpg`<br>`0370-movements-hip-extension-mid.jpg`<br>`0371-movements-hip-extension-end.jpg` | — |
| Muscles → Movements → Hip → Abduction | `movements/24-hip-abduction.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Abduction | — | `0372-movements-hip-abduction-start.jpg`<br>`0373-movements-hip-abduction-mid.jpg`<br>`0374-movements-hip-abduction-end.jpg` | — |
| Muscles → Movements → Hip → Adduction | `movements/25-hip-adduction.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Adduction | — | `0375-movements-hip-adduction-start.jpg`<br>`0376-movements-hip-adduction-mid.jpg`<br>`0377-movements-hip-adduction-end.jpg` | — |
| Muscles → Movements → Hip → Lateral rotation | `movements/26-hip-lateral.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Lateral rotation | — | `0378-movements-hip-lateral-rotation-start.jpg`<br>`0379-movements-hip-lateral-rotation-mid.jpg`<br>`0380-movements-hip-lateral-rotation-end.jpg` | — |
| Muscles → Movements → Hip → Medial rotation | `movements/27-hip-medial.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Medial rotation | — | `0381-movements-hip-medial-rotation-start.jpg`<br>`0382-movements-hip-medial-rotation-mid.jpg`<br>`0383-movements-hip-medial-rotation-end.jpg` | — |
| Muscles → Movements → Knee → Flexion | `movements/28-knee-flexion.jpg`<br>`muscles/08-knee.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Flexion | — | `0384-movements-knee-flexion-start.jpg`<br>`0385-movements-knee-flexion-mid.jpg`<br>`0386-movements-knee-flexion-end.jpg` | — |
| Muscles → Movements → Knee → Extension | `movements/29-knee-extension.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Extension | — | `0387-movements-knee-extension-start.jpg`<br>`0388-movements-knee-extension-mid.jpg`<br>`0389-movements-knee-extension-end.jpg` | — |
| Muscles → Movements → Knee → Lateral rotation | `movements/30-knee-lateral.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Lateral rotation | — | `0390-movements-knee-lateral-rotation-start.jpg`<br>`0391-movements-knee-lateral-rotation-mid.jpg`<br>`0392-movements-knee-lateral-rotation-end.jpg` | — |
| Muscles → Movements → Knee → Medial rotation | `movements/31-knee-medial.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Medial rotation | — | `0393-movements-knee-medial-rotation-start.jpg`<br>`0394-movements-knee-medial-rotation-mid.jpg`<br>`0395-movements-knee-medial-rotation-end.jpg` | — |
| Muscles → Movements → Ankle → Dorsiflexion | `movements/32-ankle-dorsiflexion.jpg`<br>`muscles/09-ankle.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Dorsiflexion | — | `0396-movements-ankle-dorsiflexion-start.jpg`<br>`0397-movements-ankle-dorsiflexion-mid.jpg`<br>`0398-movements-ankle-dorsiflexion-end.jpg` | — |
| Muscles → Movements → Ankle → Plantar flexion | `movements/33-ankle-plantar.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Plantar flexion | — | `0399-movements-ankle-plantar-flexion-start.jpg`<br>`0400-movements-ankle-plantar-flexion-mid.jpg`<br>`0401-movements-ankle-plantar-flexion-end.jpg` | — |
| Muscles → Movements → Ankle → Inversion | `movements/34-ankle-inversion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Inversion | — | `0402-movements-ankle-inversion-start.jpg`<br>`0403-movements-ankle-inversion-mid.jpg`<br>`0404-movements-ankle-inversion-end.jpg` | — |
| Muscles → Movements → Ankle → Eversion | `movements/35-ankle-eversion.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Eversion | — | `0405-movements-ankle-eversion-start.jpg`<br>`0406-movements-ankle-eversion-mid.jpg`<br>`0407-movements-ankle-eversion-end.jpg` | — |

## Motion steps

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Muscles → Movements → Locomotion → Walking → phase 01 · Heel contact 0 | `movements/01-phase-01.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Initial contact | — | — | — |
| Muscles → Movements → Locomotion → Walking → phase 02 · loading 2 | `movements/01-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Loading response | — | — | — |
| Muscles → Movements → Locomotion → Walking → phase 03 · midstance 10 | `movements/01-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Midstance | — | — | — |
| Muscles → Movements → Locomotion → Walking → phase 04 · late stance 30 | `movements/01-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Terminal stance | — | — | — |
| Muscles → Movements → Locomotion → Walking → phase 05 · pre-swing 50 | `movements/01-phase-05.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Pre-swing | — | — | — |
| Muscles → Movements → Locomotion → Walking → phase 06 · early swing 60 | `movements/01-phase-06.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Initial swing | — | — | — |
| Muscles → Movements → Locomotion → Walking → phase 07 · mid-swing 73 | `movements/01-phase-07.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Mid-swing | — | — | — |
| Muscles → Movements → Locomotion → Walking → phase 08 · late swing 87 | `movements/01-phase-08.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Terminal swing | — | — | — |
| Muscles → Movements → Locomotion → Running → phase 01 · Impact absorption 0 | `movements/02-phase-01.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Contact | — | — | — |
| Muscles → Movements → Locomotion → Running → phase 02 · propulsion 16 | `movements/02-phase-02.jpg` | gap | — | — | — |
| Muscles → Movements → Locomotion → Running → phase 03 · first flight 36 | `movements/02-phase-03.jpg` | gap | — | — | — |
| Muscles → Movements → Locomotion → Running → phase 04 · recovery 50 | `movements/02-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Recovery | — | — | — |
| Muscles → Movements → Locomotion → Running → phase 05 · second flight 86 | `movements/02-phase-05.jpg` | gap | — | — | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 01 · Dip 0 | `movements/03-phase-01.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Countermovement | — | — | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 02 · take-off 24 | `movements/03-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Take-off | — | — | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 03 · airborne 38 | `movements/03-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Flight | — | — | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 04 · landing 62 | `movements/03-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Landing | — | — | — |
| Muscles → Movements → Locomotion → Vertical jump → phase 05 · recovery 73 | `movements/03-phase-05.jpg` | gap | — | — | — |
| Muscles → Movements → Strength training → Squat → phase 01 · Descent 0 | `movements/04-phase-01.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Descent | — | — | — |
| Muscles → Movements → Strength training → Squat → phase 02 · bottom 42 | `movements/04-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Bottom position | — | — | — |
| Muscles → Movements → Strength training → Squat → phase 03 · ascent 58 | `movements/04-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Ascent | — | — | — |
| Muscles → Movements → Strength training → Push-ups → phase 01 · Hand support 0 | `movements/05-phase-01.jpg` | gap | — | — | — |
| Muscles → Movements → Strength training → Push-ups → phase 02 · lowering 8 | `movements/05-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Descent | — | — | — |
| Muscles → Movements → Strength training → Push-ups → phase 03 · bottom 45 | `movements/05-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Bottom position | — | — | — |
| Muscles → Movements → Strength training → Push-ups → phase 04 · press 55 | `movements/05-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Ascent | — | — | — |
| Muscles → Movements → Strength training → Push-ups → phase 05 · finish 88 | `movements/05-phase-05.jpg` | gap | — | — | — |
| Muscles → Movements → Strength training → Dips → phase 01 · Bar support 0 | `movements/06-phase-01.jpg` | gap | — | — | — |
| Muscles → Movements → Strength training → Dips → phase 02 · lowering 9 | `movements/06-phase-02.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Descent | — | — | — |
| Muscles → Movements → Strength training → Dips → phase 03 · bottom 45 | `movements/06-phase-03.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Bottom position | — | — | — |
| Muscles → Movements → Strength training → Dips → phase 04 · ascent 55 | `movements/06-phase-04.jpg` | [partial](../../crates/oculum/src/body/muscles/movement.rs) · Ascent | — | — | — |
| Muscles → Movements → Elbow → Flexion → chapter 01 · Flexor group | `movements/13-elbow-flexion.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Flexion → chapter 02 · brachialis | `movements/13-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Flexion → chapter 03 · biceps and forearm position | `movements/13-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Flexion → chapter 04 · brachioradialis | `movements/13-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Flexion → chapter 05 · opposing triceps | `movements/13-chapter-05.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Flexion → chapter 06 · leverage | `movements/13-chapter-06.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Extension → chapter 01 · Straightening | `movements/14-elbow-extension.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Extension → chapter 02 · triceps tendon | `movements/14-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Extension → chapter 03 · anconeus | `movements/14-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Pronation → chapter 01 · Pair overview | `movements/15-elbow-pronation.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Pronation → chapter 02 · pronator teres | `movements/15-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Pronation → chapter 03 · pronator quadratus | `movements/15-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Supination → chapter 01 · Pair overview | `movements/16-elbow-supination.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Supination → chapter 02 · supinator | `movements/16-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Supination → chapter 03 · biceps | `movements/16-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Dumbbell curl → chapter 01 · Palm-up curl | `movements/17-elbow-curl.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Dumbbell curl → chapter 02 · hammer grip | `movements/17-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Dumbbell curl → chapter 03 · reverse grip | `movements/17-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Dumbbell curl → chapter 04 · interactive comparison | `movements/17-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 01 · Flexors | `movements/18-wrist-flexion.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 02 · radial flexor | `movements/18-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 03 · ulnar flexor | `movements/18-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 04 · palmaris longus | `movements/18-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 05 · finger flexors | `movements/18-chapter-05.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 06 · two joint levels | `movements/18-chapter-06.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Palmar flexion → chapter 07 · leverage | `movements/18-chapter-07.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 01 · Extensors | `movements/19-wrist-extension.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 02 · radial pair | `movements/19-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 03 · ulnar extensor | `movements/19-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 04 · finger extensors | `movements/19-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 05 · finger coordination | `movements/19-chapter-05.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Dorsal extension → chapter 06 · leverage | `movements/19-chapter-06.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Radial deviation → chapter 01 · Radial muscle pair | `movements/20-wrist-radial.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Radial deviation → chapter 02 · thumb muscles | `movements/20-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Radial deviation → chapter 03 · limiting factors | `movements/20-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Ulnar deviation → chapter 01 · Ulnar pair | `movements/21-wrist-ulnar.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Ulnar deviation → chapter 02 · dart-throwing arc | `movements/21-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Wrist → Ulnar deviation → chapter 03 · range comparison | `movements/21-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Flexion → chapter 01 · Flexors | `movements/22-hip-flexion.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Flexion → chapter 02 · iliopsoas | `movements/22-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Flexion → chapter 03 · two-joint muscles | `movements/22-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Flexion → chapter 04 · tensor fasciae latae | `movements/22-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Flexion → chapter 05 · antagonists | `movements/22-chapter-05.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Flexion → chapter 06 · leverage | `movements/22-chapter-06.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Extension → chapter 01 · Extensors | `movements/23-hip-extension.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Extension → chapter 02 · gluteus maximus | `movements/23-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Extension → chapter 03 · hamstrings | `movements/23-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Abduction → chapter 01 · Abductors | `movements/24-hip-abduction.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Abduction → chapter 02 · pelvic stabilization | `movements/24-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Abduction → chapter 03 · gluteus minimus and tensor fasciae latae | `movements/24-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Abduction → chapter 04 · leverage | `movements/24-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Adduction → chapter 01 · Adductors | `movements/25-hip-adduction.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Adduction → chapter 02 · layers and nerve supply | `movements/25-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Adduction → chapter 03 · gracilis | `movements/25-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Lateral rotation → chapter 01 · Rotators | `movements/26-hip-lateral.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Lateral rotation → chapter 02 · deep group | `movements/26-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Lateral rotation → chapter 03 · effect of hip flexion | `movements/26-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Medial rotation → chapter 01 · Shared muscle roles | `movements/27-hip-medial.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Medial rotation → chapter 02 · leverage in flexion | `movements/27-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Flexion → chapter 01 · Flexors | `movements/28-knee-flexion.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Flexion → chapter 02 · hamstrings | `movements/28-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Flexion → chapter 03 · pes anserinus | `movements/28-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Flexion → chapter 04 · gastrocnemius and popliteus | `movements/28-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Flexion → chapter 05 · quadriceps | `movements/28-chapter-05.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Flexion → chapter 06 · patella | `movements/28-chapter-06.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Flexion → chapter 07 · leverage | `movements/28-chapter-07.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Extension → chapter 01 · Quadriceps | `movements/29-knee-extension.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Extension → chapter 02 · rectus femoris | `movements/29-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Extension → chapter 03 · vasti | `movements/29-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Extension → chapter 04 · extensor mechanism | `movements/29-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Extension → chapter 05 · terminal extension | `movements/29-chapter-05.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Lateral rotation → chapter 01 · Flexed-knee setup | `movements/30-knee-lateral.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Lateral rotation → chapter 02 · biceps femoris | `movements/30-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Medial rotation → chapter 01 · Medial rotators | `movements/31-knee-medial.jpg` | gap | — | — | — |
| Muscles → Movements → Knee → Medial rotation → chapter 02 · popliteus | `movements/31-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 01 · Dorsiflexors | `movements/32-ankle-dorsiflexion.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 02 · tibialis anterior | `movements/32-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 03 · toe extensors | `movements/32-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 04 · calf resistance | `movements/32-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Dorsiflexion → chapter 05 · leverage | `movements/32-chapter-05.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 01 · Plantar flexors | `movements/33-ankle-plantar.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 02 · calf pair | `movements/33-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 03 · Achilles tendon | `movements/33-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 04 · bent-knee soleus | `movements/33-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 05 · helpers | `movements/33-chapter-05.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Plantar flexion → chapter 06 · leverage | `movements/33-chapter-06.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Inversion → chapter 01 · Subtalar axis | `movements/34-ankle-inversion.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Inversion → chapter 02 · tibialis posterior | `movements/34-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Inversion → chapter 03 · other invertors | `movements/34-chapter-03.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Inversion → chapter 04 · lateral sprain | `movements/34-chapter-04.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Eversion → chapter 01 · Evertors | `movements/35-ankle-eversion.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Eversion → chapter 02 · fibularis longus and brevis | `movements/35-chapter-02.jpg` | gap | — | — | — |
| Muscles → Movements → Ankle → Eversion → chapter 03 · supporting muscles | `movements/35-chapter-03.jpg` | gap | — | — | — |

## Motion controls

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Muscles → Movements → Locomotion → Walking → Play | `movements/01-walking-playing.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Play | — | — | — |
| Muscles → Movements → Strength training → Dips → Both sides | `movements/06-both-sides.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · Both sides | — | — | — |
| Muscles → Movements → Elbow → Flexion → Palm up | `movements/13-palm-up.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Flexion → Neutral | `movements/13-neutral.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Flexion → Palm down | `movements/13-palm-down.jpg` | gap | — | — | — |
| Muscles → Movements → Elbow → Dumbbell curl → Grip comparison | `movements/17-expanded.jpg` | gap | — | — | — |
| Muscles → Movements → Hip → Flexion → All muscles | `movements/22-all-muscles.jpg` | [code](../../crates/oculum/src/body/muscles/movement.rs) · All muscles | — | — | — |
| Muscles → Movements → Hip → Flexion → Going further | `movements/22-expanded.jpg` | gap | — | — | — |

## Workspace

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Explore → 3D view | — | [code](../../crates/oculum/src/body.rs) · 3D view | — | — | — |
| Explore → Slice view | `explore-slice.jpg`<br>`iphone-se/easyanat/320-slice.jpg`<br>`iphone-se/easyanat/375-slice.jpg` | [code](../../crates/oculum/src/body.rs) · Slice view | — | — | — |
| Menu → Skeleton → Bones by region | `regions.jpg`<br>`tree-Bones.jpg` | [code](../../crates/oculum/src/body/tree.rs) · Bones by region | — | — | — |
| Menu → Layers | `layers.jpg`<br>`tree-Layers.jpg` | [code](../../crates/oculum/src/body/tree.rs) · Layers | — | — | — |
| Menu → Layers → Muscles expanded | `tree-scopes.jpg` | [partial](../../crates/oculum/src/body.rs) · Muscles | — | — | — |
| Menu → Search for a scene | `search.jpg` | [code](../../crates/oculum/src/body.rs) · Search for a scene | — | — | — |
| Scene tools | `tools.jpg`<br>`iphone-se/easyanat/320-tools.jpg`<br>`iphone-se/easyanat/375-tools.jpg` | [code](../../crates/oculum/src/body.rs) · Scene tools | — | — | — |
| Scene tools → Dissect | — | [code](../../crates/oculum/src/body/menu.rs) · Dissect | — | — | — |
| Scene tools → Recentre | — | [code](../../crates/oculum/src/body/menu.rs) · Recentre on the front view | — | — | — |
| Scene bar → Add | `tree-add.jpg` | [code](../../crates/oculum/src/body.rs) · Add | — | — | — |
| Scene bar → Compare | `compare.jpg` | [code](../../crates/oculum/src/body.rs) · Compare | — | — | — |
| Scene bar → Structures | `structure-list.jpg`<br>`tree-structures.jpg` | [code](../../crates/oculum/src/body.rs) · Structures in the scene | — | — | — |
| Scene bar → Layer dropdown | `tree-layer-dropdown.jpg` | [partial](../../crates/oculum/src/body.rs) · Structures in the scene | — | — | — |
| Light theme | `light.jpg` | gap | — | — | — |
| Inspector → Femur | `bone-inspector.jpg` | [partial](../../crates/oculum/src/body.rs) · Isolate the bone | — | — | — |
| Inspector → Femur → Landmarks | `landmarks.jpg` | [partial](../../crates/oculum/src/body.rs) · Landmarks in colour | — | `0519-landmarks-right-femur.jpg`<br>`0575-landmarks-right-femur.jpg` | — |
| Inspector → Isolate | `isolation.jpg` | [code](../../crates/oculum/src/body.rs) · Isolate | — | — | — |
| Inspector → L3 | — | [partial](../../crates/oculum/src/body.rs) · Isolate the bone | — | `0706-landmarks-vertebra-l3.jpg` | — |
| Inspector → Delete | — | [code](../../crates/oculum/src/body.rs) · Delete | — | — | — |
| Inspector → Hidden list | — | gap | — | — | — |
| Inspector → Right scapula → Fractures | `learning-pathology.jpg` | gap | — | — | — |
| Other | — | [code](../../crates/oculum/src/body.rs) · Other | — | — | — |
| Other → Credits and licences | — | [code](../../crates/oculum/src/body/menu.rs) · Credits and licences | — | — | — |
| Offline | — | [code](../../crates/oculum/src/body/menu.rs) · Offline | — | — | — |
| Sign in | — | gap | — | — | — |
| Library | — | [code](../../crates/oculum/src/body.rs) · Library | — | — | — |
| Library → Search | — | [code](../../crates/oculum/src/body/library.rs) · Search the anatomy library | — | — | — |
| Library → Scapula → Card | — | [partial](../../crates/oculum/src/body/library.rs) · 3D MODEL | — | — | — |
| Library → Scapula → Views | `imaging-library-views.jpg` | [partial](../../crates/oculum/src/body/library.rs) · View in 3D | — | — | — |
| Library → Scapula → Related structures | — | [partial](../../crates/oculum/src/body/library.rs) · RELATED ANATOMY | — | — | — |
| Layers → Scope → Scene | `tree-Scene.jpg` | [code](../../crates/oculum/src/body/tree.rs) · Scene | — | — | — |
| Layers → Scope → Region | `tree-Region.jpg` | [code](../../crates/oculum/src/body/tree.rs) · Region | — | — | — |
| Layers → Scope → Whole body | `tree-Whole-body.jpg` | [code](../../crates/oculum/src/body/tree.rs) · Whole body | — | — | — |
| Library → Available view → 3D | — | gap | — | — | — |
| Library → Available view → Osteology | — | gap | — | — | — |
| Library → Available view → Dissection | — | gap | — | — | — |
| Library → Available view → Slice | — | gap | — | — | — |
| Library → Available view → Radiograph | — | gap | — | — | — |
| Library → Scapula → Card → Clinical pearls | — | gap | — | — | — |
| Library → Scapula → Card → Applied anatomy | — | gap | — | — | — |
| Library → Scapula → Card → Fractures | — | gap | — | — | — |
| Library → Scapula → Card → Pitfalls | — | gap | — | — | — |
| Library → Scapula → Card → Associated injuries | — | gap | — | — | — |
| Library → Scapula → Card → Imaging | — | gap | — | — | — |
| Library → Scapula → Card → Landmarks | — | gap | — | — | — |
| Library → Scapula → Card → References | — | gap | — | — | — |
| Library → Scapula → Views → Left 3D | — | gap | — | — | — |
| Library → Scapula → Views → Right 3D | — | gap | — | — | — |
| Library → Scapula → Views → Imaging search | — | gap | — | — | — |
| Library → Scapula → Views → Bassett | — | gap | — | — | — |
| Library → Scapula → Views → PA radiograph | — | gap | — | — | — |
| Scene tools → Report an error | — | gap | — | — | — |
| Scene tools → Scene quiz | — | gap | — | — | — |
| Explore → Slice view → Axial | `explore-slice.jpg` | [code](../../crates/oculum/src/body/slice.rs) · Axial | — | — | — |
| Explore → Slice view → Coronal | — | [code](../../crates/oculum/src/body/slice.rs) · Coronal | — | — | — |
| Explore → Slice view → Sagittal | — | [code](../../crates/oculum/src/body/slice.rs) · Sagittal | — | — | — |
| Other → Credits and licences → Model attribution | — | gap | — | — | — |
| Other → Credits and licences → Imaging sources | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Primary | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Elevation | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Depression | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Abduction | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Adduction | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Elevation in abduction | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Elevation in adduction | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Depression in abduction | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Depression in adduction | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Intorsion | — | gap | — | — | — |
| CNS → Orbit and eye movements → Gaze → Extorsion | — | gap | — | — | — |
| Menu → Systems | `iphone-se/easyanat/320-systems.jpg`<br>`iphone-se/easyanat/375-systems.jpg` | [code](../../crates/oculum/src/body/phone.rs) · Systems | — | — | — |
| Guide → Tap a bone | `iphone-se/easyanat/375-last.jpg` | gap | — | — | — |
| Guide → Test yourself with quizzes | — | gap | — | — | — |
| Choose language | — | gap | — | — | — |

## Imaging

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Imaging | — | [code](../../crates/oculum/src/body/imaging.rs) · Imaging | — | — | — |
| Imaging → Search | — | [partial](../../crates/oculum/src/body/imaging.rs) · Search for a structure | — | — | — |
| Imaging → CT | — | [partial](../../crates/oculum/src/body/imaging.rs) · CT | — | — | — |
| Imaging → MRI | — | [partial](../../crates/oculum/src/body/imaging.rs) · MRI | — | — | — |
| Imaging → Chest X-ray | — | [partial](../../crates/oculum/src/body/imaging.rs) · Chest X-ray | — | — | — |
| Imaging → Normal exams | `imaging-normal-exams.jpg` | [partial](../../crates/oculum/src/body/imaging.rs) · Normal exams → Knee MRI | — | — | — |
| Imaging → Real sections | `imaging-real-sections.jpg` | [partial](../../crates/oculum/src/body/imaging.rs) · Real sections → selected axial cuts | — | — | — |
| Imaging → CT → CAP | `imaging-ct-cap.jpg` | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop → Abdomen & pelvis | — | — | [Abdomen & pelvis](#study-ct-0) |
| Imaging → CT → Parenchyma | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop → Thorax | — | — | [Thorax](#study-ct-1) |
| Imaging → CT → Facial skeleton → Cone beam CT | — | gap | — | — | — |
| Imaging → CT → Facial skeleton → Micro-CT | — | gap | — | — | — |
| Imaging → CT → Facial skeleton → Ear | — | gap | — | — | — |
| Imaging → CT → Brain → Circle of Willis | — | gap | — | — | — |
| Imaging → CT → Brain → Contrast-enhanced CT | — | gap | — | — | — |
| Imaging → CT → Lower limb CTA | — | gap | — | — | — |
| Imaging → Real sections → Axial | — | [partial](../../crates/oculum/src/body/sections.rs) · Selected axial cryosections | — | — | — |
| Imaging → Real sections → Coronal | — | gap | — | — | — |
| Imaging → Real sections → Sagittal | — | gap | — | — | — |
| Imaging → Real sections → Fusion | — | gap | — | — | — |
| Imaging → Real sections → Fusion → Blend | — | gap | — | — | — |
| Imaging → Real sections → Fusion → Curtain | — | gap | — | — | — |
| Imaging → Real sections → Fusion → Toggle | — | gap | — | — | — |
| Imaging → MRI → Brain → T1 → Structures | — | gap | — | — | — |
| Imaging → MRI → Brain → T1 → Subdivisions | — | gap | — | — | — |
| Imaging → MRI → Brain → T1 → Tracts | — | gap | — | — | — |
| Imaging → MRI → Brain → T1 → Territories | — | gap | — | — | — |
| Imaging → CT → Facial skeleton → Cone beam CT → 3D view | — | gap | — | — | — |
| Imaging → CT → Facial skeleton → Micro-CT → 3D view | — | gap | — | — | — |
| Imaging → CT → Brain → Circle of Willis → 3D view | — | gap | — | — | — |
| Imaging → CT → Lower limb CTA → 3D view | — | gap | — | — | — |
| Imaging → MRI → Brain → TOF angio → 3D view | — | gap | — | — | — |
| Imaging → Real sections → Go to → Head | — | [partial](../../crates/oculum/src/body/sections/plates.rs) · Head | — | — | — |
| Imaging → Real sections → Go to → Neck | — | gap | — | — | — |
| Imaging → Real sections → Go to → Thorax | — | [partial](../../crates/oculum/src/body/sections/plates.rs) · Chest | — | — | — |
| Imaging → Real sections → Go to → Abdomen | — | [partial](../../crates/oculum/src/body/sections/plates.rs) · Abdomen | — | — | — |
| Imaging → Real sections → Go to → Pelvis | — | gap | — | — | — |
| Imaging → Real sections → Go to → Thighs | — | [partial](../../crates/oculum/src/body/sections/plates.rs) · Thighs | — | — | — |
| Imaging → Real sections → Go to → Knees | — | [partial](../../crates/oculum/src/body/sections/plates.rs) · Knees | — | — | — |
| Imaging → Real sections → Go to → Legs | — | gap | — | — | — |
| Imaging → Real sections → Go to → Feet | — | [partial](../../crates/oculum/src/body/sections/plates.rs) · Feet | — | — | — |
| Imaging → Real sections → Fusion → CT | `imaging-fusion.jpg` | gap | — | — | — |
| Imaging → Real sections → Fusion → T1 MRI | — | gap | — | — | — |
| Imaging → Real sections → Fusion → T2 MRI | — | gap | — | — | — |
| Imaging → MRI → Brain → T1 | `imaging-mri-brain.jpg` | [partial](../../crates/oculum/src/body/scans.rs) · MRI → Brain (OASIS T1 template) | — | — | [Brain](#study-mri-0) |
| Imaging → MRI → Brain → TOF angio | — | gap | — | — | — |
| Imaging → MRI → Spine | — | gap | — | — | — |
| Imaging → MRI → Knee | — | gap | — | — | — |
| Imaging → MRI → Sequences | — | gap | — | — | — |
| Imaging → MRI → Sequences → T1 | `imaging-mri-sequences.jpg` | gap | — | — | — |
| Imaging → MRI → Sequences → T1 gadolinium | — | gap | — | — | — |
| Imaging → MRI → Sequences → T2 | — | gap | — | — | — |
| Imaging → MRI → Sequences → FLAIR | — | gap | — | — | — |
| Imaging → MRI → Sequences → Diffusion | — | gap | — | — | — |
| Imaging → MRI → Sequences → ADC | — | gap | — | — | — |
| Imaging → MRI → Sequences → SWI | — | gap | — | — | — |
| Imaging → MRI → Sequences → TOF | — | gap | — | — | — |
| Imaging → MRI → Sequences → The 3-step method | — | gap | — | — | — |
| Imaging → Chest X-ray → PA | `imaging-xray-pa.jpg` | [code](../../crates/oculum/src/body/radiograph/collection.rs) · Chest X-ray → Chest → PA | — | — | [Chest PA](#study-xray-0) |
| Imaging → Chest X-ray → PA → Fissures | — | gap | — | — | — |
| Imaging → Chest X-ray → PA → Quiz | — | [partial](../../crates/oculum/src/body/radiograph.rs) · Quiz | — | — | — |
| Imaging → Chest X-ray → Lateral | — | [code](../../crates/oculum/src/body/radiograph/collection.rs) · Chest X-ray → Chest → Lateral | — | — | [Chest Lateral](#study-xray-1) |
| Imaging → Chest X-ray → Lateral → Fissures | — | gap | — | — | — |
| Imaging → Chest X-ray → Lateral → Quiz | — | [partial](../../crates/oculum/src/body/radiograph.rs) · Quiz | — | — | — |

## Normal exams

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Imaging → Normal exams → Shoulder → MRI | — | gap | — | — | — |
| Imaging → Normal exams → Shoulder → CT arthrography | — | gap | — | — | — |
| Imaging → Normal exams → Elbow → MRI | — | gap | — | — | — |
| Imaging → Normal exams → Elbow → CT arthrography | — | gap | — | — | — |
| Imaging → Normal exams → Wrist and hand → MRI | — | gap | — | — | — |
| Imaging → Normal exams → Wrist and hand → CT arthrography | — | gap | — | — | — |
| Imaging → Normal exams → Cervical spine → MRI | — | gap | — | — | — |
| Imaging → Normal exams → Lumbar spine → MRI | — | gap | — | — | — |
| Imaging → Normal exams → Hip → MRI | — | [partial](../../crates/oculum/src/body/scans.rs) · MRI → Right hip (separate study outside Normal exams) | — | — | [Right hip](#study-mri-2) |
| Imaging → Normal exams → Hip → CT arthrography | — | gap | — | — | — |
| Imaging → Normal exams → Knee → MRI | `imaging-normal-knee.jpg` | [partial](../../crates/oculum/src/body/exams.rs) · Knee MRI (teaching specimen) | — | — | — |
| Imaging → Normal exams → Knee → CT arthrography | — | gap | — | — | — |
| Imaging → Normal exams → Leg → MRI | — | gap | — | — | — |
| Imaging → Normal exams → Ankle and foot → MRI | — | gap | — | — | — |
| Imaging → Normal exams → Ankle and foot → CT arthrography | — | gap | — | — | — |

## Regional scenes

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Imaging / 3D | `imaging-scenes-index.jpg` | [partial](../../crates/oculum/src/body/menu.rs) · Other → Imaging / 3D (MR-Eye) | — | — | — |
| Other → Imaging / 3D → Brain → Deep nuclei | `imaging-scenes-deep-nuclei.jpg` | gap | — | — | — |
| Other → Imaging / 3D → Brain → ventricles | — | gap | — | — | — |
| Other → Imaging / 3D → Brain → medial temporal lobe | — | gap | — | — | — |
| Other → Imaging / 3D → Brain → brainstem | — | gap | — | — | — |
| Other → Imaging / 3D → Brain → circle of Willis | — | gap | — | — | — |
| Other → Imaging / 3D → Brain → internal carotids and M1 | — | gap | — | — | — |
| Other → Imaging / 3D → Neck → Jugular/carotid vessels | — | gap | — | — | — |
| Other → Imaging / 3D → Neck → left scalenes and carotids | — | gap | — | — | — |
| Other → Imaging / 3D → Shoulder → Left girdle | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Left shoulder | — | — | [Left shoulder](#study-ct-6) |
| Other → Imaging / 3D → Shoulder → sternoclavicular joints | — | gap | — | — | — |
| Other → Imaging / 3D → Thorax → Carina and bronchi | — | gap | — | — | — |
| Other → Imaging / 3D → Thorax → great vessels | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Heart & great vessels | — | — | [Heart & great vessels](#study-ct-2) |
| Other → Imaging / 3D → Thorax → lobes | — | gap | — | — | — |
| Other → Imaging / 3D → Thorax → heart chambers | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Heart & great vessels | — | — | [Heart & great vessels](#study-ct-2) |
| Other → Imaging / 3D → Thorax → cervicothoracic outlet | — | gap | — | — | — |
| Other → Imaging / 3D → Thorax → pulmonary trunk division | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → Liver segments | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → pancreas/splenic vein | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → renal compartments | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Kidneys & upper abdomen | — | — | [Kidneys & upper abdomen](#study-ct-8) |
| Other → Imaging / 3D → Abdomen → aortomesenteric junction | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → adrenals | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → spleen/stomach | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → hepatic veins | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → coeliac and mesenteric origins | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → portal confluence | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → renal hila | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Kidneys & upper abdomen | — | — | [Kidneys & upper abdomen](#study-ct-8) |
| Other → Imaging / 3D → Abdomen → iliopsoas/quadratus lumborum | — | gap | — | — | — |
| Other → Imaging / 3D → Abdomen → abdominal wall | — | gap | — | — | — |
| Other → Imaging / 3D → Spine → Cervical | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Cervical spine | — | — | [Cervical spine](#study-ct-4) |
| Other → Imaging / 3D → Spine → thoracic | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Thoracolumbar spine | — | — | [Thoracolumbar spine](#study-ct-5) |
| Other → Imaging / 3D → Spine → lumbosacral | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Thoracolumbar spine | — | — | [Thoracolumbar spine](#study-ct-5) |
| Other → Imaging / 3D → Pelvis → Iliac vessels | — | gap | — | — | — |
| Other → Imaging / 3D → Pelvis → hips | — | [partial](../../crates/oculum/src/body/volumes/points.rs) · CT crop only → Left hip | — | — | [Left hip](#study-ct-11) |
| Other → Imaging / 3D → Pelvis → gluteal layers and trochanters | — | gap | — | — | — |
| Other → Imaging / 3D → Pelvis → bladder/prostate/seminal vesicles | — | gap | — | — | — |
| Other → Imaging / 3D → Knee → Cruciates | — | gap | — | — | — |
| Other → Imaging / 3D → Knee → menisci | — | gap | — | — | — |
| Other → Imaging / 3D → Knee → patella | — | gap | — | — | — |
| Other → Imaging / 3D → Knee → popliteal fossa | — | gap | — | — | — |
| Other → Imaging / 3D → Knee → extensor mechanism | — | gap | — | — | — |
| Other → Imaging / 3D → Knee → bony landmarks | — | gap | — | — | — |
| Other → Imaging / 3D → Leg → Left lower-leg arterial tree | — | gap | — | — | — |
| Other → Imaging / 3D → Ankle and foot → Ankle mortise | — | gap | — | — | — |
| Other → Imaging / 3D → Ankle and foot → hindfoot and midfoot | — | gap | — | — | — |
| Other → Imaging / 3D → Brain → Deep nuclei → About | — | gap | — | — | — |
| Other → Imaging / 3D → Brain → Deep nuclei → Quiz | — | gap | — | — | — |
| Other → Imaging / 3D → Brain → Deep nuclei → Reconstruction | — | gap | — | — | — |
| Other → Imaging / 3D → Brain → Deep nuclei → Anatomical model | — | gap | — | — | — |

## Dissection

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Dissection | `imaging-dissection-index.jpg` | [partial](../../crates/oculum/src/body/menu.rs) · Other → Dissection · historical atlas (Gray) | — | — | — |
| Other → Dissection → Labelled | — | gap | — | — | — |
| Other → Dissection → All | — | gap | — | — | — |
| Other → Dissection → Head and neck | — | gap | — | — | — |
| Other → Dissection → Upper limb | — | gap | — | — | — |
| Other → Dissection → Thorax | — | gap | — | — | — |
| Other → Dissection → Abdomen and pelvis | — | gap | — | — | — |
| Other → Dissection → Lower limb | — | gap | — | — | — |
| Other → Dissection → Back and spine | — | gap | — | — | — |
| Other → Dissection → Bassett 35-1 | `imaging-dissection-skull.jpg` | gap | — | — | — |
| Other → Dissection → Bassett 3-6 | `imaging-dissection-brainstem.jpg` | gap | — | — | — |
| Other → Dissection → Bassett 35-1 → Quiz | — | gap | — | — | — |
| Other → Dissection → Bassett 35-1 → Numbered drawing | — | gap | — | — | — |
| Other → Dissection → Filter → Annotated dissections | — | gap | — | — | — |
| Other → Dissection → Filter → Osteology | — | gap | — | — | — |
| Other → Dissection → Filter → Radiology | — | gap | — | — | — |
| Other → Dissection → Filter → Sections | — | gap | — | — | — |
| Other → Dissection → Filter → Dissection | — | gap | — | — | — |

## Voxels

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Vue Pixel | — | [code](../../crates/oculum/src/body/menu.rs) · Voxel anatomy | — | — | — |
| Other → Vue Pixel → Knee | — | [partial](../../crates/oculum/src/body/voxels.rs) · Left knee | — | — | — |
| Other → Vue Pixel → Brain | — | [partial](../../crates/oculum/src/body/voxels.rs) · Brain | — | — | — |
| Other → Vue Pixel → Thorax | — | [partial](../../crates/oculum/src/body/voxels.rs) · Thorax | — | — | — |
| Other → Vue Pixel → Lungs | — | [partial](../../crates/oculum/src/body/voxels.rs) · Lungs | — | — | — |
| Other → Vue Pixel → Abdomen | — | [partial](../../crates/oculum/src/body/voxels.rs) · Abdomen | — | — | — |
| Other → Vue Pixel → Skeleton | — | [partial](../../crates/oculum/src/body/voxels.rs) · Skeleton | — | — | — |
| Other → Vue Pixel → Explore | — | [code](../../crates/oculum/src/body/voxels/ui.rs) · Inspect | — | — | — |
| Other → Vue Pixel → Dig | — | [code](../../crates/oculum/src/body/voxels/ui.rs) · Dig | — | — | — |
| Other → Vue Pixel → Cut | — | [code](../../crates/oculum/src/body/voxels/ui.rs) · Cut | — | — | — |
| Other → Vue Pixel → Tour | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom | `learning-pixel-skeleton.jpg` | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Head and neck | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Chest | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Lumbar spine and pelvis | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Left → Shoulder and arm | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Left → Forearm and hand | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Left → Hip and thigh | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Left → Leg and foot | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Right → Shoulder and arm | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Right → Forearm and hand | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Right → Hip and thigh | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → 1 mm zoom → Right → Leg and foot | — | gap | — | — | — |
| Other → Vue Pixel → Skeleton → Fractures | — | gap | — | — | — |
| Other → Vue Pixel → Knee → Cut | `imaging-pixel-knee.jpg`<br>`learning-pixel.jpg` | [partial](../../crates/oculum/src/body/voxels/ui.rs) · Cut | — | — | — |

## Plate controls

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Plates | — | [partial](../../crates/oculum/src/body/menu.rs) · Plates | — | — | — |
| Other → Plates → Discover | — | [partial](../../crates/oculum/src/body/plates.rs) · Show labels | — | — | — |
| Other → Plates → Hidden names | — | [partial](../../crates/oculum/src/body/plates.rs) · Hide labels | — | — | — |
| Other → Plates → Brain → Discover | — | gap | — | — | — |
| Other → Plates → Brain → Name it | — | gap | — | — | — |
| Other → Plates → Brain → Find it | — | gap | — | — | — |
| Other → Plates → Brain → Lobes | — | gap | — | — | — |
| Other → Plates → Brain → Gyri | — | gap | — | — | — |
| Other → Plates → Brain → Sulci | — | gap | — | — | — |
| Other → Plates → Brain → Essential | — | gap | — | — | — |
| Other → Plates → Brain → Detailed | — | gap | — | — | — |
| Other → Plates → Brain → MRI | — | gap | — | — | — |
| Other → Plates → Brain → Labels | — | gap | — | — | — |

## Plates

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Plates → Bones → Scapula anterior | `learning-bone-plate.jpg` | [partial](../../crates/oculum/src/body/plates.rs) · Left arm bones | — | — | — |
| Other → Plates → Bones → Scapula posterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left arm bones | — | — | — |
| Other → Plates → Bones → Scapula lateral | — | [partial](../../crates/oculum/src/body/plates.rs) · Left arm bones | — | — | — |
| Other → Plates → Bones → Clavicle superior | — | gap | — | — | — |
| Other → Plates → Bones → Clavicle inferior | — | gap | — | — | — |
| Other → Plates → Bones → Humerus anterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left arm bones | — | — | — |
| Other → Plates → Bones → Humerus posterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left arm bones | — | — | — |
| Other → Plates → Bones → Forearm bones anterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left arm bones | — | — | — |
| Other → Plates → Bones → Forearm bones posterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left arm bones | — | — | — |
| Other → Plates → Bones → Hip bone lateral | — | gap | — | — | — |
| Other → Plates → Bones → Hip bone medial | — | gap | — | — | — |
| Other → Plates → Bones → Femur anterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left leg bones | — | — | — |
| Other → Plates → Bones → Femur posterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left leg bones | — | — | — |
| Other → Plates → Bones → Leg bones anterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left leg bones | — | — | — |
| Other → Plates → Bones → Leg bones posterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left leg bones | — | — | — |
| Other → Plates → Bones → Tibial plateau superior | — | gap | — | — | — |
| Other → Plates → Bones → Talus and calcaneus lateral | — | gap | — | — | — |
| Other → Plates → Bones → Talus and calcaneus medial | — | gap | — | — | — |
| Other → Plates → Bones → C1 superior | — | gap | — | — | — |
| Other → Plates → Bones → C5 superior | — | gap | — | — | — |
| Other → Plates → Bones → C2 left lateral | — | gap | — | — | — |
| Other → Plates → Bones → T8 left lateral | — | gap | — | — | — |
| Other → Plates → Bones → L3 superior | — | gap | — | — | — |
| Other → Plates → Bones → L3 left lateral | — | gap | — | — | — |
| Other → Plates → Bones → Sacrum anterior | — | gap | — | — | — |
| Other → Plates → Bones → Sacrum posterior | — | gap | — | — | — |
| Other → Plates → Muscles → Shoulder and axilla anterior 1 | — | gap | — | — | — |
| Other → Plates → Muscles → Shoulder and axilla anterior 2 | — | gap | — | — | — |
| Other → Plates → Muscles → Shoulder posterior | — | gap | — | — | — |
| Other → Plates → Muscles → Arm anterior | — | gap | — | — | — |
| Other → Plates → Muscles → Arm posterior | — | gap | — | — | — |
| Other → Plates → Muscles → Forearm anterior 1 | — | gap | — | — | — |
| Other → Plates → Muscles → Forearm anterior 2 | — | gap | — | — | — |
| Other → Plates → Muscles → Forearm posterior 1 | — | gap | — | — | — |
| Other → Plates → Muscles → Forearm posterior 2 | — | gap | — | — | — |
| Other → Plates → Muscles → Hip and thigh anterior 1 | — | [partial](../../crates/oculum/src/body/plates.rs) · Anterior thigh | — | — | — |
| Other → Plates → Muscles → Hip and thigh anterior 2 | — | [partial](../../crates/oculum/src/body/plates.rs) · Anterior thigh | — | — | — |
| Other → Plates → Muscles → Hip and thigh lateral | — | [partial](../../crates/oculum/src/body/plates.rs) · Anterior thigh | — | — | — |
| Other → Plates → Muscles → Buttock and thigh posterior 1 | — | gap | — | — | — |
| Other → Plates → Muscles → Buttock and thigh posterior 2 | — | gap | — | — | — |
| Other → Plates → Muscles → Leg with dorsal foot anterior | — | gap | — | — | — |
| Other → Plates → Muscles → Leg lateral | — | gap | — | — | — |
| Other → Plates → Muscles → Leg posterior 1 | — | gap | — | — | — |
| Other → Plates → Muscles → Leg posterior 2 | — | gap | — | — | — |
| Other → Plates → Muscles → Sole | — | gap | — | — | — |
| Other → Plates → Arteries → Shoulder and arm anterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left arm arteries | — | — | — |
| Other → Plates → Arteries → Forearm and hand anterior | — | gap | — | — | — |
| Other → Plates → Arteries → Hip and thigh anterior | — | gap | — | — | — |
| Other → Plates → Arteries → Leg and foot anterior | — | gap | — | — | — |
| Other → Plates → Arteries → Knee and leg posterior | — | gap | — | — | — |
| Other → Plates → Nerves → Shoulder and arm anterior | — | [partial](../../crates/oculum/src/body/plates.rs) · Left arm nerves | — | — | — |
| Other → Plates → Nerves → Forearm and hand anterior | — | gap | — | — | — |
| Other → Plates → Nerves → Thigh and lumbar plexus anterior | — | gap | — | — | — |
| Other → Plates → Nerves → Buttock and sacral plexus posterior | — | gap | — | — | — |
| Other → Plates → Nerves → Leg and foot posterior | — | gap | — | — | — |
| Other → Plates → Nerves → Leg and foot anterior | — | gap | — | — | — |
| Other → Plates → Brain → Left lateral | `learning-brain-plate.jpg` | gap | — | — | — |
| Other → Plates → Brain → Right medial | — | gap | — | — | — |
| Other → Plates → Brain → Axial basal nuclei and internal capsule | `imaging-brain-plate.jpg` | gap | — | — | — |
| Other → Plates → Brain → Axial midbrain and hippocampi | — | gap | — | — | — |
| Other → Plates → Brain → Coronal anterior commissure and basal nuclei | — | gap | — | — | — |
| Other → Plates → Brain → Coronal thalamus and hippocampi | — | gap | — | — | — |
| Other → Plates → Brain → Sagittal basal nuclei hippocampus and amygdala | — | gap | — | — | — |

## Quiz

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Quiz | — | [code](../../crates/oculum/src/body/menu.rs) · Quiz | — | — | — |
| Other → Quiz → Anatomy | — | [code](../../crates/oculum/src/body/menu.rs) · Quiz | — | — | — |
| Other → Quiz → Imaging | — | [partial](../../crates/oculum/src/body/menu.rs) · Other → Imaging quiz (orbital MRI) | — | — | — |
| Other → Quiz → Anatomy → Path | `learning-quiz-path.jpg` | [partial](../../crates/oculum/src/body/learning.rs) · Path | — | — | — |
| Other → Quiz → Anatomy → Daily | `learning-quiz-daily.jpg` | gap | — | — | — |
| Other → Quiz → Anatomy → Timed | `learning-quiz-timed.jpg` | gap | — | — | — |
| Other → Quiz → Anatomy → Free play | `learning-quiz-free.jpg` | [partial](../../crates/oculum/src/body/learning.rs) · Free practice | — | — | — |
| Other → Quiz → Anatomy → Free play → Point to it | — | [partial](../../crates/oculum/src/body/learning.rs) · Point to it | — | — | — |
| Other → Quiz → Anatomy → Free play → Type it | — | gap | — | — | — |
| Other → Quiz → Anatomy → Path → Discover | — | [partial](../../crates/oculum/src/body/learning.rs) · Discover | — | — | — |
| Other → Quiz → Anatomy → Path → Practise | — | [partial](../../crates/oculum/src/body/learning.rs) · Practise · Name it | — | — | — |
| Other → Quiz → Anatomy → Path → Master | — | [partial](../../crates/oculum/src/body/learning.rs) · Master · Point to it | — | — | — |
| Other → Quiz → Anatomy → Path → Unit test | — | gap | — | — | — |
| Other → Quiz → Imaging → Path | `learning-quiz-imaging.jpg` | gap | — | — | — |
| Other → Quiz → Imaging → Free play | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → Name it | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → Find it | — | gap | — | — | — |

## Anatomy units

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Quiz → Anatomy → Path → Foundations → Major bones | — | gap | — | — | — |
| Other → Quiz → Anatomy → Path → Foundations → Upper limb | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Upper limb skeleton | — | — | — |
| Other → Quiz → Anatomy → Path → Foundations → Lower limb | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Pelvis & lower limb | — | — | — |
| Other → Quiz → Anatomy → Path → Foundations → Thorax and spine | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Rib cage | — | — | — |
| Other → Quiz → Anatomy → Path → Foundations → Individual vertebrae | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Vertebral column | — | — | — |
| Other → Quiz → Anatomy → Path → Foundations → Skull | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Skull & face | — | — | — |
| Other → Quiz → Anatomy → Path → Muscles → Upper limb | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Shoulder & arm muscles | — | — | — |
| Other → Quiz → Anatomy → Path → Muscles → Thigh and hip | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Hip, thigh & leg muscles | — | — | — |
| Other → Quiz → Anatomy → Path → Muscles → Leg and foot | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Hip, thigh & leg muscles | — | — | — |
| Other → Quiz → Anatomy → Path → Muscles → Trunk | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Trunk & pelvic floor | — | — | — |
| Other → Quiz → Anatomy → Path → Muscles → Head and neck | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Head & neck muscles | — | — | — |
| Other → Quiz → Anatomy → Path → Bone detail → Shoulder to arm | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Upper limb joints | — | — | — |
| Other → Quiz → Anatomy → Path → Bone detail → Elbow to hand | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Upper limb joints | — | — | — |
| Other → Quiz → Anatomy → Path → Bone detail → Pelvis to femur | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Hip, knee & ankle joints | — | — | — |
| Other → Quiz → Anatomy → Path → Bone detail → Knee to foot | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Hip, knee & ankle joints | — | — | — |
| Other → Quiz → Anatomy → Path → Bone detail → Spine and thorax | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Spine & pelvic ring | — | — | — |
| Other → Quiz → Anatomy → Path → Bone detail → Joints and ligaments | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Upper limb joints | — | — | — |
| Other → Quiz → Anatomy → Path → Vessels and nerves → Heart and central vessels | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Heart & central vessels | — | — | — |
| Other → Quiz → Anatomy → Path → Vessels and nerves → Limb vessels | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Arterial routes | — | — | — |
| Other → Quiz → Anatomy → Path → Vessels and nerves → Head/neck vessels | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Head & neck circulation | — | — | — |
| Other → Quiz → Anatomy → Path → Vessels and nerves → Limb and trunk nerves | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Peripheral nerve routes | — | — | — |
| Other → Quiz → Anatomy → Path → Neuro and organs → Brain | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Brain & spinal cord | — | — | — |
| Other → Quiz → Anatomy → Path → Neuro and organs → Cranial nerves and senses | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Cranial nerves & senses | — | — | — |
| Other → Quiz → Anatomy → Path → Neuro and organs → Thoracic and abdominal contents | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Breathing & lung segments | — | — | — |
| Other → Quiz → Anatomy → Path → Neuro and organs → Urinary/endocrine/lymphatic structures | — | [partial](../../crates/oculum/src/body/learning/path.txt) · Urinary & reproductive systems | — | — | — |

## Quiz groups

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Quiz → Anatomy → Free play → Head/neck | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Spine/back | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Thorax/abdomen | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Shoulder/arm/elbow | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Forearm/wrist/hand | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Pelvis/hip | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Thigh/knee | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Leg/ankle/foot | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Whole skeleton | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Arteries | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Veins | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Nerves | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Brain/spinal cord | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Eye/ear | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Respiratory | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Digestive | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Urinary/genital | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Endocrine | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Lymphatic | — | gap | — | — | — |
| Other → Quiz → Anatomy → Free play → Joints/ligaments | — | gap | — | — | — |
| Other → Quiz → Anatomy → Timed → Bones | — | gap | — | — | — |
| Other → Quiz → Anatomy → Timed → Bony landmarks | — | gap | — | — | — |
| Other → Quiz → Anatomy → Timed → Muscles | — | gap | — | — | — |
| Other → Quiz → Anatomy → Timed → Heart/vessels | — | gap | — | — | — |
| Other → Quiz → Anatomy → Timed → Nervous system | — | gap | — | — | — |
| Other → Quiz → Anatomy → Timed → Organs | — | gap | — | — | — |
| Other → Quiz → Anatomy → Timed → Joints | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → T1 MRI | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → TOF angiography | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → Spine MRI | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → Knee MRI | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → Shuffle all | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → Skeleton | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → Lung parenchyma | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → Cone beam CT | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → Micro-CT | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → Ear | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → Circle of Willis | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → Contrast CT | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → Lower-limb CTA | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Airways | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Lung segments | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Heart/mediastinum | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Arteries | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Veins | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Digestive tract | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Hepatopancreatic and splenic anatomy | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Kidneys/pelvis | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Glands | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Bones | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Spine | — | gap | — | — | — |
| Other → Quiz → Imaging → Free play → CT → CAP → Muscles | — | gap | — | — | — |

## Imaging units

| Reference path or state | Reference | Static OCULUM | OCULUM QA | GPU captures (prior build) | Supplemental only |
|---|---|---|---|---|---|
| Other → Quiz → Imaging → Path → CAP CT → Heart and great vessels | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → CAP CT → thoracic and neck veins | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → CAP CT → lungs, bronchi and lobes | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → CAP CT → lung segments | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → CAP CT → chest wall | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → CAP CT → solid organs | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → CAP CT → digestive tract | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → CAP CT → abdominal vessels | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → CAP CT → pelvis, spine and muscles | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → Axial skeleton and pelvis | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → limb bones | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → spine MRI | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → knee MRI hard tissues | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → knee MRI stabilizers | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → knee MRI neurovascular/muscle anatomy | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → lower-limb arteries | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Skeleton, spine and limbs → petrous temporal bone and ear | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Brain MRI → Ventricles, brainstem and cerebellum | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Brain MRI → deep grey matter and diencephalon | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Brain MRI → lobes and gyri | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Brain MRI → arterial circle | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Brain MRI → white matter pathways | — | gap | — | — | — |
| Other → Quiz → Imaging → Path → Brain MRI → nuclear subdivisions | — | gap | — | — | — |

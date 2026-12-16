# Easy Anat — Muscles screen reference

**Explore → 3D view → Muscles**, public English desktop UI, 2026-12-16. All **48** main destinations opened and rendered: Overview, eight Movements screens, Attachments, then 9 + 5 + 5 + 9 + 10 regional screens. See [the atlas directory](3d-atlas.md) for other systems.

**Capture directory:** `/tmp/opencode/easyanat-shots/muscles/` (local, outside the repository). Each filename below is relative to that directory. The 63 JPEGs comprise 48 main views, 11 menu states and 4 interaction examples. They show the full 1920 × 855 desktop viewport. Moving scenes are individual frames, not a prescribed starting pose. The inventory covers the first screen of each movement, not every exercise, phase, alternate camera or scrolled card.

## Navigation and persistent state

- The top navigation stays above a charcoal canvas. The scrollable panel at left contains scene search, collapse, system chips, a Muscles branch, the open submenu, **Bones** opacity with a percentage, and **Layers**. Long menus can push the search or slider out of view. A gold line marks the hierarchy. A light system chip, muted gold branch and bright yellow destination distinguish three levels.
- Opening a branch changes the choices without immediately replacing the model. For example, `00-menu.jpg` still shows the skeleton. The open branch can say **Choose a scene** while the previous scene remains visible. Selecting a child changes the framing, scene title and tools. Arm, Forearm, Thigh and Leg are counted disclosures, not additional models.
- In ordinary regional scenes, the floating bar shows the parent and scene, **Muscles**, **Bones**, **Nerves**, **Arteries**, **Veins**, **Ligaments**, **All**, **Add**, **Compare** and a numbered structure list. Active chips can have a half-circle and dropdown; available additions have a plus. Eye also has **Eye and ear**. The structure list supports search, layer filtering and hiding individual entries. The global Overview has no **All** chip in the capture.
- The bottom hints advertise drag to rotate, wheel to zoom and right-button drag to pan. Scene-specific view buttons sit just below the scene bar; the first option listed below was selected. **Labels** toggles the leader lines and their named buttons. A dash in the controls column means no additional local strip was visible.
- **M/list** below gives the Muscles chip number and the scene-list number as displayed. These are independent UI values, not counts of unique muscles. A translucent supporting skeleton can coexist with a 100% Bones slider. The screenshots are the reference for which bones are subdued.

### Expanded menu captures

| JPEG | Open path below Muscles | Model still displayed |
|---|---|---|
| `00-menu.jpg` | Muscles root | Skeleton |
| `01a-movements.jpg` | Movements | Full muscular figure |
| `10a-head-and-neck.jpg` | Head and neck | Attachments |
| `19a-thorax-and-back.jpg` | Thorax and back | Tongue and pharynx |
| `24a-abdomen-and-pelvis.jpg` | Abdomen and pelvis | Suboccipital muscles |
| `29a-upper-limb.jpg` | Upper limb | Pelvic floor |
| `32a-arm.jpg` | Upper limb → Arm (2) | Shoulder and girdle |
| `34a-forearm.jpg` | Upper limb → Forearm (2) | Posterior arm |
| `38a-lower-limb.jpg` | Lower limb | Hand |
| `40a-thigh.jpg` | Lower limb → Thigh (3) | Gluteals |
| `43a-leg.jpg` | Lower limb → Leg (3) | Hamstrings |

## Direct choices

| JPEG | Destination | Composition and actions |
|---|---|---|
| `01-overview.jpg` | Overview | Whole standing figure, straight on, arms slightly separated and palms forward. Red superficial muscle bellies, pale tendons and exposed landmarks. Muscles and list both read 317. Bones 100%. No local view strip. |
| `10-attachments.jpg` | Attachments | Front-facing skeleton framed from pelvis and hands to feet, with red and blue patches directly on the bone surfaces. No regular scene bar or movement panel. Pick a colored area to identify the muscle and attachment; picking exposed bone can instead open a bone card. |

**Attachment picks tested:** `10b-origin.jpg` shows a red femoral patch opening a vastus intermedius origin card. The title appeared in French despite the English interface. `10c-insertion.jpg` shows a blue distal forearm patch identifying the pronator quadratus insertion. The right panel has a close button, anatomical detail, related structures, references and other views. Keep the patch hit target distinct from its underlying bone.

## Movements — 8

Path: **Muscles → Movements → destination**. A scrollable right-hand **Movements** panel with **×** replaces the usual scene bar. The first tab is active and motion plays automatically. The capture may show a different phase by the time the panel is read. The left menu remains available.

| JPEG | Destination and tab buttons, in order | Default view and interactive state |
|---|---|---|
| `02-locomotion.jpg` | Locomotion → Walking / Running / Vertical jump | Whole skeleton in right-facing profile, floor line, gold and red working muscles on the legs. Walking uses an eight-part right-side cycle. Phase arrows, phase segments, speed, pause, percentage scrubber, muscle rows, Both sides and Reframe. |
| `03-strength-training.jpg` | Strength training → Squat / Push-ups / Dips | Full figure in oblique profile, arms forward, legs highlighted. Squat has Descent, Bottom position and Ascent. Same phase interface with a shorter speed list and a muscle list for the exercise. |
| `04-shoulder.jpg` | Shoulder → Abduction / Adduction / Flexion (antepulsion) / Extension (retropulsion) / Lateral rotation / Medial rotation | Skull, trunk, pelvis and one complete arm. Red shoulder muscles against bone. Frontal-plane abduction, angle slider and 0–180° range. Prime movers: acromial deltoid, supraspinatus, trapezius, serratus anterior. All muscles and Reframe. |
| `05-elbow.jpg` | Elbow → Flexion / Extension / Pronation / Supination / Dumbbell curl | Single limb from shoulder to fingertips in profile, red upper-arm flexors. First step contrasts brachialis, biceps brachii and brachioradialis with triceps. Going further is visible below the rows. |
| `06-wrist.jpg` | Wrist → Flexion (palmar) / Extension (dorsal) / Radial deviation / Ulnar deviation | Long vertical arm, largely bare humerus, forearm muscles and skeletal hand. First step covers wrist flexors; rows include both radial and ulnar wrist flexors, palmaris longus and an opposing extensor. |
| `07-hip.jpg` | Hip → Flexion / Extension / Abduction / Adduction / Lateral rotation / Medial rotation | Enlarged lumbar spine, half pelvis and thigh, knee near the lower edge. Hip flexion also bends the knee. Iliopsoas, rectus femoris and sartorius lead the visible rows. |
| `08-knee.jpg` | Knee → Flexion / Extension / Lateral rotation / Medial rotation | Side view from pelvis to foot, thigh and calf highlighted. Flexion step shows the hamstrings and assisting muscles. The axis is indicated at the condyles. |
| `09-ankle.jpg` | Ankle → Dorsiflexion / Plantar flexion / Inversion / Eversion | Large oblique knee-to-toes view. Long tendons pass down the shin onto the foot. The first four rows are tibialis anterior, extensor hallucis longus, extensor digitorum longus and fibularis tertius. |

**Playback details:** Walking offers 0.1×, 0.25×, 0.5× and 1×; Squat offers 0.25×, 0.5× and 1×. Walking phase buttons progress through initial contact, loading response, midstance, terminal stance, pre-swing, initial swing, mid-swing and terminal swing. The muscle list includes the two gluteals, quadriceps, hamstrings, triceps surae, tibialis anterior and iliopsoas. Squat lists gluteus maximus, quadriceps, hamstrings, triceps surae and gluteus medius.

**Joint details:** Screens 05–09 show a numbered teaching step, previous/next arrows, segmented progress, a short explanation, plane and axis, pause and an angular scrubber with degrees. The first previous arrow is dimmed. Muscle rows have a filled or hollow marker, changing percentage, small bar and moment arm in cm; antagonist rows are identified. These are different from the cycle percentage on 02–03 and the compact prime-mover buttons on 04.

## Head and neck — 9

Path: **Muscles → Head and neck**. Bones read 100% except Eye (10%) and Tongue and pharynx (20%).

| JPEG | Destination | M/list | Local controls | Composition and visible annotation targets |
|---|---|---:|---|---|
| `11-head-and-neck.jpg` | Overview | 84/123 | — | Frontal bust from scalp to shoulder girdle. Facial and neck muscles form a continuous surface above exposed clavicles and scapulae. |
| `12-facial-expression.jpg` | Facial expression | 21/35 | Labels | Three-quarter head and neck turned toward screen right. Frontalis, orbicularis oculi, zygomaticus major and orbicularis oris. |
| `13-mastication.jpg` | Mastication | 6/12 | Lateral / Pterygoids; Labels | Tight right-facing skull profile. Fan-shaped temporalis and superficial masseter marked against the jaw. |
| `14-suprahyoid.jpg` | Suprahyoid muscles | 6/9 | Labels | Low side close-up under the mandible; hyoid below. Mylohyoid, stylohyoid and both digastric bellies. |
| `15-infrahyoid.jpg` | Infrahyoid muscles | 4/15 | Labels | Frontal strap muscles stretched between hyoid and shoulder girdle. Omohyoid, sternohyoid and thyrohyoid. |
| `16-eye.jpg` | Eye | 11/18 | Lateral / Medial; Labels | One globe in a transparent orbit. Lateral rectus, superior rectus and levator palpebrae superioris called out. Eye and ear 3, Nerves 1. |
| `17-neck.jpg` | Neck | 10/32 | Overview / Deep plane | Oblique neck between skull base and clavicles, with overlapping diagonal and upright muscle bands. |
| `18-larynx.jpg` | Larynx | 8/13 | Posterior / Lateral; Labels | Isolated posterior larynx, paired red patches low on pale cartilage. Posterior crico-arytenoid, transverse arytenoid and cricoid. |
| `19-tongue-and-pharynx.jpg` | Tongue and pharynx | 7/12 | Labels | Side view with faint skull and jaw, tongue projecting right. Genioglossus, hyoglossus and superior and inferior constrictors. |

**Eye interaction tested:** switching to **Medial** changed the view and replaced the three callouts with medial rectus, superior oblique and optic nerve (II), retaining the 18-item list (`16a-medial.jpg`). Toggling **Labels** removed the leaders and named buttons while retaining the view controls (`16b-labels-off.jpg`). This is the muscle preset, separate from CNS → Orbit and eye movements.

## Thorax and back — 5

Path: **Muscles → Thorax and back**.

| JPEG | Destination | M/list | Local controls | Composition and visible annotation targets |
|---|---|---:|---|---|
| `20-thorax-and-back.jpg` | Overview | 29/85 | — | Frontal trunk from skull base to pelvis. Broad pectorals, ribs, upper arms and exposed lumbar spine. |
| `21-superficial-back.jpg` | Superficial back | 9/65 | Overview / Under trapezius | Straight posterior view; broad back muscles converge toward the spine and pelvis, with scapular edges visible. |
| `22-erector-spinae.jpg` | Erector spinae | 22/63 | Overview / Erectors | Rear oblique trunk, long vertical columns beside the vertebrae, ribs projecting to one side. |
| `23-thoracic-wall.jpg` | Thoracic wall | 10/50 | Overview / Intercostals | Tight frontal chest with clavicles, pectorals, upper arms and rib spaces below. |
| `24-suboccipital.jpg` | Suboccipital muscles | 4/7 | Labels | Close posterior skull base and upper cervical vertebrae. Major and minor posterior rectus capitis plus superior and inferior oblique muscles. |

## Abdomen and pelvis — 5

Path: **Muscles → Abdomen and pelvis**.

| JPEG | Destination | M/list | Local controls | Composition and visible annotation targets |
|---|---|---:|---|---|
| `25-abdomen-and-pelvis.jpg` | Overview | 19/53 | — | Front view from ribs to proximal thighs. Segmented rectus abdominis and pale midline dominate. |
| `26-anterolateral-wall.jpg` | Anterolateral wall | 7/40 | Superficial / Internal / Transverse; Labels | Frontal abdominal wall, one flank exposing deeper fibers. External oblique, rectus abdominis and linea alba. |
| `27-posterior-wall.jpg` | Posterior wall | 3/14 | Labels | Looking into the pelvis from the front. Lumbar spine flanked by red muscles and iliac fans. T12, psoas major, quadratus lumborum and iliacus. |
| `28-diaphragm.jpg` | Diaphragm | 1/29 | Inferior / Passages | Looking up into the dome; pale central tendon and opening surrounded by red fibers, faint ribs and spine. |
| `29-pelvic-floor.jpg` | Pelvic floor | 6/9 | Superior / Inferior | Overhead oblique view into translucent pelvic ring with the red floor and central opening exposed. |

## Upper limb — 9

Path: **Muscles → Upper limb**. Follow the additional Arm or Forearm disclosure where shown.

| JPEG | Destination | M/list | Local controls | Composition and visible annotation targets |
|---|---|---:|---|---|
| `30-upper-limb.jpg` | Overview | 56/88 | — | Both arms spread slightly from faint ribs, complete hands visible. Red shoulders and forearms contrast with white tendons. |
| `31-rotator-cuff.jpg` | Rotator cuff | 4/6 | Posterior / Anterior; Labels | Scapula fills the frame with humeral head to the right. Supraspinatus, infraspinatus and teres minor. |
| `32-shoulder-and-girdle.jpg` | Shoulder and girdle | 17/64 | Anterior / Posterior | One shoulder attached to half a thorax; pectoral fan, deltoid and rib attachments visible. |
| `33-anterior-arm.jpg` | Arm → Anterior arm | 4/8 | Overview / Deep plane; Labels | Upright shoulder-to-elbow view. Both biceps heads and brachialis marked; forearm continues beyond frame. |
| `34-posterior-arm.jpg` | Arm → Posterior arm | 4/7 | Labels | Scapula above triceps, elbow below. Long head, lateral head and anconeus. |
| `35-anterior-forearm.jpg` | Forearm → Anterior forearm | 12/42 | Overview / Deep plane | Elbow at top and palm facing forward. Flexor mass narrows into pale tendons at the wrist. |
| `36-posterior-forearm.jpg` | Forearm → Posterior forearm | 13/43 | Overview / Deep plane | Slender oblique rear view from elbow to fingertips, extensor group along one side. |
| `37-palmar-interossei.jpg` | Palmar interossei and extensor hoods | 5/32 | — | Close crop of metacarpals and finger bases. Narrow muscle slips and pale hoods are visible between enlarged bones. |
| `38-hand.jpg` | Hand | 16/43 | Palm / Dorsum | Palm toward viewer, thumb on screen left, fingers descending. Thenar and other intrinsic muscle groups exposed. |

## Lower limb — 10

Path: **Muscles → Lower limb**. Thigh and Leg each expand to three choices.

| JPEG | Destination | M/list | Local controls | Composition and visible annotation targets |
|---|---|---:|---|---|
| `39-lower-limb.jpg` | Overview | 122/156 | — | Both legs from pelvis to toes, frontal standing pose, knees and distal tendons visible. |
| `40-gluteals.jpg` | Gluteals | 10/15 | Overview / Deep plane | Oblique close-up of one side of pelvis and proximal femur, broad red gluteal surface. |
| `41-anterior-thigh.jpg` | Thigh → Anterior thigh | 11/24 | Overview / Quadriceps | Narrow oblique view from lumbar spine and hip to knee, with anterior thigh mass prominent. |
| `42-adductors.jpg` | Thigh → Adductors | 7/12 | Overview / Deep plane | Medial thigh in profile, pelvic origin above and knee below, femoral shaft beside the red muscle group. |
| `43-hamstrings.jpg` | Thigh → Hamstrings | 4/11 | Labels | Rear thigh from pelvis to below knee. Semitendinosus, semimembranosus and long head of biceps femoris. |
| `44-anterior-leg.jpg` | Leg → Anterior leg | 6/35 | Anterior / Ankle; Labels | Frontal shin and foot. Tibialis anterior, extensor digitorum longus and extensor hallucis longus. |
| `45-lateral-leg.jpg` | Leg → Lateral leg | 4/33 | Lateral / Ankle; Labels | Side view, toes pointing right. Fibularis brevis, fibularis longus and superior retinaculum. |
| `46-posterior-leg.jpg` | Leg → Posterior leg | 10/41 | Overview / Deep plane / Ankle | Rear oblique calf, paired upper bellies tapering toward the heel and foot. |
| `47-plantar-aponeurosis.jpg` | Plantar aponeurosis | 1/28 | Automatic structure card | Sole facing the viewer, heel down, white fascial sheet spreading toward toes. The right inspector opens immediately. |
| `48-foot.jpg` | Foot | 4/31 | Sole / Deep / Dorsum / Sheaths; Labels | Enlarged diagonal sole from lower-left heel to upper-right toes. Plantar aponeurosis, abductor hallucis and abductor digiti minimi. |

**Screen 47 inspector:** Close, Isolate, Hide (Del), Bony attachments and Compare; expandable Origin, Insertion, Innervation, Action, clinical/imaging and References sections; Quiz: muscles and Other views. The captured references and other-views counts were 8 and 9 respectively. Keep this selected-object state distinct from the ordinary Foot scene.

## Implementation notes for the Rust atlas

1. Keep the open navigation branch, loaded scene and selected structure independent. The menu-only captures show why opening a branch should not immediately change the camera.
2. Store framing, active groups, bone opacity, available view buttons and label anchors per preset. Several regions share geometry but differ in crop, orientation, transparency and annotation set.
3. Give movement playback, attachment picking and ordinary scene inspection separate control layouts. A phase percentage, joint angle and bone opacity are different values even though each uses a slider.
4. Preserve scrolling inside the left menu and right inspector. The screenshots show only the visible portion of those panels. Controls listed beyond the viewport were identified from the browser's accessible interface; alternate states were sampled rather than exhaustively exercised.

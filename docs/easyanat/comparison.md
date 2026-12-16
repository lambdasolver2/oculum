# Desktop comparison — 16 December 2026

Compared `http://localhost:5199/` with `https://easyanat.com/` in fresh 1440 × 900 desktop tabs, dark mode, 3D view. These observations describe the live build at capture time. Paired screenshots are in the browser verification session: full overview and Spine, then cropped L3 inspector, expanded Layers, scrolled list and Muscles disclosure. Coordinates below are CSS pixels from the viewport’s top left.

## 1. Spine — highest visual impact

Choose **Skeleton → Bones by region → Spine**. Both show a lateral spine, 26 structures, a selected yellow Spine chip and Bones at 100%.

- **Restore surrounding context.** The reference keeps translucent ribs, pelvis and skull around the opaque vertebrae. Local immediately isolates the column. Treat selecting a region separately from explicitly isolating a bone. Keep the gesture hints and help button in regional view; reserve the local Front/Side/Back toolbar and “Isolated · 26 structures” badge for explicit isolation.
- **Reframe the camera.** Local vertebrae center near x=720; reference lumbar bodies are near x=870. Move the focus right into the space beside the sidebar and enlarge the spine: the reference coccyx reaches y≈834 versus y≈790 locally. The local vertebrae also have softer edges and flatter lighting.
- **Match the scene bar.** Reference spans x≈309–1419, local x≈359–1379. Give active Bones its opacity icon and disclosure, use dashed outlines on inactive layers, and remove the extra All chip from this state.

## 2. L3 inspector

Click the L3 body (local ≈751,591; reference ≈873,604). Both zoom and show a 390 px right-hand card with Isolate and Delete. Local card starts at (1030,84), reference (1026,84).

- Reference shows **Lumbar spine → L3 vertebra**, 19 landmarks, visibility and colour controls, point markers and leader labels. Local shows **Bones → Vertebra L3**, highlights the entire bone yellow and offers Focus and Compare. Prioritize individual landmark selection and visibility. L3 occupies about twice as much vertical space in the reference close-up.
- Replace generic System Context, Reference Mesh and the empty Related Groups area with structure-specific sections where data exists. The reference shows Applied Anatomy, Fractures, Pitfalls, Associated Injuries, Imaging, Clinical Pearls (3), References, Other views (13) and a collapsible landmark list (19). The reference card ends at y≈733; local ends at y≈664 with substantial unused space.

## 3. Layers — behavior and coverage

Close the inspector, expand **Layers**, scroll over the sidebar to the bottom, then click the **Muscles chevron** with its switch off.

- **Disclosure changes visibility differently.** Reference turns Muscles green/on and exposes five rows with eye icons. Local stays off, adds another Scene/Region/Whole body selector and uses hollow circles. Match the activation behavior and expose per-region visibility controls. Verify group membership before changing displayed counts:

  | Muscle group | Local | Reference |
  | --- | ---: | ---: |
  | Head and neck | 163 | 163 |
  | Thorax | 73 | 79 |
  | Abdomen and pelvis | 61 | 55 |
  | Upper limb | 100 | 110 |
  | Lower limb | 236 | 252 |

- **List coverage:** local has 12 rows, reference 18. Reference uses Eye and ear and separate Genital/Female genital entries where local has Special senses and Reproductive. It also exposes Dermatomes, Sensory territories, Endocrine, Lymphatic and Joints.
- **Scrolling and alignment:** both scroll, but only the reference shows a scrollbar. Reference expanded panel ends at y≈826 versus y≈874 locally. Move switches left from x≈227 to x≈188 to leave space for the opacity affordance visible on row hover. Remove the extra Skeleton chevron and narrow the selected Scene segment from ≈78 to ≈61 px.

## 4. Initial Skeleton overview — polish

Both center the skeleton at x≈720 and place the 268 px sidebar at (20,76). Feet align near y=800. Local skull starts at y≈135 versus y≈125; raise the crown about 10 px while keeping the feet anchored. Local shows more of the skull top and less of the face; adjust the viewing angle toward frontal.

- Center the view switch near x=655 instead of x=692. Reference header includes Other, Offline, Sign in, theme and language; local shows Quiz and a music icon instead. Preserve local branding.
- Widen the initial scene bar from ≈790 to ≈864 px. Add search and compare icons, a search-field magnifier and `/` hint. Reduce empty space below Layers so the sidebar ends near y=509 instead of 521.
- Replace the bright outlined bottom instruction pill with small muted keycaps and labels around y=851. Before selecting a region, retain Overview’s active styling and show “Choose a scene” beneath the region chips.

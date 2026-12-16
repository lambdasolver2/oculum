# Full-body atlas: reference inventory and implementation

Inspected the public English desktop interface on 16 December 2026. The live
`#scene` canvas identified **three.js r170**. The browser also loaded OrbitControls,
DRACOLoader and custom material modules. The material module uses roughness, metalness,
emissive terms and shader customisation. No official public Easy Anat application
repository was identified. [Credits](https://easyanat.com/credits) distinguish the
Z-Anatomy and BodyParts3D meshes, photography, scans and other resources.

## Navigation and screenshots

For implemented coverage see the [mesh audit](coverage.md), [system presets](organ-system-coverage.md)
and [initial desktop comparison](comparison.md). Menu counts below describe the reference.
OCULUM's lessons, quizzes and notes are original. The imaging collection covers
13 CT crops, 11 radiographs, three regional MRI volumes, three knee MRI series
from one teaching specimen, two orbital MRI templates, six Visible Human cryosections,
numbered model plates, voxel models and 48 historical drawings. This is a subset
of the reference collection. See [the screen evidence matrix](screens.md).

- [Explore and 3D anatomy](3d-atlas.md) — 9 top-level systems, 34 expandable menus,
  323 paths. This is a count of navigable entries; not every destination was tested.
- [Imaging and dissection](imaging.md) — 17 reference captures.
- [Learning, pathology and movement](learning.md) — 11 reference captures.
- [All 48 muscle destinations](muscles.md) — 63 reference captures.
- [35 individual movements](movements.md) — 143 lesson and control captures.

The local archive `.tmp/easyanat-reference.zip` contains 255 reference JPEGs plus three
contact sheets. These are inspection records, not application assets, and are not
published to Pages. The 21 atlas captures are listed in the 3D inventory. Some views
preserve the prior selection, theme or camera. Captures are representative; they do
not form a screenshot of every possible combination.

## OCULUM coverage

| Workflow | Implementation |
|---|---|
| Explore | Rust/Rune full-screen workspace with 10 system shortcuts, 19 layer controls, regional camera presets, selected scene groups, search and FMA groups. `body/tree.rs` supplies shared numbered levels, branches, leaves, connectors and layer controls. |
| Rendering | Rust `wgpu` geometry, contact and lighting passes. See [materials and lighting](../02-spec/08-materials.md). |
| Interaction | Pointer ID lookup from the presented frame, name tooltip, selection, optional synthesised click, focus, isolate, add, compare, dissection and undo. The eye returns tissue IDs with each frame. Retinal cell picking uses a one-ray compute query. |
| Detail | 1,230 landmark anchors across 204 meshes, including all 202 detailed bone meshes. Surface alignment is not independent clinical validation. |
| Sections | Axial, coronal and sagittal clipping with adjustable offset and flip. This does not reconstruct tissue inside surface meshes and is not diagnostic imaging. |
| Practice | 186 original lessons, 25 units, timed practice, 17 interactive plates, eye quizzes and MRI recognition. Progress is local; no account or cross-device sync. |
| Eye | Procedural eye, detailed orbit, bilateral visual pathway, cellular retina, case simulations and MR-Eye templates and surfaces. |
| Muscles | Regional dissections, attachment patches and 35 motion options. The motion model uses illustrative joint pivots and weighted deformation, not a validated musculoskeletal solver. It does not duplicate every lesson or exercise prop. |
| Collections | Six local voxel models, 40 animated teaching diagrams, the local anatomy library and regional imaging studies. External links lead to additional collections. |

### Reproducing screen checks

Use the development-only review feature in a separate directory; the production
build does not expose a scene-control interface. Install Playwright Core and
provide `PLAYWRIGHT_CORE` (module path) and `CHROME` (executable path).

```sh
OCULUM_OUT=.tmp/review-web scripts/web.sh build --features review
OCULUM_OUT=.tmp/review-web scripts/web.sh serve 5291
# From another shell, with the production preview also running on 5199:
node scripts/review.mjs --url http://localhost:5291/ --out .tmp/review
node scripts/imaging.mjs
node scripts/illustrations.mjs
python3 scripts/screens.py --sweep .tmp/review/results.json \
  --imaging .tmp/imaging/manifest.json --illustrations .tmp/illustrations/results.json \
  > docs/easyanat/screens.md
```

The review build frames each preset using its own Rust action. It checks picking
IDs against scene membership and records the actual rendered viewport. This is
distinct from traversing the menu by hand. The two collection drivers navigate
the release canvas using the positions of Rune accessibility controls.

The original GPU sweep captured 722 scenes before the navigation reorganization.
The current scene count differs because hearing entries were regrouped and some
destinations use diagrams. To check the actual controls independently of direct
scene loading, `cargo test -p oculum --lib` exercises the rendered branches in
Rune, including nested groups, all 12 cranial nerve buttons, the muscle and
skeletal trees, Add/Compare, and the Credits and slice transition layouts.

### Data limits

BodyParts3D is a different reference from the edited Easy Anat model. The number of
meshes is not a count of all named structures. The [processed detail layers](../../apps/web/anatomy/detail/DETAIL.md)
are CC BY-SA 4.0 and include cranial and limb nerves as well as lymphatic structures.
The CNS/PNS shortcuts group the available neural meshes and do not provide full spinal
or limb innervation. The 3D system menu is for navigation, not a medical ontology.
The shader's surface texture is illustrative, not measured histology.

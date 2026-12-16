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
OCULUM's lessons, quizzes and notes are original. The imaging collection covers a
CT study, PA chest radiograph, two orbital MRI templates, numbered model plates,
voxel models and historical drawings. This is a subset of the reference collection.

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
| Explore | Rust/Rune full-screen workspace with 10 system shortcuts, 16 layer controls, regional camera presets, selected scene groups, search and FMA groups. The scene tree is a subset of the reference. |
| Rendering | Rust `wgpu` geometry and lighting passes. The first records normals, depth and per-mesh IDs. The second uses studio lighting, screen-space ambient occlusion and model-space material variation. Rune presents the image. No Three.js runtime. |
| Interaction | Pointer ID lookup from the presented frame, name tooltip, selection, optional synthesised click, focus, isolate, add, compare, dissection and undo. Eye and cell shaders use a one-ray compute query instead of a mesh ID. |
| Detail | System context, related groups, bounds, identifiers and selected applied anatomy notes. Femurs include seven approximate landmarks per side. These are not a complete landmark atlas. |
| Sections | Axial, coronal and sagittal clipping with adjustable offset and flip. This does not reconstruct tissue inside surface meshes and is not diagnostic imaging. |
| Practice | Local skeletal identification and eye quizzes. No account, progress sync, timed curriculum or daily challenge. |
| Eye | Procedural eye, detailed orbit, bilateral visual pathway, cellular retina, case simulations and MR-Eye templates and surfaces. |
| Muscles | Regional dissections, attachment patches and 35 motion options. The motion model uses illustrative joint pivots and weighted deformation, not a validated musculoskeletal solver. It does not duplicate every lesson or exercise prop. |
| External resources | Imaging and Library link to original collections. The complete clinical imaging collection, voxel viewer, plates and full clinical library are not reproduced locally. |

### Data limits

BodyParts3D is a different reference from the edited Easy Anat model. The number of
meshes is not a count of all named structures. The [processed detail layers](../../apps/web/anatomy/detail/DETAIL.md)
are CC BY-SA 4.0 and include cranial and limb nerves as well as lymphatic structures.
The CNS/PNS shortcuts group the available neural meshes and do not provide full spinal
or limb innervation. The 3D system menu is for navigation, not a medical ontology.
The shader's surface texture is illustrative, not measured histology.

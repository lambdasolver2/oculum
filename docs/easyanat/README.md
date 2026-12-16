# Full-body atlas: reference inventory and implementation

Inspected the public English desktop interface on 16 December 2026. The live
`#scene` canvas identified **three.js r170**. The browser also loaded OrbitControls,
DRACOLoader and custom material modules. The material module uses roughness, metalness,
emissive terms and shader customisation. No official public Easy Anat application
repository was identified. [Credits](https://easyanat.com/credits) distinguish the
Z-Anatomy and BodyParts3D meshes, photography, scans and other resources.

## Navigation and screenshots

- [Explore and 3D anatomy](3d-atlas.md) — 9 top-level systems, 34 expandable menus,
  323 paths. This is a count of navigable entries; not every destination was tested.
- [Imaging and dissection](imaging.md) — 17 reference captures.
- [Learning, pathology and movement](learning.md) — 11 reference captures.

The local archive `.tmp/easyanat-reference.zip` contains 49 reference JPEGs plus a
contact sheet. These are inspection records, not application assets, and are not
published to Pages. The 21 atlas captures are listed in the 3D inventory. Some views
preserve the prior selection, theme or camera. Captures are representative; they do
not form a screenshot of every possible combination.

## OCULUM coverage

| Workflow | Implementation |
|---|---|
| Explore | Rust/Rune full-screen workspace with 9 system shortcuts, 15 independently loadable layers, regional camera presets, selected scene groups, search and FMA groups. The scene tree is a subset of the reference. |
| Rendering | Rust `wgpu` geometry and lighting passes. The first records normals, depth and per-mesh IDs. The second uses studio lighting, screen-space ambient occlusion and model-space material variation. Rune presents the image. No Three.js runtime. |
| Interaction | Pointer ID lookup from the presented frame, name tooltip, selection, optional synthesised click, focus, isolate, add, compare, dissection and undo. Eye and cell shaders use a one-ray compute query instead of a mesh ID. |
| Detail | System context, related groups, bounds, identifiers and selected applied anatomy notes. Femurs include seven approximate landmarks per side. These are not a complete landmark atlas. |
| Sections | Axial, coronal and sagittal clipping with adjustable offset and flip. This does not reconstruct tissue inside surface meshes and is not diagnostic imaging. |
| Practice | Local skeletal identification and eye quizzes. No account, progress sync, timed curriculum or daily challenge. |
| Eye lab | Procedural eye, orbit, bilateral visual pathway, retina and clinical teaching workspaces. |
| External resources | Imaging and Library link to original collections. The clinical scan viewers, movement simulator, voxel viewer, plates and full clinical library are not reproduced locally. |

### Data limits

BodyParts3D is a different reference from the edited Easy Anat model. The number of
meshes is not a count of all named structures. For example, the lymphatic layer covers
the spleen and thymus, and the peripheral nerve meshes are predominantly cranial.
The CNS/PNS shortcuts group the available neural meshes and do not provide full spinal
or limb innervation. The 3D system menu is for navigation, not a medical ontology.
The shader's surface texture is illustrative, not measured histology.

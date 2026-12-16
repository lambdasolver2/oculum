# Organ-system presets

`crates/oculum/src/body/systems.rs` covers the seven systems after Skeleton and Muscles in the [scene directory](3d-atlas.md). Opening a group only changes navigation. Selecting a mesh scene replaces the isolation, frames its geometry and saves the original membership for Layers. The three section presets also set the atlas clipping plane.

| System | Mesh presets | Distinct catalog parts in presets |
|---|---:|---:|
| Heart and vessels | 38 | 836 |
| CNS | 42 | 428 |
| PNS | 68 | 548 |
| Respiratory | 10 | 131 |
| Digestive | 17 | 95 |
| Urogenital | 18 | 117 |
| Endocrine | 3 | 10 |

These are **196 selectable mesh paths** across **1,859 distinct parts**. Paths count shared destinations in each system. The seven system overviews and four CNS links into the procedural eye (orbit, section, anterior and fundus cameras) are separate. Counts describe the local implementation, not equivalence to every reference destination.

## What the views show

- Heart, vascular and lymphatic scenes use named valves, vessels, nodes and organs. The catalog lacks separate cardiac conduction tissue.
- Brain lobes use cortical landmarks. The orbit camera is a static view.
- Skull openings show the parent bones and adjacent structures. Myotomes use representative muscles. PNS → Dermatomes shows 62 surface patches (layer 16, pack 32); Sensory territories shows 72 (layer 17, pack 33). Both use the same whole-body scale. Cutaneous nerves remains a separate nerve view.
- Lung lobules and hepatic lobules have gross-anatomy context views only. Intestinal sections clip a jejunum mesh; wall histology and enteric plexuses are unavailable.

## Hearing and renal pelvis

- **CNS → Ear and hearing**: Hearing overview combines all 12 supplemental meshes (pack 35, Special senses layer 12) with the two vestibular nerves. Separate views show the external ear, right eardrum, auditory tubes, VII and VIII, cochlear innervation and the four cochlear nuclei. The VII and VIII camera centres on the right CN VIII trunk. The ossicles and labyrinth, including the cochlea itself, are unavailable.
- **CNS and PNS → VIII**: both sides include the vestibulocochlear trunk and its cochlear and vestibular divisions. The PNS internal acoustic meatus view also includes both divisions.
- **Urogenital → Kidney structure**: Renal pelvis isolates both dedicated surfaces (pack 36, Urinary layer 9). Section view clips the right kidney, right renal pelvis and intrarenal vessels. Upper urinary tract and Urinary tract overview retain the BodyParts3D ureters, which already include collecting systems. No preset combines those ureters with pack 36. Cortex, medulla and nephrons are not separately segmented.

## Urogenital → Female genital

All eight views use the [supplemental female pelvis](../../apps/web/anatomy/extras/README.md) exclusively (layer 18, pack 34), including adjacent organs, vessels and bones. This reference is not registered to the male body. The camera fits each selected group’s bounds.

| Scene | Parts | Initial view |
|---|---:|---|
| Female genital overview | 38 | Oblique |
| Uterus and adnexa | 23 | Oblique |
| Bladder, vagina, rectum | 9 | Lateral |
| Vessels and ureters | 28 | Oblique |
| Peritoneum and pouch of Douglas | 10 | Elevated lateral oblique |
| Vulva and perineum | 25 | Inferior |
| Perineal muscles | 9 | Inferior |
| All | 83 | Oblique, including the bony pelvis |

## Recheck membership

Run `cargo test -p oculum --lib body::systems::tests -- --nocapture`. The tests walk all mesh leaves against the merged catalog, check every selector term and its pack, verify geometry and report unique part counts. Boundary checks cover similarly named vessels and nerves, the two retinacula, brain ventricles, segment counts and renal and thyroid structures. Supplemental checks cover full-body map framing, female-only membership and pelvic landmarks.

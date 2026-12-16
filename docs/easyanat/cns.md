# CNS navigation comparison

Checked the English [Easy Anat 3D explorer](https://easyanat.com/) on 2026-12-16. Opened each CNS group, inspected the navigation screenshots and accessibility tree, and selected all **55 destinations**. Each selection reported `current=true`. This checks the directory, not visual equivalence of the anatomy. Scene controls such as Bone opacity and Landmarks are not directory children.

## Reference order

With CNS at level 1, the level-2 choices appear in this order. A dash denotes a direct selection.

| Level 2 | Level 3, in order | Destinations |
|---|---|---:|
| Overview | — | 1 |
| Brain | Lobes; Gyri and sulci; Grey nuclei; Ventricles; Cerebellum; Blood supply | 6 |
| Brainstem and cranial nerves | Overview; I; II; III; IV; V; VI; VII; VIII; IX; X; XI; XII | 13 |
| Cranial nerve nuclei | — | 1 |
| Spinal cord | — | 1 |
| Cavernous sinus | Overview; Lateral wall; Inside the sinus; Carotid siphon; Coronal section; Roof and oculomotor triangle; Superior orbital fissure; Tributaries and drainage; Inside the skull | 9 |
| Orbit and eye movements | Gaze; Muscles; Eye in section; Anterior segment; Fundus; Innervation; Vessels; Orbital walls; Lacrimal apparatus | 9 |
| Ear and hearing | From ear canal to cochlea; Ear canal and eardrum; Ossicles; Stapes and oval window; VII and VIII; Labyrinth; Vestibule and canals; Utricle and saccule; **cochlea** | 15 |

**Ear and hearing → cochlea** is the only level-4 list. Its seven children are Cochlear scalae; Cochlear section; Cochlear duct; Organ of Corti; Hair cells; Cochlear innervation; Stereocilia. The `7` next to `cochlea` is a count.

## Comparison with `crates/oculum/src/body/systems.rs`

- `CENTRAL` already included Brainstem and cranial nerves and all twelve nerves via `cranial_nerves`. It placed Cranial nerve nuclei and Spinal cord before Brain. The reordered list puts Brainstem and cranial nerves directly after Brain. Its screenshot shows **Overview** above two rows of six numerals; the selected nerve name appears below the buttons. The overview's accessible name is `Overview · Brainstem and cranial nerves`. Nuclei and spinal cord are siblings, not children.
- Brain, Cavernous sinus and Orbit and eye movements had the correct number of choices. The labels now use Blood supply, Roof and oculomotor triangle, Gaze, Muscles and Vessels. The four eye-camera destinations are Gaze, Eye in section, Anterior segment and Fundus.
- Ear and hearing previously had seven mesh presets plus a separate flat list of illustrations. Its directory now interleaves four mesh scenes with eleven existing `micro/ear.rs` illustrations. Cochlear innervation sits between Hair cells and Stereocilia. External ear and Right eardrum are combined; auditory tubes and cochlear nuclei are included in broader scenes. The local meshes do not depict the full ear canal or cochlea.

The local directory totals one system overview, 39 mesh scenes, four eye-camera links and eleven illustrations.

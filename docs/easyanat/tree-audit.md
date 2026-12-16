# Easy Anat 3D system tree audit — 2026-12-16

**Static menu corrections implemented.** All six systems now follow the public L2 order for standard entries. The original audit found 185 public choices with local counterparts by topic, including 27 illustrated pages, two missing disclosures and nine misplaced destinations.

- Corrected six scene titles: **Air and blood**, **Whole loop**, **Liver, stomach, pancreas and vessels**, **Portal tract**, **Blood flow** and **Genital**. Mesh rules and camera keys are preserved.
- Kept both OCULUM additions: **Cutaneous nerves** follows Sensory territories; **Renal pelvis** is last in the static Kidney structure array. Insert Nephron **before** Renal pelvis when merging illustrated choices.
- Common UI integration: keep unique scene keys for selection and framing (especially `Female genital overview`), but display `Overview` for the aliases below. The shared cranial nerve function supplies the full nerve names. The five illustrated group titles are unchanged. The findings below describe the pre-change baseline and target ordering, not a post-integration UI check.

Checked the English desktop [Easy Anat](https://easyanat.com/) Explore → 3D view → System panel against [3d-atlas.md](3d-atlas.md) and [`body/systems.rs`](../../crates/oculum/src/body/systems.rs). Opened all 20 second-level menus and all nine nested disclosures in these six systems. The directory agrees with the browser on membership and parentage; its **Direct** rows group choices that are interleaved with menus on screen. Skeleton, Muscles and CNS are outside this audit. Counts refer to navigation paths, not model or interaction equivalence. I inspected buttons and source mappings, not every rendered destination.

## Original findings by system

L1 = system. L2–L4 count **destinations** at each level, excluding disclosures. Local matches count system Overview (injected by `menu`), `Scene` entries and illustrated pages, respectively. Extras are excluded from matches.

| System | Public L2 / L3 / L4 | Public total | Local matches | Status |
|---|---:|---:|---:|---|
| Heart and vessels | 2 / 25 / 13 | 40 | 1 + 38 + 1 | Reorder L2 and Heart; overview labels |
| PNS | 4 / 45 / 19 | 68 | 1 + 67 + 0 | Reorder L2; extra Cutaneous nerves; labels |
| Respiratory | 4 / 12 / 3 | 19 | 1 + 10 + 8 | Reorder L2; missing pulmonary alveoli group |
| Digestive | 2 / 27 / 0 | 29 | 1 + 17 + 11 | Reorder L2 and two mixed menus; labels |
| Urogenital | 2 / 17 / 6 | 25 | 1 + 17 + 7 | Reorder L2; missing Nephron group; extra Renal pelvis |
| Endocrine | 4 / 0 / 0 | 4 | 1 + 3 + 0 | Match |
| **Total** | **18 / 126 / 41** | **185** | **6 + 152 + 27** | **176 at expected depth; 9 one level too high** |

`systems.rs` has all 20 L2 groups but only seven of nine L3 groups. [`micro.rs`](../../crates/oculum/src/body/micro.rs) appends `micro::links(title)` as a flat **Illustrated sections** row after ordinary choices. This explains both the missing hierarchy and the ordering differences below. `Note` and the illustrated heading aren't destinations. The `review` walker over `Item` alone misses the appended pages and injected overviews.

## L2: observed order, implemented in static data

Bold = disclosure, plain = direct choice. Use these sequences rather than putting all direct choices first. Public overview buttons can have accessible names such as `Overview · PNS`; that is one button.

| System | Browser sequence | Implemented change |
|---|---|---|
| Heart and vessels | Overview → **Heart** → **Arteries** → **Veins** → **Lymphatic** → Mediastinum | `CARDIO`: move Mediastinum last. |
| PNS | Overview → **Cranial nerves** → **Interactive brachial plexus** → **Skull base · foramina** → **Upper limb** → Trunk → **Lower limb** → Dermatomes → **Myotomes** → Sensory territories | `PERIPHERAL`: interleave the three direct scenes as shown; append Cutaneous nerves. |
| Respiratory | Overview → Nasal mucosa → Nasal cartilages → **Larynx and trachea** → Bronchial tree → **Lungs** → **Lobule and alveolus** | `RESPIRATORY`: move Bronchial tree after Larynx and trachea. |
| Digestive | Overview → **Digestive tract** → **Intestinal wall** → **Liver and pancreas** → **Hepatic lobule** → Salivary glands | `DIGESTIVE`: move Salivary glands last. |
| Urogenital | Overview → **Kidneys and urinary tract** → Genital → **Female genital** → **Kidney structure** | `UROGENITAL`: move `Genital · male` after Kidneys and urinary tract; display `Genital`. |
| Endocrine | Overview → Thyroid and parathyroids → Pituitary and pineal glands → Suprarenal glands | `ENDOCRINE`: exact; no deeper menus. |

## L3 and L4: mixed scene and illustrated menus

These are the **target sequences**. `M(group,page)` denotes the existing zero-based `micro::open` arguments, not a new mesh. Unmarked choices are existing scenes. Brackets delimit L4 children. Keep the existing page indices even when moving a link.

- **Heart and vessels → Heart (6):** Structure of the heart; Heart valves; Cardiac conduction `M(1,0)`; Coronary arteries; Veins of the heart; Great vessels. Conduction is currently appended last. The first accessible name is `Structure of the heart · Heart`; there is no separate Heart overview.
- **Respiratory → Lobule and alveolus (10):** Lobules `M(3,0)`; Centre of the lobule `M(3,1)`; Acinus `M(3,2)`; Air and blood; Septa and lymphatic vessels `M(3,3)`; Lobular pedicle `M(3,4)`; **pulmonary alveoli (3)** [Alveolar sac `M(3,5)`; Alveolar–capillary barrier `M(3,6)`; The three layers `M(3,7)`]; In the lung. Add the missing disclosure; the browser summary starts lowercase, the directory capitalizes it. `In the lung` is an L3 sibling after the group. Display `Air and blood` for `Air and blood · lung`.
- **Digestive → Intestinal wall (7):** Layers `M(4,0)`; Whole loop; Cross-section; Mucosa and circular folds `M(4,1)`; Muscularis and plexuses `M(4,2)`; Mesentery and vessels; Innervation `M(4,3)`. Shorten `Whole loop · jejunum`. Layers here is a destination, distinct from the visibility panel.
- **Digestive → Hepatic lobule (10):** Lobules `M(5,0)`; Plates and sinusoids `M(5,1)`; Portal tract; Blood flow; Biliary tract `M(5,2)`; Classic lobule `M(5,3)`; Portal lobule `M(5,4)`; Acinus and zones `M(5,5)`; Hepatocyte and sinusoid `M(5,6)`; In the liver. Shorten `Portal tract · vessels and ducts` and `Blood flow · hepatic vessels`. Keep this Biliary tract separate from the Liver and pancreas scene.
- **Urogenital → Kidney structure (11):** Section view; Whole kidney; Cortex and medulla `M(6,0)`; Upper urinary tract; Blood supply; **Nephron (6)** [Overview `M(6,1)`; Cortical nephron `M(6,2)`; Juxtamedullary nephron `M(6,3)`; Renal corpuscle `M(6,4)`; Tubule and loop `M(6,5)`; Nephron vessels `M(6,6)`]. The disclosure disambiguates its Overview. Keep the extra `Renal pelvis` scene at L3 after Nephron.

## Remaining 15 menus

Membership, depth and sibling order match [the directory](3d-atlas.md#system-and-scene-directory) for these menus. Counts include nested destinations. Use `Overview` as the contextual label for the local aliases below.

| System | L2 menu (paths) | Verified combinations and label changes |
|---|---|---|
| Heart and vessels | Arteries (16) | `Arteries overview`; Aortic arch; **Head and neck (6)**; Aorta; **Abdomen and pelvis (3)**; **Upper limb (2)**; **Lower limb (2)**. `Upper limb arteries` and `Lower limb arteries` are the respective L4 Overviews, followed by Palmar arches and Arteries of the foot respectively. Aorta stays at L3. |
| Heart and vessels | Veins (9); Lymphatic (7) | Flat; `Veins overview`, `Lymphatic overview`. |
| PNS | Cranial nerves (13) | `Cranial nerves overview`, then I–XII. Public buttons use Roman numerals alone; retain full nerve names as descriptions. |
| PNS | Interactive brachial plexus (3) | Exact: In situ, Terminal branches, Collateral branches. Separate from Upper limb → Brachial plexus. |
| PNS | Skull base · foramina (15) | Internal skull base and External skull base, then **Openings (13)** from Cribriform plate through Foramen magnum. |
| PNS | Upper limb (11); Lower limb (11) | Eight L3 choices each, starting with `Upper limb nerves` / `Lower limb nerves` as Overview. Each ends with **Anatomical relations (3)**: upper → Axilla, Cubital fossa, Carpal tunnel; lower → Femoral triangle, Popliteal fossa, Tarsal tunnel. |
| PNS | Myotomes (11) | Exact: C5–C8, T1, L2–L5, S1–S2. No extra regional groups. |
| Respiratory | Larynx and trachea (2); Lungs (3) | Flat; `Larynx and trachea overview`, `Lungs overview`. |
| Digestive | Digestive tract (6); Liver and pancreas (4) | Flat; `Digestive tract overview`, `Liver and pancreas overview`. Change `Liver, stomach and vessels` to `Liver, stomach, pancreas and vessels` (the rule already includes pancreas). |
| Urogenital | Kidneys and urinary tract (4); Female genital (8) | Flat; `Urinary tract overview`, `Female genital overview`. `Bladder, vagina, rectum` is one scene; `All` is the eighth female scene. |

## Implementation and verification notes

- Represent the 27 illustrated links as ordered items alongside scenes and groups. Suppress the appended links for migrated menus to avoid duplicates. Preserve their illustrated treatment and existing handlers.
- Keep display labels separate from action keys. `choose` uses names for camera and slice behavior; `tree.scene` compares names. Repeated Overview, Lobules, Biliary tract and Anatomical relations require parent context. Recheck index-based `subsection` consumers after L2 moves.
- In the browser, switching L2 menus replaced the prior children. Under Arteries, opening Head and neck → Upper limb → Lower limb → Abdomen and pelvis in succession left only the latest summary expanded. The four summaries stay interleaved with L3 scenes and show counts. Local `menu` emits a separate next-level row without counts. No L5 disclosure was observed; the existing depth limit of four suffices.
- Check the resulting tree by full parent path and sibling order: **18 direct + 126 L3 + 41 L4**. L4 splits into **13 arterial + 19 PNS + 3 alveolar + 6 nephron** choices. A flat count alone misses both absent parents.

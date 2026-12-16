# Packaged anatomy vs Easy Anat

**18 of 18 documented layer switches have a corresponding mesh pack**
(14 detail, 3 supplemental and one BP urinary base).
Two more supplemental packs contribute to existing switches. **Ear is partial:
12 records versus a badge of 14; both cochleae are excluded.**
This measures available geometry, not working controls, complete layers or scene parity.
The [desktop inventory](3d-atlas.md) counts 323 navigation paths, including repeated
views. It supplies no object manifest against which to compute scene completeness.

Regenerate offline from the repository root with Python 3:

```sh
python3 scripts/coverage.py > docs/easyanat/coverage.md
```

## Layer evidence

Rows count catalog records in the indicated `.mesh` files under
[BodyParts3D](../../apps/web/anatomy/ATTRIBUTION.md) (BP) and
[Z-Anatomy detail](../../apps/web/anatomy/detail/DETAIL.md) including
[supplemental packs](../../apps/web/anatomy/extras/README.md) (ZA).
The script checks unique part IDs, gzip decoding, triangle counts, unpacked length
and first/last picking IDs per vertex span. A dash means no corresponding file.
BP nervous includes peripheral nerves too; it is listed once. Connective includes
joint-associated tissues. The sensory file alone does not establish ear coverage.

| Reference switch | Pack | BP | ZA |
|---|---|---:|---:|
| Skeleton | skeletal | 282 | 250 |
| Muscles | muscular | 425 | 633 |
| Heart | cardiac | 23 | 19 |
| Arteries | arterial | 639 | 425 |
| Veins | venous | 395 | 231 |
| Nerves | peripheral | — | 255 |
| Brain and spinal cord | nervous | 146 | 278 |
| Eye and ear | sensory + extras/ear | 39 | 42 |
| Dermatomes | extras/dermatomes | — | 62 |
| Sensory territories | extras/territories | — | 72 |
| Respiratory | respiratory | 105 | 64 |
| Digestive | digestive | 108 | 52 |
| Urinary | urinary + extras/pelvis | 6 | 2 |
| Genital | reproductive | 12 | 14 |
| Female genital | extras/female | — | 83 |
| Endocrine | endocrine | 4 | 10 |
| Lymphatic | lymphatic | 3 | 158 |
| Joints | connective | 42 | 409 |

BP has **2,234** meshes including 5 integumentary records.
ZA has **3,059** anatomical and map meshes (2,828 detail + 231 supplemental) plus **841** attachment
patches. Layer 14 means skin-related anatomy in BP but attachments in ZA.
MR-Eye adds 18 surfaces in its own coordinate system (9 labels repeated
across two templates); its layer 9 is not urinary. [Voxel derivatives](../../apps/web/anatomy/voxels/README.md)
and [CT](../../apps/web/anatomy/volumes/README.md) are not additional atlas parts.

## Supplemental geometry and relationships

The combined catalog has 6,152 records in BP → detail → MR-Eye → extras order.
For extras, every vertex has the expected one-based picking ID and finite XYZ;
every triangle indexes its own part. Measured part extrema agree with catalog
bounds within 0.006 mm (packing precision). Dimensions below are the union of
part bounds in model axes, not measurements of individual organs.

| Layer | Pack | IDs | Vertices | Triangles | X × Y × Z (mm) | Sided pairs |
|---:|---|---|---:|---:|---|---:|
| 16 | dermatomes | 5922–5983 | 120,643 | 215,526 | 679.3 × 1708.9 × 293.3 | 31 |
| 17 | territories | 5984–6055 | 119,539 | 214,426 | 679.2 × 1708.9 × 293.3 | 36 |
| 18 | female | 6056–6138 | 147,157 | 283,671 | 320.9 × 263.4 × 220.3 | 25 |
| 19 | ear | 6139–6150 | 7,505 | 14,962 | 101.2 × 10.1 × 32.4 | 6 |
| 20 | pelvis | 6151–6152 | 1,369 | 2,710 | 152.2 × 90.1 × 32.3 | 1 |

Every sided label has an opposite-side counterpart and the expected bounding-box
midpoint sign (left +X, right −X). S4–S5 is one combined surface per side.
Dermatomes and named nerve territories are separate maps, not myotomes.
Removing “cutaneous territory of” yields **40 of 72** exact same-side
peripheral-pack label matches. The 32 unmatched labels may describe branches,
groups or synonyms. A label match is not an explicit innervation edge.

The female pelvic pack includes adjacent anatomy: 18 labels recur in detail and
18 in BP (12 in both). Retain separate model instances;
these overlaps do not establish spatial registration.

The ear and renal pelvis labels match the bilateral [source allowlists](../../apps/web/anatomy/extras/sources.json).
The six ear pairs are auditory tubes, tympanic membranes, cochlear nerves,
vestibulocochlear nerves (VIII), and anterior and posterior cochlear nuclei.
**Neither cochlea is included.** The nerves and nuclei are distinct from the
sensory organs; the badge difference alone cannot establish reference membership.

`extras/pelvis` contains only the left and right renal pelves. Each bounding box
overlaps the same-side BP kidney and ureter boxes on all three axes. The BP
ureters (FJ3144, FJ3146) already include collecting-system geometry according
to the [pack notes](../../apps/web/anatomy/extras/README.md). The new surfaces
are separately selectable; box overlap proves neither registration nor continuity.

## Selected child badges

These are word-bounded filters on the listed ZA packs and BP urinary base.
The script includes aliases (e.g. suprarenal for adrenal) and counts components
(e.g. valve leaflets and salivary ducts). Equal counts do not verify membership.
Regional partitions such as muscle groups lack authoritative membership in the
catalogs. For extras, each record matches exactly one inferred group. We assign
supraclavicular territories to head and neck, clunial territories to trunk and
perineum, the broad ligament to peritoneal folds, the perineal body to the
perineal muscle group and the external urethral orifice to vulvar anatomy.
These are grouping conventions, not verified reference memberships.
Unchecked badges are unknown, not missing. Never sum UI badges as entities.

| Switch | Group | Badge | Pack hits | Difference |
|---|---|---:|---:|---:|
| Heart | Cavities | 4 | 4 | +0 |
| Heart | Papillary muscles | 4 | 4 | +0 |
| Heart | Valves | 11 | 11 | +0 |
| Eye and ear | Lacrimal apparatus | 10 | 10 | +0 |
| Eye and ear | Ear | 14 | 12 | -2 |
| Eye and ear | Eye | 20 | 20 | +0 |
| Dermatomes | Trigeminal V1–V3 | 6 | 6 | +0 |
| Dermatomes | Cervical C2–C8 | 14 | 14 | +0 |
| Dermatomes | Thoracic T1–T12 | 24 | 24 | +0 |
| Dermatomes | Lumbar L1–L5 | 10 | 10 | +0 |
| Dermatomes | Sacral S1–S5 | 8 | 8 | +0 |
| Sensory territories | Head and neck | 16 | 16 | +0 |
| Sensory territories | Upper limb | 14 | 14 | +0 |
| Sensory territories | Trunk and perineum | 18 | 18 | +0 |
| Sensory territories | Lower limb | 24 | 24 | +0 |
| Respiratory | Nasal cartilages | 5 | 5 | +0 |
| Respiratory | Segmental bronchi | 20 | 20 | +0 |
| Respiratory | Main and lobar bronchi | 8 | 8 | +0 |
| Respiratory | Pleura | 1 | 1 | +0 |
| Respiratory | Lobes and segments | 24 | 24 | +0 |
| Digestive | Salivary glands | 12 | 12 | +0 |
| Digestive | Oesophagus and stomach | 2 | 2 | +0 |
| Digestive | Liver and segments | 9 | 9 | +0 |
| Urinary | Kidney | 2 | 2 | +0 |
| Urinary | Renal pelvis | 2 | 2 | +0 |
| Urinary | Ureter | 2 | 2 | +0 |
| Urinary | Urethra | 1 | 1 | +0 |
| Urinary | Bladder | 1 | 1 | +0 |
| Genital | Corpus cavernosum of penis | 1 | 1 | +0 |
| Genital | Corpus spongiosum of penis | 1 | 1 | +0 |
| Genital | Vas deferens | 2 | 2 | +0 |
| Genital | Ejaculatory duct | 2 | 2 | +0 |
| Genital | Epididymis | 2 | 2 | +0 |
| Genital | Glans penis | 1 | 1 | +0 |
| Genital | Prostate | 1 | 1 | +0 |
| Genital | Seminal vesicle | 2 | 2 | +0 |
| Genital | Testis | 2 | 2 | +0 |
| Female genital | Uterus, tubes, ovaries | 14 | 14 | +0 |
| Female genital | Vagina | 1 | 1 | +0 |
| Female genital | Perineal muscles | 9 | 9 | +0 |
| Female genital | Vulva and clitoris | 15 | 15 | +0 |
| Female genital | Bladder, urethra, ureters | 4 | 4 | +0 |
| Female genital | Sigmoid colon | 1 | 1 | +0 |
| Female genital | Rectum and anal canal | 2 | 2 | +0 |
| Female genital | Arteries | 5 | 5 | +0 |
| Female genital | Veins | 16 | 16 | +0 |
| Female genital | Ligaments | 8 | 8 | +0 |
| Female genital | Peritoneum and pouches | 4 | 4 | +0 |
| Female genital | Bony pelvis | 4 | 4 | +0 |
| Endocrine | Adenohypophysis | 1 | 1 | +0 |
| Endocrine | Inferior parathyroid gland | 2 | 2 | +0 |
| Endocrine | Neurohypophysis | 1 | 1 | +0 |
| Endocrine | Pineal gland | 1 | 1 | +0 |
| Endocrine | Superior parathyroid gland | 2 | 2 | +0 |
| Endocrine | Adrenal gland | 2 | 2 | +0 |
| Endocrine | Thyroid gland | 1 | 1 | +0 |
| Lymphatic | Spleen, thymus, tonsils | 5 | 5 | +0 |

Of 112 documented numeric badges, **57** were scored:
**56** numerical matches and **1** difference.

## Cross-pack checks for scene topics

Cells show **whole label / containing phrase** counts across all body packs except
patches. Whole labels allow a leading side and trailing Roman nerve number.
Phrase hits also include branches and supporting structures: the ZA kidney hits
are intrarenal arteries and veins. Zero means no matching label, not necessarily absent
geometry: a foramen can be part of a bone, a tunnel a space between structures.

| Topic | Label probe | BP | ZA |
|---|---|---:|---:|
| Skeleton / tooth | femur | 2 / 2 | 2 / 4 |
| Skeleton / tooth | vertebra l3 or third lumbar vertebra | 1 / 2 | 1 / 1 |
| Skeleton / tooth | tooth | 0 / 28 | 0 / 8 |
| Skeleton / tooth | enamel or dentine or dentin or cementum | 0 / 0 | 0 / 0 |
| Skeleton / tooth | dental pulp | 0 / 0 | 0 / 0 |
| Muscles | diaphragm | 1 / 1 | 1 / 1 |
| Muscles | supraspinatus | 2 / 2 | 0 / 2 |
| Muscles | vastus intermedius | 2 / 2 | 0 / 2 |
| Muscles | pronator quadratus | 2 / 2 | 2 / 2 |
| Heart and vessels | ophthalmic artery | 2 / 2 | 2 / 2 |
| Heart and vessels | sinoatrial node or atrioventricular node | 0 / 0 | 0 / 0 |
| CNS / orbit | cavernous sinus | 0 / 0 | 2 / 2 |
| CNS / orbit | lens | 2 / 4 | 2 / 2 |
| CNS / orbit | optic nerve | 4 / 4 | 2 / 2 |
| CNS / orbit | white matter | 0 / 2 | 0 / 0 |
| CNS / orbit | optic canal | 0 / 0 | 0 / 0 |
| CNS / hearing | auditory tube | 0 / 0 | 2 / 2 |
| CNS / hearing | tympanic membrane | 0 / 0 | 2 / 2 |
| CNS / hearing | vestibular nerve | 0 / 0 | 2 / 2 |
| CNS / hearing | vestibulocochlear nerve | 0 / 0 | 2 / 2 |
| CNS / hearing | cochlear nerve | 0 / 0 | 2 / 2 |
| CNS / hearing | cochlear nucleus | 0 / 0 | 0 / 4 |
| CNS / hearing | cochlea | 0 / 0 | 0 / 0 |
| CNS / hearing | organ of corti or stereocilia | 0 / 0 | 0 / 0 |
| PNS | brachial plexus | 0 / 0 | 0 / 22 |
| PNS | median nerve | 0 / 0 | 2 / 14 |
| PNS | sciatic nerve | 0 / 0 | 2 / 2 |
| PNS | dermatome | 0 / 0 | 0 / 62 |
| PNS | myotome | 0 / 0 | 0 / 0 |
| PNS | cutaneous territory | 0 / 0 | 0 / 72 |
| PNS / relations | axilla or cubital fossa or carpal tunnel | 0 / 0 | 0 / 0 |
| PNS / relations | femoral triangle or popliteal fossa or tarsal tunnel | 0 / 0 | 0 / 0 |
| Respiratory | vocal fold | 0 / 0 | 2 / 2 |
| Respiratory | pulmonary alveolus or alveolar sac or alveolar-capillary barrier | 0 / 0 | 0 / 0 |
| Digestive | pancreas | 1 / 2 | 1 / 1 |
| Digestive | hepatic lobule or hepatocyte or hepatic sinusoid | 0 / 0 | 0 / 0 |
| Urogenital | kidney | 2 / 2 | 0 / 4 |
| Urogenital | renal pelvis | 0 / 0 | 2 / 2 |
| Urogenital | nephron or renal corpuscle | 0 / 0 | 0 / 0 |
| Urogenital | uterus or ovary or vagina or vulva or clitoris | 0 / 0 | 3 / 20 |
| Endocrine | pituitary gland | 1 / 1 | 0 / 0 |
| Endocrine | adenohypophysis or neurohypophysis | 0 / 0 | 2 / 2 |

Phrase matches: **12** both, **2** BP only,
**16** ZA only, **12** neither. These are selected
terms, not a sample from which to estimate overall coverage.
ZA stores 2 lens records in `nervous`. Word boundaries prevent
“cochlear nerve” from matching “cochlea”. Territory names containing
a nerve name raise phrase counts without adding nerve meshes.

## Overlap and anatomical relationships

After case and whitespace normalization, retaining side, BP has 1,659
distinct labels and ZA anatomy 3,041; **530**
are shared. These are candidate duplicates, not equivalences. Synonyms, Roman
numerals, segmentation and different coordinate frames preclude a unique anatomy
total by addition or name subtraction.

BP parts carry 1,659 distinct direct concept IDs.
The 3,432 FMA concepts have 46,234 distinct concept–element links to
2,234 BP records. The flattened membership lists do not distinguish
IS-A from PART-OF or encode innervation, blood supply or spatial adjacency.
ZA's `conceptId` is a source tag, not a crosswalk to those indices.

| FMA concept | BP members | Examples (up to three) |
|---|---:|---|
| kidney (FMA7203) | 2 | Left kidney (FJ3145); Right kidney (FJ3147) |
| left optic nerve (FMA50878) | 2 | Left optic nerve (FJ1313); Left optic nerve (FJ1772) |
| heart (FMA7088) | 83 | Left anterior cusp of pulmonary valve (FJ2417); Anterolateral head of lateral papillary muscle of left ventricle (FJ2418); Anterior papillary muscle of right ventricle (FJ2419) |
| spinal cord (FMA7647) | 1 | Central canal of spinal cord (FJ1737) |
| left eyeball (FMA12515) | 9 | Anterior chamber of left eyeball (FJ1282); Left choroid (FJ1285); Left choroid (FJ1286) |

The spinal cord example shows why membership is insufficient evidence of a whole
organ. The left optic nerve has multiple mesh IDs for one sided concept.

For [attachments](muscles.md), 427 origin and 414 insertion
patches name 348 distinct targets after stripping the role prefix.
172 targets have both roles; 306 match a ZA muscle-pack
label exactly after normalization, including 160 with both roles.
Repeated patches are not extra muscles. Target strings do not supply a bone ID,
validate attachment sites or demonstrate movement or nerve–muscle relationships.

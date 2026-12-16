# Abdomen and pelvis CT

`abdomen.bin` and the landmark coordinates in `crates/oculum/src/body/volumes/points.rs`
are adaptations of **Jakob Wasserthal, University Hospital Basel (2023),
[Small subset of TotalSegmentator Dataset, v2.0.1](https://doi.org/10.5281/zenodo.10047263)**.
Source and derivatives: [Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/),
which permits sharing and adaptation, including commercial redistribution, with
credit, a license link and indication of changes. [Zenodo license record](https://zenodo.org/api/records/10047263)
(`metadata.license.id = cc-by-4.0`). Retain this notice when redistributing.
Methods: Wasserthal et al., [TotalSegmentator](https://doi.org/10.1148/ryai.230024).

Source: `Totalsegmentator_dataset_small_v201.zip` (Zenodo MD5
`6b5524af4b15e6ba06ef2d700c0c73e0`), `s1366/ct.nii.gz` (SHA-256
`4632d9141096aeabeff324f75802adf4b7c7a53330b5f00bd17beb2fedb5551c`)
and corresponding `segmentations/*.nii.gz`. The directory key is a public
archive locator. No demographics, acquisition identifiers, NIfTI headers,
source coordinates, facial data or dataset metadata tables are embedded.

Run `python3 scripts/volumes.py` with NumPy, SciPy and nibabel. The script
verifies the study bytes, crops RAS indices `[53:277,104:268,58:328]`, reverses
all three axes, and stores 224 × 164 × 270 unsigned bytes, x fastest, right to
left, anterior to posterior, superior to inferior. Spacing is 1.5 mm isotropic.
Intensity codes 0, 32, 192, 255 correspond to −1024, −160, 320, 1832 HU
with linear interpolation between knots, rounding and clipping. Each landmark
is a voxel farthest from the outside of its cropped source mask. These are
approximate educational references, not diagnostic measurements.

Output SHA-256: `daa3037e2c821f0ada57fae2fff92efd03c5a32e68c07561d12b7d35860aed7d`.

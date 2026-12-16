//! Linked MR reformats. Data and landmarks: scripts/scans.py.
use super::chip;
use crate::{eye::mri::cache::Asset, state::AppState, theme::*};
use rune::{Color, Drag, El, Phase, Pixels, ScrollSpec, Tx, WheelEvent, col, el, row};
use std::{cell::RefCell, rc::Rc};

const AXES: [[usize; 3]; 3] = [[0, 1, 2], [0, 2, 1], [1, 2, 0]];
const PLANES: [&str; 3] = ["Axial", "Coronal", "Sagittal"];
const DIRECTIONS: [&str; 3] = ["R ←   A ↑   → L", "R ←   S ↑   → L", "A ←   S ↑   → P"];
type Point = [usize; 3];

struct Study {
    name: &'static str,
    dims: Point,
    mm: [f32; 3],
    landmarks: &'static [(&'static str, Point)],
}

const STUDIES: [Study; 3] = [
    Study {
        name: "Brain",
        dims: [133, 170, 129],
        mm: [1.; 3],
        landmarks: &[
            ("R lateral ventricle", [59, 59, 56]),
            ("Corpus callosum", [66, 44, 55]),
            ("Pons", [66, 91, 97]),
            ("Cerebellum", [43, 125, 106]),
            ("White matter", [92, 79, 40]),
            ("Deep gray matter", [76, 87, 64]),
        ],
    },
    Study {
        name: "Abdomen",
        dims: [192, 144, 41],
        mm: [380. / 192., 285. / 144., 6.],
        landmarks: &[
            ("Liver", [52, 79, 15]),
            ("R kidney", [54, 85, 33]),
            ("L kidney", [139, 86, 28]),
            ("Spleen", [142, 99, 19]),
            ("Aorta", [101, 87, 10]),
            ("Stomach", [132, 65, 16]),
            ("Spinal cord", [93, 94, 27]),
        ],
    },
    Study {
        name: "Right hip",
        dims: [160, 160, 54],
        mm: [1.5, 1.5, 7.],
        landmarks: &[
            ("Femoral head", [91, 81, 3]),
            ("Hip bone", [105, 100, 4]),
            ("Gluteus maximus", [55, 123, 9]),
            ("Iliopsoas", [90, 53, 1]),
            ("Bladder", [142, 67, 2]),
        ],
    },
];

fn request(study: usize) -> Rc<Asset<Vec<u8>>> {
    thread_local! {
        static SCANS: RefCell<[Option<Rc<Asset<Vec<u8>>>>; 3]> = const { RefCell::new([None, None, None]) };
    }
    SCANS.with_borrow_mut(|slots| {
        Asset::request(
            &mut slots[study],
            #[cfg(all(target_arch = "wasm32", not(test)))]
            [
                "anatomy/scans/brain.bin",
                "anatomy/scans/abdomen.bin",
                "anatomy/scans/hip.bin",
            ][study],
            #[cfg(any(not(target_arch = "wasm32"), test))]
            match study {
                0 => include_bytes!("../../../../apps/web/anatomy/scans/brain.bin"),
                1 => include_bytes!("../../../../apps/web/anatomy/scans/abdomen.bin"),
                _ => include_bytes!("../../../../apps/web/anatomy/scans/hip.bin"),
            },
            move |bytes| {
                if study == 0 {
                    brain(&bytes)
                } else {
                    (bytes.len() == STUDIES[study].dims.iter().product::<usize>()).then_some(bytes)
                }
            },
        )
    })
}

fn brain(mut bytes: &[u8]) -> Option<Vec<u8>> {
    let mut voxels = vec![0; STUDIES[0].dims.iter().product()];
    for row in voxels.chunks_exact_mut(STUDIES[0].dims[0]) {
        let (start, len) = (*bytes.first()? as usize, *bytes.get(1)? as usize);
        row.get_mut(start..start + len)?
            .copy_from_slice(bytes.get(2..2 + len)?);
        bytes = &bytes[2 + len..];
    }
    bytes.is_empty().then_some(voxels)
}

#[test]
fn regional_volumes_match_dimensions_and_reject_bad_runs() {
    for (i, study) in STUDIES.iter().enumerate() {
        let data = request(i).ready().unwrap();
        assert_eq!(data.len(), study.dims.iter().product::<usize>());
    }
    assert!(brain(&[0, 3, 42]).is_none());
    assert!(brain(&[133, 1, 42]).is_none());
}

#[derive(Default)]
pub(super) struct Scans {
    pub active: bool,
    study: usize,
    plane: usize,
    cursor: Point,
    guides: bool,
    contrast: bool,
    pending: Option<Rc<Asset<Vec<u8>>>>,
    data: Option<Rc<Vec<u8>>>,
    images: [Pixels; 3],
}

impl Scans {
    fn select(&mut self, study: usize) {
        self.study = study;
        let asset = request(study);
        self.data = asset.ready();
        self.pending = self.data.is_none().then_some(asset);
        self.plane = 0;
        self.contrast = false;
        self.locate(STUDIES[study].landmarks[0].1);
    }

    fn locate(&mut self, point: Point) {
        self.cursor = point;
        self.guides = true;
        self.refresh();
    }

    fn slice(&mut self, axis: usize, n: f32) {
        self.cursor[axis] = (n.round() as usize).min(STUDIES[self.study].dims[axis] - 1);
        self.refresh();
    }

    fn refresh(&self) {
        let dims = STUDIES[self.study].dims;
        let stride = [1, dims[0], dims[0] * dims[1]];
        let Some(data) = &self.data else { return };
        for (i, [a, b, c]) in AXES.into_iter().enumerate() {
            let mut rgba = Vec::with_capacity(dims[a] * dims[b] * 4);
            for y in 0..dims[b] {
                let base = self.cursor[c] * stride[c] + y * stride[b];
                for x in 0..dims[a] {
                    let mut v = data[base + x * stride[a]];
                    if self.contrast {
                        v = (i16::from(v) * 2 - 80).clamp(0, 255) as u8;
                    }
                    rgba.extend_from_slice(&[v, v, v, 255]);
                }
            }
            self.images[i].set(dims[a] as u32, dims[b] as u32, rgba);
        }
    }

    fn panel(&self, plane: usize, w: f32, h: f32) -> El {
        let study = &STUDIES[self.study];
        let [a, b, c] = AXES[plane];
        let extent = |axis: usize| study.dims[axis] as f32 * study.mm[axis];
        let scale = ((w - 8.) / extent(a)).min((h - 32.) / extent(b));
        let (iw, ih) = (scale * extent(a), scale * extent(b));
        let mut image = el()
            .absolute((w - iw) / 2., 12. + (h - ih) / 2.)
            .size(iw, ih)
            .pixels(&self.images[plane])
            .on_drag(move |s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
                if d.phase == Phase::Up {
                    return;
                }
                let v = &mut s.body.scans;
                let mut p = v.cursor;
                for (axis, t) in [(a, d.x / d.w), (b, d.y / d.h)] {
                    let n = STUDIES[v.study].dims[axis];
                    p[axis] = ((t * n as f32) as usize).min(n - 1);
                }
                v.locate(p);
                tx.instant();
            });
        if self.guides {
            let center = |axis: usize| (self.cursor[axis] as f32 + 0.5) * study.mm[axis] * scale;
            let (x, y) = (center(a), center(b));
            for (l, t, dx, dy) in [
                (0., y - 0.75, x - 5., 1.5),
                (x + 5., y - 0.75, iw - x - 5., 1.5),
                (x - 0.75, 0., 1.5, y - 5.),
                (x - 0.75, y + 5., 1.5, ih - y - 5.),
            ] {
                if dx > 0. && dy > 0. {
                    image = image.child(el().absolute(l, t).size(dx, dy).fill(ACCENT));
                }
            }
        }
        el().size(w, h)
            .fill(Color::srgb(0x030405))
            .radius(12.)
            .on_wheel(move |s: &mut AppState, e: WheelEvent, tx: &mut Tx| {
                let v = &mut s.body.scans;
                if e.dy != 0. {
                    v.slice(c, v.cursor[c] as f32 + e.dy.signum());
                    tx.instant();
                }
                true
            })
            .child(
                row()
                    .absolute(9., 6.)
                    .w(w - 18.)
                    .justify_between()
                    .child(txt(
                        format!("{}  {}", PLANES[plane], self.cursor[c] + 1),
                        11.,
                        600.,
                        TEXT,
                    ))
                    .child(txt(DIRECTIONS[plane], 10., 550., GOLD)),
            )
            .child(image)
    }

    fn controls(&self, w: f32) -> El {
        let study = &STUDIES[self.study];
        let mut jumps = row().w(w).flex_wrap().gap(5.);
        for &(name, p) in study.landmarks {
            jumps = jumps.child(chip(name, self.cursor == p && self.guides, move |s| {
                s.body.scans.locate(p)
            }));
        }
        let (source, url, note) = if self.study == 0 {
            (
                "OASIS30ANTs · Avants & Tustison ↗",
                "https://www.templateflow.org/templates/OASIS30ANTs/",
                "Skull-stripped T1 average · 1 mm voxels. Fluid in the ventricles appears dark against bright white matter.",
            )
        } else {
            (
                "TotalSegmentator MRI · Wasserthal et al. ↗",
                "https://doi.org/10.5281/zenodo.22688334",
                if self.study == 1 {
                    "Abdominal MRI · 6 mm axial spacing. Compare the liver on the right with the spleen on the left."
                } else {
                    "Right hip and thigh MRI · 7 mm axial spacing. Follow the femoral head down to the shaft."
                },
            )
        };
        let link = |label: &'static str, url: &'static str| {
            txt(label, 11., 600., GOLD)
                .role("button")
                .focusable(true)
                .on_press(move |_: &mut AppState, tx: &mut Tx| {
                    let _ = tx.open_url(url);
                })
        };
        col().w(w).gap(10.)
            .child(eyebrow("JUMP TO LANDMARK"))
            .child(jumps)
            .child(para(note,12.,PANEL_TEXT))
            .child(para("Drag to move the crosshair across planes. Use the slider or mouse wheel to change slices.",11.,MUTED))
            .child(rule_line())
            .child(para("Teaching images · Approximate landmarks. R/L = right/left, A/P = front/back, S = superior.",11.,MUTED))
            .child(link(source,url))
            .child(link("Adapted under CC BY 4.0 ↗","https://creativecommons.org/licenses/by/4.0/"))
            .child(el().h(12.))
    }
}

pub(super) fn open(s: &mut AppState) {
    let b = &mut s.body;
    b.resources = false;
    b.listing = false;
    b.question = None;
    b.phone = Default::default();
    b.scans.active = true;
    b.scans.select(0);
}

pub(super) fn view(s: &AppState, w: f32, h: f32) -> El {
    let v = &s.body.scans;
    let wide = w >= 730.;
    let width = if wide { w - 302. } else { w - 24. };
    let height = if wide {
        (h - 236.).max(180.)
    } else {
        (h - 304.).min(width * 1.25).max(162.)
    };
    let mut studies = row().gap(5.);
    for (i, study) in STUDIES.iter().enumerate() {
        studies = studies.child(chip(study.name, i == v.study, move |s| {
            s.body.scans.select(i)
        }));
    }
    if let Some(asset) = &v.pending {
        let status = asset.loading(
            STUDIES[v.study].name,
            |s| {
                let scans = &mut s.body.scans;
                scans.select(scans.study);
            },
            |s| {
                s.body.scans.active = false;
                s.body.left = true;
            },
        );
        return col()
            .size(w, h)
            .fill(BG)
            .padding(12.)
            .child(studies)
            .child(status.h(h - 70.));
    }
    let mut planes = row().gap(5.);
    for (i, name) in PLANES.into_iter().enumerate() {
        planes = planes.child(chip(name, i == v.plane, move |s| s.body.scans.plane = i));
    }
    let panels = if width >= 650. && height >= 350. {
        let side = (width * 0.31).min(330.);
        let sh = (height - 8.) / 2.;
        row()
            .gap(8.)
            .child(v.panel(v.plane, width - side - 8., height))
            .child(
                col()
                    .gap(8.)
                    .child(v.panel((v.plane + 1) % 3, side, sh))
                    .child(v.panel((v.plane + 2) % 3, side, sh)),
            )
    } else {
        v.panel(v.plane, width, height)
    };
    let axis = AXES[v.plane][2];
    let count = STUDIES[v.study].dims[axis];
    let index = v.cursor[axis];
    let slider = stepped_slider(
        "mr-slice",
        "Slice",
        index as f32,
        0.,
        (count - 1) as f32,
        format!("{} / {}", index + 1, count),
        width - 94.,
        1.,
        |s| {
            let v = &s.body.scans;
            v.cursor[AXES[v.plane][2]] as f32
        },
        |s, n| {
            let v = &mut s.body.scans;
            v.slice(AXES[v.plane][2], n);
        },
    );
    let step = |label: &'static str, delta: f32| {
        chip(label, false, move |s| {
            let v = &mut s.body.scans;
            v.slice(axis, v.cursor[axis] as f32 + delta);
        })
        .size(40., 38.)
    };
    let mut main = col()
        .w(width)
        .gap(8.)
        .child(studies)
        .child(planes)
        .child(panels)
        .child(
            row()
                .gap(7.)
                .center_y()
                .child(step("−", -1.))
                .child(slider)
                .child(step("+", 1.)),
        )
        .child(
            row()
                .gap(6.)
                .child(chip("Crosshair", v.guides, |s| {
                    s.body.scans.guides = !s.body.scans.guides
                }))
                .child(chip("High contrast", v.contrast, |s| {
                    let v = &mut s.body.scans;
                    v.contrast = !v.contrast;
                    v.refresh();
                })),
        );
    let title = STUDIES[v.study]
        .landmarks
        .iter()
        .find(|(_, p)| v.guides && *p == v.cursor)
        .map_or_else(
            || format!("MRI  ·  {}", STUDIES[v.study].name),
            |(name, _)| format!("MRI  ·  {name}"),
        );
    let mut root = el().size(w, h).fill(BG).child(
        row()
            .absolute(12., 9.)
            .w(w - 24.)
            .justify_between()
            .center_y()
            .child(chip("← Explore", false, |s| {
                s.body.scans.active = false;
                s.body.left = true;
            }))
            .child(txt(title, 12., 650., TEXT)),
    );
    let scroll = |x, width| {
        col()
            .absolute(x, 50.)
            .size(width, h - 50.)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
    };
    if wide {
        root = root.child(scrollable(
            "mr-side".into(),
            scroll(w - 278., 278.).child(v.controls(258.)),
        ));
    } else {
        main = main.child(v.controls(width));
    }
    root.child(scrollable("mr-view".into(), scroll(12., width).child(main)))
}

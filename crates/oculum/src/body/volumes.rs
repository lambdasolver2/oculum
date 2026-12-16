//! Linked CT reformats. See apps/web/anatomy/volumes/README.md for provenance.
use super::chip;
use crate::{state::AppState, theme::*};
use rune::{Cx, Drag, El, Phase, Pixels, ScrollSpec, Tx, WheelEvent, col, el, row};

mod points;
use points::POINTS;

const SIZE: [usize; 3] = [224, 164, 270];
const DATA: &[u8; SIZE[0] * SIZE[1] * SIZE[2]] =
    include_bytes!("../../../../apps/web/anatomy/volumes/abdomen.bin");
// Screen horizontal, screen vertical, slice axis, in radiological convention.
const AXES: [[usize; 3]; 3] = [[0, 1, 2], [0, 2, 1], [1, 2, 0]];
const PLANES: [&str; 3] = ["Axial", "Coronal", "Sagittal"];
const ORIENTATION: [&str; 3] = ["R ←   A ↑   → L", "R ←   S ↑   → L", "A ←   S ↑   → P"];
const WINDOWS: [(&str, i32, i32); 3] = [
    ("Soft tissue", 400, 50),
    ("Bone", 1800, 450),
    ("Lung", 1500, -500),
];

fn hu(value: u8) -> i32 {
    let code = i32::from(value);
    match code {
        0..=32 => -1024 + code * 27,
        33..=192 => -160 + (code - 32) * 3,
        _ => 320 + (code - 192) * 24,
    }
}

fn voxel([x, y, z]: [usize; 3]) -> u8 {
    DATA[x + SIZE[0] * (y + SIZE[1] * z)]
}

pub(super) struct Volumes {
    pub active: bool,
    images: [Pixels; 3],
    cursor: [usize; 3],
    plane: usize,
    width: i32,
    level: i32,
    guides: bool,
}

impl Default for Volumes {
    fn default() -> Self {
        Self {
            active: false,
            images: std::array::from_fn(|_| Pixels::new()),
            cursor: [112, 100, 98],
            plane: 0,
            width: WINDOWS[0].1,
            level: WINDOWS[0].2,
            guides: true,
        }
    }
}

impl Volumes {
    fn refresh(&self) {
        let lut: [u8; 256] = std::array::from_fn(|i| {
            let diff = hu(i as u8) - self.level;
            (128 + diff * 255 / self.width).clamp(0, 255) as u8
        });
        for (plane, [a, b, _]) in AXES.into_iter().enumerate() {
            let (w, h) = (SIZE[a], SIZE[b]);
            let mut p = self.cursor;
            let mut rgba = Vec::with_capacity(w * h * 4);
            for y in 0..h {
                p[b] = y;
                for x in 0..w {
                    p[a] = x;
                    let g = lut[voxel(p) as usize];
                    let dx = x.abs_diff(self.cursor[a]);
                    let dy = y.abs_diff(self.cursor[b]);
                    if self.guides && (dx == 0 || dy == 0) && dx + dy > 3 {
                        rgba.extend_from_slice(&[150 + g / 3, 108 + g / 3, 28 + g / 3, 255]);
                    } else {
                        rgba.extend_from_slice(&[g, g, g, 255]);
                    }
                }
            }
            self.images[plane].set(w as u32, h as u32, rgba);
        }
    }

    fn axis(&self) -> usize {
        AXES[self.plane][2]
    }

    fn slice(&mut self, axis: usize, n: f32) {
        self.cursor[axis] = (n.round() as usize).min(SIZE[axis] - 1);
        self.refresh();
    }

    fn panel(&self, plane: usize, w: f32, h: f32) -> El {
        let [a, b, c] = AXES[plane];
        let scale = ((w - 8.) / SIZE[a] as f32).min((h - 34.) / SIZE[b] as f32);
        let (iw, ih) = (SIZE[a] as f32 * scale, SIZE[b] as f32 * scale);
        let image = el()
            .absolute((w - iw) / 2., 14. + (h - ih) / 2.)
            .size(iw, ih)
            .pixels(&self.images[plane])
            .on_drag(move |s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
                if d.phase == Phase::Up {
                    return;
                }
                let v = &mut s.body.volumes;
                for (axis, ratio) in [(a, d.x / d.w), (b, d.y / d.h)] {
                    v.cursor[axis] = ((ratio * SIZE[axis] as f32) as usize).min(SIZE[axis] - 1);
                }
                v.guides = true;
                v.refresh();
                tx.instant();
            });
        el().size(w, h)
            .fill(INSET)
            .radius(12.)
            .border(
                1.,
                if plane == self.plane {
                    BORDER_HI
                } else {
                    BORDER
                },
            )
            .on_wheel(move |s: &mut AppState, e: WheelEvent, tx: &mut Tx| {
                let v = &mut s.body.volumes;
                if e.dy != 0. {
                    v.slice(c, v.cursor[c] as f32 + e.dy.signum());
                    tx.instant();
                }
                true
            })
            .child(
                row()
                    .absolute(10., 8.)
                    .w(w - 20.)
                    .justify_between()
                    .child(txt(
                        format!("{}  {}", PLANES[plane], self.cursor[c] + 1),
                        11.,
                        600.,
                        TEXT,
                    ))
                    .child(txt(ORIENTATION[plane], 10., 550., GOLD)),
            )
            .child(image)
    }

    fn controls(&self, w: f32) -> El {
        let mut presets = row().gap(4.).flex_wrap();
        for (label, width, level) in WINDOWS {
            presets = presets.child(chip(
                label,
                (width, level) == (self.width, self.level),
                move |s| {
                    let v = &mut s.body.volumes;
                    v.width = width;
                    v.level = level;
                    v.refresh();
                },
            ));
        }
        let mut landmarks = row().w(w).gap(5.).flex_wrap();
        for &(name, point) in POINTS {
            landmarks = landmarks.child(chip(name, point == self.cursor, move |s| {
                let v = &mut s.body.volumes;
                v.cursor = point;
                v.guides = true;
                v.refresh();
            }));
        }
        col().w(w).gap(10.)
            .child(eyebrow("WINDOW"))
            .child(presets)
            .child(stepped_slider("ct-width", "Width", self.width as f32, 40., 3000.,
                format!("{} HU", self.width), w, 10., |s| s.body.volumes.width as f32,
                |s, n| {
                    let v = &mut s.body.volumes;
                    v.width = n.round() as i32;
                    v.refresh();
                }))
            .child(stepped_slider("ct-level", "Level", self.level as f32, -1000., 1500.,
                format!("{} HU", self.level), w, 5., |s| s.body.volumes.level as f32,
                |s, n| {
                    let v = &mut s.body.volumes;
                    v.level = n.round() as i32;
                    v.refresh();
                }))
            .child(rule_line())
            .child(eyebrow("JUMP TO LANDMARK"))
            .child(landmarks)
            .child(para("Drag on a scan to move the crosshair in all planes. Scroll over a scan to step through slices.", 11., PANEL_TEXT))
            .child(rule_line())
            .child(para("1.5 mm isotropic CT crop · Approximate HU and mask-derived landmarks for teaching.", 10.5, MUTED))
            .child(txt("TotalSegmentator · J. Wasserthal ↗", 11., 600., GOLD).role("button").on_press(|_: &mut AppState, tx: &mut Tx| {
                let _ = tx.open_url("https://doi.org/10.5281/zenodo.10047263");
            }))
            .child(txt("Adapted under CC BY 4.0 ↗", 11., 600., GOLD).role("button").on_press(|_: &mut AppState, tx: &mut Tx| {
                let _ = tx.open_url("https://creativecommons.org/licenses/by/4.0/");
            }))
    }
}

pub(super) fn open(s: &mut AppState) {
    let b = &mut s.body;
    b.resources = false;
    b.listing = false;
    b.question = None;
    b.phone = Default::default();
    b.volumes.active = true;
    b.volumes.refresh();
}

pub(super) fn view(s: &AppState, _cx: &mut Cx<AppState>, w: f32, h: f32) -> El {
    let v = &s.body.volumes;
    let sidebar = w >= 730.;
    let stage_w = if sidebar { w - 302. } else { w - 24. };
    let stage_h = if sidebar {
        (h - 186.).max(146.)
    } else {
        (h * 0.43).min(stage_w * 1.2).max(144.)
    };
    let mut modes = row().gap(4.);
    for (i, label) in PLANES.into_iter().enumerate() {
        modes = modes.child(chip(label, i == v.plane, move |s| s.body.volumes.plane = i));
    }
    let mut header = row()
        .absolute(12., 10.)
        .w(w - 24.)
        .center_y()
        .justify_between()
        .child(chip("← Explore", false, |s| {
            s.body.volumes.active = false;
            s.body.left = true;
        }))
        .child(txt("CT  ·  Abdomen & pelvis", 13., 650., TEXT));
    if sidebar {
        header = header.child(txt("1.5 mm  /  Multiplanar", 11., 550., MUTED));
    }
    let mut scans = row().gap(8.);
    if stage_w >= 680. && stage_h >= 360. {
        let side = (stage_w * 0.3).min(330.);
        let sh = (stage_h - 8.) / 2.;
        scans = scans
            .child(v.panel(v.plane, stage_w - side - 8., stage_h))
            .child(
                col()
                    .gap(8.)
                    .child(v.panel((v.plane + 1) % 3, side, sh))
                    .child(v.panel((v.plane + 2) % 3, side, sh)),
            );
    } else {
        scans = scans.child(v.panel(v.plane, stage_w, stage_h));
    }
    let axis = v.axis();
    let slice = stepped_slider(
        "ct-slice",
        "Slice",
        v.cursor[axis] as f32,
        0.,
        (SIZE[axis] - 1) as f32,
        format!("{} / {}", v.cursor[axis] + 1, SIZE[axis]),
        stage_w,
        1.,
        |s| {
            let v = &s.body.volumes;
            v.cursor[v.axis()] as f32
        },
        |s, n| {
            let v = &mut s.body.volumes;
            v.slice(v.axis(), n);
        },
    );
    let scroll = |x, width| {
        col()
            .absolute(x, 52.)
            .size(width, h - 52.)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
    };
    let mut main = col()
        .w(stage_w)
        .gap(8.)
        .child(modes)
        .child(scans)
        .child(slice);
    let mut root = el().size(w, h).fill(BG).child(header);
    let readout = row()
        .w(stage_w)
        .center_y()
        .justify_between()
        .child(chip("Crosshair", v.guides, |s| {
            let v = &mut s.body.volumes;
            v.guides = !v.guides;
            v.refresh();
        }))
        .child(txt(
            format!("≈ {} HU", hu(voxel(v.cursor))),
            12.,
            600.,
            GOLD,
        ));
    main = main.child(readout);
    if sidebar {
        root = root.child(scrollable(
            "ct-side".into(),
            scroll(w - 278., 278.).child(v.controls(258.)),
        ));
    } else {
        main = main.child(v.controls(stage_w));
    }
    root.child(scrollable(
        "ct-view".into(),
        scroll(12., stage_w).child(main),
    ))
}

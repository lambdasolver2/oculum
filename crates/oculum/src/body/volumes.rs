//! Linked CT reformats. See apps/web/anatomy/volumes/README.md for provenance.
use super::chip;
use crate::{state::AppState, theme::*};
use rune::{Cx, Drag, El, Phase, Pixels, ScrollSpec, Tx, WheelEvent, col, el, row};

mod points;
use points::STUDIES;
use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
};

struct Study {
    title: &'static str,
    file: &'static str,
    size: [usize; 3],
    bytes: usize,
    #[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
    adler: u32,
    preset: usize,
    plane: usize,
    points: &'static [(&'static str, [usize; 3])],
}

type Download = OnceCell<Result<Vec<u8>, ()>>;

#[cfg(target_arch = "wasm32")]
async fn download(
    study: &Study,
    slot: &std::rc::Weak<Download>,
) -> Result<Vec<u8>, wasm_bindgen::JsValue> {
    use std::io::Read;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let url = format!("anatomy/volumes/{}", study.file);
    let response = JsFuture::from(web_sys::window().unwrap().fetch_with_str(&url))
        .await?
        .dyn_into::<web_sys::Response>()?;
    if !response.ok() || slot.strong_count() == 0 {
        return Err("CT unavailable".into());
    }
    let buffer = JsFuture::from(response.array_buffer()?).await?;
    let compressed = js_sys::Uint8Array::new(&buffer);
    if compressed.length() as usize != study.bytes || slot.strong_count() == 0 {
        return Err("Unexpected CT response".into());
    }
    let bytes = compressed.to_vec();
    let expected = study.size.iter().product::<usize>();
    // The original abdomen study is stored as raw voxels.
    if study.file == STUDIES[0].file {
        return (bytes.len() == expected)
            .then_some(bytes)
            .ok_or_else(|| "Unexpected CT size".into());
    }
    // Pin the zlib trailer to this study; the decoder validates it against the output.
    if !bytes.ends_with(&study.adler.to_be_bytes()) {
        return Err("Wrong study".into());
    }
    let mut data = Vec::with_capacity(expected + 1);
    let mut decoder = flate2::read::ZlibDecoder::new(bytes.as_slice());
    (&mut decoder)
        .take(expected as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|_| "Invalid CT")?;
    if data.len() != expected || decoder.total_in() != study.bytes as u64 {
        return Err("Unexpected CT size".into());
    }
    Ok(data)
}

const DEFAULT_CURSOR: [usize; 3] = [112, 100, 98];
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

fn voxel(data: &[u8], size: [usize; 3], [x, y, z]: [usize; 3]) -> u8 {
    data[x + size[0] * (y + size[1] * z)]
}

pub(super) struct Volumes {
    pub active: bool,
    study: &'static Study,
    picking: bool,
    download: Option<Rc<Download>>,
    rendered: Cell<bool>,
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
            study: &STUDIES[0],
            picking: false,
            download: None,
            rendered: Cell::new(false),
            images: std::array::from_fn(|_| Pixels::new()),
            cursor: DEFAULT_CURSOR,
            plane: 0,
            width: WINDOWS[0].1,
            level: WINDOWS[0].2,
            guides: true,
        }
    }
}

impl Volumes {
    fn data(&self) -> Option<&[u8]> {
        self.download.as_ref()?.get()?.as_deref().ok()
    }

    fn select(&mut self, study: &'static Study) {
        self.picking = false;
        if study.file == self.study.file
            && self
                .download
                .as_ref()
                .is_some_and(|d| !matches!(d.get(), Some(Err(_))))
        {
            return;
        }
        self.study = study;
        self.plane = study.plane;
        (_, self.width, self.level) = WINDOWS[study.preset];
        self.guides = true;
        self.cursor = if study.file == STUDIES[0].file {
            DEFAULT_CURSOR
        } else {
            study.points[0].1
        };
        self.rendered.set(false);
        // Only this selection owns its result. Late responses cannot replace a newer study.
        let download_slot = self.download.insert(Rc::default());
        #[cfg(target_arch = "wasm32")]
        {
            let slot = Rc::downgrade(download_slot);
            wasm_bindgen_futures::spawn_local(async move {
                let result = download(study, &slot).await.map_err(|_| ());
                if let Some(slot) = slot.upgrade() {
                    let _ = slot.set(result);
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../apps/web/anatomy/volumes")
                .join(study.file);
            let data = std::fs::read(path)
                .ok()
                .filter(|data| data.len() == study.size.iter().product::<usize>())
                .ok_or(());
            let _ = download_slot.set(data);
        }
    }

    fn refresh(&self) {
        let Some(data) = self.data() else { return };
        let size = self.study.size;
        let lut: [u8; 256] = std::array::from_fn(|i| {
            let diff = hu(i as u8) - self.level;
            (128 + diff * 255 / self.width).clamp(0, 255) as u8
        });
        for (plane, [a, b, _]) in AXES.into_iter().enumerate() {
            let (w, h) = (size[a], size[b]);
            let mut p = self.cursor;
            let mut rgba = Vec::with_capacity(w * h * 4);
            for y in 0..h {
                p[b] = y;
                for x in 0..w {
                    p[a] = x;
                    let g = lut[voxel(data, size, p) as usize];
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
        self.rendered.set(true);
    }

    fn axis(&self) -> usize {
        AXES[self.plane][2]
    }

    fn slice(&mut self, axis: usize, n: f32) {
        self.cursor[axis] = (n.round() as usize).min(self.study.size[axis] - 1);
        self.refresh();
    }

    fn panel(&self, plane: usize, w: f32, h: f32) -> El {
        let [a, b, c] = AXES[plane];
        let size = self.study.size;
        let scale = ((w - 8.) / size[a] as f32).min((h - 34.) / size[b] as f32);
        let (iw, ih) = (size[a] as f32 * scale, size[b] as f32 * scale);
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
                    let count = v.study.size[axis];
                    v.cursor[axis] = ((ratio * count as f32) as usize).min(count - 1);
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
        for &(name, point) in self.study.points {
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
    b.volumes.select(b.volumes.study);
}

pub(super) fn view(s: &AppState, cx: &mut Cx<AppState>, w: f32, h: f32) -> El {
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
        .child(if cfg!(target_arch = "wasm32") {
            chip(format!("CT · {}  ▾", v.study.title), v.picking, |s| {
                s.body.volumes.picking = !s.body.volumes.picking;
            })
        } else {
            txt(format!("CT · {}", v.study.title), 13., 650., TEXT)
        });
    if sidebar {
        header = header.child(txt("1.5 mm  /  Multiplanar", 11., 550., MUTED));
    }
    let mut root = el().size(w, h).fill(BG).child(header);
    if v.picking {
        let width = (w - 24.).min(420.);
        let mut list = col()
            .absolute((w - width) / 2., 52.)
            .size(width, h - 52.)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .gap(6.)
            .child(eyebrow("CHOOSE A CT STUDY"));
        for study in STUDIES {
            let current = study.file == v.study.file;
            let detail = format!("{:.1} MB", study.bytes as f32 / 1e6);
            list = list.child(
                row()
                    .w(width)
                    .min_h(44.)
                    .px(12.)
                    .center_y()
                    .justify_between()
                    .role("button")
                    .focusable(true)
                    .radius(10.)
                    .fill(CARD)
                    .hover_fill(CARD_HI)
                    .border(1., if current { GOLD } else { BORDER })
                    .child(txt(
                        study.title,
                        12.,
                        600.,
                        if current { GOLD } else { TEXT },
                    ))
                    .child(txt(detail, 11., 550., MUTED))
                    .on_press(move |s: &mut AppState| s.body.volumes.select(study)),
            );
        }
        return root.child(scrollable("ct-picker".into(), list));
    }
    let Some(data) = v.data() else {
        let study = v.study;
        let mut status = col().absolute(0., 52.).size(w, h - 52.).center().gap(10.);
        if v.download.as_ref().and_then(|d| d.get()).is_none() {
            cx.wake_at_unix(cx.unix_ms() + 100);
            status = status.child(txt(format!("Loading {}…", study.title), 13., 600., TEXT));
        } else {
            status = status
                .child(txt("Could not load this study.", 13., 600., TEXT))
                .child(chip("Retry", true, move |s| s.body.volumes.select(study)));
        }
        if study.file != STUDIES[0].file {
            status = status.child(chip("Open abdomen CT", false, |s| {
                s.body.volumes.select(&STUDIES[0])
            }));
        }
        return root.child(status);
    };
    if !v.rendered.get() {
        v.refresh();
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
        (v.study.size[axis] - 1) as f32,
        format!("{} / {}", v.cursor[axis] + 1, v.study.size[axis]),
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
            format!("≈ {} HU", hu(voxel(data, v.study.size, v.cursor))),
            12.,
            600.,
            GOLD,
        ));
    main = main.child(readout);
    if sidebar {
        root = root.child(scrollable(
            format!("ct-side-{}", v.study.file),
            scroll(w - 278., 278.).child(v.controls(258.)),
        ));
    } else {
        main = main.child(v.controls(stage_w));
    }
    root.child(scrollable(
        format!("ct-view-{}", v.study.file),
        scroll(12., stage_w).child(main),
    ))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn ct_catalog_matches_assets_and_landmarks() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/web/anatomy/volumes");
    let mut total = 0;
    for (index, study) in STUDIES.iter().enumerate() {
        let bytes = std::fs::read(dir.join(study.file)).unwrap();
        assert_eq!(bytes.len(), study.bytes, "{}", study.file);
        assert!(bytes.len() < 20_000_000);
        if index == 0 {
            assert_eq!(bytes.len(), study.size.iter().product::<usize>());
        } else {
            total += bytes.len();
            assert!(
                bytes.ends_with(&study.adler.to_be_bytes()),
                "{}",
                study.file
            );
        }
        assert!(study.preset < WINDOWS.len() && study.plane < AXES.len());
        assert!(!study.points.is_empty());
        for &(name, point) in study.points {
            assert!(
                point.into_iter().zip(study.size).all(|(p, n)| p < n),
                "{}: {name}",
                study.file
            );
        }
    }
    assert!(total < 60_000_000);
}

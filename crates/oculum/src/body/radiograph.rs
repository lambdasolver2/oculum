//! PA teaching film. Source and processing: apps/web/anatomy/radiograph/README.md.
use super::{AppState, Pixels, chip};
use crate::theme::*;
use rune::{El, ScrollSpec, Tx, col, el, row};

const W: usize = 1080;
const H: usize = 876;
const FILM: &[u8; W * H] = include_bytes!("../../../../apps/web/anatomy/radiograph/chest.gray");
const SOURCE: &str = "https://commons.wikimedia.org/wiki/File:Chest_Xray_PA_3-8-2010.png";

// Coordinates in the exported film, measured from its upper left.
const POINTS: &[(&str, f32, f32, &str)] = &[
    (
        "Trachea",
        522.,
        137.,
        "Trace the dark column of air down the midline, in front of the spine.",
    ),
    (
        "Right clavicle",
        310.,
        162.,
        "Follow this bright bone from the shoulder toward the sternum. It crosses the upper lung field.",
    ),
    (
        "Right lung",
        292.,
        354.,
        "Air makes the lung look dark. The branching white lines are mostly blood vessels.",
    ),
    (
        "Left lung",
        794.,
        412.,
        "Compare the two lung fields. Part of the left lung lies behind the heart in this view.",
    ),
    (
        "Aortic knob",
        628.,
        325.,
        "The aortic arch forms this rounded contour above the left hilum.",
    ),
    (
        "Right hilum",
        397.,
        487.,
        "Follow the pulmonary vessels inward to the lung root. The right hilum usually sits lower than the left.",
    ),
    (
        "Left heart border",
        742.,
        645.,
        "The left ventricle forms most of the lower left edge of the cardiac silhouette.",
    ),
    (
        "Right diaphragm",
        303.,
        722.,
        "Trace the dome above the liver. It sits higher than the left dome on this film.",
    ),
    (
        "Right costophrenic angle",
        84.,
        843.,
        "Follow the diaphragm outward to the sharp corner where it meets the chest wall.",
    ),
];

pub(super) struct Radiograph {
    pub active: bool,
    image: Pixels,
    level: i32,
    contrast: i32,
    reveal: bool,
    selected: usize,
}

impl Default for Radiograph {
    fn default() -> Self {
        Self {
            active: false,
            image: Pixels::new(),
            level: 128,
            contrast: 100,
            reveal: false,
            selected: 0,
        }
    }
}

impl Radiograph {
    fn refresh(&self) {
        let lut: [u8; 256] = std::array::from_fn(|i| {
            (128 + (i as i32 - self.level) * self.contrast / 100).clamp(0, 255) as u8
        });
        let mut rgba = Vec::with_capacity(W * H * 4);
        for &sample in FILM {
            let g = lut[sample as usize];
            rgba.extend_from_slice(&[g, g, g, 255]);
        }
        self.image.set(W as u32, H as u32, rgba);
    }

    fn film(&self, w: f32, h: f32) -> El {
        let scale = (w / W as f32).min(h / H as f32);
        let (iw, ih) = (W as f32 * scale, H as f32 * scale);
        let mut film = el()
            .absolute((w - iw) / 2., (h - ih) / 2.)
            .size(iw, ih)
            .child(el().absolute(0., 0.).size(iw, ih).pixels(&self.image));
        for (side, x) in [("R", 5.), ("L", iw - 31.)] {
            film = film.child(
                el().absolute(x, 5.)
                    .size(26., 26.)
                    .center()
                    .fill(BG)
                    .radius(4.)
                    .child(txt(side, 13., 700., TEXT)),
            );
        }
        if self.reveal {
            let d = (iw * 0.045).clamp(19., 32.);
            for (i, &(name, x, y, _)) in POINTS.iter().enumerate() {
                let active = self.selected == i;
                film = film.child(
                    el().absolute(x * scale - d / 2., (y * scale - d / 2.).min(ih - d))
                        .size(d, d)
                        .center()
                        .radius(d / 2.)
                        .fill(if active { GOLD } else { STAGE_PANEL })
                        .border(1.5, if active { BG } else { TEXT })
                        .child(txt(
                            (i + 1).to_string(),
                            11.,
                            700.,
                            if active { BG } else { TEXT },
                        ))
                        .role("button")
                        .label(name)
                        .focusable(true)
                        .on_press(move |s: &mut AppState| s.body.radiograph.selected = i),
                );
            }
        }
        el().size(w, h).fill(INSET).child(film)
    }

    fn controls(&self, w: f32) -> El {
        let mut panel = col().w(w).gap(10.).child(
            row()
                .w(w)
                .center_y()
                .justify_between()
                .child(eyebrow("ANATOMY"))
                .child(chip(
                    if self.reveal {
                        "Hide landmarks"
                    } else {
                        "Reveal landmarks"
                    },
                    self.reveal,
                    |s| {
                        let r = &mut s.body.radiograph;
                        r.reveal = !r.reveal;
                    },
                )),
        );
        let (name, _, _, tip) = POINTS[self.selected];
        if self.reveal {
            panel = panel
                .child(section_title(format!("{}  ·  {name}", self.selected + 1)))
                .child(lead(tip));
        } else {
            panel = panel.child(lead(format!(
                "Find the {} before revealing the numbered markers.",
                name.to_lowercase()
            )));
        }
        let mut names = row().w(w).gap(5.).flex_wrap();
        for (i, &(name, ..)) in POINTS.iter().enumerate() {
            names = names.child(chip(
                format!("{}  {name}", i + 1),
                self.selected == i,
                move |s| {
                    s.body.radiograph.selected = i;
                },
            ));
        }
        panel.child(names).child(rule_line())
            .child(row().w(w).center_y().justify_between()
                .child(eyebrow("DISPLAY"))
                .child(chip("Reset", false, |s| {
                    let r = &mut s.body.radiograph;
                    r.level = 128;
                    r.contrast = 100;
                    r.refresh();
                })))
            .child(stepped_slider("xr-level","Level",self.level as f32,0.,255.,self.level.to_string(),w,1.,
                |s| s.body.radiograph.level as f32, |s,n| {
                    let r = &mut s.body.radiograph;
                    r.level = n.round() as i32;
                    r.refresh();
                }))
            .child(stepped_slider("xr-contrast","Contrast",self.contrast as f32,25.,300.,format!("{}%",self.contrast),w,1.,
                |s| s.body.radiograph.contrast as f32, |s,n| {
                    let r = &mut s.body.radiograph;
                    r.contrast = n.round() as i32;
                    r.refresh();
                }))
            .child(rule_line())
            .child(note("Posteroanterior (PA) · The beam travels from back to front. Face the patient: their right is on your left.", MUTED))
            .child(txt("Stillwaterising · Wikimedia · CC0 ↗", 11.,600.,GOLD)
                .role("button").focusable(true)
                .on_press(|_: &mut AppState, tx: &mut Tx| { let _ = tx.open_url(SOURCE); }))
            .child(el().h(12.))
    }
}

pub(super) fn open(s: &mut AppState) {
    let b = &mut s.body;
    b.interrupt();
    b.hover = None;
    b.resources = false;
    b.listing = false;
    b.question = None;
    b.phone = Default::default();
    b.radiograph.active = true;
    b.radiograph.refresh();
}

pub(super) fn view(s: &AppState, w: f32, h: f32) -> El {
    let r = &s.body.radiograph;
    let side = w >= 730. || (w >= 560. && h < 450.);
    let width = w - 24.;
    let height = h - 62.;
    let cw = if side {
        (w * 0.34).clamp(244., 328.)
    } else {
        width
    };
    let fw = if side { width - cw - 16. } else { width };
    let fh = if side {
        height
    } else {
        (height * 0.52).min(fw * H as f32 / W as f32)
    };
    let (x, y) = if side { (fw + 16., 0.) } else { (0., fh + 10.) };
    el().size(w, h)
        .fill(BG)
        .child(
            row()
                .absolute(12., 10.)
                .w(width)
                .center_y()
                .justify_between()
                .child(chip("← Explore", false, |s| {
                    s.body.radiograph.active = false;
                    s.body.left = true;
                }))
                .child(txt("Normal chest  ·  PA", 13., 650., TEXT)),
        )
        .child(r.film(fw, fh).absolute(12., 52.))
        .child(scrollable(
            "chest-controls".into(),
            col()
                .absolute(12. + x, 52. + y)
                .size(cw, height - y)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(r.controls(cw - 12.)),
        ))
}

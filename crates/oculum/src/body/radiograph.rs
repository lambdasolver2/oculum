//! Teaching films. Sources and processing: apps/web/anatomy/radiograph/README.md.
mod collection;
use super::{AppState, Pixels, chip};
use crate::theme::*;
use collection::{FILMS, Film};
use rune::{El, LiveText, ScrollSpec, Tx, col, el, row};
use std::{
    borrow::Cow,
    cell::{Cell, OnceCell},
    rc::Rc,
};

const W: usize = 1080;
const H: usize = 876;
const FILM: &[u8; W * H] = include_bytes!("../../../../apps/web/anatomy/radiograph/chest.gray");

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
    frame: Rc<Frame>,
    reveal: bool,
    selected: usize,
}

impl Default for Radiograph {
    fn default() -> Self {
        Self {
            active: false,
            frame: Frame::load(&FILMS[0]),
            reveal: false,
            selected: 0,
        }
    }
}

// A load owns its pixels and window, so a late response can never replace a
// newer projection. Pixels and LiveText wake Rune directly on completion.
struct Frame {
    film: &'static Film,
    samples: OnceCell<Cow<'static, [u8]>>,
    image: Pixels,
    status: LiveText,
    level: Cell<i32>,
    contrast: Cell<i32>,
}

impl Frame {
    fn load(film: &'static Film) -> Rc<Self> {
        let frame = Rc::new(Self {
            film,
            samples: OnceCell::new(),
            image: Pixels::new(),
            status: LiveText::new("Loading film…"),
            level: Cell::new(128),
            contrast: Cell::new(100),
        });
        if film.file == "chest" {
            let _ = frame.samples.set(Cow::Borrowed(FILM));
        } else {
            #[cfg(target_arch = "wasm32")]
            {
                let target = Rc::downgrade(&frame);
                wasm_bindgen_futures::spawn_local(async move {
                    let result = fetch(film.file).await.ok();
                    if let Some(frame) = target.upgrade() {
                        frame.finish(result);
                    }
                });
            }
            #[cfg(not(target_arch = "wasm32"))]
            frame.finish(
                std::fs::read(format!(
                    "{}/../../apps/web/anatomy/radiograph/{}.gray",
                    env!("CARGO_MANIFEST_DIR"),
                    film.file
                ))
                .ok(),
            );
        }
        frame
    }

    fn finish(&self, bytes: Option<Vec<u8>>) {
        if let Some(data) = bytes.filter(|v| v.len() == self.film.width * self.film.height) {
            let _ = self.samples.set(Cow::Owned(data));
            self.refresh();
        } else {
            self.status.set("Unavailable · reselect view to retry");
        }
    }

    fn refresh(&self) {
        let Some(samples) = self.samples.get() else {
            return;
        };
        let (level, contrast) = (self.level.get(), self.contrast.get());
        let lut: [u8; 256] = std::array::from_fn(|i| {
            (128 + (i as i32 - level) * contrast / 100).clamp(0, 255) as u8
        });
        let mut rgba = Vec::with_capacity(samples.len() * 4);
        for &sample in samples.iter() {
            let g = lut[sample as usize];
            rgba.extend_from_slice(&[g, g, g, 255]);
        }
        self.image
            .set(self.film.width as u32, self.film.height as u32, rgba);
        self.status.set("");
    }
}

#[cfg(target_arch = "wasm32")]
async fn fetch(file: &str) -> Result<Vec<u8>, wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let url = format!("anatomy/radiograph/{file}.gray");
    let response = JsFuture::from(web_sys::window().unwrap().fetch_with_str(&url))
        .await?
        .dyn_into::<web_sys::Response>()?;
    if !response.ok() {
        return Err("Film unavailable".into());
    }
    let buffer = JsFuture::from(response.array_buffer()?).await?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}

impl Radiograph {
    fn select(&mut self, film: &'static Film) {
        self.frame = Frame::load(film);
        if film.file == "chest" {
            self.frame.refresh();
        }
        self.selected = 0;
        self.reveal = false;
    }

    fn film(&self, w: f32, h: f32) -> El {
        let f = self.frame.film;
        let (fw, fh) = (f.width as f32, f.height as f32);
        let fit = (w / fw).min(h / fh);
        let (iw, ih) = (fw * fit, fh * fit);
        let scale = ih / if f.file == "chest" { H as f32 } else { 400. };
        let mut film = el()
            .absolute((w - iw) / 2., (h - ih) / 2.)
            .size(iw, ih)
            .child(el().absolute(0., 0.).size(iw, ih).pixels(&self.frame.image));
        if f.file == "chest" {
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
        }
        if self.reveal {
            let d = (iw * 0.045).clamp(19., 32.);
            for (i, &(name, x, y, _)) in f.points.iter().enumerate() {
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
        el().size(w, h)
            .fill(INSET)
            .center()
            .child(
                txt("Unavailable · reselect view to retry", 12., 600., TEXT)
                    .live_text(&self.frame.status),
            )
            .child(film)
    }

    fn controls(&self, w: f32) -> El {
        let frame = &self.frame;
        let f = frame.film;
        let mut regions = row().w(w).gap(5.).flex_wrap();
        let mut views = row().w(w).gap(5.).flex_wrap();
        let mut previous = "";
        for film in FILMS {
            if previous != film.region {
                previous = film.region;
                regions = regions.child(chip(film.region, film.region == f.region, move |s| {
                    s.body.radiograph.select(film)
                }));
            }
            if film.region == f.region {
                views = views.child(chip(film.projection, film.file == f.file, move |s| {
                    s.body.radiograph.select(film)
                }));
            }
        }
        let mut panel = col().w(w).gap(10.).child(regions).child(views).child(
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
        let (name, _, _, tip) = f.points[self.selected];
        if self.reveal {
            panel = panel
                .child(section_title(format!("{}  ·  {name}", self.selected + 1)).key("xr-answer"))
                .child(lead(tip));
        } else {
            panel = panel.child(lead(format!(
                "Find the {} before revealing the numbered markers.",
                name.to_lowercase()
            )));
        }
        let mut names = row().w(w).gap(5.).flex_wrap();
        for (i, &(name, ..)) in f.points.iter().enumerate() {
            names = names.child(chip(
                format!("{}  {name}", i + 1),
                self.selected == i,
                move |s| {
                    s.body.radiograph.selected = i;
                },
            ));
        }
        panel
            .child(names)
            .child(rule_line())
            .child(
                row()
                    .w(w)
                    .center_y()
                    .justify_between()
                    .child(eyebrow("DISPLAY WINDOW"))
                    .child(chip("Reset", false, |s| {
                        let r = &s.body.radiograph.frame;
                        r.level.set(128);
                        r.contrast.set(100);
                        r.refresh();
                    })),
            )
            .child(stepped_slider(
                "xr-level",
                "Level",
                frame.level.get() as f32,
                0.,
                255.,
                frame.level.get().to_string(),
                w,
                1.,
                |s| s.body.radiograph.frame.level.get() as f32,
                |s, n| {
                    let r = &s.body.radiograph.frame;
                    r.level.set(n.round() as i32);
                    r.refresh();
                },
            ))
            .child(stepped_slider(
                "xr-contrast",
                "Contrast",
                frame.contrast.get() as f32,
                25.,
                300.,
                format!("{}%", frame.contrast.get()),
                w,
                1.,
                |s| s.body.radiograph.frame.contrast.get() as f32,
                |s, n| {
                    let r = &s.body.radiograph.frame;
                    r.contrast.set(n.round() as i32);
                    r.refresh();
                },
            ))
            .child(rule_line())
            .child(note(f.orientation, MUTED))
            .child(
                txt(format!("{} ↗", f.credit), 11., 600., GOLD)
                    .role("button")
                    .focusable(true)
                    .on_press(move |_: &mut AppState, tx: &mut Tx| {
                        let _ = tx.open_url(&format!(
                            "https://commons.wikimedia.org/wiki/File:{}",
                            f.source
                        ));
                    }),
            )
            .child(el().h(12.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Runtime;

    fn exercise<const W: usize, const H: usize>() {
        let mut state = AppState::new();
        open(&mut state);
        let mut rt = Runtime::new(
            state,
            |s, _| view(s, W as f32, H as f32),
            (W as f32, H as f32),
            rune::Env::new(true, 2.),
        );
        rt.frame(1. / 60.);
        for film in FILMS {
            rt.click_by_role("button", film.region);
            rt.frame(0.5);
            rt.click_by_role("button", film.projection);
            rt.frame(0.5);
            rt.click_by_role("button", "Reveal landmarks");
            rt.frame(0.5);
            let r = &rt.state.body.radiograph;
            assert_eq!(r.frame.film.file, film.file);
            assert_eq!(
                r.frame.image.size(),
                (film.width as u32, film.height as u32)
            );
            assert!(r.reveal);
            for e in rt.elements() {
                let [x, _, width, _] = e.rect;
                assert!(
                    x >= -0.5 && x + width <= W as f32 + 0.5,
                    "{} {:?} {:?} {:?}",
                    film.file,
                    e.label,
                    e.text,
                    e.rect
                );
            }
            rt.click_by_role("button", film.points[1].0);
            rt.frame(0.5);
            assert_eq!(rt.state.body.radiograph.selected, 1);
        }
    }

    #[test]
    fn mobile_and_desktop() {
        exercise::<320, 568>();
        exercise::<1280, 800>();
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
    b.radiograph.frame.refresh();
}

pub(super) fn view(s: &AppState, w: f32, h: f32) -> El {
    let r = &s.body.radiograph;
    let f = r.frame.film;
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
        (height * 0.52).min(fw * f.height as f32 / f.width as f32)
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
                .child(txt(
                    match f.file {
                        "flexion" | "extension" => format!("Cervical  ·  {}", f.projection),
                        "lumbar" => "Lumbar  ·  Lateral".into(),
                        _ => format!("{}  ·  {}", f.region, f.projection),
                    },
                    13.,
                    650.,
                    TEXT,
                )),
        )
        .child(r.film(fw, fh).absolute(12., 52.))
        .child(scrollable(
            format!("xr-controls-{}", f.file),
            col()
                .absolute(12. + x, 52. + y)
                .size(cw, height - y)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(r.controls(cw - 12.)),
        ))
}

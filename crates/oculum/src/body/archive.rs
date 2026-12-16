//! Regional readings of public-domain Gray plates. See scripts/archive.py.
use super::*;

struct Plate {
    number: u16,
    data: &'static [u8],
    region: &'static str,
    title: &'static str,
    reading: &'static str,
    focus: [f32; 2], // Detail center in original image pixels.
}

macro_rules! plate {
    ($n:literal, $region:literal, $title:literal, $reading:literal, $focus:expr) => {
        Plate {
            number: $n,
            data: include_bytes!(concat!(
                "../../../../apps/web/anatomy/archive/",
                stringify!($n),
                ".idx"
            )),
            region: $region,
            title: $title,
            reading: $reading,
            focus: $focus,
        }
    };
}

const PLATES: &[Plate] = &[
    plate!(
        409,
        "Back",
        "Two depths of dissection",
        "Compare the shoulder blades. On the left of the drawing, trapezius fans out from the spine. On the right, its removal exposes the rhomboids running to the medial border of the scapula.",
        [409., 342.]
    ),
    plate!(
        378,
        "Face",
        "Rings and rays",
        "Follow the circular fibers around the eye and mouth. Between them, the oblique zygomatic muscles descend from the cheekbone toward the upper lip and corner of the mouth.",
        [222., 237.]
    ),
    plate!(
        385,
        "Neck",
        "Behind the jaw",
        "Start just behind the ear. Trace sternocleidomastoid down to its two origins on the sternum and clavicle. The narrower strap muscles in front of it lead up to the hyoid.",
        [222., 281.]
    ),
    plate!(
        417,
        "Forearm",
        "Two bones in section",
        "Find the pale cut surfaces of the radius on the left and ulna on the right. Follow the thin interosseous membrane between them. The finger flexors occupy much of the space above it.",
        [271., 206.]
    ),
    plate!(
        1120,
        "Abdomen",
        "A posterior window",
        "The spleen marks the body's left in this view from behind. Follow the pale ureters down from the kidneys. Between them, the red aorta and blue inferior vena cava run side by side.",
        [341., 418.]
    ),
    plate!(
        432,
        "Thigh",
        "Layers of the quadriceps",
        "Start at the oval rectus femoris at the top of the section. Moving inward to the pale femur, you cross vastus intermedius. Compare the depth of these two knee extensors.",
        [232., 164.]
    ),
    plate!(
        441,
        "Ankle",
        "Tendons under restraint",
        "Follow the long extensor tendons onto the top of the foot. The bands crossing them hold the tendons close to the ankle. Gray's “cruciate ligament” here is the inferior extensor retinaculum.",
        [310., 215.]
    ),
];

#[derive(Default)]
pub(super) struct Archive {
    pub active: bool,
    image: Pixels,
    index: usize,
    size: [f32; 2],
    center: [f32; 2],
    start: [f32; 2],
    zoom: f32,
}

impl Archive {
    fn select(&mut self, index: usize) {
        self.index = index;
        let data = PLATES[index].data;
        let w = u16::from_le_bytes([data[0], data[1]]) as u32;
        let h = u16::from_le_bytes([data[2], data[3]]) as u32;
        let (palette, samples) = data[4..].split_at(768);
        let mut rgba = Vec::with_capacity(samples.len() * 4);
        for &sample in samples {
            let i = 3 * sample as usize;
            rgba.extend_from_slice(&palette[i..i + 3]);
            rgba.push(255);
        }
        self.image.set(w, h, rgba);
        self.size = [w as f32, h as f32];
        self.magnify(1.);
    }

    fn magnify(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(1., 6.);
        if self.zoom == 1. {
            self.center = self.size.map(|v| v / 2.);
        }
    }

    fn drawing(&self, w: f32, h: f32) -> El {
        let [iw, ih] = self.size;
        let scale = (w / iw).min(h / ih) * self.zoom;
        // Keep the paper centered on any axis that fits; otherwise stop at its edges.
        let bounds = [iw.min(w / scale) / 2., ih.min(h / scale) / 2.];
        let constrain = move |[x, y]: [f32; 2]| {
            [
                x.clamp(bounds[0], iw - bounds[0]),
                y.clamp(bounds[1], ih - bounds[1]),
            ]
        };
        let [x, y] = constrain(self.center);
        el().size(w, h)
            .clip_rounded(6.)
            .fill(INSET)
            .child(
                el().absolute(w / 2. - x * scale, h / 2. - y * scale)
                    .size(iw * scale, ih * scale)
                    .pixels(&self.image),
            )
            .on_drag(move |s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
                let a = &mut s.body.archive;
                match d.phase {
                    Phase::Down => a.start = constrain(a.center),
                    Phase::Move => {
                        a.center =
                            constrain([a.start[0] - d.dx / scale, a.start[1] - d.dy / scale]);
                        tx.instant();
                    }
                    Phase::Up => {}
                }
            })
            .on_magnify(|s: &mut AppState, e: rune::MagnifyEvent, tx: &mut Tx| {
                let a = &mut s.body.archive;
                a.magnify(a.zoom * (1. + e.delta));
                tx.instant();
                true
            })
    }

    fn notes(&self, w: f32) -> El {
        let p = &PLATES[self.index];
        let mut list = row().w(w).gap(6.).flex_wrap();
        for (i, plate) in PLATES.iter().enumerate() {
            list = list.child(chip(plate.region, i == self.index, move |s| {
                s.body.archive.select(i)
            }));
        }
        col().w(w).gap(10.)
            .child(eyebrow(format!("{}   /   FIG. {}", p.region.to_uppercase(), p.number)))
            .child(para(p.title, 17., TEXT))
            .child(lead(p.reading))
            .child(rule_line())
            .child(eyebrow("REGIONAL INDEX"))
            .child(list)
            .child(rule_line())
            .child(note("Henry Gray · Anatomy of the Human Body (1918). Illustrations credited to Henry Vandyke Carter. Original labels use historical terminology.", MUTED))
            .child(txt("Public domain · Wikimedia Commons ↗", 10., 600., GOLD)
                .role("button").focusable(true).on_press(move |_: &mut AppState, tx: &mut Tx| {
                    let _ = tx.open_url(&format!("https://commons.wikimedia.org/wiki/File:Gray{}.png", p.number));
                }))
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
    b.archive.active = true;
    b.archive.select(b.archive.index);
}

pub(super) fn view(s: &AppState, w: f32, h: f32) -> El {
    let a = &s.body.archive;
    let side = w >= 720. || (w >= 530. && h < 470.);
    let width = (w - 24.).max(1.);
    let height = (h - 62.).max(1.);
    let notes_w = if side {
        (w * 0.34).clamp(228., 340.)
    } else {
        width
    };
    let stage_w = if side { width - notes_w - 16. } else { width };
    let stage_h = if side { height } else { height * 0.57 };
    let (nx, ny) = if side {
        (stage_w + 16., 0.)
    } else {
        (0., stage_h + 8.)
    };
    let n = PLATES.len();
    let i = a.index;
    let navigation = row()
        .gap(6.)
        .center_y()
        .child(chip("←", false, move |s| {
            s.body.archive.select((i + n - 1) % n)
        }))
        .child(txt(format!("{} / {n}", i + 1), 11., 600., TEXT))
        .child(chip("→", false, move |s| {
            s.body.archive.select((i + 1) % n)
        }));
    let mut bar = row()
        .absolute(12., 10.)
        .w(width)
        .center_y()
        .justify_between()
        .child(chip("← Explore", false, |s| {
            s.body.archive.active = false;
            s.body.left = true;
        }));
    if w >= 420. {
        bar = bar.child(eyebrow("HISTORICAL PLATES"));
    }
    let tools = row()
        .absolute(12., 52. + stage_h - 36.)
        .w(stage_w)
        .center_y()
        .justify_center()
        .gap(5.)
        .child(chip("Fit", a.zoom == 1., |s| s.body.archive.magnify(1.)))
        .child(chip("Detail", false, |s| {
            let a = &mut s.body.archive;
            a.center = PLATES[a.index].focus;
            a.magnify(2.5);
        }))
        .child(chip("−", false, |s| {
            let a = &mut s.body.archive;
            a.magnify(a.zoom / 1.5);
        }))
        .child(chip("+", false, |s| {
            let a = &mut s.body.archive;
            a.magnify(a.zoom * 1.5);
        }));
    el().size(w, h)
        .fill(BG)
        .child(bar.child(navigation))
        .child(
            a.drawing(stage_w, (stage_h - 44.).max(1.))
                .absolute(12., 52.),
        )
        .child(tools)
        .child(scrollable(
            "archive-notes".into(),
            col()
                .absolute(12. + nx, 52. + ny)
                .size(notes_w, (height - ny).max(1.))
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(a.notes(notes_w - 12.)),
        ))
}

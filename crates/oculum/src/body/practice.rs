//! Right-orbit T1 recognition. The marker and reveal use the same consensus map.
use crate::{eye::mri::TISSUES, state::AppState, theme::*};
use rune::{Color, El, Pixels, ScrollSpec, col, el, row};

const PLANES: [(&str, &str); 3] = [
    ("Axial", "Temporal ←   anterior ↑   → nasal"),
    ("Coronal", "Temporal ←   superior ↑   → nasal"),
    ("Sagittal", "Anterior ←   superior ↑   → posterior"),
];

const CLUES: [&str; 10] = [
    "",
    "Look for the small lens just behind the iris, at the front of the globe. Its curved surfaces focus light on the retina.",
    "The globe is the rounded eyeball. The atlas labels the lens separately at its front, and the optic nerve leaves its back.",
    "Trace the optic nerve from the back of the globe toward the orbital apex. Bright intraconal fat surrounds it on T1.",
    "The four rectus muscles form a cone. Intraconal fat fills the space inside it, around the optic nerve.",
    "Extraconal fat lies between the muscle cone and the orbital walls. Its location, rather than its brightness, distinguishes it from intraconal fat.",
    "The lateral rectus runs along the temporal side of the right orbit. It turns the eye away from the nose.",
    "The medial rectus follows the nasal wall of the orbit. It turns the eye toward the nose.",
    "The inferior rectus runs beneath the globe toward its lower surface. Its main action is to lower the eye.",
    "The superior rectus runs above the globe, below the muscle that lifts the upper lid. Its main action is to raise the eye.",
];

#[derive(Clone, Copy)]
struct Case {
    id: usize,
    plane: usize,
    female: bool,
}

#[derive(Default)]
struct Slice {
    w: usize,
    h: usize,
    index: usize,
    target: usize,
    samples: Vec<[u8; 2]>,
}

impl Case {
    fn slice(self) -> Slice {
        // pack-mr-eye.py: interleaved T1 and maximum-probability ID, RAS, 1 mm.
        let (dims, data): (_, &[u8]) = if self.female {
            (
                [77, 95, 94],
                include_bytes!("../../../../apps/web/anatomy/mr-female.bin"),
            )
        } else {
            (
                [61, 70, 68],
                include_bytes!("../../../../apps/web/anatomy/mr-male.bin"),
            )
        };
        let [a, b, c] = [[0, 1, 2], [0, 2, 1], [1, 2, 0]][self.plane];
        let strides = [dims[1] * dims[2], dims[2], 1];
        let (w, h) = (dims[a], dims[b]);
        let mut counts = vec![0usize; dims[c]];
        for (i, pair) in data.chunks_exact(2).enumerate() {
            if pair[1] as usize == self.id {
                counts[i / strides[c] % dims[c]] += 1;
            }
        }
        let index = (0..dims[c]).max_by_key(|&i| counts[i]).unwrap();
        let mut samples = Vec::with_capacity(w * h);
        for y in (0..h).rev() {
            for x in (0..w).rev() {
                let i = 2 * (x * strides[a] + y * strides[b] + index * strides[c]);
                samples.push([data[i], data[i + 1]]);
            }
        }
        // Maximise distance to the edge of the mask. Centroids can land in the
        // wrong compartment, particularly for fat surrounding another tissue.
        let inside = |i: usize| samples[i][1] as usize == self.id;
        let target = (0..samples.len())
            .filter(|&i| inside(i))
            .max_by_key(|&i| {
                let (x, y) = (i % w, i / w);
                let limit = x.min(w - x - 1).min(y).min(h - y - 1);
                (1..=limit)
                    .take_while(|&r| {
                        (y - r..=y + r).all(|v| (x - r..=x + r).all(|u| inside(v * w + u)))
                    })
                    .count()
            })
            .expect("each MR-Eye template contains all nine tissues");
        Slice {
            w,
            h,
            index,
            target,
            samples,
        }
    }
}

impl Slice {
    fn draw(&self, image: &Pixels, reveal: bool) {
        let label = self.samples[self.target][1];
        let mut rgba = Vec::with_capacity(self.samples.len() * 4);
        for &[v, id] in &self.samples {
            if reveal && id == label {
                rgba.extend([170 + v / 3, 119 + v / 3, 24 + v / 3, 255]);
            } else {
                rgba.extend([v, v, v, 255]);
            }
        }
        image.set(self.w as u32, self.h as u32, rgba);
    }
}

#[derive(Default)]
pub(super) struct Practice {
    pub active: bool,
    cases: Vec<Case>,
    missed: Vec<Case>,
    review: bool,
    current: usize,
    chosen: Option<usize>,
    choices: [usize; 4],
    slice: Slice,
    image: Pixels,
    seed: u32,
}

fn shuffle<T>(items: &mut [T], seed: &mut u32) {
    for i in (1..items.len()).rev() {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        items.swap(i, ((*seed as u64 * (i + 1) as u64) >> 32) as usize);
    }
}

impl Practice {
    fn start(&mut self, review: bool) {
        self.review = review;
        self.current = 0;
        if review {
            self.cases = std::mem::take(&mut self.missed);
        } else {
            self.missed.clear();
            let mut ids = [1, 2, 3, 4, 5, 6, 7, 8, 9];
            shuffle(&mut ids, &mut self.seed);
            self.cases = ids
                .into_iter()
                .enumerate()
                .map(|(i, id)| Case {
                    id,
                    plane: i % 3,
                    female: (i + (self.seed >> 31) as usize) % 2 == 0,
                })
                .collect();
        }
        shuffle(&mut self.cases, &mut self.seed);
        self.load();
    }

    fn load(&mut self) {
        self.chosen = None;
        let case = self.cases[self.current];
        self.slice = case.slice();
        self.slice.draw(&self.image, false);
        let mut others: Vec<_> = (1..TISSUES.len()).filter(|&id| id != case.id).collect();
        shuffle(&mut others, &mut self.seed);
        self.choices = [case.id, others[0], others[1], others[2]];
        shuffle(&mut self.choices, &mut self.seed);
    }

    fn answer(&mut self, id: usize) {
        if self.chosen.is_some() {
            return;
        }
        self.chosen = Some(id);
        let case = self.cases[self.current];
        if case.id != id {
            self.missed.push(case);
        }
        self.slice.draw(&self.image, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_marker_hits_its_atlas_label() {
        for female in [false, true] {
            for plane in 0..3 {
                for id in 1..TISSUES.len() {
                    let slice = Case { id, plane, female }.slice();
                    assert_eq!(slice.samples[slice.target][1] as usize, id);
                }
            }
        }
    }

    #[test]
    fn review_repeats_only_missed_images() {
        let mut p = Practice::default();
        p.start(false);
        let mut ids = p.cases.iter().map(|case| case.id).collect::<Vec<_>>();
        ids.sort_unstable();
        assert_eq!(ids, (1..=9).collect::<Vec<_>>());
        for plane in 0..3 {
            assert_eq!(p.cases.iter().filter(|case| case.plane == plane).count(), 3);
        }
        let original = p.slice.samples.clone();
        p.answer(*p.choices.iter().find(|&&id| id != p.cases[0].id).unwrap());
        p.answer(p.cases[0].id);
        for i in 1..p.cases.len() {
            p.current = i;
            p.load();
            p.answer(p.cases[i].id);
        }
        p.start(true);
        assert_eq!(p.cases.len(), 1);
        assert_eq!(p.slice.samples, original);
        assert!(p.chosen.is_none());
        assert!(p.missed.is_empty());
    }
}

pub(super) fn open(s: &mut AppState) {
    let p = &mut s.body.practice;
    p.active = true;
    p.seed ^= (s.clock * 1000.) as u32;
    p.start(false);
}

fn scan(p: &Practice, width: f32, height: f32) -> El {
    let case = p.cases[p.current];
    let (plane, orientation) = PLANES[case.plane];
    let group = if case.female { "Female" } else { "Male" };
    let slice = &p.slice;
    let scale = (width / slice.w as f32).min(height / slice.h as f32);
    let (w, h) = (slice.w as f32 * scale, slice.h as f32 * scale);
    let x = (slice.target % slice.w) as f32 * scale + scale / 2.;
    let y = (slice.target / slice.w) as f32 * scale + scale / 2.;
    let gap = scale.max(4.);
    let mut image = el().size(w, h).pixels(&p.image);
    for (left, top, dx, dy) in [
        (0., y - 1., x - gap, 2.),
        (x + gap, y - 1., w - x - gap, 2.),
        (x - 1., 0., 2., y - gap),
        (x - 1., y + gap, 2., h - y - gap),
    ] {
        if dx > 0. && dy > 0. {
            image = image.child(el().absolute(left, top).size(dx, dy).fill(ACCENT));
        }
    }
    col()
        .w(width)
        .gap(8.)
        .child(txt(
            format!(
                "{plane} {}  ·  {group} T1 average  ·  Right orbit",
                slice.index + 1
            ),
            11.,
            600.,
            TEXT,
        ))
        .child(
            el().size(width, height)
                .center()
                .fill(Color::srgb(0x030405))
                .radius(12.)
                .child(image),
        )
        .child(txt(orientation, 11., 550., MUTED))
}

fn question(p: &Practice, width: f32) -> El {
    let id = p.cases[p.current].id;
    let mut panel = col().w(width).gap(10.);
    if let Some(chosen) = p.chosen {
        panel = if chosen == id {
            panel.child(txt("Correct", 13., 650., GREEN))
        } else {
            panel.child(txt(
                format!("You chose {}", TISSUES[chosen].0),
                13.,
                650.,
                RED,
            ))
        };
        panel = panel
            .child(section_title(TISSUES[id].0))
            .child(para(CLUES[id], 13., PANEL_TEXT))
            .child(para(
                "Gold shows the consensus label on this slice.",
                11.,
                ACCENT_INK,
            ));
        if p.current + 1 < p.cases.len() {
            panel = panel.child(
                button("Next image", true, |s| {
                    let p = &mut s.body.practice;
                    p.current += 1;
                    p.load();
                })
                .h(42.)
                .w_full(),
            );
        } else {
            let n = p.cases.len();
            panel = panel.child(rule_line()).child(section_title(format!(
                "{} / {n} correct",
                n - p.missed.len()
            )));
            if !p.missed.is_empty() {
                panel = panel.child(
                    button(format!("Review mistakes ({})", p.missed.len()), true, |s| {
                        s.body.practice.start(true)
                    })
                    .h(42.)
                    .w_full(),
                );
            }
            panel = panel.child(
                button("New round", p.missed.is_empty(), open)
                    .h(42.)
                    .w_full(),
            );
        }
    } else {
        panel = panel.child(section_title("What is at the crosshair?"));
        for choice in p.choices {
            panel = panel.child(
                button(TISSUES[choice].0, false, move |s| {
                    s.body.practice.answer(choice);
                })
                .h(42.)
                .w_full(),
            );
        }
    }
    panel
}

pub(super) fn view(s: &AppState, w: f32, h: f32) -> El {
    let p = &s.body.practice;
    let wide = w >= 660.;
    let width = (w - 32.).min(1080.);
    let panel_w = if wide {
        (width * 0.39).min(360.)
    } else {
        width
    };
    let scan_w = if wide { width - panel_w - 20. } else { width };
    let scan_h = if wide {
        (h - 150.).max(230.)
    } else {
        (h - 440.).clamp(200., 440.)
    };
    let title = if p.review { "Review" } else { "MR-Eye" };
    let answered = p.current + usize::from(p.chosen.is_some());
    let header = row()
        .w_full()
        .h(54.)
        .px(16.)
        .center_y()
        .justify_between()
        .child(txt(
            format!("{title}  ·  {} / {}", p.current + 1, p.cases.len()),
            13.,
            650.,
            TEXT,
        ))
        .child(txt(
            format!("{} correct", answered - p.missed.len()),
            11.,
            600.,
            GREEN,
        ))
        .child(
            button("Exit", false, |s| s.body.practice.active = false)
                .h(34.)
                .w(62.),
        );
    let layout = if wide { row().center_y() } else { col() };
    col().size(w, h).fill(BG)
        .child(header)
        .child(rule_line())
        .child(scrollable("practice".into(),col().w_full().grow(1.).min_h(0.).scroll(ScrollSpec { stick_bottom: false })
            .padding(16.).gap(14.)
            .child(row().w_full().center().child(layout.w(width).gap(20.)
                .child(scan(p, scan_w, scan_h))
                .child(question(p, panel_w))))
            .child(para("MR-Eye v1.0 · Barranco et al. · CC BY 4.0 · Population averages and consensus labels", 10., MUTED))))
}

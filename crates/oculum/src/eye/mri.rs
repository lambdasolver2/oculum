//! MR-Eye population averages, RAS voxel order, 1 mm isotropic.
use crate::{body, state::AppState, theme::*};
use rune::{Color, Drag, El, Phase, Pixels, ScrollSpec, Tx, WheelEvent, col, el, row};

pub(crate) const TISSUES: [(&str, u32); 10] = [
    ("Background", 0),
    ("Lens", 0xffe379),
    ("Globe", 0x418cff),
    ("Optic nerve", 0xffb335),
    ("Intraconal fat", 0x34ad91),
    ("Extraconal fat", 0xbfc787),
    ("Lateral rectus", 0xf56464),
    ("Medial rectus", 0xdb66db),
    ("Inferior rectus", 0xf39b86),
    ("Superior rectus", 0x89d7ff),
];
pub struct Study {
    female: bool,
    plane: usize,
    index: usize,
    selected: usize,
    opacity: f32,
    image: Pixels,
}
impl Study {
    fn dims(&self) -> [usize; 3] {
        if self.female {
            [77, 95, 94]
        } else {
            [61, 70, 68]
        }
    }
    fn axes(&self) -> [usize; 3] {
        [[0, 1, 2], [0, 2, 1], [1, 2, 0]][self.plane]
    }
    fn size(&self) -> [usize; 3] {
        self.axes().map(|axis| self.dims()[axis])
    }
    fn data(&self) -> &'static [u8] {
        if self.female {
            include_bytes!("../../../../apps/web/anatomy/mr-female.bin")
        } else {
            include_bytes!("../../../../apps/web/anatomy/mr-male.bin")
        }
    }
    fn sample(&self, x: usize, y: usize) -> (u8, usize) {
        let [a, b, c] = self.axes();
        let d = self.dims();
        let mut p = [0; 3];
        p[a] = d[a] - 1 - x;
        p[b] = d[b] - 1 - y;
        p[c] = self.index;
        let offset = 2 * ((p[0] * d[1] + p[1]) * d[2] + p[2]);
        let data = self.data();
        (data[offset], data[offset + 1] as usize)
    }
    fn refresh(&self) {
        let [w, h, _] = self.size();
        let mut rgba = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let (grey, id) = self.sample(x, y);
                let alpha = if id == 0 || (self.selected != 0 && self.selected != id) {
                    0.
                } else {
                    self.opacity
                };
                for shift in [16, 8, 0] {
                    let channel = ((TISSUES[id].1 >> shift) & 255) as f32;
                    rgba.push((grey as f32 * (1. - alpha) + channel * alpha) as u8);
                }
                rgba.push(255);
            }
        }
        self.image.set(w as u32, h as u32, rgba);
    }
    fn slice(&mut self, n: f32) {
        self.index = (n.round() as usize).min(self.size()[2] - 1);
        self.refresh();
    }
    fn centre(&mut self) {
        let d = self.dims();
        let axis = self.axes()[2];
        let stride = d[axis + 1..].iter().product::<usize>();
        let mut area = vec![0; d[axis]];
        let target = if self.selected == 0 { 2 } else { self.selected };
        for (i, pair) in self.data().chunks_exact(2).enumerate() {
            if pair[1] as usize == target {
                area[(i / stride) % d[axis]] += 1;
            }
        }
        self.index = area.iter().enumerate().max_by_key(|(_, n)| *n).unwrap().0;
        self.refresh();
    }
}
pub fn open(s: &mut AppState) {
    open_group(s, false);
}
pub fn open_group(s: &mut AppState, female: bool) {
    body::open_eye(s);
    let mut study = Study {
        female,
        plane: 0,
        index: 0,
        selected: 0,
        opacity: 0.53,
        image: Pixels::new(),
    };
    study.centre();
    s.mri = Some(study);
    s.right_open = true;
}
fn edit(s: &mut AppState) -> &mut Study {
    s.mri.as_mut().unwrap()
}
pub fn panels(s: &AppState, r: &Study, m: &Metrics) -> (El, El, El) {
    let female = r.female;
    let [nx, ny, n] = r.size();
    let scale = ((m.main_h - 180.) / ny as f32).min(m.center_w / nx as f32);
    let (w, h) = (nx as f32 * scale, ny as f32 * scale);
    let mut left = col()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .padding(12.)
        .gap(9.)
        .child(body::system_picker(&s.body))
        .child(eyebrow("2  ·  EYE / ORBITAL MRI"))
        .child(button("Eye anatomy", false, body::open_eye))
        .child(button("3D MRI reconstruction", true, move |s| {
            body::mri_model(s, female)
        }))
        .child(button("3D connections", false, |s| body::connections(s, 0)))
        .child(block_title("AVERAGE T1 TEMPLATE"));
    for (female, title) in [
        (false, "Male · 594 subjects"),
        (true, "Female · 616 subjects"),
    ] {
        left = left.child(button(title, r.female == female, move |s| {
            let r = edit(s);
            r.female = female;
            r.centre();
        }));
    }
    left = left.child(para(
        "Right orbit · 1 mm voxels. These are population averages, not images of the patient.",
        10.5,
        PANEL_TEXT,
    ));
    let mut controls = row().gap(6.).flex_wrap();
    for (i, name) in ["Axial", "Coronal", "Sagittal"].iter().enumerate() {
        controls = controls.child(button(*name, i == r.plane, move |s| {
            let r = edit(s);
            r.plane = i;
            r.centre();
        }));
    }
    let image = el()
        .size(w, h)
        .pixels(&r.image)
        .on_wheel(|s: &mut AppState, e: WheelEvent, tx: &mut Tx| {
            let r = edit(s);
            r.slice(r.index as f32 + e.dy.signum());
            tx.instant();
            true
        })
        .on_drag(|s: &mut AppState, p: &mut Drag, _: &mut Tx| {
            if p.phase != Phase::Down {
                return;
            }
            let r = edit(s);
            let [nx, ny, _] = r.size();
            let (_, id) = r.sample(
                ((p.x / p.w * nx as f32) as usize).min(nx - 1),
                ((p.y / p.h * ny as f32) as usize).min(ny - 1),
            );
            r.selected = id;
            r.refresh();
        });
    let stage=el().w_full().h_full().fill(BG).child(col().absolute(m.center_x,14.).w(m.center_w).gap(10.)
        .child(controls)
        .child(txt(["Temporal ←  anterior ↑  → nasal","Temporal ←  superior ↑  → nasal","Anterior ←  superior ↑  → posterior"][r.plane],11.,550.,TEXT))
        .child(row().w_full().justify_center().child(image))
        .child(stepped_slider("mr-slice","Slice · scroll or drag",r.index as f32,0.,(n-1)as f32,
            format!("{} / {}",r.index+1,n),m.center_w,1.,|s|s.mri.as_ref().unwrap().index as f32,|s,x|edit(s).slice(x)))
        .child(para("Select a coloured region to isolate its label. Choose a tissue on the right to centre its largest section.",10.5,MUTED)));
    let mut legend = col()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .padding(12.)
        .gap(8.)
        .child(slider(
            "mr-opacity",
            "Overlay",
            r.opacity,
            0.,
            1.,
            format!("{:.0}%", 100. * r.opacity),
            m.right_w - 32.,
            |s| s.mri.as_ref().unwrap().opacity,
            |s, x| {
                let r = edit(s);
                r.opacity = x;
                r.refresh();
            },
        ))
        .child(button("All labels", r.selected == 0, |s| {
            let r = edit(s);
            r.selected = 0;
            r.refresh();
        }));
    for (i, &(name, c)) in TISSUES.iter().enumerate().skip(1) {
        legend = legend.child(
            row()
                .gap(8.)
                .center_y()
                .child(el().size(12., 12.).radius(6.).fill(Color::srgb(c)))
                .child(button(name, i == r.selected, move |s| {
                    let r = edit(s);
                    r.selected = i;
                    r.centre();
                })),
        );
    }
    legend=legend.child(rule_line()).child(eyebrow("MR-EYE · BARRANCO ET AL."))
        .child(para("Consensus segmentation, not a tracing of an individual. Fine layers, muscle insertions and tiny vessels cannot be resolved reliably at this scale.",10.3,PANEL_TEXT))
        .child(txt("Dataset and methods ↗",10.8,600.,GOLD).role("button").on_press(|_:&mut AppState,tx:&mut Tx|{let _=tx.open_url("https://zenodo.org/records/13325371");}));
    (
        flat_panel(
            m.left_x(),
            8.,
            m.left_w,
            m.panel_h(),
            "EXPLORE",
            None,
            None,
            left,
        ),
        stage,
        flat_panel(
            m.right_x(),
            8.,
            m.right_w,
            m.panel_h(),
            "MRI LABELS",
            None,
            None,
            legend,
        ),
    )
}

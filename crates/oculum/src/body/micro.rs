//! Illustrated teaching sections for structures smaller than the atlas meshes.
use super::*;
mod detail;
mod digestive;
mod ear;
mod kidney;
mod lung;

struct Diagram {
    shape: rune::Shape,
    time: f32,
    scale: f32,
    points: Vec<([f32; 2], String, String)>,
}
impl Diagram {
    fn take(&mut self) -> rune::Shape {
        std::mem::replace(&mut self.shape, rune::Shape::new())
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, ink: u32) {
        self.shape = self.take().line(
            a,
            b,
            (width * self.scale).max(0.55),
            rune::LineCap::Round,
            Color::srgb(ink),
        );
    }
    fn path(&mut self, pts: &[[f32; 2]], width: f32, ink: u32) {
        self.shape = self
            .take()
            .stroke(pts, (width * self.scale).max(0.55), Color::srgb(ink));
    }
    fn ellipse(&mut self, [x, y]: [f32; 2], [rx, ry]: [f32; 2], ink: u32) {
        let n = ((rx.max(ry) * self.scale).sqrt() * 5.).clamp(10., 64.) as usize;
        let pts = (0..n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / n as f32;
                [x + rx * a.cos(), y + ry * a.sin()]
            })
            .collect::<Vec<_>>();
        self.shape = self.take().fill(pts, Color::srgb(ink));
    }
    fn rect(&mut self, bounds: [f32; 4], radius: f32, ink: u32) {
        self.shape = self.take().rounded_rect(bounds, radius, Color::srgb(ink));
    }
    fn point(&mut self, p: [f32; 2], name: impl Into<String>, note: impl Into<String>) {
        self.points.push((p, name.into(), note.into()));
    }
}

#[derive(Default)]
pub(super) struct Study {
    pub active: bool,
    group: usize,
    page: usize,
    selected: usize,
    time: f32,
    paused: bool,
    hide: bool,
}
const GROUPS: [&str; 7] = [
    "Tooth structure",
    "Heart",
    "Ear and hearing",
    "Lobule and alveolus",
    "Intestinal wall",
    "Hepatic lobule",
    "Kidney structure",
];
fn pages(g: usize) -> &'static [&'static str] {
    match g {
        0 => &detail::PAGES[..2],
        1 => &detail::PAGES[2..],
        2 => ear::PAGES,
        3 => lung::PAGES,
        4 => &digestive::PAGES[..4],
        5 => &digestive::PAGES[4..],
        _ => kidney::PAGES,
    }
}
fn diagram(m: &Study, scale: f32) -> Diagram {
    let mut d = Diagram {
        time: m.time,
        shape: rune::Shape::new().view_box(640., 420.),
        scale,
        points: vec![],
    };
    match m.group {
        0 => detail::draw(m.page, &mut d),
        1 => detail::draw(2, &mut d),
        2 => ear::draw(m.page, &mut d),
        3 => lung::draw(m.page, &mut d),
        4 => digestive::draw(m.page, &mut d),
        5 => digestive::draw(m.page + 4, &mut d),
        _ => kidney::draw(m.page, &mut d),
    }
    d
}
pub(super) fn open(s: &mut AppState, group: usize, page: usize) {
    s.body.micro = Study {
        active: true,
        group,
        page,
        ..Default::default()
    };
    s.body.phone = phone::Sheet::None;
    s.body.other = false;
    s.body.hover = None;
}
pub(super) fn links(title: &str) -> Option<El> {
    let group = GROUPS.iter().position(|&s| s == title)?;
    let mut choices = row().w_full().flex_wrap().gap(4.);
    for (i, &name) in pages(group).iter().enumerate() {
        choices = choices.child(
            chip(name, false, move |s| open(s, group, i))
                .px(7.)
                .h(30.)
                .radius(8.),
        );
    }
    Some(
        col()
            .w_full()
            .gap(6.)
            .child(eyebrow("ILLUSTRATED SECTIONS"))
            .child(choices),
    )
}
pub(super) fn advance(b: &mut Body, t: f64, tx: &mut Tx) -> bool {
    let dt = (t - b.last_frame).clamp(0., 0.12) as f32;
    b.last_frame = t;
    if b.micro.paused {
        return false;
    }
    b.micro.time += dt;
    tx.wake_after(std::time::Duration::from_millis(40));
    true
}
pub(super) fn view(b: &Body, w: f32, h: f32) -> El {
    let m = &b.micro;
    let choices = pages(m.group);
    let wide = w >= 840.;
    let max_w = if wide { w - 356. } else { w - 24. };
    let max_h = if wide {
        h - 126.
    } else {
        (h * 0.39).min(h - 210.)
    };
    let scale = (max_w / 640.).min(max_h / 420.).max(0.1);
    let (dw, dh) = (640. * scale, 420. * scale);
    let d = diagram(m, scale);
    let x = 12. + (max_w - dw) * 0.5;
    let y = if wide { 98. + (max_h - dh) * 0.5 } else { 101. };
    let g = m.group;
    let n = choices.len();
    let prev = (m.page + n - 1) % n;
    let next = (m.page + 1) % n;
    let mut header = row()
        .absolute(12., 9.)
        .w(w - 24.)
        .gap(6.)
        .center_y()
        .child(chip("‹ Explore", false, |s| s.body.micro.active = false))
        .child(el().grow(1.));
    if n > 1 {
        header = header
            .child(chip("‹", false, move |s| open(s, g, prev)).label("Previous section"))
            .child(txt(format!("{} / {}", m.page + 1, n), 11., 600., TEXT))
            .child(chip("›", false, move |s| open(s, g, next)).label("Next section"));
    }
    header = header.child(chip(
        if m.paused { "Play" } else { "Pause" },
        !m.paused,
        |s| s.body.micro.paused = !s.body.micro.paused,
    ));
    let mut stage = el()
        .size(w, h)
        .fill(BG)
        .child(header)
        .child(
            col()
                .absolute(14., 53.)
                .w(w - 28.)
                .gap(3.)
                .child(eyebrow(format!(
                    "{}  ·  ILLUSTRATION",
                    GROUPS[g].to_uppercase()
                )))
                .child(txt(choices[m.page], 15., 650., TEXT).w_full().wrap()),
        )
        .child(rune::canvas(d.shape).absolute(x, y).size(dw, dh));
    let mut list = col().w_full().gap(7.);
    let select = |i| {
        move |s: &mut AppState| {
            s.body.micro.selected = i;
            s.body.micro.hide = false;
        }
    };
    for (i, (p, name, _)) in d.points.iter().enumerate() {
        let active = i == m.selected;
        if !m.hide {
            stage = stage.child(
                el().absolute(x + p[0] * scale - 14., y + p[1] * scale - 14.)
                    .size(28., 28.)
                    .center()
                    .focusable(true)
                    .role("button")
                    .label(name.as_str())
                    .on_press(select(i))
                    .child(
                        el().size(21., 21.)
                            .center()
                            .radius(11.)
                            .fill(if active { GOLD } else { PANEL })
                            .border(1., GOLD)
                            .child(txt(
                                (i + 1).to_string(),
                                10.,
                                700.,
                                if active { BG } else { TEXT },
                            )),
                    ),
            );
        }
        list = list.child(
            row()
                .w_full()
                .min_h(36.)
                .padding(8.)
                .radius(8.)
                .gap(7.)
                .center_y()
                .role("button")
                .label(name.as_str())
                .focusable(true)
                .on_press(select(i))
                .fill(if active { ACCENT_DIM } else { CARD })
                .hover_fill(CARD_HI)
                .child(txt(format!("{}", i + 1), 11., 700., GOLD))
                .child(txt(name, 11.8, 550., TEXT).grow(1.).min_w(0.).wrap()),
        );
    }
    let (px, py, pw) = if wide {
        (w - 328., 99., 316.)
    } else {
        (12., y + dh + 10., w - 24.)
    };
    let (_, label, description) = &d.points[m.selected];
    let panel = col()
        .absolute(px, py)
        .size(pw, h - py - 10.)
        .padding(13.)
        .gap(9.)
        .fill(PANEL)
        .radius(15.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(
            row()
                .w_full()
                .center_y()
                .gap(7.)
                .child(txt(label, 14., 650., GOLD).grow(1.).min_w(0.).wrap())
                .child(
                    chip(if m.hide { "Show" } else { "Hide" }, false, |s| {
                        s.body.micro.hide = !s.body.micro.hide
                    })
                    .label("Toggle markers"),
                ),
        )
        .child(para(description, 12., TEXT))
        .child(list)
        .child(rule_line())
        .child(eyebrow("MORE SECTIONS"));
    let mut groups = row().w_full().flex_wrap().gap(5.);
    for (j, &title) in GROUPS.iter().enumerate() {
        groups = groups.child(chip(title, g == j, move |s| open(s, j, 0)));
    }
    stage.child(scrollable(
        format!("micro-{g}-{}-{}", m.page, m.selected),
        panel.child(groups),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_section_has_in_frame_targets() {
        let mut count = 0;
        for g in 0..GROUPS.len() {
            for page in 0..pages(g).len() {
                count += 1;
                let d = diagram(
                    &Study {
                        group: g,
                        page,
                        ..Default::default()
                    },
                    0.5,
                );
                assert!(d.points.len() >= 3, "{}", pages(g)[page]);
                for ([x, y], title, note) in d.points {
                    assert!(
                        (0.0..640.).contains(&x) && (0.0..420.).contains(&y) && !note.is_empty(),
                        "{title}"
                    );
                }
            }
        }
        assert_eq!(count, 40);
    }
}

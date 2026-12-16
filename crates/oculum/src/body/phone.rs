use super::*;
#[derive(Default, Copy, Clone, PartialEq)]
pub(super) enum Sheet {
    #[default]
    None,
    Systems,
    Tools,
    Detail,
    Library,
    Imaging,
    More,
    Movement,
    Quiz,
    List,
}
fn tab(label: &'static str, tab: Sheet, current: Sheet) -> El {
    let active = current == tab;
    el().role("button")
        .label(label)
        .focusable(true)
        .grow(1.)
        .center()
        .h(48.)
        .child(txt(label, 10.2, 600., if active { TEXT } else { MUTED }))
        .border_sides(
            [2., 0., 0., 0.],
            if active { GOLD } else { Color::TRANSPARENT },
        )
        .on_press(move |s: &mut AppState| s.body.phone = if active { Sheet::None } else { tab })
}
pub(super) fn view(mut root: El, s: &AppState, w: f32, h: f32) -> El {
    let b = &s.body;
    let mode = b.phone;
    let height = h - 54.;
    root = root.child(
        row()
            .absolute(0., 0.)
            .h(54.)
            .w_full()
            .center_y()
            .px(10.)
            .gap(6.)
            .child(
                el().size(21., 21.)
                    .radius(11.)
                    .border(2., TEXT)
                    .center()
                    .role("button")
                    .label("Home")
                    .child(el().size(8., 8.).radius(4.).fill(GOLD))
                    .on_press(|s: &mut AppState| s.body.load_system(0)),
            )
            .child(el().grow(1.))
            .child(
                row()
                    .padding(4.)
                    .radius(22.)
                    .fill(glass())
                    .border(1., BORDER)
                    .child(chip("3D view", b.plane == 0, |s| {
                        s.body.plane = 0;
                        s.body.phone = Sheet::None;
                    }))
                    .child(chip("Slice view", b.plane != 0, |s| {
                        s.body.plane = 2;
                        s.body.cut = 0.;
                        s.body.phone = Sheet::None;
                    })),
            )
            .child(el().grow(1.))
            .child(
                chip(if s.sound { "♫" } else { "×" }, false, |s| {
                    s.sound = !s.sound
                })
                .label("Toggle sound"),
            ),
    );
    if b.plane != 0 {
        let mut planes = row().absolute(0., 55.).w_full().justify_center().gap(4.);
        for (i, name) in [(2, "Axial"), (3, "Coronal"), (1, "Sagittal")] {
            planes = planes.child(chip(name, b.plane.abs() == i, move |s| {
                s.body.plane = i;
                s.body.cut = 0.;
            }));
        }
        let len = height - 174.;
        let axis = b.plane.unsigned_abs() as usize - 1;
        let mm = b
            .visible()
            .into_iter()
            .map(|id| {
                let p = &catalog().parts[id];
                (p.bounds[0][axis] - b.pivot[axis])
                    .abs()
                    .max((p.bounds[1][axis] - b.pivot[axis]).abs())
                    * 1000.
            })
            .fold(1., f32::max)
            .ceil()
            .max(b.cut.abs());
        let y = (len - 36.) * (0.5 - 0.5 * b.cut / mm);
        root = root
            .child(planes)
            .child(
                el().absolute(w - 52., 100.)
                    .size(42., len)
                    .radius(21.)
                    .fill(glass())
                    .role("slider")
                    .label("Slice position")
                    .range_value(b.cut as f64, -(mm as f64), mm as f64)
                    .range_step(0.1)
                    .on_step(move |s: &mut AppState, n, _| {
                        s.body.cut = (s.body.cut + 0.1 * n as f32).clamp(-mm, mm)
                    })
                    .child(
                        el().absolute(19., 15.)
                            .size(4., len - 30.)
                            .radius(2.)
                            .fill(BORDER_HI),
                    )
                    .child(
                        el().absolute(5., y + 2.)
                            .size(32., 32.)
                            .radius(16.)
                            .fill(GOLD),
                    )
                    .on_drag(move |s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
                        s.body.cut = mm * (1. - 2. * ((d.y - 18.) / (d.h - 36.)).clamp(0., 1.));
                        tx.instant();
                    }),
            )
            .child(
                txt(format!("{:+.1} mm", b.cut), 10., 650., TEXT)
                    .absolute(w - 138., y + 106.)
                    .padding(5.)
                    .fill(BG)
                    .radius(6.),
            );
    }
    let contextual = if b.question.is_some() {
        Some(("Quiz", Sheet::Quiz))
    } else if b.muscle.motion.is_some() {
        Some(("Movement", Sheet::Movement))
    } else if b.selected.is_some() {
        Some(("Inspect", Sheet::Detail))
    } else {
        None
    };
    let mut shortcuts = row()
        .absolute(10., height - 52.)
        .w(w - 20.)
        .gap(5.)
        .center_y()
        .child(chip("Systems", false, |s| s.body.phone = Sheet::Systems))
        .child(el().grow(1.));
    if let Some((name, target)) = contextual {
        shortcuts = shortcuts.child(chip(name, false, move |s| s.body.phone = target));
    }
    shortcuts =
        shortcuts.child(chip("Tools", false, |s| s.body.phone = Sheet::Tools).label("Scene tools"));
    root = root.child(shortcuts);
    let mut tools = row().w_full().flex_wrap().gap(7.);
    for (i, name) in ["Front", "Side", "Back"].iter().enumerate() {
        tools = tools.child(chip(*name, false, move |s| {
            s.body.fly(0.);
            s.body.angles = [i as f32 * 1.5707964, 0.];
            s.body.phone = Sheet::None;
        }));
    }
    tools = tools
        .child(chip("−", false, |s| {
            s.body.half = (s.body.half * 1.25).min(3.)
        }))
        .child(chip("+", false, |s| {
            s.body.half = (s.body.half / 1.25).max(0.002)
        }))
        .child(chip("Fit", false, |s| {
            s.body.load_system(s.body.system);
            s.body.phone = Sheet::None;
        }))
        .child(chip("Flip slice", false, |s| s.body.plane *= -1))
        .child(chip("Dissect", s.dissect, |s| {
            s.dissect = !s.dissect;
            s.body.phone = Sheet::None;
        }))
        .child(chip("Structures", false, |s| s.body.phone = Sheet::List))
        .child(chip(
            ["Realistic", "Textbook", "Ivory"][b.style],
            false,
            |s| s.body.style = (s.body.style + 1) % 3,
        ));
    let contents = match mode {
        Sheet::None => None,
        Sheet::Systems => Some(explore(s)),
        Sheet::Detail => b.selected.map(|i| details(b, i)),
        Sheet::Tools => Some(tools),
        Sheet::Library | Sheet::Imaging => Some(resources(mode == Sheet::Imaging)),
        Sheet::List => Some(structure_list(b)),
        Sheet::Quiz => b.question.map(|i| quiz(b, i)),
        Sheet::Movement => b.muscle.motion.map(|_| muscles::controller(b)),
        Sheet::More => Some(
            col()
                .w_full()
                .gap(9.)
                .child(chip("Quiz", false, |s| {
                    s.body.quiz(0);
                    s.body.phone = Sheet::Quiz;
                }))
                .child(chip("Scene tools", false, |s| s.body.phone = Sheet::Tools))
                .child(chip("Layers", false, |s| {
                    s.body.layers = true;
                    s.body.phone = Sheet::Systems;
                }))
                .child(chip("Eye", false, open_eye)),
        ),
    };
    if let Some(content) = contents {
        let size = match mode {
            Sheet::Tools | Sheet::More => 219.,
            Sheet::Detail | Sheet::Quiz => height * 0.57,
            _ => height - 65.,
        };
        root = root
            .child(
                el().absolute(0., 0.)
                    .size(w, height)
                    .fill(BG.alpha(0.2))
                    .on_press(|s: &mut AppState| s.body.phone = Sheet::None),
            )
            .child(sheet(
                6.,
                height - size - 3.,
                w - 12.,
                size,
                col()
                    .w_full()
                    .gap(7.)
                    .child(
                        row()
                            .w_full()
                            .justify_end()
                            .child(button("Done", false, |s| s.body.phone = Sheet::None)),
                    )
                    .child(content),
            ));
    }
    root.child(
        row()
            .absolute(0., height)
            .w_full()
            .h(54.)
            .center_y()
            .fill(PANEL)
            .child(tab("Explore", Sheet::None, mode))
            .child(tab("Imaging", Sheet::Imaging, mode))
            .child(tab("Library", Sheet::Library, mode))
            .child(tab("Other", Sheet::More, mode))
            .child(
                el().role("button")
                    .label("Eye")
                    .grow(1.)
                    .h(48.)
                    .center()
                    .child(txt("Eye", 10.6, 650., GOLD))
                    .on_press(open_eye),
            ),
    )
}

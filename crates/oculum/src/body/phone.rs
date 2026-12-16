use super::*;
use rune::{Icon, icon};

#[derive(Default, Copy, Clone, PartialEq, Debug)]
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
    Layers,
    Compare,
}

macro_rules! outline {
    ($name:ident, $path:literal) => {
        static $name: Icon = Icon {
            name: concat!("body-phone-", stringify!($name)),
            view: 24.,
            body: concat!(
                r#"<path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d=""#,
                $path, r#""/>"#
            ),
        };
    };
}
outline!(
    BONE,
    "M5 16L16 5C15 1 20 1 20 4C23 4 23 9 19 8L8 19C9 23 4 23 4 20C1 20 1 15 5 16Z"
);
outline!(CUBE, "M12 2L21 7V17L12 22L3 17V7ZM3 7L12 12L21 7M12 12V22");
outline!(
    SCAN,
    "M7 3H17Q21 3 21 7V17Q21 21 17 21H7Q3 21 3 17V7Q3 3 7 3ZM12 6V18M6 12H18M12 6A5 6 0 1 0 12 18A5 6 0 1 0 12 6"
);
outline!(
    BOOKS,
    "M2 4H6V21H2ZM8 4H12V21H8ZM14 5L18 4L22 20L18 21ZM2 9H6M8 16H12"
);
outline!(DOTS, "M4 12h2M5 11v2M11 12h2M12 11v2M18 12h2M19 11v2");
outline!(
    EYE,
    "M2 12Q12 -3 22 12Q12 27 2 12ZM12 9A3 3 0 1 0 12 15A3 3 0 1 0 12 9"
);
outline!(
    STACK,
    "M2 8L12 3L22 8L12 13ZM2 12L12 17L22 12M2 16L12 21L22 16"
);
outline!(
    TOOLS,
    "M3 3H10V10H3ZM14 3H21V10H14ZM3 14H10V21H3ZM17 14A3 3 0 1 0 17 20A3 3 0 1 0 17 14M19 19L22 22"
);
outline!(CLOSE, "M5 5L19 19M5 19L19 5");
outline!(
    SOUND,
    "M3 9H7L12 5V19L7 15H3ZM16 9Q19 12 16 15M19 6Q25 12 19 18"
);
outline!(MUTE, "M3 9H7L12 5V19L7 15H3ZM16 10L21 15M21 10L16 15");
outline!(
    STYLE,
    "M12 8A4 4 0 1 0 12 16A4 4 0 1 0 12 8M12 2V4M12 20V22M2 12H4M20 12H22M5 5L6 6M18 18L19 19M5 19L6 18M18 6L19 5"
);
outline!(UP, "M6 15L12 9L18 15");
outline!(DOWN, "M6 9L12 15L18 9");
outline!(LIST, "M4 6H5M4 12H5M4 18H5M9 6H21M9 12H21M9 18H21");
outline!(SEARCH, "M10 3A7 7 0 1 0 10 17A7 7 0 1 0 10 3M15 15L21 21");
outline!(CUT, "M3 21L6 14L18 2L22 6L10 18ZM6 14L10 18M14 21H22");
outline!(
    FIT,
    "M3 9V3H9M15 3H21V9M21 15V21H15M9 21H3V15M12 8A4 4 0 1 0 12 16A4 4 0 1 0 12 8"
);

outline!(
    PAIR,
    "M9 6A6 6 0 1 0 9 18A6 6 0 1 0 9 6M15 6A6 6 0 1 0 15 18A6 6 0 1 0 15 6"
);

// Shared panels also dismiss themselves through the desktop visibility flags.
fn current(b: &Body) -> Sheet {
    match b.phone {
        Sheet::Systems if !b.left => Sheet::None,
        Sheet::Library | Sheet::Imaging if !b.resources => Sheet::None,
        Sheet::List if !b.listing => Sheet::None,
        Sheet::Compare if !b.compare_mode => Sheet::None,
        Sheet::Detail if b.selected.is_none() => Sheet::None,
        Sheet::Quiz if b.question.is_none() => Sheet::None,
        Sheet::Movement if b.muscle.motion.is_none() => Sheet::None,
        mode => mode,
    }
}

fn open(s: &mut AppState, mode: Sheet) {
    if mode == Sheet::Quiz && s.body.question.is_none() {
        learning::open(s);
        return;
    }
    let b = &mut s.body;
    b.phone = mode;
    b.resources = matches!(mode, Sheet::Library | Sheet::Imaging);
    b.imaging = mode == Sheet::Imaging;
    b.listing = mode == Sheet::List;
    b.adding = false;
    if mode == Sheet::Compare && !b.compare_mode {
        compare::toggle(b);
    }
    if matches!(mode, Sheet::List | Sheet::Systems) {
        b.page = 0;
    }
    if mode == Sheet::Systems {
        b.left = true;
        b.search = TextEdit::new("");
    }
}

fn dismiss(s: &mut AppState) {
    open(s, Sheet::None);
}

fn target(label: &'static str, action: impl Fn(&mut AppState) + 'static) -> El {
    row()
        .role("button")
        .label(label)
        .focusable(true)
        .center()
        .h(44.)
        .radius(22.)
        .press_fill(CARD_HI)
        .on_press(action)
}

fn nav(mode: Sheet, w: f32, y: f32) -> El {
    let mut bar = row()
        .absolute(0., y)
        .w_full()
        .h(56.)
        .px(5.)
        .center_y()
        .fill(INSET)
        .border_sides([1., 0., 0., 0.], BORDER);
    for (label, glyph, page) in [
        ("Explore", &CUBE, Sheet::None),
        ("Imaging", &SCAN, Sheet::Imaging),
        ("Library", &BOOKS, Sheet::Library),
        ("Other", &DOTS, Sheet::More),
    ] {
        let active = match page {
            Sheet::None => !matches!(mode, Sheet::Library | Sheet::Imaging | Sheet::More),
            Sheet::More => matches!(mode, Sheet::More | Sheet::Library),
            Sheet::Library => false,
            _ => page == mode,
        };
        bar = bar.child(tab(label, glyph, active, w, move |s| {
            if page == Sheet::Library {
                library::open(s);
                return;
            }
            let next = match (page, mode) {
                (Sheet::None, Sheet::None) => Sheet::Systems,
                _ if page == mode => Sheet::None,
                _ => page,
            };
            open(s, next);
        }));
    }
    bar.child(tab("Eye", &EYE, false, w, open_eye))
}

fn tab(
    label: &'static str,
    glyph: &'static Icon,
    active: bool,
    w: f32,
    action: impl Fn(&mut AppState) + 'static,
) -> El {
    let ink = if active { TEXT } else { DIM };
    target(label, action)
        .w((w - 10.) / 5.)
        .h(54.)
        .radius(10.)
        .child(
            col()
                .center()
                .gap(3.)
                .child(icon(glyph, 20.).color(ink))
                .child(txt(label, 9.3, 600., ink)),
        )
}

fn segment(
    name: &'static str,
    active: bool,
    tint: Color,
    action: impl Fn(&mut AppState) + 'static,
) -> El {
    target(name, action).child(
        el().h(36.)
            .px(10.)
            .center()
            .radius(18.)
            .fill(if active { tint } else { Color::TRANSPARENT })
            .child(txt(name, 9.8, 600., if active { BG } else { MUTED })),
    )
}

fn header(s: &AppState) -> El {
    let slice = s.body.plane != 0;
    let mut bar = row()
        .absolute(0., 5.)
        .w_full()
        .center_y()
        .pr(4.)
        .child(
            target("Home", |s| {
                show_body(s);
                s.body.load_system(0);
                s.body.plane = 0;
            })
            .w(44.)
            .child(icon(&BONE, 19.).color(TEXT)),
        )
        .child(el().grow(1.))
        .child(
            row()
                .px(4.)
                .radius(23.)
                .fill(PANEL_HEAD)
                .border(1., BORDER)
                .child(segment("3D view", !slice, TEXT, |s| s.body.plane = 0))
                .child(segment("Slice view", slice, TEXT, |s| {
                    if s.body.plane == 0 {
                        slice::set(&mut s.body, 2);
                    }
                })),
        )
        .child(el().grow(1.));
    for (name, glyph, action) in [
        (
            "Cycle model style",
            &STYLE,
            (|s: &mut AppState| s.body.style = (s.body.style + 1) % 3) as fn(&mut AppState),
        ),
        ("Toggle sound", if s.sound { &SOUND } else { &MUTE }, |s| {
            s.sound = !s.sound;
            if s.sound {
                crate::picking::tick();
            }
        }),
    ] {
        bar = bar.child(
            target(name, action).w(44.).child(
                el().size(36., 36.)
                    .radius(18.)
                    .center()
                    .fill(INSET)
                    .border(1., BORDER)
                    .child(icon(glyph, 18.).color(TEXT)),
            ),
        );
    }
    bar
}

fn scene_controls(b: &Body, w: f32) -> El {
    let title = if b.orbit {
        "Orbit"
    } else {
        SYSTEMS[b.system].0
    };
    let tint = if b.system == 1 {
        Color::srgb(LAYERS[1].2)
    } else {
        GOLD
    };
    let mut list = target("Structures", |s| open(s, Sheet::List))
        .px(9.)
        .min_w(44.)
        .gap(4.)
        .fill(CARD)
        .child(icon(&LIST, 16.).color(TEXT));
    if w >= 360. || title.len() <= 12 {
        list = list.child(txt(b.visible().len().to_string(), 9.5, 600., TEXT));
    }
    row()
        .absolute(12., 59.)
        .w(w - 24.)
        .h(54.)
        .px(5.)
        .gap(4.)
        .center_y()
        .radius(27.)
        .fill(PANEL_HEAD.alpha(0.94))
        .border(1., BORDER)
        .child(
            target(title, |s| open(s, Sheet::Layers))
                .grow(1.)
                .min_w(0.)
                .gap(5.)
                .fill(tint.alpha(0.16))
                .border(1., tint.alpha(0.55))
                .child(el().size(9., 9.).radius(5.).fill(tint))
                .child(txt(title, 10.8, 600., TEXT))
                .child(icon(&DOWN, 14.).color(MUTED)),
        )
        .child(
            target("Add to scene", add_to_scene)
                .w(44.)
                .fill(ACCENT_DIM)
                .child(icon(&SEARCH, 17.).color(GOLD)),
        )
        .child(
            target("Compare", |s| open(s, Sheet::Compare))
                .w(44.)
                .fill(if b.compare_mode { ACCENT_DIM } else { CARD })
                .child(icon(&PAIR, 18.).color(TEXT)),
        )
        .child(list)
}

fn add_to_scene(s: &mut AppState) {
    open(s, Sheet::Systems);
    s.body.adding = true;
}

fn slice_controls(root: El, b: &Body, w: f32, bottom: f32) -> El {
    let mut planes = row().px(5.).radius(23.).fill(PANEL_HEAD).border(1., BORDER);
    for (i, name) in [(2, "Axial"), (3, "Coronal"), (1, "Sagittal")] {
        planes = planes.child(segment(name, b.plane.abs() == i, GOLD, move |s| {
            slice::set(&mut s.body, i);
        }));
    }
    let root = root.child(
        row()
            .absolute(0., 58.)
            .w_full()
            .justify_center()
            .child(planes),
    );
    let len = bottom - 108.;
    if len < 140. {
        return root;
    }
    let axis = b.plane.unsigned_abs() as usize - 1;
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for id in b.visible() {
        let bounds = &catalog().parts[id].bounds;
        lo = lo.min(((bounds[0][axis] - b.pivot[axis]) * 1000.).floor());
        hi = hi.max(((bounds[1][axis] - b.pivot[axis]) * 1000.).ceil());
    }
    if hi <= lo {
        (lo, hi) = (-1., 1.);
    }
    let cut = b.cut.clamp(lo, hi);
    let travel = len - 132.;
    let y = travel * ((hi - cut) / (hi - lo));
    let mut slider = el()
        .absolute(2., 46.)
        .size(48., travel + 40.)
        .role("slider")
        .focusable(true)
        .label("Slice position")
        .range_value(cut as f64, lo as f64, hi as f64)
        .range_step(0.1)
        .on_step(move |s: &mut AppState, n, _| slice::step(&mut s.body, 0.1 * n as f32))
        .on_drag(move |s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
            if matches!(d.phase, Phase::Down) {
                d.data = s.body.cut;
            }
            if d.cancelled() {
                s.body.cut = d.data;
                return;
            }
            let value = hi - (hi - lo) * ((d.y - 20.) / travel).clamp(0., 1.);
            s.body.cut = (value * 10.).round() * 0.1;
            tx.instant();
        });
    for i in 0..=10 {
        slider = slider.child(
            el().absolute(13., 20. + travel * i as f32 / 10.)
                .size(22., 1.)
                .fill(BORDER_HI),
        );
    }
    slider = slider
        .child(
            el().absolute(20., 20.)
                .size(8., travel)
                .radius(4.)
                .fill(BORDER),
        )
        .child(
            el().absolute(20., 20. + y)
                .size(8., travel - y)
                .radius(4.)
                .fill(GOLD.alpha(0.36)),
        )
        .child(
            el().absolute(4., y)
                .size(40., 40.)
                .radius(20.)
                .fill(GOLD)
                .border(3., BG),
        );
    let mut rail = el()
        .absolute(w - 60., 108.)
        .size(52., len)
        .radius(26.)
        .fill(PANEL.alpha(0.94))
        .border(1., BORDER)
        .child(slider);
    for (label, glyph, top, step) in [
        ("Raise slice", &UP, 2., 1.),
        ("Lower slice", &DOWN, len - 46., -1.),
    ] {
        rail = rail.child(
            target(label, move |s| slice::step(&mut s.body, step))
                .absolute(4., top)
                .w(44.)
                .fill(CARD)
                .child(icon(glyph, 18.).color(TEXT)),
        );
    }
    let label = if axis == 1 && !b.orbit {
        format!("{:.1} cm from the floor", b.pivot[1] * 100. + cut * 0.1)
    } else {
        format!("{cut:+.1} mm")
    };
    root.child(rail).child(
        row()
            .absolute(w - 232., 158. + y)
            .w(170.)
            .justify_end()
            .child(
                txt(label, 10.4, 650., TEXT)
                    .padding(8.)
                    .radius(8.)
                    .fill(PANEL)
                    .border(1., GOLD.alpha(0.4)),
            ),
    )
}

fn shortcuts(s: &AppState, w: f32, y: f32, tools: bool) -> El {
    let b = &s.body;
    let context = if b.question.is_some() {
        Some(("Quiz", Sheet::Quiz))
    } else if b.compare_mode {
        Some(("Compare", Sheet::Compare))
    } else if b.muscle.motion.is_some() {
        Some(("Movement", Sheet::Movement))
    } else if b.selected.is_some() {
        Some(("Inspect", Sheet::Detail))
    } else {
        None
    };
    let mut bar = row()
        .absolute(10., y)
        .w(w - 20.)
        .center_y()
        .child(
            target("Systems", |s| open(s, Sheet::Systems))
                .px(12.)
                .gap(6.)
                .fill(INSET)
                .border(1., BORDER)
                .child(icon(&STACK, 17.).color(TEXT))
                .child(txt("Systems", 10.4, 550., TEXT)),
        )
        .child(el().grow(1.));
    if s.dissect {
        bar = bar.child(
            target("Stop dissecting", |s| s.dissect = false)
                .px(12.)
                .fill(GOLD)
                .child(txt("End dissection", 10., 600., BG)),
        );
    } else if let Some((label, page)) = context {
        bar = bar.child(
            target(label, move |s| open(s, page))
                .px(12.)
                .fill(PANEL)
                .border(1., BORDER)
                .child(txt(label, 10.4, 600., TEXT)),
        );
    }
    bar.child(el().grow(1.)).child(
        target("Scene tools", move |s| {
            open(s, if tools { Sheet::None } else { Sheet::Tools })
        })
        .size(46., 46.)
        .radius(23.)
        .fill(INSET)
        .border(1., if tools { GOLD } else { BORDER })
        .child(
            icon(if tools { &CLOSE } else { &TOOLS }, 22.).color(if tools { GOLD } else { TEXT }),
        ),
    )
}

fn item(label: &'static str, glyph: &'static Icon, action: impl Fn(&mut AppState) + 'static) -> El {
    target(label, action)
        .w_full()
        .justify_start()
        .px(14.)
        .gap(12.)
        .radius(12.)
        .hover_fill(CARD)
        .child(icon(glyph, 18.).color(MUTED))
        .child(txt(label, 11.4, 600., TEXT))
}

fn tools(s: &AppState) -> El {
    let mut menu = col()
        .w_full()
        .child(item(
            if s.dissect {
                "Stop dissecting"
            } else {
                "Dissect"
            },
            &CUT,
            |s| {
                s.body.question = None;
                if s.body.compare_mode {
                    compare::toggle(&mut s.body);
                }
                s.dissect = !s.dissect;
                dismiss(s);
            },
        ))
        .child(item("Recentre on the front view", &FIT, |s| {
            let ids = s.body.visible();
            if !ids.is_empty() {
                s.body.focus(&ids);
            }
            s.body.angles = [0.; 2];
            dismiss(s);
        }))
        .child(item("Structures", &LIST, |s| open(s, Sheet::List)));
    if s.body.plane != 0 {
        menu = menu.child(item("Flip slice", &SCAN, |s| {
            s.body.plane *= -1;
            dismiss(s);
        }));
    }
    if !s.body.hidden.is_empty() {
        menu = menu.child(item("Undo removal", &EYE, |s| {
            if let Some(id) = s.body.hidden.pop() {
                if let Some(group) = &mut s.body.only {
                    group.push(id);
                }
            }
        }));
    }
    menu.child(item("Add to scene", &SEARCH, add_to_scene).fill(ACCENT_DIM))
}

fn more() -> El {
    let mut views = row().w_full().gap(4.);
    for (i, label) in ["Front", "Side", "Back"].into_iter().enumerate() {
        views = views.child(
            target(label, move |s| {
                s.body.fly(0.);
                s.body.angles = [i as f32 * std::f32::consts::FRAC_PI_2, 0.];
                dismiss(s);
            })
            .grow(1.)
            .fill(CARD)
            .child(txt(label, 10.5, 600., TEXT)),
        );
    }
    let mut zoom = row().w_full().gap(4.);
    for (label, factor) in [("Zoom out", 1.25), ("Zoom in", 0.8)] {
        zoom = zoom.child(
            target(label, move |s| {
                s.body.interrupt();
                s.body.half = (s.body.half * factor).clamp(0.002, 3.);
            })
            .grow(1.)
            .fill(CARD)
            .child(txt(label, 10.5, 600., TEXT)),
        );
    }
    col()
        .w_full()
        .gap(4.)
        .child(menu::more())
        .child(rule_line())
        .child(item("Layers", &STACK, |s| open(s, Sheet::Layers)))
        .child(item("Scene tools", &TOOLS, |s| open(s, Sheet::Tools)))
        .child(views)
        .child(zoom)
}

fn drawer(mode: Sheet, content: El, w: f32, bottom: f32, b: &Body) -> El {
    let popup = mode == Sheet::Tools;
    let width = if popup { (w - 20.).min(280.) } else { w - 16. };
    let height = match mode {
        Sheet::Tools => {
            192. + 44. * (usize::from(b.plane != 0) + usize::from(!b.hidden.is_empty())) as f32
        }
        Sheet::Detail | Sheet::Movement => bottom * 0.56,
        _ => bottom * 0.73,
    }
    .min(bottom - 8.);
    let mut panel = col()
        .absolute(if popup { w - width - 10. } else { 8. }, bottom - height)
        .size(width, height)
        .radius(19.)
        .clip_rounded(19.)
        .fill(PANEL_HEAD.alpha(if popup { 0.97 } else { 0.87 }))
        .border(1., BORDER)
        .shadow(6., 22., BG.alpha(0.42));
    if !popup {
        panel = panel.child(
            target("Close drawer", dismiss)
                .w_full()
                .min_h(44.)
                .child(el().size(38., 5.).radius(3.).fill(DIM))
                .on_drag(|s: &mut AppState, d: &mut Drag, _: &mut Tx| {
                    if matches!(d.phase, Phase::Up) && !d.cancelled() && d.dy > 24. {
                        dismiss(s);
                    }
                }),
        );
    }
    panel.child(scrollable(
        format!("drawer-{mode:?}"),
        col()
            .key(format!("phone-{mode:?}"))
            .grow(1.)
            .min_h(0.)
            .w_full()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .px(if popup { 6. } else { 12. })
            .pt(if popup { 8. } else { 0. })
            .pb(if popup { 8. } else { 12. })
            .child(content),
    ))
}

pub(super) fn view(mut root: El, s: &AppState, w: f32, h: f32) -> El {
    let b = &s.body;
    let mode = current(b);
    let bottom = h - 56.;
    let shortcuts_y = bottom - 54.;
    root = root.child(header(s));
    if b.plane != 0 {
        root = slice_controls(root, b, w, shortcuts_y - 8.);
    } else if b.system != 0 || b.only.is_some() || b.orbit {
        root = root.child(scene_controls(b, w));
    }
    let content = match mode {
        Sheet::None => None,
        Sheet::Systems => Some(explore(s)),
        Sheet::Layers => Some(tree::layers(b)),
        Sheet::Compare => Some(compare::panel(b)),
        Sheet::Detail => b.selected.map(|i| details(b, i)),
        Sheet::Tools => Some(tools(s)),
        Sheet::Library | Sheet::Imaging => Some(resources(mode == Sheet::Imaging)),
        Sheet::List => Some(structure_list(b)),
        Sheet::Quiz => b.question.map(|_| learning::view(b)),
        Sheet::Movement => b.muscle.motion.map(|_| muscles::controller(b)),
        Sheet::More => Some(more()),
    };
    if let Some(content) = content {
        let popup = mode == Sheet::Tools;
        root = root
            .child(
                el().absolute(0., 0.)
                    .size(w, bottom)
                    .fill(BG.alpha(0.12))
                    .on_press(dismiss),
            )
            .child(drawer(
                mode,
                content,
                w,
                if popup { shortcuts_y - 5. } else { bottom - 8. },
                b,
            ));
    }
    if matches!(mode, Sheet::None | Sheet::Tools) {
        root = root.child(shortcuts(s, w, shortcuts_y, mode == Sheet::Tools));
    }
    root.child(nav(mode, w, bottom))
}

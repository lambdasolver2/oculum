use super::*;

/// Offset in millimetres from the same pivot used in the GPU clipping plane.
fn limits(b: &Body) -> (f32, f32) {
    let axis = b.plane.unsigned_abs().saturating_sub(1) as usize;
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for i in b.visible() {
        let p = &catalog().parts[i];
        lo = lo.min(p.bounds[0][axis]);
        hi = hi.max(p.bounds[1][axis]);
    }
    if hi <= lo {
        return (-1., 1.);
    }
    (
        ((lo - b.pivot[axis]) * 1000.).floor(),
        ((hi - b.pivot[axis]) * 1000.).ceil(),
    )
}

pub(super) fn set(b: &mut Body, axis: i32) {
    b.plane = axis;
    b.question = None;
    b.tools = false;
    if axis == 0 {
        return;
    }
    let (lo, hi) = limits(b);
    b.cut = if lo < 0. && hi > 0. {
        0.
    } else {
        (lo + hi) * 0.5
    };
    b.fly(0.);
    b.angles = match axis.abs() {
        2 => [0., 1.15],
        1 => [1.32, 0.],
        _ => [0., 0.],
    };
}

pub(super) fn step(b: &mut Body, by: f32) {
    let (lo, hi) = limits(b);
    b.cut = (b.cut + by).clamp(lo, hi);
}

pub(super) fn controls(b: &Body, w: f32, h: f32, right: f32) -> El {
    let mut selector = row()
        .center_y()
        .gap(4.)
        .radius(22.)
        .fill(glass())
        .padding(4.)
        .border(1., BORDER);
    for (i, title) in [(2, "Axial"), (3, "Coronal"), (1, "Sagittal")] {
        selector = selector.child(chip(title, b.plane.abs() == i, move |s| {
            set(&mut s.body, i)
        }));
    }
    selector = selector.child(chip("Flip", b.plane < 0, |s| s.body.plane *= -1));
    let (lo, hi) = limits(b);
    let cut = b.cut.clamp(lo, hi);
    let (top, bottom) = match b.plane.abs() {
        1 => ("LEFT", "RIGHT"),
        2 => ("TOP", "BOTTOM"),
        _ => ("FRONT", "BACK"),
    };
    let length = (h - 372.).clamp(72., 580.);
    let offset = (hi - cut) / (hi - lo) * length;
    let x = w - right - 74.;
    let y = (h - length - 112.) * 0.5 + 30.;
    let label = if b.plane.abs() == 2 && !b.orbit {
        format!("{:.1} cm from the floor", b.pivot[1] * 100. + cut * 0.1)
    } else {
        format!("{cut:+.1} mm")
    };
    let nudge = |name: &'static str, amount: f32| {
        chip(name, false, move |s| step(&mut s.body, amount))
            .size(34., 32.)
            .label(if amount > 0. {
                "Next slice"
            } else {
                "Previous slice"
            })
    };
    let rail = el()
        .absolute(x, y)
        .size(52., length + 112.)
        .radius(26.)
        .fill(glass())
        .border(1., BORDER_HI)
        .child(nudge("↑", 1.).absolute(8., 4.))
        .child(
            txt(top, 8., 650., MUTED)
                .absolute(0., 38.)
                .w(52.)
                .align(rune::Align::Center),
        )
        .child(
            el().absolute(24., 56.)
                .size(4., length)
                .radius(2.)
                .fill(BORDER_HI),
        )
        .child(
            el().absolute(24., 56. + offset)
                .size(4., length - offset)
                .radius(2.)
                .fill(GOLD),
        )
        .child(
            el().absolute(13., 43. + offset)
                .size(26., 26.)
                .radius(13.)
                .border(2., BG)
                .fill(GOLD),
        )
        .child(
            el().absolute(0., 48.)
                .size(52., length + 16.)
                .role("slider")
                .label("Slice position")
                .focusable(true)
                .range_value(cut as f64, lo as f64, hi as f64)
                .range_step(0.1)
                .on_step(|s: &mut AppState, n, _| step(&mut s.body, n as f32 * 0.1))
                .on_drag(move |s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
                    if matches!(d.phase, Phase::Down) {
                        d.data = s.body.cut;
                    }
                    let value = if d.press_mods().shift {
                        d.data - d.dy * 0.1
                    } else {
                        hi - (d.y - 8.) / length * (hi - lo)
                    };
                    s.body.cut = ((value * 10.).round() * 0.1).clamp(lo, hi);
                    s.body.dragging = !matches!(d.phase, Phase::Up);
                    tx.instant();
                }),
        )
        .child(
            txt(bottom, 8., 650., MUTED)
                .absolute(0., length + 65.)
                .w(52.)
                .align(rune::Align::Center),
        )
        .child(nudge("↓", -1.).absolute(8., length + 76.));
    el().absolute(0., 0.)
        .size(w, h)
        .child(
            row()
                .absolute(0., 64.)
                .w(w)
                .justify_center()
                .child(selector),
        )
        .child(rail)
        .child(
            row()
                .absolute(x - 154., y + 40. + offset)
                .w(150.)
                .justify_end()
                .child(
                    txt(label, 10.8, 600., TEXT)
                        .padding(7.)
                        .radius(8.)
                        .fill(PANEL)
                        .border(1., BORDER_HI),
                ),
        )
}

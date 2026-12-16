//! Cellular scale of the Atlas: rods & cones with their mitochondria, RPE, Bruch's membrane, the
//! two blood supplies (choriocapillaris and the three retinal capillary plexuses), the inner
//! retinal neurons and glia — plus an oxygen / ROS map and "what can kill these cells".

use rune::{
    Color, Cx, Drag, El, MagnifyEvent, Phase, ScrollSpec, ShaderSpec, ShaderStatus, Shape, Tx, WheelEvent, canvas,
    col, el, row,
};

use crate::atlas_ui::{eye_system, flat_bar, stage_btn};
use crate::cells::{CELL_STRESSES, CELL_TYPES, CELLS_WGSL, anchor_world, cell_shader, cell_type, project, stress, two_d};
use crate::state::AppState;
use crate::theme::*;

pub fn panels(s: &AppState, cx: &mut Cx<AppState>, m: &Metrics) -> (El, El, El) {
    (left(s, m), stage(s, cx, m), right(s, m))
}

pub(crate) fn list_row(label: &'static str, sub: &'static str, swatch: Color, active: bool, on: impl Fn(&mut AppState) + 'static) -> El {
    row()
        .w_full()
        .gap(7.0)
        .center_y()
        .px(6.0)
        .py(4.0)
        .radius(2.0)
        .role("button")
        .label(label)
        .focusable(true)
        .fill(if active { ACCENT_DIM } else { Color::TRANSPARENT })
        .border(1.0, if active { ACCENT } else { Color::srgb(0xffffff).alpha(0.0) })
        .hover_fill(CARD_HI)
        .child(el().size(9.0, 9.0).radius(2.0).fill(swatch).border(1.0, Color::srgb(0x1f2a36).alpha(0.3)))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(0.0)
                .child(txt(label, 9.6, if active { 650.0 } else { 550.0 }, if active { ACCENT_INK } else { TEXT }).w_full().wrap())
                .child(txt(sub, 8.0, 500.0, MUTED).w_full().wrap()),
        )
        .on_press(move |s: &mut AppState| on(s))
}

fn left(s: &AppState, m: &Metrics) -> El {
    if !m.left_open {
        return panel_rail(m.left_rail_x(), 8.0, "Open cell browser", true);
    }
    let mut killers = col().w_full().gap(2.0);
    for (i, k) in CELL_STRESSES.iter().enumerate() {
        let c = if i == 0 { GREEN } else { RED };
        killers = killers.child(list_row(k.name, k.kills, c, s.cell_stress == i, move |s| s.guide_cell_stress(i)));
    }
    let mut cells = col().w_full().gap(2.0);
    for c in CELL_TYPES {
        let kind = c.kind;
        cells = cells.child(list_row(c.name, c.layer, Color::srgb(c.color), s.cell_selected == Some(kind), move |s| {
            s.select_cell((s.cell_selected != Some(kind)).then_some(kind));
        }));
    }
    let body = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .padding(8.0)
        .gap(8.0)
        .child(eye_system(s,m))
        .child(block_title("WHAT CAN KILL THESE CELLS?").w_full().wrap())
        .child(killers)
        .child(block_title("RETINAL CELLS"))
        .child(para("Light travels from the vitreous side, through the inner retina to the rods and cones.",10.2,PANEL_TEXT))
        .child(cells);
    flat_panel(m.left_x(), 8.0, m.left_w, m.panel_h(), "CELLULAR RETINA", Some(badge("µm", ACCENT)), Some(true), body)
}

fn right(s: &AppState, m: &Metrics) -> El {
    if !m.right_open {
        return panel_rail(m.right_rail_x(), 8.0, "Open inspector", false);
    }
    let k = stress(s.cell_stress);
    let sev = s.cell_sev;
    let stage_txt = if s.cell_stress == 0 {
        "baseline"
    } else if sev < 0.2 {
        "onset · reversible dysfunction"
    } else if sev < 0.5 {
        "early · stressed cells, shortened outer segments"
    } else if sev < 0.8 {
        "established · cells dying (apoptosis)"
    } else {
        "end stage · cell loss / scarring"
    };
    let mut body = col()
        .key(format!("cell-detail-{:?}", s.cell_selected))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .padding(10.0)
        .gap(8.0);
    if let Some(c) = s.cell_selected.and_then(cell_type) {
        body = body
            .child(eyebrow(c.layer))
            .child(section_title(c.name).w_full().wrap())
            .child(para(c.role, 10.6, PANEL_TEXT))
            .child(block_title("BLOOD / O₂ SUPPLY"))
            .child(para(c.supply, 10.0, PANEL_TEXT))
            .child(block_title("WHAT KILLS IT"))
            .child(para(c.vulnerability, 10.0, PANEL_TEXT))
            .child(rule_line());
    }
    body = body
        .child(txt("MECHANISM · FROM FIRST PRINCIPLES", 8.4, 650.0, ACCENT))
        .child(txt(k.name, 13.0, 650.0, TEXT).w_full().wrap())
        .child(
            row()
                .w_full()
                .gap(4.0)
                .flex_wrap()
                .child(badge(format!("kills: {}", k.kills), if s.cell_stress == 0 { GREEN } else { RED }))
                .child(badge(format!("{:.0}% · {}", sev * 100.0, stage_txt), MUTED)),
        )
        .child(para(k.mechanism, 9.6, PANEL_TEXT))
        .child(txt("TIME COURSE", 8.2, 650.0, MUTED))
        .child(para(k.timescale, 9.4, PANEL_TEXT))
        .child(txt("CLINICAL CLUE", 8.2, 650.0, MUTED))
        .child(para(k.clue, 9.4, PANEL_TEXT))
        .child(rule_line())
        .child(txt("OXYGEN & OXIDATION", 8.4, 650.0, ACCENT))
        .child(para(
            "Two blood supplies, two failure modes: the choroid (outer third — RPE, photoreceptors) and the central retinal artery's three capillary plexuses (inner two-thirds — bipolar, amacrine, ganglion cells). Inner-segment mitochondria sit at the oxygen minimum; electrons leaking from complexes I/III make superoxide, and DHA-rich outer-segment discs are easily peroxidised — the reason light, high O2 and failing antioxidants kill photoreceptors.",
            9.2,
            PANEL_TEXT,
        ));
    body = body.child(para(
        "Illustrative teaching model: cell sizes and pO2 values are typical literature values (dark-adapted primate/cat), not patient measurements.",
        8.4,
        MUTED,
    ));
    flat_panel(m.right_x(), 8.0, m.right_w, m.panel_h(), "INSPECTOR", Some(badge("CELLS", ACCENT)), Some(false), body)
}

fn labels(s: &AppState, m: &Metrics, aspect: f32) -> El {
    let (w, h) = (m.w, m.main_h);
    let mut layer = el().key("cell-labels").absolute(0.0, 0.0).w(w).h(h);
    if !s.labels {
        return layer;
    }
    let x_min = m.center_x + 4.0;
    let x_max = m.center_x + m.center_w - 4.0;
    let y_min = 94.0;
    let y_max = h - 124.0;
    let mut anchors: Vec<(f32, f32, &'static crate::cells::CellType)> = Vec::new();
    for c in CELL_TYPES {
        let p = anchor_world(c, s);
        if let Some((ax, ay)) = project(s, aspect, p, w, h) {
            if ax > x_min && ax < x_max && ay > y_min - 20.0 && ay < y_max + 10.0 {
                anchors.push((ax, ay, c));
            }
        }
    }
    let mid = m.center_x + m.center_w * 0.5;
    let chip_w = |c: &crate::cells::CellType| c.name.chars().count() as f32 * 5.75 + 32.0;
    let mut placed: Vec<(f32, f32, f32, f32, bool, &'static crate::cells::CellType)> = Vec::new();
    // Top / bottom columns would collide with the bars, so: left and right columns sorted by height.
    let (mut lft, mut rgt): (Vec<_>, Vec<_>) = anchors.into_iter().partition(|a| a.0 < mid);
    for (is_right, list) in [(false, &mut lft), (true, &mut rgt)] {
        list.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let n = list.len();
        if n == 0 {
            continue;
        }
        // The right column stops above the "where you are" eye inset.
        let y_lim = if is_right { y_max - 186.0 } else { y_max };
        let mut ys: Vec<f32> = list.iter().map(|a| (a.1 - 9.5).clamp(y_min, y_lim - 20.0)).collect();
        for i in 1..n {
            ys[i] = ys[i].max(ys[i - 1] + 23.0);
        }
        if ys[n - 1] > y_lim - 20.0 {
            ys[n - 1] = y_lim - 20.0;
            for i in (0..n - 1).rev() {
                ys[i] = ys[i].min(ys[i + 1] - 23.0);
            }
        }
        for (i, (ax, ay, c)) in list.iter().copied().enumerate() {
            let cw = chip_w(c);
            let cx = if is_right { x_max - cw - 6.0 } else { x_min + 6.0 };
            placed.push((cx, ys[i].max(y_min), ax, ay, is_right, c));
        }
    }
    let mut shape = Shape::new();
    for (cx, cy, ax, ay, is_right, c) in placed.iter().copied() {
        let sel = s.cell_selected == Some(c.kind);
        let col_l = if sel { ACCENT } else { Color::srgb(0x141c26) };
        let cw = chip_w(c);
        let ey = cy + 9.5;
        let ex = if is_right { cx } else { cx + cw };
        let elbow = if is_right { ex - 12.0 } else { ex + 12.0 };
        shape = shape
            .stroke(vec![[ex, ey], [elbow, ey], [ax, ay]], if sel { 4.0 } else { 3.4 }, Color::WHITE.alpha(0.92))
            .stroke(vec![[ex, ey], [elbow, ey], [ax, ay]], if sel { 1.7 } else { 1.1 }, col_l)
            .rounded_rect([ax - 4.0, ay - 4.0, 8.0, 8.0], 4.0, Color::WHITE)
            .rounded_rect([ax - 2.4, ay - 2.4, 4.8, 4.8], 2.4, col_l);
    }
    layer = layer.child(canvas(shape).key("cell-leaders").absolute(0.0, 0.0).size(w, h));
    for (cx, cy, _ax, _ay, _r, c) in placed {
        let kind = c.kind;
        let sel = s.cell_selected == Some(kind);
        let chip = el()
            .key(format!("clbl-{}", kind))
            .role("button")
            .label(c.name)
            .focusable(true)
            .absolute(cx, cy)
            .h(19.0)
            .px(5.0)
            .center_y()
            .gap(5.0)
            .radius(2.0)
            .fill(if sel { ACCENT_DIM } else { glass() })
            .border(1.0, if sel { ACCENT } else { Color::srgb(0xb7c5d2) })
            .child(el().size(9.0, 9.0).radius(2.0).fill(Color::srgb(c.color)).border(1.0, Color::srgb(0x1f2a36).alpha(0.35)))
            .child(txt(c.name, 8.8, if sel { 650.0 } else { 550.0 }, if sel { ACCENT_INK } else { TEXT }))
            .on_press(move |s: &mut AppState| {
                s.select_cell((s.cell_selected != Some(kind)).then_some(kind));
            })
            .on_hover_change(move |s: &mut AppState, inside: bool, tx: &mut Tx| {
                if inside {
                    s.cell_hovered = Some(kind);
                } else if s.cell_hovered == Some(kind) {
                    s.cell_hovered = None;
                }
                tx.instant();
            });
        layer = layer.child(chip);
    }
    layer
}

fn progression_bar(s: &AppState, center_w: f32) -> El {
    let k = stress(s.cell_stress);
    let inner = (center_w - 16.0 - 2.0).max(160.0);
    let sl = slider(
        "sl-cell-sev",
        "Disease progression",
        s.cell_sev,
        0.0,
        1.0,
        format!("{:.0}%", s.cell_sev * 100.0),
        inner,
        |s| s.cell_sev,
        |s, v| s.set_cell_sev(v),
    );
    let play = stage_btn(
        if s.cell_playing { "❚❚ Pause" } else if s.cell_sev >= 0.999 { "↺ Replay" } else { "▶ Play" },
        s.cell_playing,
        AppState::toggle_cell_play,
    );
    let stage_i = ((s.cell_sev * 4.0) as usize).min(3);
    let narration = if s.cell_stress==0{
        "Light → inner retina → photoreceptors. Red cells move inside the vessels; flow is shown in slow motion.".to_string()
    }else{format!("{} / 4 · {}", stage_i + 1, k.stages[stage_i])};
    let mut stages=row().w_full().gap(4.);
    for (i,title) in ["Onset","Stress","Injury","Outcome"].iter().enumerate(){
        stages=stages.child(stage_btn(*title,i==stage_i,move|s|{
            s.set_cell_sev(i as f32*0.25);
        }).grow(1.));
    }
    col()
        .w(center_w)
        .gap(4.0)
        .padding(8.0)
        .radius(12.0)
        .fill(glass())
        .border(1.0, glass_border())
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(txt(if center_w<650.{k.short}else{k.name}, 11.0, 650.0, TEXT).grow(1.).min_w(0.).wrap())
                .child(play),
        )
        .child(if s.cell_stress==0{el()}else{stages})
        .child(para(narration, 10.8, if s.cell_stress == 0 { PANEL_TEXT } else { ACCENT_INK }))
        .child(if s.cell_stress==0{el()}else{sl})
}

fn cue(s:&AppState,m:&Metrics,aspect:f32,bar_y:f32)->El{
    let (label,point)=crate::cells::focus(s);
    let Some((x,y))=project(s,aspect,point,m.w,m.main_h)else{return el()};
    if x<m.center_x || x>m.center_x+m.center_w || y<58. || y>bar_y{return el()}
    let cw=184_f32.min(m.center_w-8.);
    let left=m.center_x+(m.center_w-cw)*if x>m.center_x+m.center_w*0.5{0.14}else{0.86};
    let top=if m.w<860.{60.}else if m.center_w<640.{103.}else{79.};
    let pulse=(s.circulation.time*4.).sin() as f32;
    let r=10.+pulse*2.8;
    let mut sh=Shape::new();
    for (width,col) in [(4.,BG),(1.6,GOLD)]{
        sh=sh.line([left+cw*0.5,top+14.],[x,y],width,rune::LineCap::Round,col);
    }
    sh=sh.rounded_rect([x-r,y-r,2.*r,2.*r],r,GOLD.alpha(0.32))
        .rounded_rect([x-5.,y-5.,10.,10.],5.,BG)
        .rounded_rect([x-3.,y-3.,6.,6.],3.,GOLD);
    el().absolute(0.,0.).size(m.w,m.main_h)
        .child(canvas(sh).absolute(0.,0.).size(m.w,m.main_h))
        .child(el().absolute(left,top).size(cw,29.).center().radius(10.).fill(BG).border(1.,GOLD)
            .child(txt(label,10.4,650.,ACCENT_INK)))
}

/// "Where am I?" inset: the whole eye with light entering through cornea and lens, a magnifier
/// box on the posterior retina near the fovea, and a mini layer strip matching the cell view
/// (vitreous / light on the left → choroid on the right).
fn eye_context(_s: &AppState) -> El {
    let (w, h) = (236.0_f32, 118.0_f32);
    let sc = 2.35;
    let cx = 70.0;
    let cy = h * 0.5;
    let mut sh = crate::atlas_ui::eye_localizer(146.0, h, cx, cy, sc, false);
    // Light ray through the pupil and lens to the fovea.
    let gold = Color::srgb(0xf2b233);
    sh = sh.stroke(vec![[2.0, cy - 2.6 * sc], [cx - 6.45 * sc, cy - 1.0 * sc], [cx + 10.6 * sc, cy]], 1.2, gold);
    sh = sh.stroke(vec![[2.0, cy + 2.6 * sc], [cx - 6.45 * sc, cy + 1.0 * sc], [cx + 10.6 * sc, cy]], 1.2, gold);
    // Magnifier box on the retina at the posterior pole.
    let bx = cx + 10.0 * sc;
    let box_ = [bx - 4.0, cy - 7.0, 11.0, 14.0];
    let teal = Color::srgb(0x0f8f8a);
    sh = sh
        .stroke(vec![[box_[0], box_[1]], [box_[0] + box_[2], box_[1]], [box_[0] + box_[2], box_[1] + box_[3]], [box_[0], box_[1] + box_[3]], [box_[0], box_[1]]], 1.6, teal)
        .stroke(vec![[box_[0] + box_[2], box_[1]], [158.0, 8.0]], 1.0, teal)
        .stroke(vec![[box_[0] + box_[2], box_[1] + box_[3]], [158.0, h - 8.0]], 1.0, teal);
    // Mini layer strip (same order and palette as the cell view).
    let strip: [(f32, u32); 9] = [
        (0.10, 0xebd69e), // NFL
        (0.10, 0xcc619e), // GCL
        (0.12, 0xfbf2dc), // IPL
        (0.13, 0x33adb3), // INL
        (0.06, 0xfbeedf), // OPL
        (0.15, 0x5242a0), // ONL
        (0.16, 0xf2b838), // photoreceptor segments
        (0.06, 0x573320), // RPE
        (0.12, 0x9e4d42), // choroid
    ];
    let (x0, x1) = (158.0_f32, w - 4.0);
    let mut x = x0;
    for (frac, c) in strip {
        let ww = (x1 - x0) * frac;
        sh = sh.rect([x, 8.0, ww, h - 16.0], Color::srgb(c));
        x += ww;
    }
    sh = sh.stroke(vec![[x0, 8.0], [x1, 8.0], [x1, h - 8.0], [x0, h - 8.0], [x0, 8.0]], 1.2, teal);
    col()
        .gap(2.0)
        .padding(5.0)
        .radius(3.0)
        .fill(glass())
        .border(1.0, glass_border())
        .child(txt("WHERE YOU ARE · retina near the fovea (~250 µm thick)", 7.8, 650.0, ACCENT_INK))
        .child(canvas(sh).key("cells-eye-context").size(w, h))
        .child(txt("light → vitreous · ganglion … photoreceptors · RPE · choroid", 7.4, 500.0, MUTED))
}

fn stage(s: &AppState, cx: &mut Cx<AppState>, m: &Metrics) -> El {
    let aspect = (m.w / m.main_h.max(1.0)).clamp(0.35, 3.0);
    crate::eye_shader::set_section_fit(aspect, (m.center_x + m.center_w * 0.5) / m.w.max(1.0), m.center_w / m.w.max(1.0));
    let spec = ShaderSpec::new(CELLS_WGSL);
    let status = cx.shader_status(&spec);
    let draft = s.cell_playing || s.pointer_drag || s.interact_until > 0.0 || crate::atlas_ui::refine_pending(cx, crate::atlas_ui::scene_sig(s, aspect));
    let mut host = el()
        .key("atlas-host")
        .w_full()
        .h_full()
        .fill(STAGE)
        .on_wheel(|s: &mut AppState, ev: WheelEvent, tx: &mut Tx| {
            let raw = if ev.dy.abs() > 0.01 { ev.dy } else { ev.dx };
            if raw.abs() < 0.001 && ev.ticks.is_none() {
                return false;
            }
            // Same handling as the eye stage: notched wheel ~16% per line, trackpad deltas smooth.
            let amount = if let Some(t) = ev.ticks {
                if t.abs() > 1e-4 { t * 0.16 } else if ev.precise { raw * 0.0012 } else { raw.signum() * 0.16 }
            } else if ev.precise {
                raw * 0.0012
            } else {
                raw.signum() * 0.16
            };
            if amount.abs() < 1e-5 {
                return false;
            }
            s.zoom = (s.zoom * amount.exp()).clamp(0.45, 4.0);
            s.mark_interaction();
            tx.instant();
            tx.wake_after(std::time::Duration::from_millis(60));
            true
        })
        .on_magnify(|s: &mut AppState, ev: MagnifyEvent, tx: &mut Tx| {
            if ev.delta.abs() < 1e-5 {
                return false;
            }
            s.zoom = (s.zoom * (1.0 + ev.delta).clamp(0.6, 1.4)).clamp(0.45, 4.0);
            s.mark_interaction();
            tx.instant();
            true
        })
        .child(
            el()
                .key("cells-view")
                .w_full()
                .h_full()
                .fill(STAGE)
                .child(crate::eye_shader::raster_layer(cell_shader(s,aspect,draft),m.w,m.main_h,
                    if draft {210_000.}else{f32::INFINITY}))
                .on_pointer_move_local(|s: &mut AppState, p, tx| {
                    if !p.pressing && !s.pointer_drag {
                        crate::picking::request(s, tx, p.w, p.h, p.x, p.y, false);
                    }
                })
                .on_hover_change(|s: &mut AppState, inside, _| {
                    if !inside { crate::picking::leave(s); }
                })
                .on_drag(move |s: &mut AppState, d: &mut Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        s.drag_yaw = s.orbit_yaw;
                        s.drag_pitch = s.orbit_pitch;
                        s.drag_pan = s.pan;
                        s.pointer_drag = true;
                        let mods = d.press_mods();
                        d.data = if s.pan_mode || mods.shift || mods.ctrl || mods.alt || two_d(s) { 1.0 } else { 0.0 };
                    }
                    Phase::Move if d.data > 0.5 => {
                        if two_d(s) {
                            let k = 2.0 / d.h.max(1.0);
                            s.pan = [s.drag_pan[0] + d.dx * k, s.drag_pan[1] - d.dy * k];
                        } else {
                            let k = crate::eye_shader::mm_per_px(&crate::cells::cell_cfg(s), d.h);
                            s.pan = [s.drag_pan[0] - d.dx * k, s.drag_pan[1] + d.dy * k];
                        }
                        tx.instant();
                    }
                    Phase::Move => {
                        if !two_d(s) {
                            s.orbit_yaw = (s.drag_yaw - d.dx * 0.006).clamp(-1.3, 1.3);
                            s.orbit_pitch = (s.drag_pitch + d.dy * 0.005).clamp(-1.0, 1.0);
                        }
                        tx.instant();
                    }
                    Phase::Up => {
                        s.pointer_drag = false;
                        if d.dx.abs() + d.dy.abs() < 5.0 {
                            crate::picking::request(s, tx, d.w, d.h, d.x, d.y, true);
                        } else {
                            s.mark_interaction();
                        }
                        tx.instant();
                        tx.wake_after(std::time::Duration::from_millis(60));
                    }
                }),
        )
        .child(labels(s, m, aspect));
    let cam = flat_bar(
        row()
            .gap(3.0)
            .center_y()
            .child(txt(
                if m.center_w < 640.0 {
                    if two_d(s) { "2D" } else { "3D · drag to orbit" }
                } else if two_d(s) {
                    if s.cell_histo { "H&E histology section · light enters from the left" } else { "Cell illustration · light enters from the left (vitreous)" }
                } else {
                    "Cellular retina · 3D · drag to orbit · right-drag to pan"
                },
                9.0,
                600.0,
                PANEL_TEXT,
            )),
    );
    let narrow = m.center_w < 640.0;
    let tools = row()
        .gap(3.0)
        .center_y()
        .child(stage_btn("Labels", s.labels, |s: &mut AppState| s.toggle_labels()))
        .child(stage_btn("O₂ / ROS map", s.cell_o2, |s: &mut AppState| s.cell_o2 = !s.cell_o2))
        .child(stage_btn("Illustration", two_d(s) && !s.cell_histo, |s: &mut AppState| {
            s.cell_histo = false;
            if !two_d(s) {
                s.set_dimension_2d(true);
            }
        }))
        .child(stage_btn("H&E histology", two_d(s) && s.cell_histo, |s: &mut AppState| {
            s.cell_histo = true;
            if !two_d(s) {
                s.set_dimension_2d(true);
            }
        }));
    let zoom = row()
        .gap(3.0)
        .center_y()
        .child(stage_btn("−", false, |s: &mut AppState| s.zoom = (s.zoom / 1.2).clamp(0.45, 4.0)))
        .child(txt(format!("{:.0}%", s.zoom * 100.0), 8.8, 650.0, PANEL_TEXT).w(38.0).align(rune::Align::Center))
        .child(stage_btn("+", false, |s: &mut AppState| s.zoom = (s.zoom * 1.2).clamp(0.45, 4.0)))
        .child(stage_btn("Fit", false, |s: &mut AppState| {
            s.zoom = 1.0;
            s.pan = [0.0, 0.0];
            s.orbit_yaw = 0.0;
            s.orbit_pitch = 0.0;
        }))
        .child(stage_btn("Pan", s.pan_mode, |s: &mut AppState| s.pan_mode = !s.pan_mode));
    // Narrow stages: two rows so nothing overflows the centre column.
    let view = if narrow {
        flat_bar(col().gap(3.0).child(tools).child(zoom))
    } else {
        flat_bar(row().gap(3.0).center_y().child(tools).child(el().size(1.0, 13.0).fill(BORDER)).child(zoom))
    };
    let bar_h = if s.cell_stress==0{86.}else if m.center_w<500.{166.}else{142.};
    let bar_y = (m.main_h - 10.0 - bar_h).max(120.0);
    host = host
        .child(row().absolute(m.center_x, 8.0).w(m.center_w).justify_center().child(cam))
        .child(row().absolute(m.center_x, 37.0).w(m.center_w).justify_center().child(view))
        .child(col().absolute(m.center_x, bar_y).w(m.center_w).child(progression_bar(s, m.center_w)));
    if s.cell_stress!=0 && !s.labels {
        host=host.child(cue(s,m,aspect,bar_y));
    }else if m.center_w>910. && m.main_h>670. && !s.labels{
        host=host.child(col().absolute(m.center_x+m.center_w-262.,bar_y-165.).child(eye_context(s)));
    }
    if s.cell_o2 && (s.cell_stress==0 || m.center_w>750.) {
        // Colour key for the oxygen map.
        let mut key = row().gap(0.0);
        for (i, c) in [0x331a73u32, 0x1a73d9, 0x33c773, 0xfac733, 0xe6382a].iter().enumerate() {
            let _ = i;
            key = key.child(el().size(22.0, 7.0).fill(Color::srgb(*c)));
        }
        host = host.child(
            col()
                .absolute(if s.cell_stress==0{m.center_x + m.center_w * 0.5 - 120.0}else{m.center_x+m.center_w*0.5-110.}, if narrow { 96.0 } else { 70.0 })
                .gap(2.0)
                .padding(5.0)
                .radius(3.0)
                .fill(glass())
                .border(1.0, glass_border())
                .child(txt("pO₂  0 → 70 mmHg   ·   green sparks = ROS", 8.2, 600.0, PANEL_TEXT))
                .child(key),
        );
    }
    if status == ShaderStatus::Pending || status == ShaderStatus::Failed {
        host = host.child(
            el().absolute(m.center_x, 70.0).w(m.center_w).h(40.0).center().child(
                txt(
                    if status == ShaderStatus::Failed { "Cellular shader could not start in this browser" } else { "Preparing the cellular view (first time only)…" },
                    10.0,
                    600.0,
                    if status == ShaderStatus::Failed { RED } else { Color::WHITE },
                ),
            ),
        );
    }
    host
}

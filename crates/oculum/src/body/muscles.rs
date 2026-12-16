//! Regional dissections and illustrative joint motion for the detailed atlas.
use super::*;
mod labels;
mod movement;
mod regions;
#[cfg(test)]
mod tests;
pub(super) use labels::labels;
pub(super) use movement::controller;
use movement::{GROUPS, MOTIONS, movement};
use regions::{REGIONAL, regional, views};

#[derive(Default,Clone)]
pub(super) struct Explorer {
    pub scene: Option<&'static str>,
    pub motion: Option<usize>,
    pub playing: bool,
    pub(super) progress: f32,
    speed: usize,
    last: f64,
    reverse: bool,
    both: bool,
    expanded: bool,
    lesson: usize,
    branch: Option<(usize, usize)>,
    preset: Option<(usize, usize)>,
    view: usize,
    labels: bool,
}
impl Explorer {
    pub(super) fn hold(&mut self,t:f64){self.last=t;}
}
fn matches(name: &str, terms: &str) -> bool {
    terms.split('|').any(|term| name.contains(term))
}
fn center(p: &Part) -> [f32; 3] {
    std::array::from_fn(|i| (p.bounds[0][i] + p.bounds[1][i]) * 0.5)
}
/// Rigid segments use the entire bone's assignment, never the individual
/// vertex position. Soft tissue gets a separate blending envelope per limb.
pub fn segment(p: &Part) -> u32 {
    let [x, y, _] = center(p);
    let n = &p.name;
    if p.layer == 0 {
        if n.ends_with("humerus") {
            1
        } else if n.ends_with("radius") || n.ends_with("ulna") {
            2
        } else if x.abs() > 0.19 && y > 0.55 && y < 0.92 {
            3
        } else if n.ends_with("femur") || n.ends_with("patella") {
            4
        } else if n.ends_with("fibula") || n.ends_with("tibia") {
            5
        } else if y < 0.12 {
            6
        } else {
            0
        }
    } else if y < 0.54 || (y < 1.01 && x.abs() < 0.17) {
        8
    } else {
        7
    }
}
fn reset(b: &mut Body) {
    b.phone = phone::Sheet::None;
    b.previous = None;
    b.error = None;
    b.tree = Default::default();
    b.compare_mode = false;
    b.compare = None;
    b.adding = false;
    b.landmarks = false;
    b.cut = 0.;
    b.hidden.clear();
    b.only = None;
    b.selected = None;
    b.hover = None;
    b.listing = false;
    b.resources = false;
    b.plane = 0;
    b.bone_opacity = 1.;
    b.muscle = Explorer {
        branch: b.muscle.branch,
        ..Default::default()
    };
}
fn disclosure(group: usize, index: usize) -> Option<(usize, &'static str)> {
    match (group, index) {
        (3, 3..=4) => Some((3, "Arm (2)")),
        (3, 5..=6) => Some((5, "Forearm (2)")),
        (4, 2..=4) => Some((2, "Thigh (3)")),
        (4, 5..=7) => Some((5, "Leg (3)")),
        _ => None,
    }
}
fn destination(
    title: &'static str,
    selected: bool,
    action: impl Fn(&mut AppState) + 'static,
) -> El {
    let fill = if selected { GOLD } else { CARD };
    el().role("button")
        .label(title)
        .focusable(true)
        .px(7.)
        .h(26.)
        .radius(7.)
        .center_y()
        .fill(fill)
        .hover_fill(if selected { GOLD } else { CARD_HI })
        .border(1., if selected { GOLD } else { BORDER })
        .child(txt(
            title,
            9.8,
            600.,
            if selected { BG } else { PANEL_TEXT },
        ))
        .on_press(action)
}
#[cfg(all(feature = "review", target_arch = "wasm32"))]
pub(super) fn review(cases: &mut review::Cases) {
    cases.add("muscles", "Attachments", |b| {
        b.load_system(1);
        reset(b);
        b.subsection = 2;
        b.muscle.scene = Some("Attachments");
        b.region(7);
        b.pivot[1] = 0.5;
        b.half = 0.65;
        b.only = Some(
            catalog()
                .parts
                .iter()
                .enumerate()
                .filter_map(|(i, p)| (p.detailed() && matches!(p.layer, 0 | 14)).then_some(i))
                .collect(),
        );
        true
    });
    for (g, &(region, entries)) in REGIONAL.iter().enumerate() {
        for (i, &(name, _)) in entries.iter().enumerate() {
            let options = views(name);
            for v in 0..options.len().max(1) {
                let mut title = format!("{region} / {name}");
                if let Some(view) = options.get(v) {
                    title.push_str(&format!(" / {view}"));
                }
                cases.add("muscles", title, move |b| {
                    b.load_system(1);
                    b.subsection = g + 3;
                    b.muscle.branch = disclosure(g, i).map(|(first, _)| (g, first));
                    regional(b, g, i, v);
                    b.muscle.preset == Some((g, i)) && b.muscle.view == v
                });
            }
        }
    }
    for (i, &(group, name, _, _)) in MOTIONS.iter().enumerate() {
        for (label, progress) in [("start", 0.), ("mid", 0.5), ("end", 1.)] {
            cases.add(
                "movements",
                format!("{} / {name} / {label}", GROUPS[group]),
                move |b| {
                    b.load_system(1);
                    b.subsection = 1;
                    movement(b, i);
                    b.muscle.playing = false;
                    b.muscle.progress = progress;
                    b.muscle.motion == Some(i)
                },
            );
        }
    }
}

pub(super) fn tree(b: &Body) -> El {
    let mut choices = row()
        .w_full()
        .flex_wrap()
        .gap(5.)
        .child(button(
            "Overview",
            b.muscle.scene.is_none() && b.muscle.motion.is_none(),
            |s| {
                reset(&mut s.body);
                s.body.load_system(1)
            },
        ))
        .child(button("Movements ›", b.subsection == 1, |s| {
            let b = &mut s.body;
            b.subsection = if b.subsection == 1 { 0 } else { 1 };
        }))
        .child(button(
            "Attachments",
            b.muscle.scene == Some("Attachments"),
            |s| {
                let b = &mut s.body;
                reset(b);
                b.subsection = 2;
                b.muscle.scene = Some("Attachments");
                b.region(7);
                b.pivot[1] = 0.5;
                b.half = 0.65;
                b.only = Some(
                    catalog()
                        .parts
                        .iter()
                        .enumerate()
                        .filter_map(|(i, p)| {
                            (p.detailed() && matches!(p.layer, 0 | 14)).then_some(i)
                        })
                        .collect(),
                );
            },
        ));
    for (i, (name, _)) in REGIONAL.iter().enumerate() {
        choices = choices.child(button(
            format!("{name} ›"),
            b.subsection == i + 3,
            move |s| {
                let b = &mut s.body;
                b.subsection = if b.subsection == i + 3 { 0 } else { i + 3 };
            },
        ));
    }
    let mut branch = col()
        .w_full()
        .gap(8.)
        .pl(12.)
        .border_sides([0., 0., 0., 1.], GOLD.alpha(0.5))
        .child(eyebrow("2  ·  MUSCLES"))
        .child(choices);
    let mut sub = row().w_full().gap(5.).flex_wrap();
    if b.subsection == 1 {
        branch = branch.child(eyebrow("3  ·  MOVEMENTS"));
        for (i, name) in GROUPS.iter().enumerate() {
            sub = sub.child(destination(
                *name,
                b.muscle.motion.is_some_and(|j| MOTIONS[j].0 == i),
                move |s| {
                    movement(&mut s.body, MOTIONS.iter().position(|m| m.0 == i).unwrap());
                },
            ));
        }
    } else if b.subsection == 2 {
        sub = sub.child(para(
            "Red · origin    Blue · insertion\nSelect a footprint on the bone.",
            10.5,
            TEXT,
        ));
    } else if (3..3 + REGIONAL.len()).contains(&b.subsection) {
        let g = b.subsection - 3;
        branch = branch.child(eyebrow(format!("3  ·  {}", REGIONAL[g].0)));
        for (i, (name, _)) in REGIONAL[g].1.iter().enumerate() {
            if let Some((first, title)) = disclosure(g, i) {
                let open = b.muscle.branch == Some((g, first));
                if i == first {
                    sub = sub.child(button(
                        format!("{title} {}", if open { "⌄" } else { "›" }),
                        open,
                        move |s| s.body.muscle.branch = (!open).then_some((g, first)),
                    ));
                }
                if !open {
                    continue;
                }
            }
            sub = sub.child(destination(
                name,
                b.muscle.preset == Some((g, i)),
                move |s| {
                    regional(&mut s.body, g, i, 0);
                },
            ));
        }
    }
    branch = branch.child(sub);
    if let Some((g, i)) = b.muscle.preset {
        let name = REGIONAL[g].1[i].0;
        let mut controls = row().w_full().gap(5.).flex_wrap();
        for (v, title) in views(name).iter().enumerate() {
            controls = controls.child(button(*title, b.muscle.view == v, move |s| {
                regional(&mut s.body, g, i, v)
            }));
        }
        if !labels::targets(name, b.muscle.view).is_empty() {
            controls = controls.child(button("Labels", b.muscle.labels, |s| {
                s.body.muscle.labels = !s.body.muscle.labels
            }));
        }
        branch = branch
            .child(eyebrow(b.muscle.scene.unwrap()))
            .child(controls);
    }
    col()
        .w_full()
        .gap(12.)
        .child(system_picker(b))
        .child(branch)
        .child(slider(
            "bone-opacity",
            "Bone opacity",
            b.bone_opacity,
            0.,
            1.,
            format!("{:.0}%", 100. * b.bone_opacity),
            194.,
            |s| s.body.bone_opacity,
            |s, x| s.body.bone_opacity = x,
        ))
        .child(button("Layers ›", b.layers, |s| {
            s.body.layers = !s.body.layers
        }))
}

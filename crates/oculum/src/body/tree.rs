//! A scene is a set of mesh IDs, not the current visibility state. Switching a
//! layer off, expanding a branch or changing scope must not destroy that set.
use super::*;
#[derive(Default)]
pub(super) struct Tree {
    pub scene: Option<&'static str>,
    pub branch: Option<&'static str>,
    pub original: Vec<usize>,
    open: Option<usize>,
    scope: [usize; 16],
}
const REGIONAL: &[&str] = &[
    "Skull",
    "Teeth",
    "Spine",
    "Bony thorax",
    "Upper limb",
    "Pelvis",
    "Lower limb",
];
const UPPER: &[&str] = &[
    "Upper limb overview",
    "Shoulder girdle and arm",
    "Elbow and forearm",
    "Hand",
];
const LOWER: &[&str] = &[
    "Lower limb overview",
    "Hip and thigh",
    "Knee and leg",
    "Foot",
];
const JOINTS: &[&str] = &[
    "Jaw",
    "Shoulder",
    "Elbow",
    "Wrist",
    "Hip",
    "Knee",
    "Ankle",
    "Spinal joints",
];
const DENTAL: &[&str] = &[
    "Upper teeth",
    "Lower teeth",
    "Incisors",
    "Canines",
    "Premolars",
    "Molars",
];
const AREAS: &[&str] = &[
    "Head and neck",
    "Thorax",
    "Abdomen and pelvis",
    "Upper limb",
    "Lower limb",
];
const ORDER: [usize; 16] = [0, 1, 5, 3, 4, 15, 6, 12, 7, 8, 9, 13, 10, 11, 2, 14];

fn area(p: &Part) -> usize {
    let mid = |k: usize| (p.bounds[0][k] + p.bounds[1][k]) * 0.5;
    let (x, y) = (mid(0).abs(), mid(1));
    if y > 1.435 {
        0
    } else if x > 0.155 && y > 0.55 {
        3
    } else if y > 1.135 {
        1
    } else if y < 0.815 {
        4
    } else {
        2
    }
}
fn belongs(p: &Part, name: &str) -> bool {
    if !p.detailed() || !matches!(p.layer, 0 | 2) {
        return false;
    }
    let n = p.name.to_lowercase();
    let has = |words: &str| words.split('|').any(|word| n.contains(word));
    let tooth = has("molar|canine|incisor");
    let spine = has("atlas (c1)|axis (c2)|vertebra |sacrum|coccyx");
    if JOINTS.contains(&name) {
        if n.starts_with("left ") {
            return false;
        }
        return match name {
            "Jaw" => has("mandible|temporal bone|temporomandibular"),
            "Shoulder" => {
                has("scapula|humerus|clavicle|glenoid|glenohumeral|acromioclavicular|coracohumeral")
            }
            "Elbow" => {
                has("humerus|right ulna|right radius|elbow joint|annular ligament of radius")
            }
            "Wrist" => {
                has("right radius|right ulna|wrist|carpal|scaphoid|lunate bone|triquetrum|pisiform")
            }
            "Hip" => has("hip bone|femur|hip joint|acetabul|iliofemoral|ischiofemoral|pubofemoral"),
            "Knee" => has(
                "right femur|right patella|right tibia|right fibula|knee|menisc|cruciate|fibular collateral",
            ),
            "Ankle" => has(
                "right tibia|right fibula|talus|calcaneus|ankle|talofibular|tibiotalar|calcaneofibular",
            ),
            _ => {
                spine
                    || has(
                        "intervertebral disc|nucleus pulposus|longitudinal ligament|spinous ligament|ligamenta flava",
                    )
            }
        };
    }
    if p.layer != 0 {
        return false;
    }
    match name {
        "Spine" => spine,
        "Skull" => p.bounds[0][1] > 1.48 && !tooth && !spine,
        "Teeth" => tooth,
        "Upper teeth" => tooth && has("upper"),
        "Lower teeth" => tooth && has("lower"),
        "Incisors" => has("incisor"),
        "Canines" => has("canine"),
        "Molars" => has(" molar"),
        "Premolars" => has("premolar"),
        "Bony thorax" => has(" rib|sternum|manubrium|xiphoid|vertebra t"),
        "Pelvis" => has("hip bone|sacrum|coccyx"),
        "Upper limb overview" => area(p) == 3 || has("clavicle|scapula"),
        "Shoulder girdle and arm" => has("humerus|clavicle|scapula"),
        "Elbow and forearm" => has("radius|ulna|humerus"),
        "Hand" => area(p) == 3 && p.bounds[1][1] < 0.91,
        "Lower limb overview" => area(p) == 4 || has("hip bone"),
        "Hip and thigh" => has("hip bone|femur"),
        "Knee and leg" => has("patella|tibia|fibula"),
        "Foot" => p.bounds[1][1] < 0.14,
        _ => false,
    }
}
fn choose(b: &mut Body, name: &'static str) {
    let ids: Vec<_> = catalog()
        .parts
        .iter()
        .enumerate()
        .filter_map(|(i, p)| belongs(p, name).then_some(i))
        .collect();
    if ids.is_empty() {
        return;
    }
    b.hidden.clear();
    b.listing = false;
    b.resources = false;
    b.landmarks = false;
    b.plane = 0;
    b.isolate(ids.clone());
    b.tree.original = ids;
    b.tree.scene = Some(name);
    b.tree.scope = [0; 16];
    b.angles = match name {
        "Spine" | "Spinal joints" => [-1.57, 0.],
        "Upper teeth" => [0., -1.42],
        "Lower teeth" | "Foot" => [0., 1.42],
        "Jaw" => [-1.2, 0.],
        _ => [0.; 2],
    };
    if name == "Spine" {
        b.half = 0.45;
    }
    if JOINTS.contains(&name) && name != "Spinal joints" {
        let soft: Vec<_> = b
            .tree
            .original
            .iter()
            .copied()
            .filter(|&i| catalog().parts[i].layer == 2)
            .collect();
        if !soft.is_empty() {
            b.focus(&soft);
            b.half = b.half.max(0.085);
        }
    }
    if UPPER.contains(&name) || matches!(name, "Hand" | "Elbow and forearm") {
        b.region = 6;
    } else if LOWER.contains(&name) {
        b.region = 7;
    } else {
        b.region = match name {
            "Spine" | "Spinal joints" | "Bony thorax" => 3,
            "Pelvis" | "Hip" => 5,
            "Elbow" | "Wrist" | "Shoulder" => 6,
            "Ankle" | "Knee" => 7,
            _ => 1,
        };
    }
}
fn region(b: &Body) -> usize {
    match b.region {
        1 | 2 => 0,
        3 => 1,
        4 | 5 => 2,
        6 => 3,
        7 => 4,
        _ => match b.system {
            3 => 0,
            5 => 1,
            6..=8 => 2,
            _ => 1,
        },
    }
}
fn scoped(b: &Body, layer: usize, scope: usize) -> Vec<usize> {
    if scope == 0 && !b.tree.original.is_empty() {
        let group: Vec<_> = b
            .tree
            .original
            .iter()
            .copied()
            .filter(|&i| catalog().parts[i].layer == layer)
            .collect();
        if !group.is_empty() {
            return group;
        }
    }
    catalog()
        .parts
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            if !p.primary() || p.layer != layer {
                return None;
            }
            let show = match scope {
                1 => area(p) == region(b),
                0 if !b.tree.original.is_empty() => (0..3).all(|k| {
                    p.bounds[1][k] >= b.pivot[k] - b.half && p.bounds[0][k] <= b.pivot[k] + b.half
                }),
                _ => true,
            };
            show.then_some(i)
        })
        .collect()
}
fn replace(b: &mut Body, layer: usize, scope: usize, show: bool) {
    let mut group = b.visible();
    group.retain(|&i| catalog().parts[i].layer != layer);
    if show {
        group.extend(scoped(b, layer, scope));
    }
    b.only = Some(group);
    b.tree.scope[layer] = scope;
    b.selected = None;
    b.hover = None;
    b.hidden.retain(|&id| catalog().parts[id].layer != layer);
}
pub fn toggle(b: &mut Body, layer: usize) {
    let show = b.mask() & (1 << layer) == 0;
    replace(b, layer, b.tree.scope[layer], show);
}
fn node(
    label: &'static str,
    selected: bool,
    leaf: bool,
    action: impl Fn(&mut AppState) + 'static,
) -> El {
    let bg = match (selected, leaf) {
        (true, true) => GOLD,
        (true, false) => ACCENT_DIM,
        _ => CARD,
    };
    el().role("button")
        .focusable(true)
        .label(label)
        .px(if leaf { 7. } else { 9. })
        .h(if leaf { 26. } else { 28. })
        .radius(7.)
        .center_y()
        .fill(bg)
        .hover_fill(if selected { bg } else { CARD_HI })
        .border(1., if selected { bg } else { BORDER })
        .child(txt(
            label,
            if leaf { 9.8 } else { 10.3 },
            if selected { 650. } else { 500. },
            if selected && leaf {
                BG
            } else if selected {
                ACCENT_INK
            } else {
                PANEL_TEXT
            },
        ))
        .on_press(action)
}
fn level(depth: usize, title: &str, items: El) -> El {
    let ink = Color::srgb(0xc8ad76);
    let mut line = rune::Shape::new().line([0., 12.], [9., 12.], 1., rune::LineCap::Butt, ink);
    for y in (0..500).step_by(4) {
        line = line.line(
            [0.5, y as f32],
            [0.5, (y + 2) as f32],
            1.,
            rune::LineCap::Butt,
            ink.alpha(0.7),
        );
    }
    col().w_full().pl(10. + (depth - 2) as f32 * 14.).child(
        col()
            .w_full()
            .pl(14.)
            .py(6.)
            .gap(7.)
            .clip_rounded(0.)
            .child(if depth == 2 {
                el().absolute(0., 0.).w(1.).h_full().fill(ink.alpha(0.58))
            } else {
                rune::canvas(line).absolute(0., 0.).size(10., 500.)
            })
            .child(eyebrow(format!("{depth}  ·  {}", title.to_uppercase())).color(ink))
            .child(items),
    )
}
fn leaves(b: &Body, names: &[&'static str]) -> El {
    let mut row = row().w_full().flex_wrap().gap(4.);
    for &name in names {
        let group = matches!(name, "Upper limb" | "Lower limb");
        let open = b.tree.branch == Some(name);
        let title = match name {
            "Upper limb" => "Upper limb  4  ›",
            "Lower limb" => "Lower limb  4  ›",
            _ => name,
        };
        row = row.child(
            node(title, b.tree.scene == Some(name) || open, true, move |s| {
                if group {
                    s.body.tree.branch = (!open).then_some(name);
                } else {
                    choose(&mut s.body, name);
                    s.dissect = false;
                }
            })
            .label(name),
        );
    }
    row
}
pub fn skeleton(b: &Body) -> El {
    let mut choices =
        row()
            .w_full()
            .gap(5.)
            .flex_wrap()
            .child(node("Overview", b.subsection == 0, false, |s| {
                s.body.load_system(0)
            }));
    let menus = ["Bones by region", "Joints", "Tooth structure"];
    for (i, name) in menus.into_iter().enumerate() {
        let expanded = b.subsection == i + 1;
        choices = choices.child(
            node(name, expanded, false, move |s| {
                s.body.subsection = if expanded { 0 } else { i + 1 };
                s.body.tree.branch = None;
            })
            .child(txt(if expanded { "⌃" } else { "⌄" }, 9., 550., MUTED).pl(4.)),
        );
    }
    let mut tree = col()
        .w_full()
        .gap(10.)
        .child(system_picker(b))
        .child(level(2, "Skeleton", choices));
    if b.subsection > 0 {
        let names = match b.subsection {
            1 => REGIONAL,
            2 => JOINTS,
            _ => DENTAL,
        };
        let mut section = col().w_full().gap(8.).child(leaves(b, names));
        if let Some(title) = b.tree.scene {
            section = section.child(txt(title, 10.2, 550., MUTED));
        }
        tree = tree.child(level(3, menus[b.subsection - 1], section));
        if let Some(group) = b.tree.branch {
            tree = tree.child(level(
                4,
                group,
                leaves(b, if group == "Upper limb" { UPPER } else { LOWER }),
            ));
        }
    }
    if b.tree.scene.is_some() {
        let value = b.bone_opacity;
        tree = tree.child(
            row()
                .gap(8.)
                .w_full()
                .h(28.)
                .center_y()
                .child(txt("Bones", 10.6, 500., PANEL_TEXT))
                .child(
                    el().grow(1.)
                        .h(26.)
                        .center_y()
                        .role("slider")
                        .label("Bone opacity")
                        .focusable(true)
                        .range_value(value as f64, 0., 1.)
                        .range_step(0.01)
                        .on_step(|s: &mut AppState, n, _| {
                            s.body.bone_opacity =
                                (s.body.bone_opacity + n as f32 * 0.01).clamp(0., 1.)
                        })
                        .on_drag(|s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
                            s.body.bone_opacity = (d.x / d.w.max(1.)).clamp(0., 1.);
                            tx.instant();
                        })
                        .child(
                            el().grow(value)
                                .h(5.)
                                .fill(Color::srgb(0xd0bb92))
                                .radius(3.),
                        )
                        .child(el().size(14., 14.).radius(7.).fill(Color::srgb(0xd0bb92)))
                        .child(el().grow(1. - value).h(5.).fill(BORDER_HI).radius(3.)),
                )
                .child(txt(format!("{:.0} %", value * 100.), 10., 600., TEXT)),
        );
    }
    tree.child(rule_line()).child(
        row()
            .w_full()
            .h(28.)
            .justify_between()
            .center_y()
            .role("button")
            .focusable(true)
            .label("Layers")
            .child(txt("LAYERS", 10.3, 650., PANEL_TEXT))
            .child(txt(if b.layers { "⌄" } else { "›" }, 14., 550., TEXT))
            .on_press(|s: &mut AppState| s.body.layers = !s.body.layers),
    )
}
pub fn layers(b: &Body) -> El {
    let mut layers = col().w_full().gap(3.);
    let visible = b.visible();
    for layer in ORDER {
        let title = match layer {
            0 => "Skeleton",
            6 => "Brain and spinal cord",
            15 => "Nerves",
            2 => "Joints",
            _ => LAYERS[layer].1,
        };
        let active = b.mask() & (1 << layer) != 0;
        let open = b.tree.open == Some(layer);
        let toggle = el()
            .size(34., 20.)
            .radius(10.)
            .fill(if active {
                Color::srgb(0x23c765)
            } else {
                BORDER_HI
            })
            .child(
                el().absolute(if active { 16. } else { 2. }, 2.)
                    .size(16., 16.)
                    .radius(8.)
                    .fill(Color::WHITE),
            );
        layers = layers.child(
            row()
                .w_full()
                .gap(5.)
                .center_y()
                .child(
                    row()
                        .grow(1.)
                        .min_w(0.)
                        .h(34.)
                        .center_y()
                        .gap(9.)
                        .role("switch")
                        .label(title)
                        .focusable(true)
                        .child(
                            el().size(10., 10.)
                                .radius(5.)
                                .fill(Color::srgb(LAYERS[layer].2)),
                        )
                        .child(
                            txt(title, 11., 550., if active { TEXT } else { MUTED })
                                .grow(1.)
                                .min_w(0.)
                                .wrap(),
                        )
                        .child(toggle)
                        .on_press(move |s: &mut AppState| self::toggle(&mut s.body, layer)),
                )
                .child(
                    el().size(26., 30.)
                        .center()
                        .role("button")
                        .label(format!("{title} regions"))
                        .focusable(true)
                        .child(txt(if open { "⌄" } else { "›" }, 14., 600., PANEL_TEXT))
                        .on_press(move |s: &mut AppState| {
                            s.body.tree.open = (!open).then_some(layer)
                        }),
                ),
        );
        if active || open {
            let mut scopes = row().w_full().gap(2.).padding(3.).radius(10.).fill(CARD);
            for (i, name) in ["Scene", "Region", "Whole body"].into_iter().enumerate() {
                let selected = b.tree.scope[layer] == i;
                scopes = scopes.child(
                    el().grow(1.)
                        .h(24.)
                        .px(4.)
                        .radius(7.)
                        .role("button")
                        .focusable(true)
                        .label(name)
                        .center()
                        .fill(if selected {
                            Color::srgb(0xe4c995)
                        } else {
                            CARD
                        })
                        .hover_fill(if selected { ACCENT } else { CARD_HI })
                        .child(txt(name, 9.3, 600., if selected { BG } else { TEXT }))
                        .on_press(move |s: &mut AppState| replace(&mut s.body, layer, i, true)),
                );
            }
            layers = layers.child(scopes);
        }
        if open {
            let mut sub = col()
                .w_full()
                .pl(12.)
                .border_sides([0., 0., 0., 1.], BORDER_HI);
            for (a, name) in AREAS.iter().enumerate() {
                let ids: Vec<_> = catalog()
                    .parts
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| {
                        (p.primary() && p.layer == layer && area(p) == a).then_some(i)
                    })
                    .collect();
                if ids.is_empty() {
                    continue;
                }
                let enabled = ids.iter().any(|id| visible.contains(id));
                sub = sub.child(
                    row()
                        .w_full()
                        .h(30.)
                        .center_y()
                        .gap(7.)
                        .role("button")
                        .focusable(true)
                        .child(txt(
                            if enabled { "◉" } else { "○" },
                            10.,
                            500.,
                            if enabled { GOLD } else { MUTED },
                        ))
                        .child(txt(*name, 10., 550., TEXT).grow(1.))
                        .child(txt(ids.len().to_string(), 9.2, 550., MUTED))
                        .on_press(move |s: &mut AppState| {
                            let b = &mut s.body;
                            let mut list = b.visible();
                            list.retain(|id| !ids.contains(id));
                            if !enabled {
                                list.extend(&ids);
                            }
                            b.only = Some(list);
                            b.selected = None;
                        }),
                );
            }
            layers = layers.child(sub);
        }
    }
    layers
}

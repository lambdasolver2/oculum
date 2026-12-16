//! Surface annotations for the packed skeletal meshes.
use super::*;

// Coordinates in tenths of a millimetre in model space.
type Anchor = (&'static str, [i16; 3]);

#[derive(Clone, Copy, Default)]
pub(super) struct Labels {
    bone: Option<usize>,
    expanded: bool,
    selected: Option<usize>,
    hidden: u32,
}

fn data(i: usize) -> &'static [Anchor] {
    anchors(&catalog().parts[i].id)
}

pub(super) fn available(i: usize) -> bool {
    !data(i).is_empty()
}

fn state(b: &Body, i: usize) -> Labels {
    if b.labels.bone == Some(i) {
        b.labels
    } else {
        Labels {
            bone: Some(i),
            ..Labels::default()
        }
    }
}

fn show(b: &mut Body, i: usize) {
    b.labels = state(b, i);
    if !b.landmarks || b.only.as_deref() != Some(&[i]) {
        b.inspect(vec![i]);
        b.pan[0] = if b.left { -0.09 } else { -0.28 };
        let name = &catalog().parts[i].name;
        // An oblique superior view separates the paired processes and opens
        // the canal, even when arriving from a lateral view of the column.
        b.angles =
            if name.starts_with("Vertebra ") || name.ends_with("(C1)") || name.ends_with("(C2)") {
                [2.72, 0.88]
            } else {
                [0., 0.]
            };
    }
    b.landmarks = true;
}

fn select(b: &mut Body, i: usize, n: usize) {
    show(b, i);
    b.labels.hidden &= !(1 << n);
    b.labels.selected = (b.labels.selected != Some(n)).then_some(n);
}

fn ink(b: &Body, n: usize) -> Color {
    if b.colored {
        [GOLD, BLUE, GREEN, PURPLE, RED][n % 5]
    } else {
        GOLD
    }
}

pub(super) fn controls(b: &Body, i: usize) -> El {
    let points = data(i);
    let labels = state(b, i);
    let all = (1u32 << points.len()) - 1;
    let count = points.len() - labels.hidden.count_ones() as usize;
    let mut block = col()
        .w_full()
        .gap(6.)
        .child(
            button(
                if b.landmarks {
                    format!("Hide landmarks   {count}")
                } else {
                    format!("Show landmarks   {}", points.len())
                },
                b.landmarks,
                move |s| {
                    let b = &mut s.body;
                    if b.landmarks {
                        b.landmarks = false;
                    } else {
                        show(b, i);
                        b.labels.hidden = 0;
                    }
                },
            )
            .w_full()
            .h(38.)
            .radius(10.)
            .border(1., GOLD.alpha(0.65)),
        )
        .child(
            button("Landmarks in colour", b.colored && b.landmarks, move |s| {
                let b = &mut s.body;
                b.colored = !b.landmarks || !b.colored;
                show(b, i);
            })
            .w_full()
            .h(36.)
            .radius(18.)
            .border(1., GOLD.alpha(0.65)),
        );

    if let Some(n) = labels.selected.filter(|_| b.landmarks) {
        let solo = labels.hidden == (all ^ (1 << n));
        block = block.child(
            row()
                .w_full()
                .center_y()
                .gap(5.)
                .child(txt(points[n].0, 11., 650., ink(b, n)).grow(1.).wrap())
                .child(button(
                    if solo { "Show all" } else { "Only this" },
                    solo,
                    move |s| {
                        s.body.labels.hidden = if solo { 0 } else { all ^ (1 << n) };
                    },
                ))
                .child(
                    button("×", false, |s| s.body.labels.selected = None)
                        .label("Clear landmark selection"),
                ),
        );
    }
    block = block.child(
        row()
            .w_full()
            .h(32.)
            .center_y()
            .justify_between()
            .role("button")
            .focusable(true)
            .hover_fill(CARD)
            .child(eyebrow(format!("LANDMARKS   {}", points.len())))
            .child(txt(
                if labels.expanded { "−" } else { "+" },
                16.,
                550.,
                PANEL_TEXT,
            ))
            .on_press(move |s: &mut AppState| {
                s.body.labels = state(&s.body, i);
                s.body.labels.expanded = !s.body.labels.expanded;
            }),
    );
    if !labels.expanded {
        return block;
    }
    if labels.hidden != 0 || !b.landmarks {
        block = block.child(
            button("Show all", false, move |s| {
                show(&mut s.body, i);
                s.body.labels.hidden = 0;
            })
            .w_full(),
        );
    }
    for (n, &(name, _)) in points.iter().enumerate() {
        let visible = b.landmarks && labels.hidden & (1 << n) == 0;
        let active = visible && labels.selected == Some(n);
        let color = if visible { ink(b, n) } else { DIM };
        block = block.child(
            row()
                .w_full()
                .center_y()
                .gap(4.)
                .child(
                    row()
                        .h(28.)
                        .grow(1.)
                        .center_y()
                        .px(5.)
                        .gap(7.)
                        .radius(6.)
                        .fill(if active { GOLD_BG } else { PANEL })
                        .hover_fill(CARD_HI)
                        .role("button")
                        .focusable(true)
                        .child(
                            el().size(8., 8.)
                                .radius(4.)
                                .border(1., color)
                                .fill(if visible { color } else { PANEL }),
                        )
                        .child(
                            txt(name, 10.5, 550., if active { color } else { PANEL_TEXT }).wrap(),
                        )
                        .on_press(move |s: &mut AppState| select(&mut s.body, i, n)),
                )
                .child(
                    button(if visible { "Hide" } else { "Show" }, false, move |s| {
                        let b = &mut s.body;
                        if !b.landmarks {
                            show(b, i);
                            b.labels.hidden = all;
                        }
                        b.labels.hidden ^= 1 << n;
                        if b.labels.selected == Some(n) {
                            b.labels.selected = None;
                        }
                        if b.labels.hidden == all {
                            b.landmarks = false;
                            b.labels.hidden = 0;
                        }
                    })
                    .label(format!("{} {name}", if visible { "Hide" } else { "Show" })),
                ),
        );
    }
    block
}

// Reserve vertical slots for the captions. Skip slots directly over markers
// (e.g. the tips of the transverse processes in a superior lumbar view).
fn slots(side: &[(usize, f32, f32)], end: f32, right: bool, height: f32) -> Vec<f32> {
    let top = 140.;
    let bottom = (height - 86.).max(top);
    let mut slots = Vec::new();
    for gap in [32., 26., 23.] {
        slots.clear();
        let mut y = top;
        while y <= bottom {
            if !side.iter().any(|&(_, px, py)| {
                let overlaps = if right {
                    px > end - 10.
                } else {
                    px < end + 10.
                };
                overlaps && (py - y).abs() < 22.
            }) {
                slots.push(y);
            }
            y += gap;
        }
        if slots.len() >= side.len() {
            break;
        }
    }
    slots
}

pub(super) fn overlay(b: &Body, w: f32, h: f32) -> El {
    let Some(i) = b.selected else { return el() };
    if !b.landmarks
        || b.plane != 0
        || b.flight.is_some()
        || b.compare_mode
        || b.listing
        || b.resources
    {
        return el();
    }
    let labels = state(b, i);
    let points = data(i);
    let (sy, cy) = b.angles[0].sin_cos();
    let (sp, cp) = b.angles[1].sin_cos();
    let scale = h * 0.5 / b.half;
    let mut marks = vec![];
    for (n, &(_, xyz)) in points.iter().enumerate() {
        if labels.hidden & (1 << n) != 0 {
            continue;
        }
        // Match rotate() and the orthographic projection in model.wgsl.
        let [dx, dy, dz] = [0, 1, 2].map(|j| xyz[j] as f32 * 0.0001 - b.pivot[j]);
        let x = w * 0.5 * (1. + b.pan[0]) + scale * (dx * cy - dz * sy);
        let y = h * 0.5 * (1. - b.pan[1]) - scale * (dy * cp - (dx * sy + dz * cy) * sp);
        if x > 0. && x < w && y > 68. && y < h - 40. {
            marks.push((n, x, y));
        }
    }
    let left = if b.left && w >= 980. { 296. } else { 14. };
    let right = w - if w < 980. {
        288.
    } else if w < 1320. {
        346.
    } else {
        418.
    };
    let width = ((right - left) * 0.27).clamp(100., 168.);
    let mut layer = el().absolute(0., 0.).size(w, h);
    let mut lines = rune::Shape::new();
    // Split around the median projected x so a lateral orbit cannot send
    // every label into one column. Keep each side in vertical anchor order.
    marks.sort_by(|a, b| a.1.total_cmp(&b.1));
    let split = if marks.len() == 1 && marks[0].1 < (left + right) * 0.5 {
        1
    } else {
        marks.len() / 2
    };
    let (lhs, rhs) = marks.split_at_mut(split);
    for (right_side, side) in [(false, lhs), (true, rhs)] {
        side.sort_by(|a, b| a.2.total_cmp(&b.2));
        let end = if right_side {
            right - width
        } else {
            left + width
        };
        let rows = slots(side, end, right_side, h);
        let mut next = 0;
        for (j, &(n, x, y)) in side.iter().enumerate() {
            let active = labels.selected == Some(n);
            let dim = labels.selected.is_some() && !active;
            let color = ink(b, n);
            let name = points[n].0;
            let diameter = if active { 14. } else { 10. };
            let marker = el()
                .absolute(x - 8., y - 8.)
                .size(16., 16.)
                .center()
                .role("button")
                .label(name)
                .radius(8.)
                .hover_fill(TEXT)
                .child(
                    el().size(diameter, diameter)
                        .radius(7.)
                        .border(2., PANEL)
                        .fill(color),
                )
                .on_press(move |s: &mut AppState| select(&mut s.body, i, n));
            layer = layer.child(marker);
            if rows.len() < side.len() && !active {
                continue;
            }
            let last = if rows.len() < side.len() {
                rows.len().saturating_sub(1)
            } else {
                rows.len() - (side.len() - j)
            };
            while next < last && (rows[next + 1] - y).abs() < (rows[next] - y).abs() {
                next += 1;
            }
            let ty = rows.get(next).copied().unwrap_or(y);
            next += 1;
            let caption = if name.len() as f32 * 6.1 > width - 10. {
                name.replace("Superior ", "Sup. ")
                    .replace("Inferior ", "Inf. ")
                    .replace("Anterior ", "Ant. ")
                    .replace("Posterior ", "Post. ")
                    .replace("articular process", "art. proc.")
                    .replace("Transverse", "Transv.")
            } else {
                name.to_owned()
            };
            lines = lines.line(
                [x, y],
                [end, ty],
                if active { 2. } else { 1. },
                rune::LineCap::Round,
                if active {
                    color
                } else {
                    PANEL_TEXT.alpha(if dim { 0.25 } else { 0.7 })
                },
            );
            let label = row()
                .absolute(if right_side { end } else { left }, ty - 11.)
                .size(width, 22.)
                .center_y()
                .px(5.)
                .radius(6.)
                .fill(if active { GOLD_BG } else { PANEL.alpha(0.88) })
                .hover_fill(CARD_HI)
                .role("button")
                .focusable(true)
                .label(name)
                .on_press(move |s: &mut AppState| select(&mut s.body, i, n));
            let label = if right_side {
                label
            } else {
                label.justify_end()
            };
            layer = layer.child(label.child(txt(
                caption,
                if width < 135. { 9. } else { 10.5 },
                600.,
                if dim {
                    DIM
                } else if b.colored || active {
                    color
                } else {
                    TEXT
                },
            )));
        }
    }
    el().absolute(0., 0.)
        .size(w, h)
        .child(rune::canvas(lines).absolute(0., 0.).size(w, h))
        .child(layer)
}

// Generated by scripts/landmarks.py
#[rustfmt::skip]
fn anchors(id: &str) -> &'static [Anchor] {
    match id {
        "ZA-0-54" => &[ // Left femur
            ("Head", [757, 8705, 147]),
            ("Neck", [1056, 8401, 44]),
            ("Greater trochanter", [1368, 8578, -183]),
            ("Lesser trochanter", [875, 7948, -229]),
            ("Intertrochanteric line", [1140, 8331, 36]),
            ("Intertrochanteric crest", [1167, 8259, -379]),
            ("Shaft", [962, 6432, 114]),
            ("Linea aspera", [988, 6447, -175]),
            ("Popliteal surface", [725, 5040, -257]),
            ("Medial epicondyle", [323, 4671, -349]),
            ("Lateral epicondyle", [1146, 4651, -299]),
            ("Medial condyle", [504, 4308, -245]),
            ("Lateral condyle", [986, 4358, -249]),
            ("Intercondylar fossa", [751, 4540, -347]),
            ("Patellar surface", [783, 4581, -4]),
            ("Adductor tubercle", [438, 4750, -366]),
        ],
        "ZA-0-55" => &[ // Right femur
            ("Head", [-757, 8705, 147]),
            ("Neck", [-1056, 8401, 44]),
            ("Greater trochanter", [-1368, 8578, -183]),
            ("Lesser trochanter", [-875, 7948, -229]),
            ("Intertrochanteric line", [-1140, 8331, 36]),
            ("Intertrochanteric crest", [-1167, 8259, -379]),
            ("Shaft", [-962, 6432, 114]),
            ("Linea aspera", [-988, 6447, -175]),
            ("Popliteal surface", [-725, 5040, -257]),
            ("Medial epicondyle", [-323, 4671, -349]),
            ("Lateral epicondyle", [-1146, 4651, -299]),
            ("Medial condyle", [-504, 4308, -245]),
            ("Lateral condyle", [-986, 4358, -249]),
            ("Intercondylar fossa", [-751, 4540, -347]),
            ("Patellar surface", [-783, 4581, -4]),
            ("Adductor tubercle", [-438, 4750, -366]),
        ],
        "ZA-0-56" => &[ // Left fibula
            ("Head", [1246, 4009, -393]),
            ("Apex", [1101, 4176, -469]),
            ("Neck", [1100, 3820, -362]),
            ("Shaft", [1111, 2444, -428]),
            ("Lateral malleolus", [1024, 553, -522]),
        ],
        "ZA-0-57" => &[ // Right fibula
            ("Head", [-1246, 4009, -393]),
            ("Apex", [-1101, 4176, -469]),
            ("Neck", [-1100, 3820, -362]),
            ("Shaft", [-1111, 2444, -428]),
            ("Lateral malleolus", [-1024, 553, -522]),
        ],
        "ZA-0-58" => &[ // Left patella
            ("Base", [872, 4643, 72]),
            ("Apex", [872, 4241, 55]),
            ("Anterior surface", [890, 4515, 185]),
            ("Medial border", [630, 4447, 101]),
            ("Lateral border", [1057, 4446, 90]),
            ("Medial facet", [738, 4450, 9]),
            ("Lateral facet", [913, 4428, 46]),
        ],
        "ZA-0-59" => &[ // Right patella
            ("Base", [-872, 4643, 72]),
            ("Apex", [-872, 4241, 55]),
            ("Anterior surface", [-890, 4515, 185]),
            ("Medial border", [-630, 4447, 101]),
            ("Lateral border", [-1057, 4446, 90]),
            ("Medial facet", [-738, 4450, 9]),
            ("Lateral facet", [-913, 4428, 46]),
        ],
        "ZA-0-60" => &[ // Left tibia
            ("Medial condyle", [377, 4191, -330]),
            ("Lateral condyle", [1145, 4181, -356]),
            ("Intercondylar eminence", [789, 4330, -361]),
            ("Medial plateau", [589, 4271, -300]),
            ("Lateral plateau", [984, 4286, -309]),
            ("Tibial tuberosity", [840, 3988, 45]),
            ("Anterior border", [822, 2599, -66]),
            ("Shaft", [682, 2196, -289]),
            ("Medial malleolus", [545, 755, -333]),
            ("Fibular notch", [944, 946, -382]),
            ("Inferior articular surface", [783, 871, -401]),
        ],
        "ZA-0-61" => &[ // Right tibia
            ("Medial condyle", [-377, 4191, -330]),
            ("Lateral condyle", [-1145, 4181, -356]),
            ("Intercondylar eminence", [-789, 4330, -361]),
            ("Medial plateau", [-589, 4271, -300]),
            ("Lateral plateau", [-984, 4286, -309]),
            ("Tibial tuberosity", [-840, 3988, 45]),
            ("Anterior border", [-822, 2599, -66]),
            ("Shaft", [-682, 2196, -289]),
            ("Medial malleolus", [-545, 755, -333]),
            ("Fibular notch", [-944, 946, -382]),
            ("Inferior articular surface", [-783, 871, -401]),
        ],
        "ZA-0-62" => &[ // Left hip bone
            ("Iliac crest", [994, 10118, -246]),
            ("Iliac fossa", [1031, 9619, -33]),
            ("Anterior superior iliac spine", [1200, 9456, 559]),
            ("Posterior superior iliac spine", [456, 9571, -863]),
            ("Acetabulum", [637, 8727, -148]),
            ("Ischial tuberosity", [437, 7978, -345]),
            ("Pubic symphyseal surface", [32, 8454, 326]),
            ("Superior pubic ramus", [346, 8590, 313]),
            ("Inferior pubic ramus", [174, 8180, 167]),
        ],
        "ZA-0-63" => &[ // Right hip bone
            ("Iliac crest", [-994, 10118, -246]),
            ("Iliac fossa", [-1031, 9619, -33]),
            ("Anterior superior iliac spine", [-1200, 9456, 559]),
            ("Posterior superior iliac spine", [-456, 9571, -863]),
            ("Acetabulum", [-637, 8727, -148]),
            ("Ischial tuberosity", [-437, 7978, -345]),
            ("Pubic symphyseal surface", [-32, 8454, 326]),
            ("Superior pubic ramus", [-346, 8590, 313]),
            ("Inferior pubic ramus", [-174, 8180, 167]),
        ],
        "ZA-0-84" => &[ // Left humerus
            ("Head", [1457, 13878, -280]),
            ("Greater tubercle", [1937, 13936, -251]),
            ("Lesser tubercle", [1710, 13815, -16]),
            ("Intertubercular groove", [1798, 13757, -104]),
            ("Surgical neck", [1775, 13552, -144]),
            ("Shaft", [1971, 12456, -273]),
            ("Medial epicondyle", [1846, 11056, -342]),
            ("Lateral epicondyle", [2477, 11086, -414]),
            ("Trochlea", [2094, 10911, -255]),
            ("Capitulum", [2337, 11007, -298]),
            ("Olecranon fossa", [2125, 11160, -395]),
        ],
        "ZA-0-85" => &[ // Right humerus
            ("Head", [-1457, 13878, -280]),
            ("Greater tubercle", [-1937, 13936, -251]),
            ("Lesser tubercle", [-1710, 13815, -16]),
            ("Intertubercular groove", [-1798, 13757, -104]),
            ("Surgical neck", [-1775, 13552, -144]),
            ("Shaft", [-1971, 12456, -273]),
            ("Medial epicondyle", [-1846, 11056, -342]),
            ("Lateral epicondyle", [-2477, 11086, -414]),
            ("Trochlea", [-2094, 10911, -255]),
            ("Capitulum", [-2337, 11007, -298]),
            ("Olecranon fossa", [-2125, 11160, -395]),
        ],
        "ZA-0-108" => &[ // Left radius
            ("Head", [2401, 10931, -250]),
            ("Neck", [2430, 10750, -334]),
            ("Radial tuberosity", [2324, 10597, -263]),
            ("Shaft", [2556, 9689, -93]),
            ("Styloid process", [2854, 8564, 172]),
            ("Ulnar notch", [2571, 8686, 139]),
        ],
        "ZA-0-109" => &[ // Right radius
            ("Head", [-2401, 10931, -250]),
            ("Neck", [-2430, 10750, -334]),
            ("Radial tuberosity", [-2324, 10597, -263]),
            ("Shaft", [-2556, 9689, -93]),
            ("Styloid process", [-2854, 8564, 172]),
            ("Ulnar notch", [-2571, 8686, 139]),
        ],
        "ZA-0-122" => &[ // Left ulna
            ("Olecranon", [2113, 11107, -462]),
            ("Trochlear notch", [2116, 11010, -453]),
            ("Coronoid process", [2110, 10839, -240]),
            ("Shaft", [2274, 9783, -190]),
            ("Head", [2455, 8671, 221]),
            ("Styloid process", [2443, 8560, 121]),
        ],
        "ZA-0-123" => &[ // Right ulna
            ("Olecranon", [-2113, 11107, -462]),
            ("Trochlear notch", [-2116, 11010, -453]),
            ("Coronoid process", [-2110, 10839, -240]),
            ("Shaft", [-2274, 9783, -190]),
            ("Head", [-2455, 8671, 221]),
            ("Styloid process", [-2443, 8560, 121]),
        ],
        "ZA-0-124" => &[ // Left clavicle
            ("Sternal end", [113, 13968, 298]),
            ("Shaft", [801, 14060, 253]),
            ("Acromial end", [1542, 14200, -337]),
        ],
        "ZA-0-125" => &[ // Right clavicle
            ("Sternal end", [-113, 13968, 298]),
            ("Shaft", [-801, 14060, 253]),
            ("Acromial end", [-1542, 14200, -337]),
        ],
        "ZA-0-126" => &[ // Left scapula
            ("Acromion", [1735, 14121, -444]),
            ("Coracoid process", [1358, 13912, 12]),
            ("Glenoid cavity", [1418, 13822, -280]),
            ("Spine", [1089, 13811, -946]),
            ("Medial border", [642, 13408, -1030]),
            ("Inferior angle", [931, 12544, -1011]),
            ("Infraspinous fossa", [953, 13391, -905]),
            ("Subscapular fossa", [1101, 13386, -756]),
        ],
        "ZA-0-127" => &[ // Right scapula
            ("Acromion", [-1735, 14121, -444]),
            ("Coracoid process", [-1358, 13912, 12]),
            ("Glenoid cavity", [-1418, 13822, -280]),
            ("Spine", [-1089, 13811, -946]),
            ("Medial border", [-642, 13408, -1030]),
            ("Inferior angle", [-931, 12544, -1011]),
            ("Infraspinous fossa", [-953, 13391, -905]),
            ("Subscapular fossa", [-1101, 13386, -756]),
        ],
        "ZA-0-148" => &[ // Mandible
            ("Mental protuberance", [0, 15039, 819]),
            ("Body", [0, 15177, 829]),
            ("Head · L", [438, 15781, 83]),
            ("Head · R", [-438, 15781, 83]),
            ("Neck · L", [483, 15640, 107]),
            ("Neck · R", [-483, 15640, 107]),
            ("Coronoid process · L", [429, 15671, 458]),
            ("Coronoid process · R", [-429, 15671, 458]),
            ("Mandibular notch · L", [430, 15582, 305]),
            ("Mandibular notch · R", [-435, 15579, 299]),
            ("Ramus · L", [441, 15418, 206]),
            ("Ramus · R", [-441, 15418, 206]),
            ("Angle · L", [391, 15250, 138]),
            ("Angle · R", [-391, 15250, 138]),
        ],
        "ZA-0-177" => &[ // Left eighth rib
            ("Head", [175, 12801, -641]),
            ("Neck", [289, 12752, -746]),
            ("Tubercle", [374, 12692, -853]),
            ("Shaft", [1352, 11794, 26]),
            ("Anterior end", [1142, 11353, 599]),
        ],
        "ZA-0-178" => &[ // Right eighth rib
            ("Head", [-175, 12801, -641]),
            ("Neck", [-289, 12752, -746]),
            ("Tubercle", [-374, 12692, -853]),
            ("Shaft", [-1352, 11794, 26]),
            ("Anterior end", [-1142, 11353, 599]),
        ],
        "ZA-0-179" => &[ // Left eleventh rib
            ("Head", [199, 11815, -413]),
            ("Shaft", [593, 11552, -782]),
            ("Free end", [1128, 10591, -22]),
        ],
        "ZA-0-180" => &[ // Right eleventh rib
            ("Head", [-199, 11815, -413]),
            ("Shaft", [-593, 11552, -782]),
            ("Free end", [-1128, 10591, -22]),
        ],
        "ZA-0-181" => &[ // Left twelfth rib
            ("Head", [195, 11427, -284]),
            ("Shaft", [542, 11112, -681]),
            ("Free end", [815, 10565, -384]),
        ],
        "ZA-0-182" => &[ // Right twelfth rib
            ("Head", [-195, 11427, -284]),
            ("Shaft", [-542, 11112, -681]),
            ("Free end", [-815, 10565, -384]),
        ],
        "ZA-0-183" => &[ // Left ninth rib
            ("Head", [182, 12553, -568]),
            ("Neck", [273, 12453, -671]),
            ("Tubercle", [373, 12368, -785]),
            ("Shaft", [1333, 11395, 58]),
            ("Anterior end", [1232, 11039, 322]),
        ],
        "ZA-0-184" => &[ // Right ninth rib
            ("Head", [-182, 12553, -568]),
            ("Neck", [-273, 12453, -671]),
            ("Tubercle", [-373, 12368, -785]),
            ("Shaft", [-1333, 11395, 58]),
            ("Anterior end", [-1232, 11039, 322]),
        ],
        "ZA-0-185" => &[ // Left tenth rib
            ("Head", [186, 12236, -476]),
            ("Neck", [271, 12140, -598]),
            ("Tubercle", [380, 12059, -704]),
            ("Shaft", [1314, 10986, 6]),
            ("Anterior end", [1212, 10725, 180]),
        ],
        "ZA-0-186" => &[ // Right tenth rib
            ("Head", [-186, 12236, -476]),
            ("Neck", [-271, 12140, -598]),
            ("Tubercle", [-380, 12059, -704]),
            ("Shaft", [-1314, 10986, 6]),
            ("Anterior end", [-1212, 10725, 180]),
        ],
        "ZA-0-187" => &[ // Left fifth rib
            ("Head", [155, 13591, -544]),
            ("Neck", [255, 13580, -659]),
            ("Tubercle", [377, 13576, -774]),
            ("Shaft", [1313, 12965, -9]),
            ("Anterior end", [838, 12413, 977]),
        ],
        "ZA-0-188" => &[ // Right fifth rib
            ("Head", [-155, 13591, -544]),
            ("Neck", [-255, 13580, -659]),
            ("Tubercle", [-377, 13576, -774]),
            ("Shaft", [-1313, 12965, -9]),
            ("Anterior end", [-838, 12413, 977]),
        ],
        "ZA-0-189" => &[ // Left first rib
            ("Head", [163, 14355, -215]),
            ("Neck", [255, 14407, -276]),
            ("Tubercle", [348, 14437, -335]),
            ("Shaft", [711, 14081, 55]),
            ("Anterior end", [541, 13872, 348]),
        ],
        "ZA-0-190" => &[ // Right first rib
            ("Head", [-163, 14355, -215]),
            ("Neck", [-255, 14407, -276]),
            ("Tubercle", [-348, 14437, -335]),
            ("Shaft", [-711, 14081, 55]),
            ("Anterior end", [-541, 13872, 348]),
        ],
        "ZA-0-191" => &[ // Left fourth rib
            ("Head", [158, 13831, -447]),
            ("Neck", [271, 13851, -569]),
            ("Tubercle", [378, 13880, -722]),
            ("Shaft", [1253, 13256, -21]),
            ("Anterior end", [702, 12775, 902]),
        ],
        "ZA-0-192" => &[ // Right fourth rib
            ("Head", [-158, 13831, -447]),
            ("Neck", [-271, 13851, -569]),
            ("Tubercle", [-378, 13880, -722]),
            ("Shaft", [-1253, 13256, -21]),
            ("Anterior end", [-702, 12775, 902]),
        ],
        "ZA-0-193" => &[ // Left second rib
            ("Head", [173, 14248, -304]),
            ("Neck", [251, 14269, -379]),
            ("Tubercle", [350, 14294, -450]),
            ("Shaft", [994, 13908, -61]),
            ("Anterior end", [459, 13451, 639]),
        ],
        "ZA-0-194" => &[ // Right second rib
            ("Head", [-173, 14248, -304]),
            ("Neck", [-251, 14269, -379]),
            ("Tubercle", [-350, 14294, -450]),
            ("Shaft", [-994, 13908, -61]),
            ("Anterior end", [-459, 13451, 639]),
        ],
        "ZA-0-195" => &[ // Left seventh rib
            ("Head", [165, 13084, -660]),
            ("Neck", [278, 13029, -764]),
            ("Tubercle", [378, 12996, -839]),
            ("Shaft", [1416, 12170, 135]),
            ("Anterior end", [1102, 11715, 776]),
        ],
        "ZA-0-196" => &[ // Right seventh rib
            ("Head", [-165, 13084, -660]),
            ("Neck", [-278, 13029, -764]),
            ("Tubercle", [-378, 12996, -839]),
            ("Shaft", [-1416, 12170, 135]),
            ("Anterior end", [-1102, 11715, 776]),
        ],
        "ZA-0-197" => &[ // Left sixth rib
            ("Head", [158, 13327, -614]),
            ("Neck", [277, 13316, -729]),
            ("Tubercle", [380, 13301, -857]),
            ("Shaft", [1388, 12535, 52]),
            ("Anterior end", [942, 12059, 929]),
        ],
        "ZA-0-198" => &[ // Right sixth rib
            ("Head", [-158, 13327, -614]),
            ("Neck", [-277, 13316, -729]),
            ("Tubercle", [-380, 13301, -857]),
            ("Shaft", [-1388, 12535, 52]),
            ("Anterior end", [-942, 12059, 929]),
        ],
        "ZA-0-199" => &[ // Left third rib
            ("Head", [171, 14098, -402]),
            ("Neck", [259, 14105, -510]),
            ("Tubercle", [378, 14080, -597]),
            ("Shaft", [1125, 13602, -100]),
            ("Anterior end", [532, 13108, 725]),
        ],
        "ZA-0-200" => &[ // Right third rib
            ("Head", [-171, 14098, -402]),
            ("Neck", [-259, 14105, -510]),
            ("Tubercle", [-378, 14080, -597]),
            ("Shaft", [-1125, 13602, -100]),
            ("Anterior end", [-532, 13108, 725]),
        ],
        "ZA-0-224" => &[ // Atlas (C1)
            ("Anterior tubercle", [1, 15409, 30]),
            ("Facet for dens", [0, 15427, -30]),
            ("Posterior tubercle", [0, 15392, -458]),
            ("Posterior arch", [102, 15435, -377]),
            ("Lateral mass · L", [128, 15423, -169]),
            ("Lateral mass · R", [-128, 15423, -169]),
            ("Transverse process · L", [428, 15402, -148]),
            ("Transverse process · R", [-428, 15402, -148]),
            ("Superior articular facet · L", [183, 15483, -146]),
            ("Superior articular facet · R", [-183, 15483, -146]),
            ("Inferior articular facet · L", [195, 15360, -142]),
            ("Inferior articular facet · R", [-194, 15360, -142]),
            ("Transverse foramen · L", [257, 15416, -128]),
            ("Transverse foramen · R", [-257, 15416, -128]),
            ("Vertebral artery groove · L", [186, 15437, -285]),
            ("Vertebral artery groove · R", [-186, 15437, -285]),
        ],
        "ZA-0-225" => &[ // Axis (C2)
            ("Dens", [0, 15514, -92]),
            ("Anterior facet of dens", [0, 15417, -26]),
            ("Posterior facet of dens", [0, 15438, -145]),
            ("Vertebral body", [-4, 15242, 1]),
            ("Inferior endplate", [0, 15191, -68]),
            ("Spinous process", [0, 15122, -519]),
            ("Lamina · L", [106, 15232, -342]),
            ("Lamina · R", [-106, 15232, -342]),
            ("Transverse process · L", [266, 15188, -128]),
            ("Transverse process · R", [-266, 15188, -128]),
            ("Superior articular facet · L", [156, 15354, -113]),
            ("Superior articular facet · R", [-156, 15354, -113]),
            ("Inferior articular process · L", [175, 15153, -260]),
            ("Inferior articular process · R", [-175, 15153, -260]),
        ],
        "ZA-0-226" => &[ // Vertebra C3
            ("Vertebral body", [-3, 15087, 0]),
            ("Superior endplate", [0, 15160, -71]),
            ("Inferior endplate", [0, 15030, -66]),
            ("Vertebral foramen", [0, 15099, -146]),
            ("Spinous process", [0, 14944, -539]),
            ("Pedicle · L", [151, 15135, -196]),
            ("Pedicle · R", [-151, 15135, -196]),
            ("Lamina · L", [80, 15076, -317]),
            ("Lamina · R", [-80, 15076, -317]),
            ("Transverse process · L", [282, 15045, -204]),
            ("Transverse process · R", [-282, 15045, -204]),
            ("Superior articular process · L", [199, 15167, -186]),
            ("Superior articular process · R", [-199, 15167, -186]),
        ],
        "ZA-0-227" => &[ // Vertebra C4
            ("Vertebral body", [1, 14936, -6]),
            ("Superior endplate", [1, 14995, -72]),
            ("Inferior endplate", [1, 14873, -68]),
            ("Vertebral foramen", [1, 14956, -153]),
            ("Spinous process", [1, 14822, -526]),
            ("Pedicle · L", [135, 14989, -196]),
            ("Pedicle · R", [-133, 14989, -196]),
            ("Lamina · L", [83, 14925, -306]),
            ("Lamina · R", [-82, 14925, -306]),
            ("Transverse process · L", [290, 14909, -119]),
            ("Transverse process · R", [-288, 14909, -119]),
            ("Superior articular process · L", [214, 15041, -184]),
            ("Superior articular process · R", [-213, 15041, -184]),
        ],
        "ZA-0-228" => &[ // Vertebra C5
            ("Vertebral body", [0, 14787, -18]),
            ("Superior endplate", [3, 14842, -93]),
            ("Inferior endplate", [0, 14717, -79]),
            ("Vertebral foramen", [0, 14780, -166]),
            ("Spinous process", [-2, 14702, -580]),
            ("Pedicle · L", [122, 14829, -209]),
            ("Pedicle · R", [-122, 14829, -209]),
            ("Lamina · L", [86, 14795, -313]),
            ("Lamina · R", [-86, 14795, -313]),
            ("Transverse process · L", [306, 14762, -149]),
            ("Transverse process · R", [-306, 14762, -149]),
            ("Superior articular process · L", [212, 14899, -185]),
            ("Superior articular process · R", [-212, 14899, -185]),
        ],
        "ZA-0-229" => &[ // Vertebra C6
            ("Vertebral body", [0, 14611, -43]),
            ("Superior endplate", [0, 14671, -97]),
            ("Inferior endplate", [0, 14548, -95]),
            ("Vertebral foramen", [0, 14605, -199]),
            ("Spinous process", [0, 14581, -667]),
            ("Pedicle · L", [149, 14656, -235]),
            ("Pedicle · R", [-149, 14656, -235]),
            ("Lamina · L", [63, 14652, -327]),
            ("Lamina · R", [-63, 14652, -327]),
            ("Transverse process · L", [302, 14634, -172]),
            ("Transverse process · R", [-302, 14634, -172]),
            ("Superior articular process · L", [215, 14759, -233]),
            ("Superior articular process · R", [-215, 14759, -233]),
        ],
        "ZA-0-230" => &[ // Vertebra C7
            ("Vertebral body", [8, 14459, -87]),
            ("Superior endplate", [-11, 14528, -130]),
            ("Inferior endplate", [0, 14391, -136]),
            ("Vertebral foramen", [0, 14458, -264]),
            ("Spinous process", [0, 14442, -770]),
            ("Pedicle · L", [142, 14514, -287]),
            ("Pedicle · R", [-142, 14514, -287]),
            ("Lamina · L", [89, 14516, -382]),
            ("Lamina · R", [-89, 14516, -382]),
            ("Transverse process · L", [355, 14560, -260]),
            ("Transverse process · R", [-355, 14560, -260]),
            ("Superior articular process · L", [203, 14623, -244]),
            ("Superior articular process · R", [-203, 14623, -244]),
        ],
        "ZA-0-231" => &[ // Coccyx
            ("Base", [0, 8554, -807]),
            ("Apex", [0, 8305, -728]),
            ("Coccygeal cornu · L", [36, 8610, -779]),
            ("Coccygeal cornu · R", [-41, 8611, -785]),
            ("Transverse process · L", [166, 8529, -763]),
            ("Transverse process · R", [-166, 8529, -763]),
        ],
        "ZA-0-232" => &[ // Vertebra L1
            ("Vertebral body", [0, 11193, 81]),
            ("Superior endplate", [0, 11296, -80]),
            ("Inferior endplate", [0, 11031, -75]),
            ("Vertebral foramen", [4, 11189, -255]),
            ("Spinous process", [1, 10881, -707]),
            ("Pedicle · L", [120, 11139, -309]),
            ("Pedicle · R", [-120, 11139, -309]),
            ("Lamina · L", [71, 11040, -443]),
            ("Lamina · R", [-71, 11040, -443]),
            ("Transverse process · L", [371, 11114, -422]),
            ("Transverse process · R", [-371, 11114, -422]),
            ("Superior articular process · L", [121, 11185, -436]),
            ("Superior articular process · R", [-120, 11198, -430]),
            ("Inferior articular process · L", [129, 10861, -382]),
            ("Inferior articular process · R", [-128, 10866, -385]),
            ("Pars interarticularis · L", [134, 11023, -414]),
            ("Pars interarticularis · R", [-135, 11033, -416]),
            ("Mammillary process · L", [181, 11180, -549]),
            ("Mammillary process · R", [-181, 11180, -549]),
        ],
        "ZA-0-233" => &[ // Vertebra L2
            ("Vertebral body", [0, 10863, 137]),
            ("Superior endplate", [0, 10964, -22]),
            ("Inferior endplate", [-4, 10701, -25]),
            ("Vertebral foramen", [4, 10862, -193]),
            ("Spinous process", [0, 10558, -655]),
            ("Pedicle · L", [118, 10843, -258]),
            ("Pedicle · R", [-118, 10843, -258]),
            ("Lamina · L", [64, 10724, -396]),
            ("Lamina · R", [-64, 10724, -396]),
            ("Transverse process · L", [418, 10829, -401]),
            ("Transverse process · R", [-418, 10829, -401]),
            ("Superior articular process · L", [128, 10934, -358]),
            ("Superior articular process · R", [-128, 10934, -358]),
            ("Inferior articular process · L", [152, 10555, -357]),
            ("Inferior articular process · R", [-150, 10554, -355]),
            ("Pars interarticularis · L", [157, 10744, -373]),
            ("Pars interarticularis · R", [-142, 10745, -379]),
            ("Mammillary process · L", [191, 10882, -477]),
            ("Mammillary process · R", [-191, 10882, -477]),
        ],
        "ZA-0-234" => &[ // Vertebra L3
            ("Vertebral body", [0, 10504, 184]),
            ("Superior endplate", [0, 10625, 23]),
            ("Inferior endplate", [0, 10339, 25]),
            ("Vertebral foramen", [0, 10509, -168]),
            ("Spinous process", [0, 10300, -654]),
            ("Pedicle · L", [128, 10511, -214]),
            ("Pedicle · R", [-128, 10511, -214]),
            ("Lamina · L", [61, 10441, -362]),
            ("Lamina · R", [-61, 10441, -362]),
            ("Transverse process · L", [417, 10502, -323]),
            ("Transverse process · R", [-416, 10501, -321]),
            ("Superior articular process · L", [139, 10601, -301]),
            ("Superior articular process · R", [-138, 10601, -301]),
            ("Inferior articular process · L", [154, 10292, -412]),
            ("Inferior articular process · R", [-154, 10292, -412]),
            ("Pars interarticularis · L", [154, 10436, -349]),
            ("Pars interarticularis · R", [-154, 10436, -349]),
            ("Mammillary process · L", [202, 10588, -439]),
            ("Mammillary process · R", [-199, 10589, -437]),
        ],
        "ZA-0-235" => &[ // Vertebra L4
            ("Vertebral body", [0, 10179, 167]),
            ("Superior endplate", [0, 10279, -7]),
            ("Inferior endplate", [0, 10026, 10]),
            ("Vertebral foramen", [0, 10159, -198]),
            ("Spinous process", [0, 10033, -661]),
            ("Pedicle · L", [131, 10203, -246]),
            ("Pedicle · R", [-131, 10203, -246]),
            ("Lamina · L", [72, 10137, -418]),
            ("Lamina · R", [-72, 10137, -418]),
            ("Transverse process · L", [443, 10223, -331]),
            ("Transverse process · R", [-443, 10223, -331]),
            ("Superior articular process · L", [172, 10305, -316]),
            ("Superior articular process · R", [-163, 10307, -309]),
            ("Inferior articular process · L", [204, 9997, -441]),
            ("Inferior articular process · R", [-204, 9997, -441]),
            ("Pars interarticularis · L", [188, 10117, -369]),
            ("Pars interarticularis · R", [-188, 10117, -369]),
            ("Mammillary process · L", [242, 10281, -447]),
            ("Mammillary process · R", [-242, 10281, -447]),
        ],
        "ZA-0-236" => &[ // Vertebra L5
            ("Vertebral body", [0, 9782, 90]),
            ("Superior endplate", [0, 9933, -103]),
            ("Inferior endplate", [0, 9662, -94]),
            ("Vertebral foramen", [0, 9870, -275]),
            ("Spinous process", [0, 9815, -702]),
            ("Pedicle · L", [138, 9897, -340]),
            ("Pedicle · R", [-138, 9897, -340]),
            ("Lamina · L", [91, 9870, -490]),
            ("Lamina · R", [-91, 9870, -490]),
            ("Transverse process · L", [527, 9967, -329]),
            ("Transverse process · R", [-527, 9967, -329]),
            ("Superior articular process · L", [203, 10026, -339]),
            ("Superior articular process · R", [-203, 10026, -339]),
            ("Inferior articular process · L", [210, 9704, -502]),
            ("Inferior articular process · R", [-210, 9704, -502]),
            ("Pars interarticularis · L", [228, 9837, -418]),
            ("Pars interarticularis · R", [-228, 9837, -418]),
            ("Mammillary process · L", [290, 9992, -444]),
            ("Mammillary process · R", [-290, 9992, -444]),
        ],
        "ZA-0-237" => &[ // Sacrum
            ("Promontory", [-3, 9472, -39]),
            ("Base", [0, 9565, -202]),
            ("Sacral canal", [3, 9503, -416]),
            ("Median sacral crest", [0, 9089, -928]),
            ("Sacral hiatus", [0, 8821, -900]),
            ("Apex", [3, 8660, -806]),
            ("Pelvic surface", [21, 9236, -501]),
            ("Sacral ala · L", [456, 9641, -331]),
            ("Sacral ala · R", [-457, 9641, -331]),
            ("Auricular surface · L", [582, 9435, -311]),
            ("Auricular surface · R", [-583, 9435, -311]),
            ("Superior articular process · L", [223, 9787, -389]),
            ("Superior articular process · R", [-224, 9787, -389]),
            ("Sacral cornu · L", [94, 8754, -902]),
            ("Sacral cornu · R", [-98, 8752, -904]),
        ],
        "ZA-0-238" => &[ // Vertebra T1
            ("Vertebral body", [0, 14345, -117]),
            ("Superior endplate", [0, 14421, -259]),
            ("Inferior endplate", [0, 14264, -253]),
            ("Vertebral foramen", [0, 14355, -315]),
            ("Spinous process", [16, 14266, -833]),
            ("Pedicle · L", [123, 14396, -340]),
            ("Pedicle · R", [-123, 14396, -340]),
            ("Lamina · L", [87, 14386, -446]),
            ("Lamina · R", [-87, 14386, -446]),
            ("Transverse process · L", [387, 14470, -364]),
            ("Transverse process · R", [-387, 14473, -366]),
            ("Superior articular process · L", [186, 14507, -309]),
            ("Superior articular process · R", [-186, 14507, -309]),
        ],
        "ZA-0-239" => &[ // Vertebra T2
            ("Vertebral body", [19, 14175, -168]),
            ("Superior endplate", [0, 14246, -313]),
            ("Inferior endplate", [0, 14065, -296]),
            ("Vertebral foramen", [0, 14130, -400]),
            ("Spinous process", [-14, 14062, -892]),
            ("Pedicle · L", [104, 14206, -421]),
            ("Pedicle · R", [-111, 14206, -428]),
            ("Lamina · L", [84, 14189, -522]),
            ("Lamina · R", [-84, 14191, -521]),
            ("Transverse process · L", [374, 14334, -512]),
            ("Transverse process · R", [-374, 14334, -512]),
            ("Superior articular process · L", [162, 14349, -397]),
            ("Superior articular process · R", [-166, 14350, -394]),
        ],
        "ZA-0-240" => &[ // Vertebra T3
            ("Vertebral body", [0, 13954, -232]),
            ("Superior endplate", [0, 14040, -374]),
            ("Inferior endplate", [9, 13834, -363]),
            ("Vertebral foramen", [-4, 13937, -477]),
            ("Spinous process", [6, 13805, -1004]),
            ("Pedicle · L", [92, 13990, -514]),
            ("Pedicle · R", [-92, 13990, -514]),
            ("Lamina · L", [81, 13987, -620]),
            ("Lamina · R", [-81, 13987, -620]),
            ("Transverse process · L", [344, 14116, -649]),
            ("Transverse process · R", [-344, 14116, -649]),
            ("Superior articular process · L", [135, 14169, -472]),
            ("Superior articular process · R", [-133, 14150, -472]),
        ],
        "ZA-0-241" => &[ // Vertebra T4
            ("Vertebral body", [0, 13721, -307]),
            ("Superior endplate", [6, 13816, -435]),
            ("Inferior endplate", [0, 13626, -434]),
            ("Vertebral foramen", [0, 13723, -550]),
            ("Spinous process", [7, 13607, -1008]),
            ("Pedicle · L", [104, 13774, -599]),
            ("Pedicle · R", [-104, 13774, -599]),
            ("Lamina · L", [88, 13778, -696]),
            ("Lamina · R", [-88, 13778, -696]),
            ("Transverse process · L", [353, 13824, -731]),
            ("Transverse process · R", [-353, 13824, -731]),
            ("Superior articular process · L", [146, 13943, -600]),
            ("Superior articular process · R", [-146, 13943, -600]),
        ],
        "ZA-0-242" => &[ // Vertebra T5
            ("Vertebral body", [0, 13473, -345]),
            ("Superior endplate", [0, 13576, -477]),
            ("Inferior endplate", [0, 13371, -470]),
            ("Vertebral foramen", [0, 13460, -596]),
            ("Spinous process", [0, 13241, -992]),
            ("Pedicle · L", [96, 13527, -651]),
            ("Pedicle · R", [-96, 13527, -651]),
            ("Lamina · L", [79, 13499, -751]),
            ("Lamina · R", [-79, 13499, -751]),
            ("Transverse process · L", [375, 13590, -802]),
            ("Transverse process · R", [-375, 13590, -802]),
            ("Superior articular process · L", [139, 13717, -677]),
            ("Superior articular process · R", [-147, 13713, -674]),
        ],
        "ZA-0-243" => &[ // Vertebra T6
            ("Vertebral body", [19, 13224, -344]),
            ("Superior endplate", [1, 13321, -479]),
            ("Inferior endplate", [0, 13114, -480]),
            ("Vertebral foramen", [0, 13222, -618]),
            ("Spinous process", [3, 12873, -1001]),
            ("Pedicle · L", [76, 13281, -659]),
            ("Pedicle · R", [-76, 13281, -659]),
            ("Lamina · L", [78, 13241, -763]),
            ("Lamina · R", [-78, 13241, -763]),
            ("Transverse process · L", [378, 13304, -883]),
            ("Transverse process · R", [-378, 13304, -883]),
            ("Superior articular process · L", [133, 13418, -705]),
            ("Superior articular process · R", [-133, 13418, -705]),
        ],
        "ZA-0-244" => &[ // Vertebra T7
            ("Vertebral body", [0, 12950, -331]),
            ("Superior endplate", [-4, 13052, -455]),
            ("Inferior endplate", [0, 12844, -467]),
            ("Vertebral foramen", [0, 12924, -629]),
            ("Spinous process", [4, 12653, -982]),
            ("Pedicle · L", [81, 12999, -669]),
            ("Pedicle · R", [-81, 12999, -669]),
            ("Lamina · L", [77, 12947, -779]),
            ("Lamina · R", [-77, 12947, -779]),
            ("Transverse process · L", [382, 12952, -842]),
            ("Transverse process · R", [-382, 12952, -842]),
            ("Superior articular process · L", [150, 13134, -774]),
            ("Superior articular process · R", [-130, 13133, -753]),
        ],
        "ZA-0-245" => &[ // Vertebra T8
            ("Vertebral body", [0, 12656, -282]),
            ("Superior endplate", [0, 12787, -411]),
            ("Inferior endplate", [0, 12573, -407]),
            ("Vertebral foramen", [-6, 12688, -599]),
            ("Spinous process", [0, 12350, -1002]),
            ("Pedicle · L", [108, 12754, -638]),
            ("Pedicle · R", [-108, 12754, -638]),
            ("Lamina · L", [69, 12668, -805]),
            ("Lamina · R", [-69, 12668, -805]),
            ("Transverse process · L", [349, 12622, -816]),
            ("Transverse process · R", [-349, 12622, -816]),
            ("Superior articular process · L", [142, 12818, -774]),
            ("Superior articular process · R", [-142, 12818, -774]),
        ],
        "ZA-0-246" => &[ // Vertebra T9
            ("Vertebral body", [0, 12388, -232]),
            ("Superior endplate", [0, 12514, -348]),
            ("Inferior endplate", [0, 12289, -341]),
            ("Vertebral foramen", [9, 12408, -574]),
            ("Spinous process", [1, 12115, -964]),
            ("Pedicle · L", [89, 12451, -623]),
            ("Pedicle · R", [-89, 12451, -623]),
            ("Lamina · L", [81, 12386, -758]),
            ("Lamina · R", [-81, 12386, -758]),
            ("Transverse process · L", [359, 12340, -792]),
            ("Transverse process · R", [-359, 12340, -792]),
            ("Superior articular process · L", [148, 12534, -728]),
            ("Superior articular process · R", [-156, 12533, -724]),
        ],
        "ZA-0-247" => &[ // Vertebra T10
            ("Vertebral body", [1, 12110, -175]),
            ("Superior endplate", [1, 12238, -280]),
            ("Inferior endplate", [1, 12005, -279]),
            ("Vertebral foramen", [1, 12131, -521]),
            ("Spinous process", [12, 11750, -920]),
            ("Pedicle · L", [95, 12186, -553]),
            ("Pedicle · R", [-94, 12186, -553]),
            ("Lamina · L", [78, 12078, -691]),
            ("Lamina · R", [-83, 12075, -696]),
            ("Transverse process · L", [376, 12053, -711]),
            ("Transverse process · R", [-375, 12053, -711]),
            ("Superior articular process · L", [142, 12229, -676]),
            ("Superior articular process · R", [-144, 12229, -675]),
        ],
        "ZA-0-248" => &[ // Vertebra T11
            ("Vertebral body", [0, 11795, -80]),
            ("Superior endplate", [0, 11946, -195]),
            ("Inferior endplate", [0, 11696, -195]),
            ("Vertebral foramen", [16, 11861, -449]),
            ("Spinous process", [0, 11549, -842]),
            ("Pedicle · L", [99, 11870, -501]),
            ("Pedicle · R", [-99, 11870, -501]),
            ("Lamina · L", [89, 11731, -627]),
            ("Lamina · R", [-89, 11731, -627]),
            ("Transverse process · L", [289, 11789, -623]),
            ("Transverse process · R", [-289, 11789, -623]),
            ("Superior articular process · L", [138, 11913, -550]),
            ("Superior articular process · R", [-138, 11913, -550]),
        ],
        "ZA-0-249" => &[ // Vertebra T12
            ("Vertebral body", [0, 11504, 1]),
            ("Superior endplate", [0, 11641, -102]),
            ("Inferior endplate", [0, 11378, -111]),
            ("Vertebral foramen", [0, 11516, -343]),
            ("Spinous process", [0, 11211, -769]),
            ("Pedicle · L", [104, 11569, -385]),
            ("Pedicle · R", [-104, 11569, -385]),
            ("Lamina · L", [81, 11362, -527]),
            ("Lamina · R", [-81, 11362, -527]),
            ("Transverse process · L", [231, 11443, -524]),
            ("Transverse process · R", [-231, 11443, -524]),
            ("Superior articular process · L", [139, 11601, -545]),
            ("Superior articular process · R", [-139, 11601, -545]),
        ],
        "FJ3259" => &[ // Left femur
            ("Head", [803, 8923, 6]),
            ("Neck", [963, 8693, -103]),
            ("Greater trochanter", [1368, 8870, -257]),
            ("Lesser trochanter", [971, 8250, -424]),
            ("Shaft", [906, 6706, -157]),
            ("Medial condyle", [522, 4462, -246]),
            ("Lateral condyle", [918, 4519, -228]),
        ],
        "FJ3365" => &[ // Right femur
            ("Head", [-812, 8939, 4]),
            ("Neck", [-958, 8711, -94]),
            ("Greater trochanter", [-1353, 8869, -259]),
            ("Lesser trochanter", [-960, 8239, -419]),
            ("Shaft", [-1110, 6617, 23]),
            ("Medial condyle", [-497, 4463, -257]),
            ("Lateral condyle", [-939, 4517, -282]),
        ],
        _ => &[],
    }
}

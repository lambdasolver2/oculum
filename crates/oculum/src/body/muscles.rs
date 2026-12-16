//! Regional dissections and illustrative joint motion for the detailed atlas.
use super::*;
use std::time::Duration;

#[derive(Default)]
pub(super) struct Explorer {
    pub scene: Option<&'static str>,
    pub motion: Option<usize>,
    pub playing: bool,
    progress: f32,
    speed: usize,
    last: f64,
    reverse: bool,
}
const GROUPS: [&str; 8] = [
    "Locomotion",
    "Strength training",
    "Shoulder",
    "Elbow",
    "Wrist",
    "Hip",
    "Knee",
    "Ankle",
];
// Display ranges are teaching examples, not clinical targets. The ID is shared
// with the procedural joint hierarchy in body/model.wgsl.
const MOTIONS: [(usize, &str, f32, &str); 35] = [
    (
        0,
        "Walking",
        0.,
        "gluteus|tibialis anterior|soleus|gastrocnemius",
    ),
    (
        0,
        "Running",
        0.,
        "gluteus|biceps femoris|soleus|gastrocnemius",
    ),
    (
        0,
        "Vertical jump",
        0.,
        "gluteus maximus|vastus|gastrocnemius",
    ),
    (1, "Squat", 0., "gluteus maximus|rectus femoris|vastus"),
    (
        1,
        "Push-ups",
        0.,
        "pectoralis major|triceps brachii|serratus anterior",
    ),
    (1, "Dips", 0., "triceps brachii|pectoralis major"),
    (
        2,
        "Abduction",
        180.,
        "deltoid|supraspinatus|serratus anterior|trapezius",
    ),
    (
        2,
        "Adduction",
        30.,
        "pectoralis major|latissimus dorsi|teres major",
    ),
    (
        2,
        "Flexion",
        180.,
        "deltoid|coracobrachialis|pectoralis major",
    ),
    (2, "Extension", 50., "latissimus dorsi|teres major|deltoid"),
    (2, "Lateral rotation", 80., "infraspinatus|teres minor"),
    (
        2,
        "Medial rotation",
        95.,
        "subscapularis|teres major|pectoralis major",
    ),
    (
        3,
        "Flexion",
        140.,
        "biceps brachii|brachialis|brachioradialis",
    ),
    (3, "Extension", 130., "triceps brachii|anconeus"),
    (3, "Pronation", 85., "pronator"),
    (3, "Supination", 90., "supinator|biceps brachii"),
    (
        3,
        "Dumbbell curl",
        130.,
        "biceps brachii|brachialis|brachioradialis",
    ),
    (4, "Palmar flexion", 80., "flexor carpi|palmaris longus"),
    (4, "Dorsal extension", 70., "extensor carpi"),
    (4, "Radial deviation", 20., "carpi radialis"),
    (4, "Ulnar deviation", 35., "carpi ulnaris"),
    (5, "Flexion", 120., "iliacus|psoas major|rectus femoris"),
    (
        5,
        "Extension",
        20.,
        "gluteus maximus|semitendinosus|biceps femoris",
    ),
    (
        5,
        "Abduction",
        45.,
        "gluteus medius|gluteus minimus|tensor fasciae",
    ),
    (
        5,
        "Adduction",
        30.,
        "adductor magnus|adductor brevis|adductor longus|gracilis",
    ),
    (
        5,
        "Lateral rotation",
        45.,
        "piriformis|gemellus|obturator|quadratus femoris",
    ),
    (5, "Medial rotation", 35., "gluteus minimus|tensor fasciae"),
    (
        6,
        "Flexion",
        130.,
        "biceps femoris|semitendinosus|semimembranosus|gastrocnemius",
    ),
    (6, "Extension", 130., "vastus|rectus femoris"),
    (6, "Lateral rotation", 40., "biceps femoris"),
    (
        6,
        "Medial rotation",
        30.,
        "popliteus|semitendinosus|semimembranosus",
    ),
    (
        7,
        "Dorsiflexion",
        20.,
        "tibialis anterior|extensor hallucis longus",
    ),
    (7, "Plantar flexion", 50., "soleus|gastrocnemius"),
    (7, "Inversion", 30., "tibialis anterior|tibialis posterior"),
    (7, "Eversion", 15., "fibularis"),
];
const REGIONAL: [(&str, &[(&str, &str)]); 5] = [
    (
        "Head and neck",
        &[
            ("Overview", ""),
            (
                "Facial expression",
                "frontalis|orbicularis|zygomaticus|nasalis|procerus|bucinator|mentalis|anguli|labii|risorius|supercilii|occipitalis",
            ),
            ("Mastication", "masseter|temporalis muscle|pterygoid"),
            (
                "Suprahyoid muscles",
                "geniohyoid|mylohyoid|stylohyoid|digastric",
            ),
            (
                "Infrahyoid muscles",
                "omohyoid|sternohyoid|sternothyroid|thyrohyoid",
            ),
            (
                "Eye",
                "trochlea|rectus muscle|oblique muscle|tarsus|tendinous ring|levator palpebrae",
            ),
            (
                "Neck",
                "capitis|colli|scalenus|sternocleidomastoid|platysma",
            ),
            (
                "Larynx",
                "arytenoid|ary-epiglottic|cricothyroid|thyro-epiglottic",
            ),
            ("Tongue and pharynx", "glossus|pharynge"),
        ],
    ),
    (
        "Thorax and back",
        &[
            ("Overview", ""),
            (
                "Superficial back",
                "trapezius|latissimus|rhomboid|levator scapulae",
            ),
            (
                "Erector spinae",
                "longissimus|iliocostalis|spinalis|multifidus",
            ),
            (
                "Thoracic wall",
                "pectoralis|intercostal|serratus anterior|subclavius|transversus thoracis",
            ),
            (
                "Suboccipital muscles",
                "posterior major capitis|posterior minor capitis|obliquus",
            ),
        ],
    ),
    (
        "Abdomen and pelvis",
        &[
            ("Overview", ""),
            (
                "Anterolateral wall",
                "abdominal oblique|abdominis|pyramidalis|linea alba",
            ),
            ("Posterior wall", "quadratus lumborum|iliacus|psoas"),
            ("Diaphragm", "diaphragm"),
            (
                "Pelvic floor",
                "coccygeus|levator ani|anal sphincter|pubo-analis",
            ),
        ],
    ),
    (
        "Upper limb",
        &[
            ("Overview", ""),
            (
                "Rotator cuff",
                "supraspinatus|infraspinatus|subscapularis|teres minor",
            ),
            (
                "Shoulder and girdle",
                "deltoid|pectoralis|teres|spinatus|subscapularis|serratus anterior|trapezius|rhomboid",
            ),
            ("Anterior arm", "biceps brachii|brachialis"),
            ("Posterior arm", "triceps brachii|anconeus"),
            (
                "Anterior forearm",
                "flexor carpi|flexor digitorum superficialis|profundus|pronator|palmaris|flexor pollicis longus",
            ),
            (
                "Posterior forearm",
                "extensor carpi|extensor digitorum|supinator|extensor pollicis|brachioradialis|extensor indicis|abductor pollicis longus",
            ),
            (
                "Palmar interossei and extensor hoods",
                "palmar interosse|extensor expansion",
            ),
            ("Hand", "of hand|pollicis|palmar interosse|wrist"),
        ],
    ),
    (
        "Lower limb",
        &[
            ("Overview", ""),
            (
                "Gluteals",
                "gluteus|piriformis|gemellus|obturator|quadratus femoris|tensor fasciae",
            ),
            (
                "Anterior thigh",
                "rectus femoris|sartorius|vastus|quadriceps|patellar tendon",
            ),
            (
                "Adductors",
                "adductor magnus|adductor brevis|adductor longus|adductor minimus|gracilis|pectineus",
            ),
            (
                "Hamstrings",
                "biceps femoris|semitendinosus|semimembranosus",
            ),
            (
                "Anterior leg",
                "tibialis anterior|extensor digitorum longus|extensor hallucis longus|fibularis tertius",
            ),
            ("Lateral leg", "fibularis longus|fibularis brevis"),
            (
                "Posterior leg",
                "soleus|gastrocnemius|plantaris|tibialis posterior|popliteus|flexor hallucis longus|flexor digitorum longus|calcaneal tendon",
            ),
            ("Plantar aponeurosis", "plantar aponeurosis"),
            ("Foot", "of foot|plantar|hallucis|toe|calcaneal|ankle"),
        ],
    ),
];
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
    } else if y < 1.01 && x.abs() < 0.17 {
        8
    } else if y < 0.54 {
        8
    } else {
        7
    }
}
impl Explorer {
    pub fn is_prime(&self, p: &Part) -> bool {
        self.motion
            .is_some_and(|i| p.layer == 1 && matches(&p.name, MOTIONS[i].3))
    }
    pub fn uniform(&self) -> [f32; 4] {
        let Some(i) = self.motion else { return [0.; 4] };
        let angle = MOTIONS[i].2 * self.progress;
        [(i + 1) as f32, self.progress, angle.to_radians(), 0.]
    }
    pub fn advance(&mut self, t: f64, tx: &mut Tx) -> bool {
        let dt = (t - self.last).clamp(0., 0.12) as f32;
        self.last = t;
        if !self.playing {
            return false;
        }
        tx.wake_after(Duration::from_millis(32));
        let delta = dt * [1., 0.5, 0.25][self.speed] / 4.;
        if self.motion.is_some_and(|i| i < 6) {
            self.progress = (self.progress + delta).fract();
        } else {
            self.progress =
                (self.progress + if self.reverse { -delta } else { delta }).clamp(0., 1.);
            if self.progress == 1. || self.progress == 0. {
                self.reverse = !self.reverse;
            }
        }
        true
    }
}
fn reset(b: &mut Body) {
    b.phone=phone::Sheet::None;
    b.hidden.clear();
    b.only = None;
    b.selected = None;
    b.hover = None;
    b.listing = false;
    b.resources = false;
    b.plane = 0;
    b.pan = [0.; 2];
    b.bone_opacity = 1.;
    b.muscle = Default::default();
}
fn regional(b: &mut Body, group: usize, index: usize) {
    reset(b);
    let (name, filter) = REGIONAL[group].1[index];
    let mut ids = Vec::new();
    for (i, p) in catalog().parts.iter().enumerate() {
        if !p.detailed() || p.layer != 1 {
            continue;
        }
        let [x, y, _] = center(p);
        let include = if index == 0 {
            match group {
                0 => y > 1.405,
                1 => y > 1.115 && y < 1.405 && x.abs() < 0.19,
                2 => y > 0.8 && y <= 1.115 && x.abs() < 0.14,
                3 => y > 0.58 && y < 1.43 && x.abs() > 0.157,
                _ => y < 0.92 && x.abs() < 0.16,
            }
        } else {
            matches(&p.name.to_ascii_lowercase(), filter) && (group != 3 || y > 0.585)
        };
        if include && !p.name.contains("aponeurosis of external") {
            ids.push(i);
        }
    }
    if ids.is_empty() {
        return;
    }
    b.focus(&ids);
    let reach = b.half;
    for (i, p) in catalog().parts.iter().enumerate() {
        if p.layer == 0
            && p.detailed()
            && (0..3).all(|k| {
                p.bounds[1][k] >= b.pivot[k] - reach && p.bounds[0][k] <= b.pivot[k] + reach
            })
        {
            ids.push(i);
        }
    }
    b.only = Some(ids);
    b.muscle.scene = Some(if index == 0 { REGIONAL[group].0 } else { name });
    b.angles = match name {
        "Mastication" | "Suprahyoid muscles" | "Tongue and pharynx" | "Lateral leg" => {
            [-1.42, 0.08]
        }
        "Facial expression" | "Neck" => [-0.48, 0.06],
        "Diaphragm" | "Plantar aponeurosis" | "Foot" => [0., -1.42],
        "Pelvic floor" => [0., 1.4],
        _ if matches(
            name,
            "Posterior|back|spinae|Larynx|Suboccipital|Hamstrings|Gluteals|Rotator cuff",
        ) =>
        {
            [std::f32::consts::PI, 0.]
        }
        _ => [0.; 2],
    };
    if matches(
        name,
        "floor|Diaphragm|Posterior wall|Adductors|Infrahyoid|pharynx",
    ) {
        b.bone_opacity = 0.16;
    }
}
fn movement(b: &mut Body, i: usize) {
    reset(b);
    let (group, _, _, terms) = MOTIONS[i];
    let mut ids = Vec::new();
    for (id, p) in catalog().parts.iter().enumerate() {
        if !p.detailed() || p.layer > 1 {
            continue;
        }
        let [x, y, _] = center(p);
        let in_region = match group {
            0 | 1 => true,
            2 => y > 0.96 && x < 0.15 || (y > 0.57 && x < -0.17),
            3 | 4 => x < -0.14 && y > 0.56,
            5 | 6 => x <= 0. && y < 1.04 && x > -0.165,
            _ => y < 0.43 && x < 0.,
        };
        if in_region && (p.layer == 0 || matches(&p.name, terms)) {
            ids.push(id);
        }
    }
    b.only = Some(ids);
    b.muscle.motion = Some(i);
    b.phone=phone::Sheet::Movement;
    b.muscle.playing = true;
    (b.pivot, b.half) = match group {
        0 | 1 => ([0., 0.87, 0.], 1.22),
        2 => ([-0.18, 1.35, 0.], 0.98),
        3 => ([-0.23, 1.07, 0.12], 0.67),
        4 => ([-0.26, 0.87, 0.], 0.38),
        5 | 6 => ([-0.08, 0.56, 0.], 0.83),
        _ => ([-0.08, 0.21, 0.], 0.34),
    };
    b.angles = if matches!(i, 6 | 7 | 18 | 19 | 20 | 23 | 24 | 33 | 34) {
        [0.; 2]
    } else {
        [-1.36, 0.04]
    };
}
pub(super) fn tree(b: &Body) -> El {
    let mut choices = row()
        .w_full()
        .flex_wrap()
        .gap(5.)
        .child(button("Overview", b.subsection == 0, |s| {
            s.body.load_system(1)
        }))
        .child(button("Movements ›", b.subsection == 1, |s| {
            s.body.subsection = 1
        }))
        .child(button("Attachments", b.subsection == 2, |s| {
            let b = &mut s.body;
            reset(b);
            b.subsection = 2;
            b.muscle.scene = Some("Attachments");
            b.region(0);
            b.only = Some(
                catalog()
                    .parts
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| (p.detailed() && matches!(p.layer, 0 | 14)).then_some(i))
                    .collect(),
            );
        }));
    for (i, (name, _)) in REGIONAL.iter().enumerate() {
        choices = choices.child(button(
            format!("{name} ›"),
            b.subsection == i + 3,
            move |s| s.body.subsection = i + 3,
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
            sub = sub.child(button(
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
    } else if b.subsection >= 3 {
        let g = b.subsection - 3;
        branch = branch.child(eyebrow(format!("3  ·  {}", REGIONAL[g].0)));
        for (i, (name, _)) in REGIONAL[g].1.iter().enumerate() {
            sub = sub.child(button(*name, b.muscle.scene == Some(name), move |s| {
                if g == 0 && i == 5 {
                    connections(s, 0)
                } else {
                    regional(&mut s.body, g, i);
                }
            }));
        }
    }
    col()
        .w_full()
        .gap(12.)
        .child(system_picker(b))
        .child(branch.child(sub))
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
pub(super) fn controller(b: &Body) -> El {
    let m = &b.muscle;
    let i = m.motion.unwrap();
    let (g, title, max, prime) = MOTIONS[i];
    let mut tabs = row().w_full().flex_wrap().gap(5.);
    for (j, entry) in MOTIONS.iter().enumerate().filter(|(_, r)| r.0 == g) {
        tabs = tabs.child(button(entry.1, i == j, move |s| movement(&mut s.body, j)));
    }
    let angle = if matches!(i, 13 | 28) {
        1. - m.progress
    } else {
        m.progress
    };
    let readout = if max == 0. {
        format!("{:.0}%", 100. * m.progress)
    } else {
        format!("{:.0}° / {max:.0}°", max * angle)
    };
    let mut panel = col()
        .w_full()
        .gap(12.)
        .child(heading("MOVEMENTS", |s| s.body.load_system(1)))
        .child(eyebrow(GROUPS[g]))
        .child(tabs)
        .child(section_title(title))
        .child(
            row()
                .gap(6.)
                .child(chip(if m.playing { "Pause" } else { "Play" }, true, |s| {
                    s.body.muscle.playing = !s.body.muscle.playing
                }))
                .child(chip(["1×", "0.5×", "0.25×"][m.speed], false, |s| {
                    s.body.muscle.speed = (s.body.muscle.speed + 1) % 3
                }))
                .child(chip("Reframe", false, move |s| movement(&mut s.body, i))),
        )
        .child(stepped_slider(
            "joint-motion",
            if max == 0. {
                "Cycle"
            } else {
                "Range of motion"
            },
            m.progress,
            0.,
            1.,
            readout,
            210.,
            0.005,
            |s| s.body.muscle.progress,
            |s, t| {
                s.body.muscle.playing = false;
                s.body.muscle.progress = t;
            },
        ))
        .child(rule_line())
        .child(eyebrow("MUSCLES IN FOCUS"));
    for muscle in prime.split('|') {
        if let Some(id) = b.visible().into_iter().find(|&id| {
            let p = &catalog().parts[id];
            p.layer == 1 && p.name.contains(muscle)
        }) {
            panel = panel.child(
                txt(&catalog().parts[id].name, 10.6, 550., GOLD)
                    .w_full()
                    .wrap()
                    .py(4.)
                    .role("button")
                    .on_press(move |s: &mut AppState| {
                        s.body.muscle.playing = false;
                        s.body.selected = Some(id);
                    }),
            );
        }
    }
    panel.child(para("Illustrative motion. Joint centres and muscle deformation are approximate. Angles are teaching examples, not measured biomechanics.",10.0,MUTED))
}

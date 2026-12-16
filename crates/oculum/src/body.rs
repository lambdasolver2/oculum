//! Whole-body workspace. BodyParts3D mesh IDs, not label positions, drive interaction.
use crate::{
    state::{AppState, Mode},
    theme::*,
};
use rune::{
    Color, Cx, Drag, El, Key, Phase, Pixels, ScrollSpec, TextEdit, Tx, WheelEvent, col, el, row,
    text_input,
};
use serde::Deserialize;
use std::sync::OnceLock;

pub const LAYERS: [(&str, &str, u32, &str); 15] = [
    (
        "skeletal",
        "Bones",
        0xf4deb5,
        "The skeleton supports the body, protects organs and provides levers for movement. Look for articular surfaces and muscle attachment sites.",
    ),
    (
        "muscular",
        "Muscles",
        0xd56855,
        "Skeletal muscles generate tension. Follow each belly to its attachments and identify the joints crossed by its line of pull.",
    ),
    (
        "connective",
        "Connective tissue",
        0xe6d6c3,
        "Fascia, ligaments and tendons connect structures and transmit loads. Their attachments help explain stability and mobility.",
    ),
    (
        "arterial",
        "Arteries",
        0xe54940,
        "Arteries carry blood away from the heart. Trace branches back toward the parent artery and compare their territories.",
    ),
    (
        "venous",
        "Veins",
        0x659ee0,
        "Veins return blood to the heart. Compare superficial and deep drainage, and follow tributaries toward larger trunks.",
    ),
    (
        "cardiac",
        "Heart",
        0xc26559,
        "The right heart pumps to the lungs; the left heart supplies the systemic circulation. Follow each chamber to its outflow tract.",
    ),
    (
        "nervous",
        "Nerves & brain",
        0xf2c85b,
        "The brain and spinal cord integrate signals. Peripheral nerves connect them with receptors, muscles and organs.",
    ),
    (
        "respiratory",
        "Respiratory",
        0xe8a49a,
        "The conducting airways branch through the lungs. Gas exchange occurs across the alveolar–capillary interface.",
    ),
    (
        "digestive",
        "Digestive",
        0xe8996e,
        "The digestive tract processes food and absorbs nutrients. Accessory organs contribute enzymes and bile.",
    ),
    (
        "urinary",
        "Urinary",
        0xbc6853,
        "The kidneys filter plasma and regulate electrolytes. Follow the collecting system to the ureters and bladder.",
    ),
    (
        "endocrine",
        "Endocrine",
        0xf1ad64,
        "Endocrine tissues release hormones into the circulation. This layer contains only the glands distinguished in this reference.",
    ),
    (
        "lymphatic",
        "Lymphatic",
        0x74c697,
        "The spleen filters blood and the thymus supports T-cell maturation. Lymphatic channels and nodes are not mapped by this layer.",
    ),
    (
        "sensory",
        "Special senses",
        0x91cfcd,
        "Sensory structures convert physical stimuli into neural activity. Open the eye lab for retinal layers, optics and visual fields.",
    ),
    (
        "reproductive",
        "Reproductive",
        0xe69d91,
        "This reference models male reproductive anatomy. Study the relationships between the ducts, glands and urinary tract.",
    ),
    (
        "integumentary",
        "Surface",
        0xc6a893,
        "The integument forms a protective barrier. Hide the surface layer to expose the deeper structures.",
    ),
];
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    name: String,
    id: String,
    concept_id: String,
    pub layer: usize,
    bounds: [[f32; 3]; 2],
    pub vertex_count: usize,
    pub index_count: usize,
}
#[derive(Deserialize)]
struct Concept {
    name: String,
    id: String,
    elements: Vec<usize>,
}
#[derive(Deserialize)]
pub struct Catalog {
    pub parts: Vec<Part>,
    concepts: Vec<Concept>,
}
pub fn catalog() -> &'static Catalog {
    static DATA: OnceLock<Catalog> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../apps/web/anatomy/catalog.json")).unwrap()
    })
}
const REGIONS: [(&str, f32, f32); 8] = [
    ("Whole body", 0.90, 1.15),
    ("Head", 1.607, 0.19),
    ("Neck", 1.465, 0.145),
    ("Thorax", 1.26, 0.315),
    ("Abdomen", 1.045, 0.245),
    ("Pelvis", 0.875, 0.23),
    ("Upper limbs", 1.028, 0.53),
    ("Lower limbs", 0.452, 0.60),
];
const QUESTIONS: [(&str, &str, usize); 8] = [
    ("Mandible", "Find the movable bone of the lower jaw.", 1),
    ("Left clavicle", "Identify the left collarbone.", 3),
    (
        "Right humerus",
        "Find the long bone of the right upper arm.",
        6,
    ),
    (
        "Sacrum",
        "Find the fused vertebrae at the back of the pelvis.",
        5,
    ),
    ("Left femur", "Find the left thigh bone.", 7),
    (
        "Right tibia",
        "Find the medial, weight-bearing bone of the right leg.",
        7,
    ),
    ("Left patella", "Identify the left kneecap.", 7),
    (
        "Left fibula",
        "Find the slender lateral bone of the left leg.",
        7,
    ),
];
pub struct Body {
    system: usize,
    layers: bool,
    tools: bool,
    adding: bool,
    listing: bool,
    compare_mode: bool,
    subsection: usize,
    pointer: [f32; 2],
    disclosure: u8,
    landmarks: bool,
    colored: bool,
    imaging: bool,
    pub active: bool,
    pixels: Pixels,
    ids: Vec<u8>,
    size: [u32; 2],
    key: u64,
    error: Option<String>,
    mask: u32,
    selected: Option<usize>,
    hover: Option<usize>,
    hidden: Vec<usize>,
    only: Option<Vec<usize>>,
    search: TextEdit,
    region: usize,
    pivot: [f32; 3],
    half: f32,
    angles: [f32; 2],
    pan: [f32; 2],
    start: [f32; 2],
    dragging: bool,
    plane: i32,
    cut: f32,
    style: usize,
    left: bool,
    resources: bool,
    question: Option<usize>,
    score: usize,
    answer: Option<usize>,
    page: usize,
    scenes: bool,
    compare: Option<usize>,
}
impl Body {
    pub fn new() -> Self {
        Self {
            system: 0,
            layers: false,
            tools: false,
            adding: false,
            listing: false,
            compare_mode: false,
            subsection: 0,
            pointer: [0.0; 2],
            disclosure: 1,
            landmarks: false,
            colored: false,
            imaging: false,
            active: true,
            pixels: Pixels::new(),
            ids: vec![],
            size: [0, 0],
            key: 0,
            error: None,
            mask: 1,
            selected: None,
            hover: None,
            hidden: vec![],
            only: None,
            search: TextEdit::new(""),
            region: 0,
            pivot: [0.0, 0.90, 0.0],
            half: 1.15,
            angles: [0.0; 2],
            pan: [0.0; 2],
            start: [0.0; 2],
            dragging: false,
            scenes: false,
            compare: None,
            plane: 0,
            cut: 0.0,
            style: 0,
            left: true,
            resources: false,
            question: None,
            score: 0,
            answer: None,
            page: 0,
        }
    }
    fn region(&mut self, i: usize) {
        self.region = i;
        self.pivot = [0.0, REGIONS[i].1, 0.0];
        self.half = REGIONS[i].2;
        self.angles = [0.0; 2];
        self.pan = [0.0; 2];
        self.cut = 0.0;
        self.hover = None;
    }
    fn load_system(&mut self, index: usize) {
        self.question = None;
        self.system = index;
        self.subsection = 0;
        self.restore();
        self.mask = SYSTEMS[index].1;
        self.region(0);
        match index {
            3 | 4 => {
                let group: Vec<_> = catalog()
                    .parts
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        let peripheral = p.name.contains("nerve") || p.name.contains("ganglion");
                        p.layer == 6 && peripheral == (index == 4)
                    })
                    .map(|(i, _)| i)
                    .collect();
                self.isolate(group);
            }
            5 => {
                self.pivot[1] = 1.39;
                self.half = 0.46;
            }
            6 => {
                self.pivot[1] = 1.22;
                self.half = 0.59;
            }
            7 => {
                self.pivot[1] = 0.94;
                self.half = 0.38;
            }
            8 => {
                self.pivot[1] = 1.37;
                self.half = 0.48;
            }
            _ => {}
        }
    }
    fn toggle(&mut self, i: usize) {
        if let Some(group) = &mut self.only {
            if group.iter().any(|&id| catalog().parts[id].layer == i) {
                group.retain(|&id| catalog().parts[id].layer != i);
            } else {
                group.extend(
                    catalog()
                        .parts
                        .iter()
                        .enumerate()
                        .filter_map(|(id, p)| (p.layer == i).then_some(id)),
                );
            }
        } else {
            self.mask ^= 1 << i;
        }
        self.selected = None;
        self.hover = None;
    }
    fn focus(&mut self, group: &[usize]) {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for &i in group {
            let p = &catalog().parts[i];
            for k in 0..3 {
                lo[k] = lo[k].min(p.bounds[0][k]);
                hi[k] = hi[k].max(p.bounds[1][k]);
            }
        }
        self.half = 0.01;
        for k in 0..3 {
            self.pivot[k] = (lo[k] + hi[k]) * 0.5;
            self.half = self.half.max((hi[k] - lo[k]) * 0.83);
        }
        self.pan = [0.0; 2];
        self.cut = 0.0;
    }
    fn isolate(&mut self, group: Vec<usize>) {
        if group.is_empty() {
            return;
        }
        self.focus(&group);
        self.hover = None;
        self.selected = (group.len() == 1).then_some(group[0]);
        self.only = Some(group);
    }
    fn mask(&self) -> u32 {
        self.only.as_ref().map_or(self.mask, |list| {
            list.iter()
                .fold(0, |m, &i| m | (1 << catalog().parts[i].layer))
        })
    }
    fn visible(&self) -> Vec<usize> {
        self.only.clone().unwrap_or_else(|| {
            catalog()
                .parts
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    (self.mask & (1 << p.layer) != 0 && !self.hidden.contains(&i)).then_some(i)
                })
                .collect()
        })
    }
    fn restore(&mut self) {
        self.landmarks = false;
        self.compare_mode = false;
        self.adding = false;
        self.hidden.clear();
        self.only = None;
        self.selected = None;
        self.compare = None;
        self.hover = None;
        self.region(self.region);
    }
    fn hide(&mut self, i: usize) {
        if !self.hidden.contains(&i) {
            self.hidden.push(i);
        }
        self.selected = None;
        self.hover = None;
        if let Some(group) = &mut self.only {
            group.retain(|&x| x != i);
            if group.is_empty() {
                self.only = None;
                self.region(self.region);
            }
        }
    }
    fn hit(&self, x: f32, y: f32, w: f32, h: f32) -> Option<usize> {
        let [a, b] = self.size;
        if x < 0.0 || y < 0.0 || x >= w || y >= h {
            return None;
        }
        let pos = 4 * ((y / h * b as f32) as usize * a as usize + (x / w * a as f32) as usize);
        let id = u32::from_le_bytes(self.ids.get(pos..pos + 4)?.try_into().ok()?) as usize;
        id.checked_sub(1).filter(|i| *i < catalog().parts.len())
    }
    fn quiz(&mut self, i: usize) {
        if i == 0 {
            self.score = 0;
        }
        self.question = Some(i);
        self.answer = None;
        self.resources = false;
        self.listing = false;
        self.system = 0;
        self.mask = 1;
        self.plane = 0;
        self.restore();
        if let Some(q) = QUESTIONS.get(i) {
            self.region(q.2);
            if i == 3 {
                self.angles[0] = std::f32::consts::PI;
            }
        }
    }
}
pub fn key(b: &mut Body, k: &Key) -> bool {
    match k {
        Key::Escape => {
            b.question = None;
            b.resources = false;
            b.restore();
        }
        Key::Delete if b.question.is_none() => {
            if let Some(i) = b.selected {
                b.hide(i)
            }
        }
        Key::Text(t) if t == "+" => b.half = (b.half / 1.2).max(0.002),
        Key::Text(t) if t == "-" => b.half = (b.half * 1.2).min(3.0),
        _ => return false,
    }
    true
}
#[cfg(target_arch = "wasm32")]
fn render(s: &AppState, cx: &mut Cx<AppState>, w: f32, h: f32) {
    use std::hash::{Hash, Hasher};
    let b = &s.body;
    if b.error.is_some() {
        return;
    }
    let factor = if b.dragging { 0.52 } else { 1.25 };
    let width = ((w * factor / 64.0).ceil() as u32).clamp(1, 48) * 64;
    let height = (h * factor).clamp(1.0, 1800.0) as u32;
    let mask = b.mask();
    let axis = b.plane.unsigned_abs().saturating_sub(1) as usize;
    let view = [
        b.pivot[0],
        b.pivot[1],
        b.pivot[2],
        b.half,
        b.angles[0],
        b.angles[1],
        w / h,
        b.pivot[axis] + b.cut * b.half,
        b.plane as f32,
        b.hover.map_or(0, |i| i + 1) as f32,
        if b.only.as_ref().is_some_and(|v| v.len() == 1) {
            0.0
        } else {
            b.selected.map_or(0, |i| i + 1) as f32
        },
        b.style as f32,
        b.pan[0],
        b.pan[1],
        if b.dragging { 0.0 } else { 1.0 },
        0.0,
    ];
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    (
        width,
        height,
        mask,
        view.map(f32::to_bits),
        &b.hidden,
        &b.only,
    )
        .hash(&mut hash);
    let key = hash.finish();
    if b.key == key {
        return;
    }
    let mut colors = vec![0; catalog().parts.len() + 1];
    let paint = |p: &Part| {
        if p.layer == 0 && (p.name.contains("cartilage") || p.name.contains("disk")) {
            0xa8bec5
        } else {
            LAYERS[p.layer].2
        }
    };
    if let Some(list) = &b.only {
        for &i in list {
            colors[i + 1] = paint(&catalog().parts[i]);
        }
    } else {
        for (i, p) in catalog().parts.iter().enumerate() {
            colors[i + 1] = paint(p);
        }
        for &i in &b.hidden {
            colors[i + 1] = 0;
        }
    }
    crate::body_gpu::submit(crate::body_gpu::Job {
        width,
        height,
        key,
        view,
        mask,
        colors,
    });
    cx.wake_at_unix(cx.unix_ms() + 16);
}
pub fn poll(b: &mut Body, _tx: &mut Tx) -> bool {
    #[cfg(target_arch = "wasm32")]
    if let Some(result) = crate::body_gpu::take() {
        match result {
            Ok(frame) => {
                b.key = frame.key;
                b.ids = frame.ids;
                b.size = [frame.width, frame.height];
                b.pixels.set(frame.width, frame.height, frame.rgba);
            }
            Err(message) => b.error = Some(message),
        }
        return true;
    }
    false
}

fn chip(title: impl Into<String>, active: bool, action: impl Fn(&mut AppState) + 'static) -> El {
    el().role("button")
        .focusable(true)
        .h(32.0)
        .px(12.0)
        .center()
        .radius(16.0)
        .fill(if active { TEXT } else { CARD })
        .border(1.0, if active { TEXT } else { BORDER })
        .hover_fill(if active { TEXT } else { CARD_HI })
        .child(txt(
            title,
            10.8,
            600.0,
            if active { BG } else { PANEL_TEXT },
        ))
        .on_press(action)
}
fn sheet(x: f32, y: f32, w: f32, h: f32, contents: El) -> El {
    col()
        .absolute(x, y)
        .w(w)
        .h(h)
        .radius(17.0)
        .fill(glass())
        .border(1.0, BORDER)
        .shadow(6.0, 22.0, BG.alpha(0.42))
        .clip_rounded(17.0)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .padding(13.0)
                .gap(12.0)
                .child(contents),
        )
}
fn heading(title: &str, close: impl Fn(&mut AppState) + 'static) -> El {
    row()
        .w_full()
        .justify_between()
        .center_y()
        .child(eyebrow(title.to_owned()))
        .child(chip("×", false, close))
}
const SYSTEMS: [(&str, u32, &str); 9] = [
    (
        "Skeleton",
        1,
        "skull|tooth|vertebral column|rib cage|pelvis|hip bone|carpal bone|tarsal bone|intervertebral disk",
    ),
    (
        "Muscles",
        2,
        "muscle of head|extra-ocular muscle|muscle of neck|muscle of shoulder|muscle of forearm|muscle of hand|muscle of thigh|muscle of leg|muscle of foot|gluteal muscle",
    ),
    (
        "Heart and vessels",
        56,
        "heart|right side of heart|left side of heart|coronary artery|cardiac vein|arterial trunk|venous trunk|basilar artery|hepatic portal vein|celiac artery|spleen|thymus",
    ),
    (
        "CNS",
        64,
        "brain|brainstem|cerebellum|hypothalamus|segment of cerebral hemisphere|optic chiasm",
    ),
    (
        "PNS",
        64,
        "branch of cranial nerve|branch of trigeminal nerve|branch of ophthalmic nerve|ciliary ganglion",
    ),
    (
        "Respiratory",
        128,
        "trachea|left lung|right lung|segment of bronchial tree",
    ),
    (
        "Digestive",
        256,
        "stomach|liver|pancreas|zone of small intestine",
    ),
    (
        "Urogenital",
        8704,
        "kidney|ureter|urinary bladder|prostate|testis",
    ),
    (
        "Endocrine",
        1024,
        "pituitary gland|pineal body|adrenal gland",
    ),
];

fn system_tree(b: &Body) -> El {
    let mut systems = row().w_full().flex_wrap().gap(6.0);
    for (i, (title, _, _)) in SYSTEMS.iter().enumerate() {
        systems = systems.child(
            chip(
                format!("{title}  {}", if i == b.system { "⌃" } else { "⌄" }),
                b.system == i,
                move |s| {
                    s.dissect = false;
                    s.body.load_system(i);
                },
            )
            .px(10.0)
            .label(*title),
        );
    }
    let (name, _, scenes) = SYSTEMS[b.system];
    let mut choices = row()
        .w_full()
        .gap(5.0)
        .flex_wrap()
        .child(
            button("Overview", b.subsection == 0, |s| {
                s.body.load_system(s.body.system)
            })
            .h(29.0)
            .radius(8.0),
        )
        .child(
            button(
                if b.system == 0 {
                    "Bones by region  ›"
                } else {
                    "Regions  ›"
                },
                b.subsection == 1,
                |s| s.body.subsection = if s.body.subsection == 1 { 0 } else { 1 },
            )
            .h(29.0)
            .radius(8.0),
        );
    if b.system == 0 {
        choices = choices
            .child(
                button("Joints  ›", b.subsection == 2, |s| s.body.subsection = 2)
                    .h(29.0)
                    .radius(8.0),
            )
            .child(
                button("Teeth", b.subsection == 3, |s| {
                    s.body.subsection = 3;
                    if let Some(c) = catalog().concepts.iter().find(|c| c.name == "tooth") {
                        s.body.isolate(c.elements.clone());
                    }
                })
                .h(29.0)
                .radius(8.0),
            );
    } else {
        choices = choices.child(
            button("Structures  ›", b.subsection == 3, |s| {
                s.body.subsection = 3
            })
            .h(29.0),
        );
    }
    let mut branch = col()
        .w_full()
        .gap(9.0)
        .pl(14.0)
        .py(7.0)
        .border_sides([0.0, 0.0, 0.0, 1.0], GOLD.alpha(0.42))
        .child(eyebrow(format!("2  ·  {}", name.to_uppercase())))
        .child(choices);
    if b.subsection != 0 {
        let names = if b.subsection == 2 {
            "hip bone|patella|carpal bone|tarsal bone|intervertebral disk|mandible"
        } else {
            scenes
        };
        for key in names.split('|') {
            if let Some(c) = catalog()
                .concepts
                .iter()
                .find(|c| c.name == key && !c.elements.is_empty())
            {
                let mut title = key.to_string();
                title[..1].make_ascii_uppercase();
                branch = branch.child(
                    txt(title, 11.0, 500.0, PANEL_TEXT)
                        .w_full()
                        .wrap()
                        .py(5.0)
                        .role("button")
                        .hover_fill(CARD_HI)
                        .on_press(move |s: &mut AppState| s.body.isolate(c.elements.clone())),
                );
            }
        }
    }
    col()
        .w_full()
        .gap(11.0)
        .child(block_title("1  ·  SYSTEM"))
        .child(systems)
        .child(branch)
        .child(rule_line())
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .h(28.0)
                .role("button")
                .label("Layers")
                .child(txt("LAYERS", 10.2, 650.0, MUTED))
                .child(txt(if b.layers { "−" } else { "›" }, 14.0, 600.0, MUTED))
                .on_press(|s: &mut AppState| s.body.layers = !s.body.layers),
        )
}

fn explore(s: &AppState) -> El {
    let b = &s.body;
    let mut list = col().w_full().gap(12.0).child(
        row()
            .w_full()
            .center_y()
            .gap(6.0)
            .child(
                text_input(&b.search, style(11.5, 450.0))
                    .key("body-search")
                    .label("Search anatomy")
                    .placeholder(
                        if b.adding {
                            "Add a structure"
                        } else {
                            "Search for a scene"
                        },
                        MUTED,
                    )
                    .single_line()
                    .grow(1.0)
                    .min_w(0.0)
                    .h(36.0)
                    .padding(9.0)
                    .radius(10.0)
                    .fill(INSET)
                    .border(1.0, BORDER)
                    .color(TEXT)
                    .on_edit(|s: &mut AppState| &mut s.body.search),
            )
            .child(chip("«", false, |s| s.body.left = false).radius(9.0)),
    );
    let q = b.search.text.trim().to_lowercase();
    if !q.is_empty() {
        let mut results = vec![];
        for (i, p) in catalog().parts.iter().enumerate() {
            let name = p.name.to_lowercase();
            if name.contains(&q) || p.concept_id.to_lowercase() == q || p.id.to_lowercase() == q {
                results.push((name != q, name.len(), false, i));
            }
        }
        for (i, c) in catalog().concepts.iter().enumerate() {
            let name = c.name.to_lowercase();
            if !c.elements.is_empty() && (name.contains(&q) || c.id.to_lowercase() == q) {
                results.push((name != q, name.len(), true, i));
            }
        }
        results.sort_unstable();
        let pages = results.len().div_ceil(24).max(1);
        let page = b.page.min(pages - 1);
        list = list.child(
            row()
                .gap(6.0)
                .center_y()
                .child(button("‹", false, move |s| {
                    s.body.page = page.saturating_sub(1)
                }))
                .child(txt(
                    format!("{} matches · {}/{}", results.len(), page + 1, pages),
                    9.2,
                    550.0,
                    MUTED,
                ))
                .child(button("›", false, move |s| {
                    s.body.page = (page + 1).min(pages - 1)
                }))
                .child(button("Clear", false, |s| {
                    s.body.search = TextEdit::new("");
                    s.body.page = 0;
                })),
        );
        for (_, _, group, i) in results.into_iter().skip(page * 24).take(24) {
            let (title, context) = if group {
                let c = &catalog().concepts[i];
                (&c.name, format!("{} · {} meshes", c.id, c.elements.len()))
            } else {
                let p = &catalog().parts[i];
                (&p.name, format!("{} · {}", LAYERS[p.layer].1, p.concept_id))
            };
            list = list.child(
                col()
                    .w_full()
                    .gap(3.0)
                    .padding(6.0)
                    .radius(8.0)
                    .hover_fill(CARD_HI)
                    .role("button")
                    .focusable(true)
                    .child(txt(title.as_str(), 11.2, 600.0, TEXT).w_full().wrap())
                    .child(txt(context, 9.0, 500.0, MUTED))
                    .on_press(move |s: &mut AppState| {
                        s.body.resources = false;
                        let mut ids = if group {
                            catalog().concepts[i].elements.clone()
                        } else {
                            vec![i]
                        };
                        if s.body.adding {
                            ids.extend(s.body.visible());
                            ids.sort_unstable();
                            ids.dedup();
                            s.body.adding = false;
                        }
                        s.body.isolate(ids);
                        if s.sound {
                            crate::picking::tick();
                        }
                    }),
            );
        }
        return list;
    }
    list = list.child(system_tree(b));
    if !b.layers && b.hidden.is_empty() && !s.dissect {
        return list;
    }
    list = list.child(
        row()
            .gap(5.0)
            .child(chip("Layers", !b.scenes, |s| s.body.scenes = false))
            .child(chip("Scenes", b.scenes, |s| s.body.scenes = true)),
    );
    if b.scenes {
        return list.child(scene_list());
    }
    let mut regions = row().w_full().flex_wrap().gap(5.0);
    for (i, r) in REGIONS.iter().enumerate() {
        regions = regions.child(chip(r.0, b.region == i, move |s| {
            s.body.only = None;
            s.body.selected = None;
            s.body.region(i);
        }));
    }
    list = list
        .child(block_title("REGION"))
        .child(regions)
        .child(rule_line())
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(block_title("SYSTEMS"))
                .child(button("Reset", false, |s| {
                    s.body.mask = 1;
                    s.body.restore();
                    s.body.plane = 0;
                })),
        );
    let mut systems = row().w_full().flex_wrap().gap(6.0);
    for (i, &(_, title, color, _)) in LAYERS.iter().enumerate() {
        let active = b.mask() & (1 << i) != 0;
        systems = systems.child(
            row()
                .role("button")
                .focusable(true)
                .label(title)
                .h(31.0)
                .px(10.0)
                .radius(16.0)
                .gap(6.0)
                .center_y()
                .fill(if active { ACCENT_DIM } else { CARD })
                .border(1.0, if active { ACCENT } else { BORDER })
                .hover_fill(CARD_HI)
                .child(el().size(8.0, 8.0).radius(4.0).fill(Color::srgb(color)))
                .child(txt(
                    title,
                    10.5,
                    550.0,
                    if active { ACCENT_INK } else { PANEL_TEXT },
                ))
                .on_press(move |s: &mut AppState| {
                    s.body.toggle(i);
                }),
        );
    }
    list = list.child(systems).child(rule_line()).child(
        row()
            .w_full()
            .gap(6.0)
            .flex_wrap()
            .child(chip("Dissect", s.dissect, |s| s.dissect = !s.dissect))
            .child(chip(
                if s.sound { "Sound on" } else { "Muted" },
                false,
                |s| {
                    s.sound = !s.sound;
                    if s.sound {
                        crate::picking::tick();
                    }
                },
            )),
    );
    if s.dissect {
        list = list.child(para("Click a structure to remove it.", 10.2, GOLD));
    }
    if !b.hidden.is_empty() {
        list = list.child(
            row()
                .gap(5.0)
                .child(button(format!("Undo · {}", b.hidden.len()), false, |s| {
                    if let Some(i) = s.body.hidden.pop() {
                        if let Some(group) = &mut s.body.only {
                            group.push(i);
                        }
                    }
                }))
                .child(button("Restore all", false, |s| s.body.restore())),
        );
        for &i in b.hidden.iter().rev() {
            list = list.child(
                txt(
                    format!("+ {}", catalog().parts[i].name),
                    10.0,
                    500.0,
                    PANEL_TEXT,
                )
                .w_full()
                .wrap()
                .role("button")
                .on_press(move |s: &mut AppState| {
                    s.body.hidden.retain(|&x| x != i);
                    if let Some(group) = &mut s.body.only {
                        group.push(i);
                    }
                }),
            );
        }
    }
    list
}
fn scene_list() -> El {
    let mut list = col().w_full().gap(10.0);
    for (heading, names) in [
        (
            "SKELETON",
            "skull|tooth|vertebral column|rib cage|pelvis|hip bone|carpal bone|tarsal bone|intervertebral disk",
        ),
        (
            "MUSCLES",
            "extra-ocular muscle|muscle of neck|muscle of shoulder|muscle of forearm|muscle of hand|muscle of thigh|muscle of leg|muscle of foot|gluteal muscle|muscle of vertebral column",
        ),
        (
            "HEART & VESSELS",
            "heart|right side of heart|left side of heart|coronary artery|cardiac vein|arterial trunk|venous trunk|basilar artery|hepatic portal vein|celiac artery|superior mesenteric artery",
        ),
        (
            "NERVOUS SYSTEM",
            "brain|segment of cerebral hemisphere|branch of cranial nerve|branch of trigeminal nerve|branch of ophthalmic nerve",
        ),
        (
            "VISCERA",
            "respiratory system|left lung|right lung|segment of bronchial tree|liver|zone of small intestine|kidney|adrenal gland",
        ),
    ] {
        list = list.child(block_title(heading));
        for name in names.split('|') {
            let Some(group) = catalog()
                .concepts
                .iter()
                .find(|c| c.name == name && !c.elements.is_empty())
            else {
                continue;
            };
            let mut title = name.to_owned();
            title[..1].make_ascii_uppercase();
            list = list.child(
                row()
                    .w_full()
                    .role("button")
                    .focusable(true)
                    .padding(6.0)
                    .gap(6.0)
                    .radius(9.0)
                    .fill(CARD)
                    .hover_fill(CARD_HI)
                    .center_y()
                    .child(txt(title, 10.8, 550.0, TEXT).grow(1.0).min_w(0.0).wrap())
                    .child(txt(group.elements.len().to_string(), 9.2, 550.0, GOLD))
                    .on_press(move |s: &mut AppState| {
                        s.body.angles = [0.0; 2];
                        s.body.isolate(group.elements.clone());
                        s.dissect = false;
                        s.body.resources = false;
                    }),
            );
        }
    }
    list
}

fn study_note(name: &str) -> Option<&'static str> {
    let n = name.to_ascii_lowercase();
    let part = n
        .strip_prefix("right ")
        .or_else(|| n.strip_prefix("left "))
        .unwrap_or(&n);
    Some(match part {
        "femur" => {
            "The rounded head articulates with the acetabulum. Trace the neck to the trochanters and the shaft to the distal condyles. An intracapsular neck fracture can interrupt retinacular branches of the medial circumflex femoral artery."
        }
        "tibia" => {
            "The medial shin bone transmits most axial load from knee to ankle. Trace its plateau, the anterior tuberosity for the patellar ligament and the medial malleolus."
        }
        "fibula" => {
            "The fibular head lies beside the lateral tibial plateau. The common fibular nerve winds around the neck; injury here may cause foot drop. Distally the lateral malleolus stabilises the ankle."
        }
        "patella" => {
            "The patella lies in the quadriceps tendon and increases the knee extensor moment arm. Its posterior articular surface glides on the femoral trochlea."
        }
        "sacrum" => {
            "Five fused vertebrae form the posterior pelvic wall. The sacroiliac joints transfer weight to the hip bones. Compare the anterior and posterior sacral foramina."
        }
        "hip bone" => {
            "The ilium, ischium and pubis converge at the acetabulum. The two hip bones meet anteriorly at the pubic symphysis and articulate posteriorly with the sacrum."
        }
        "clavicle" => {
            "The clavicle is the bony link between the upper limb and axial skeleton. Its medial end meets the sternum; the lateral end meets the acromion. The subclavian vessels and brachial plexus pass deep to it."
        }
        "scapula" => {
            "Find the posterior spine and follow it laterally into the acromion. The shallow glenoid receives the humeral head. The rotator cuff helps centre that head during motion."
        }
        "humerus" => {
            "The surgical neck is closely related to the axillary nerve. The radial nerve passes behind the shaft, while the ulnar nerve passes behind the medial epicondyle."
        }
        "radius" => {
            "The radius is on the thumb side in anatomical position. Its head rotates against the ulna during pronation and supination. The broad distal end carries much of the load from the wrist."
        }
        "ulna" => {
            "The olecranon and coronoid process border the trochlear notch at the elbow. The radius rotates around the ulna during forearm rotation."
        }
        "mandible" => {
            "The condylar processes articulate with the temporal bones through articular discs. The inferior alveolar nerve enters the medial ramus and supplies the lower teeth."
        }
        "frontal bone" => {
            "This bone forms the forehead, orbital roofs and part of the anterior cranial floor. The supraorbital nerves emerge at the superior orbital margins."
        }
        "parietal bone" => {
            "The paired parietal bones meet at the sagittal suture. Grooves on their internal surfaces carry branches of the middle meningeal vessels."
        }
        "temporal bone" => {
            "The petrous portion encloses the middle and inner ear. The mandibular fossa contributes to the temporomandibular joint."
        }
        "occipital bone" => {
            "The foramen magnum surrounds the transition from medulla to spinal cord. The adjacent occipital condyles articulate with the atlas."
        }
        "atlas" => {
            "C1 is a ring without a typical vertebral body. Its superior facets support the occipital condyles; its anterior arch articulates with the dens of C2."
        }
        "axis" => {
            "The dens of C2 provides the pivot for rotation of C1 and the head. The transverse ligament holds the dens against the anterior arch of C1."
        }
        "kidney" => {
            "The renal hilum faces medially. The typical anterior-to-posterior order is vein, artery, renal pelvis. Urine drains from the pelvis into the ureter."
        }
        "ureter" => {
            "Urine travels from the renal pelvis to the bladder by peristalsis. The ureter crosses the pelvic brim and enters the bladder obliquely."
        }
        "spleen" => {
            "The spleen lies deep to the lower left ribs. Its vascularity makes rupture a potential source of major intraperitoneal bleeding."
        }
        "stomach" => {
            "Trace the cardia, fundus, body and pylorus. The lesser curvature faces superomedially and the greater curvature inferolaterally."
        }
        "diaphragm" => {
            "The major inspiratory muscle separates thorax and abdomen. The phrenic nerves supply it from C3–C5. The caval opening, oesophageal hiatus and aortic hiatus are at approximately T8, T10 and T12."
        }
        "optic chiasm" => {
            "Nasal retinal fibres cross here while temporal fibres remain ipsilateral. Compression from below can cause bitemporal field loss. Explore the bilateral route in Eye lab → Pathway."
        }
        "optic nerve" => {
            "Retinal ganglion cell axons pass through the optic canal to the chiasm. Disease before the chiasm typically affects vision in one eye."
        }
        "pituitary gland" => {
            "The gland sits in the sella turcica, below the optic chiasm. A mass extending superiorly may compress crossing visual fibres."
        }
        "cerebellum" => {
            "The cerebellum coordinates movement, balance and motor learning. A hemispheric lesion may impair coordination of the ipsilateral limbs."
        }
        "arch of aorta" => {
            "The typical arch gives rise to the brachiocephalic trunk, left common carotid and left subclavian arteries, in that order. Branching variants are common."
        }
        "inferior vena cava" => {
            "This vessel returns systemic venous blood from below the diaphragm to the right atrium. It passes through the central tendon of the diaphragm."
        }
        _ => return None,
    })
}
fn scene_bar(b: &Body, w: f32) -> El {
    let mut bar = row()
        .gap(6.0)
        .center_y()
        .padding(6.0)
        .radius(26.0)
        .fill(glass())
        .border(1.0, BORDER)
        .shadow(4.0, 16.0, BG.alpha(0.55))
        .child(col().px(7.0).child(eyebrow("SCENE")).child(txt(
            SYSTEMS[b.system].0,
            10.8,
            650.0,
            TEXT,
        )));
    let compact = w < 1320.0 || b.selected.is_some() || b.resources || b.listing;
    for (idx, i) in [3, 4, 6, 11, 0].into_iter().enumerate() {
        if compact && idx == 3 {
            continue;
        }
        let (_, title, color, _) = LAYERS[i];
        let title = if i == 6 { "Nerves" } else { title };
        let active = b.mask() & (1 << i) != 0;
        if w < 1080.0 && !active {
            continue;
        }
        bar = bar.child(
            row()
                .h(36.0)
                .px(if compact { 7.0 } else { 10.0 })
                .gap(5.0)
                .center_y()
                .radius(19.0)
                .role("button")
                .label(title)
                .focusable(true)
                .fill(if active { Color::srgb(0x413b30) } else { PANEL })
                .border(1.0, if active { GOLD.alpha(0.55) } else { BORDER })
                .hover_fill(CARD_HI)
                .child(
                    el().size(9.0, 9.0)
                        .radius(4.5)
                        .fill(Color::srgb(color).alpha(if active { 1.0 } else { 0.65 })),
                )
                .child(txt(
                    if active {
                        title.into()
                    } else {
                        format!("+ {title}")
                    },
                    if compact { 10.0 } else { 13.5 },
                    500.0,
                    if active { TEXT } else { MUTED },
                ))
                .on_press(move |s: &mut AppState| s.body.toggle(i)),
        );
    }
    bar.child(
        el().role("button")
            .focusable(true)
            .h(32.0)
            .px(13.0)
            .center()
            .radius(16.0)
            .fill(ACCENT_DIM)
            .border(1.0, GOLD.alpha(0.44))
            .child(txt("+  Add", 10.7, 600.0, ACCENT_INK))
            .on_press(|s: &mut AppState, tx: &mut Tx| {
                s.body.left = true;
                s.body.adding = true;
                s.body.search = TextEdit::new("");
                s.body.page = 0;
                tx.focus_when_shown("body-search", true);
            }),
    )
    .child(chip("Compare", b.compare_mode, |s| {
        let b = &mut s.body;
        b.compare_mode = !b.compare_mode;
        b.compare = if b.compare_mode { b.selected } else { None };
    }))
    .child(
        chip("☰", b.listing, |s| {
            s.body.listing = !s.body.listing;
            s.body.resources = false;
        })
        .label("Structures in the scene"),
    )
}
fn structure_list(b: &Body) -> El {
    let mut parts = b.visible();
    parts.sort_unstable_by_key(|&i| &catalog().parts[i].name);
    let pages = parts.len().div_ceil(28).max(1);
    let page = b.page.min(pages - 1);
    let mut list = col()
        .gap(8.0)
        .w_full()
        .child(heading(&format!("STRUCTURES · {}", parts.len()), |s| {
            s.body.listing = false
        }))
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(button("‹", false, move |s| {
                    s.body.page = page.saturating_sub(1)
                }))
                .child(txt(format!("{} / {}", page + 1, pages), 11.0, 550.0, MUTED))
                .child(button("›", false, move |s| {
                    s.body.page = (page + 1).min(pages - 1)
                })),
        );
    for i in parts.into_iter().skip(page * 28).take(28) {
        let p = &catalog().parts[i];
        list = list.child(
            row()
                .w_full()
                .gap(7.0)
                .center_y()
                .child(
                    el().size(8.0, 8.0)
                        .radius(4.0)
                        .fill(Color::srgb(LAYERS[p.layer].2)),
                )
                .child(
                    txt(&p.name, 10.6, 550.0, TEXT)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap()
                        .role("button")
                        .on_press(move |s: &mut AppState| {
                            s.body.listing = false;
                            s.body.selected = Some(i);
                            s.body.focus(&[i]);
                        }),
                )
                .child(button("−", false, move |s| s.body.hide(i))),
        );
    }
    list
}
fn disclosure(b: &Body, bit: u8, title: &'static str, content: El) -> El {
    let open = b.disclosure & bit != 0;
    let mut block = col().w_full().gap(6.0).child(
        row()
            .w_full()
            .h(31.0)
            .center_y()
            .gap(9.0)
            .role("button")
            .focusable(true)
            .border_sides([1.0, 0.0, 0.0, 0.0], BORDER)
            .hover_fill(CARD_HI)
            .child(txt(if open { "−" } else { "›" }, 12.0, 700.0, GOLD))
            .child(txt(title, 10.6, 650.0, PANEL_TEXT))
            .on_press(move |s: &mut AppState| s.body.disclosure ^= bit),
    );
    if open {
        block = block.child(content);
    }
    block
}
fn details(b: &Body, i: usize) -> El {
    let p = &catalog().parts[i];
    let layer = LAYERS[p.layer];
    let femur = p.name.ends_with(" femur");
    let mut info = col()
        .key(format!("part-{i}"))
        .w_full()
        .gap(8.0)
        .padding(9.0)
        .child(heading(if femur { "LOWER LIMB" } else { layer.1 }, |s| {
            s.body.selected = None
        }))
        .child(txt(&p.name, 20.0, 700.0, TEXT).w_full().wrap())
        .child(
            row()
                .gap(6.0)
                .flex_wrap()
                .child(
                    chip(
                        if p.layer == 0 {
                            "Isolate the bone"
                        } else {
                            "Isolate"
                        },
                        true,
                        move |s| s.body.isolate(vec![i]),
                    )
                    .grow(1.0)
                    .h(42.0)
                    .radius(21.0),
                )
                .child(
                    chip("Delete", false, move |s| s.body.hide(i))
                        .h(42.0)
                        .radius(10.0),
                ),
        );
    if femur {
        info = info
            .child(
                button(
                    if b.landmarks {
                        "Hide landmarks"
                    } else {
                        "○  Show landmarks   7"
                    },
                    b.landmarks,
                    move |s| {
                        s.body.landmarks = !s.body.landmarks;
                        if s.body.landmarks {
                            s.body.isolate(vec![i]);
                            s.body.angles = [0.0; 2];
                        }
                    },
                )
                .w_full()
                .h(41.0)
                .border(1.0, GOLD.alpha(0.7))
                .radius(9.0),
            )
            .child(
                button("Landmarks in colour", b.colored, move |s| {
                    s.body.colored = !s.body.colored;
                    if !s.body.landmarks {
                        s.body.landmarks = true;
                        s.body.isolate(vec![i]);
                    }
                })
                .w_full()
                .h(40.0)
                .radius(20.0)
                .border(1.0, GOLD.alpha(0.7)),
            );
    } else {
        info = info.child(
            button("Focus on structure", true, move |s| s.body.focus(&[i]))
                .w_full()
                .h(39.0),
        );
    }
    if let Some(text) = study_note(&p.name) {
        info = info.child(disclosure(b, 1, "APPLIED ANATOMY", lead(text)));
    }
    if femur {
        info=info
            .child(disclosure(b,8,"FRACTURES",lead("Distinguish intracapsular femoral neck fractures from extracapsular intertrochanteric and subtrochanteric fractures. The location affects the risk of femoral head ischaemia.")))
            .child(disclosure(b,16,"PITFALLS",lead("A nondisplaced hip fracture can be occult on initial radiographs. Referred pain may be felt at the knee.")))
            .child(disclosure(b,32,"ASSOCIATED INJURIES",lead("High-energy femoral shaft injuries can coexist with an ipsilateral femoral neck fracture or knee ligament injury.")))
            .child(disclosure(b,64,"IMAGING",lead("Study the femoral neck on orthogonal views. For suspected occult hip fracture after negative radiographs, MRI can reveal a fracture line and marrow oedema.")))
            .child(disclosure(b,128,"CLINICAL PEARLS",lead("The greater trochanter is a palpable lateral landmark. The lesser trochanter is posteromedial and receives the iliopsoas tendon.")));
    }
    if let Some(other) = b.compare {
        let q = &catalog().parts[other];
        info = info
            .child(eyebrow("COMPARE"))
            .child(para(&q.name, 11.0, TEXT))
            .child(
                row()
                    .gap(5.0)
                    .child(button("Show pair", false, move |s| {
                        s.body.isolate(vec![other, i])
                    }))
                    .child(button("Clear", false, |s| s.body.compare = None)),
            );
    } else {
        info = info.child(button("Compare with another structure", false, move |s| {
            s.body.compare = Some(i)
        }));
    }
    info = info.child(disclosure(b, 2, "SYSTEM CONTEXT", lead(layer.3)));
    let dims = [0, 1, 2].map(|k| (p.bounds[1][k] - p.bounds[0][k]) * 1000.0);
    info=info.child(disclosure(b,4,"REFERENCE MESH",
        para(format!("{}  ·  {}\nWidth × height × depth: {:.1} × {:.1} × {:.1} mm\nAxis-aligned bounds in this model.",p.concept_id,p.id,dims[0],dims[1],dims[2]),10.4,MUTED)))
        .child(rule_line()).child(block_title("RELATED GROUPS · CLICK TO EXPLORE"));
    let mut groups: Vec<_> = catalog()
        .concepts
        .iter()
        .filter(|c| c.elements.len() > 1 && c.elements.contains(&i))
        .collect();
    groups.sort_by_key(|c| c.elements.len());
    for c in groups.into_iter().take(7) {
        info = info.child(
            txt(
                format!("{}  ·  {}", c.name, c.elements.len()),
                10.8,
                550.0,
                ACCENT_INK,
            )
            .w_full()
            .wrap()
            .role("button")
            .on_press(move |s: &mut AppState| s.body.isolate(c.elements.clone())),
        );
    }
    info
}
fn femur_labels(b: &Body, w: f32, h: f32) -> El {
    let Some(i) = b.selected else { return el() };
    let part = &catalog().parts[i];
    if !part.name.ends_with(" femur") || !b.landmarks || b.plane != 0 {
        return el();
    }
    let sign = if part.name.starts_with("Right") {
        -1.0
    } else {
        1.0
    };
    let (sy, cy) = b.angles[0].sin_cos();
    let (sp, cp) = b.angles[1].sin_cos();
    let k = h * 0.5 / b.half;
    let mut layer = el().absolute(0.0, 0.0).size(w, h);
    let mut lines = rune::Shape::new();
    let mut prev = [-30.0; 2];
    let mut marks = vec![];
    // Approximate teaching anchors in the reference mesh's millimetre frame.
    for (name, x, y, z, medial) in [
        ("Head", 85., 889., -22., true),
        ("Neck", 104., 872., -26., true),
        ("Greater trochanter", 136., 865., -32., false),
        ("Lesser trochanter", 99., 831., -40., true),
        ("Shaft", 98., 665., -6., false),
        ("Medial condyle", 50., 468., -25., true),
        ("Lateral condyle", 94., 467., -22., false),
    ] {
        let dx = sign * x / 1000. - b.pivot[0];
        let dy = y / 1000. - b.pivot[1];
        let dz = z / 1000. - b.pivot[2];
        let px = w * 0.5 * (1. + b.pan[0]) + k * (dx * cy - dz * sy);
        let py = h * 0.5 * (1. - b.pan[1]) - k * (dy * cp - (dx * sy + dz * cy) * sp);
        if px > 0. && px < w && py > 110. && py < h - 80. {
            marks.push((py, px, name, medial == (sign * cy < 0.)));
        }
    }
    marks.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (n, (py, px, name, right)) in marks.into_iter().enumerate() {
        let end = if right {
            (px + 112.).min(w - 165.)
        } else {
            (px - 112.).max(165.)
        };
        let y = py.max(prev[right as usize] + 25.);
        prev[right as usize] = y;
        let color = if b.colored {
            [BLUE, GREEN, GOLD, RED, PURPLE][n % 5]
        } else {
            GOLD
        };
        lines = lines
            .line([px, py], [end, y], 1.0, rune::LineCap::Round, PANEL_TEXT)
            .rounded_rect([px - 3., py - 3., 6., 6.], 3., color);
        layer = layer.child(
            txt(name, 10.6, 550., color)
                .absolute(if right { end + 6. } else { end - 148. }, y - 8.)
                .w(142.)
                .align(if right {
                    rune::Align::Start
                } else {
                    rune::Align::End
                }),
        );
    }
    layer.child(rune::canvas(lines).absolute(0., 0.).size(w, h))
}
fn resources(imaging: bool) -> El {
    if imaging {
        let mut panel=col().w_full().gap(13.0).child(heading("IMAGING",|s|s.body.resources=false))
            .child(section_title("Anatomical sections"))
            .child(chip("Slice this model",false,|s|{s.body.plane=3;s.body.cut=0.0;s.body.resources=false;}))
            .child(rule_line()).child(eyebrow("EXTERNAL COLLECTIONS"))
            .child(lead("Open the corresponding collection at Easy Anat. Clinical scans are separate from the model."));
        for (title, url) in [
            (
                "CT & MRI · regional scenes ↗",
                "https://easyanat.com/scenes-radio",
            ),
            ("Anatomy library ↗", "https://easyanat.com/bibliotheque"),
            ("Dissection ↗", "https://easyanat.com/dissection"),
            ("Voxel anatomy ↗", "https://easyanat.com/vue-pixel"),
        ] {
            panel = panel.child(
                txt(title, 11.5, 550., ACCENT_INK)
                    .role("button")
                    .focusable(true)
                    .py(7.)
                    .on_press(move |_: &mut AppState, tx: &mut Tx| {
                        let _ = tx.open_url(url);
                    }),
            );
        }
        return panel;
    }
    let mut content=col().w_full().gap(14.0).child(heading("LIBRARY & CREDITS",|s|s.body.resources=false))
        .child(section_title("BodyParts3D 4.0"))
        .child(para("2,234 meshes · 3,432 FMA concepts. Adult male reference, not a patient scan. System groupings and colours are teaching aids. Sections clip meshes; they are not CT or MRI.",10.8,PANEL_TEXT))
        .child(para("BodyParts3D © The Database Center for Life Science, CC BY 4.0. Geometry simplified by human-atlas and repacked for OCULUM.",10.4,MUTED));
    for (name, url) in [
        (
            "Source & attribution",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/ATTRIBUTION.md",
        ),
        (
            "Creative Commons BY 4.0",
            "https://creativecommons.org/licenses/by/4.0/",
        ),
        (
            "Easy Anat · imaging library ↗",
            "https://easyanat.com/scenes-radio",
        ),
        (
            "Easy Anat · dissection plates ↗",
            "https://easyanat.com/dissection",
        ),
        ("Easy Anat · credits ↗", "https://easyanat.com/credits"),
    ] {
        content = content.child(
            txt(name, 10.8, 600.0, GOLD)
                .role("button")
                .focusable(true)
                .on_press(move |_: &mut AppState, tx: &mut Tx| {
                    let _ = tx.open_url(url);
                }),
        );
    }
    content
}
fn quiz(b: &Body, i: usize) -> El {
    let mut c = col()
        .w_full()
        .gap(12.0)
        .child(heading("IDENTIFY · BONES", |s| s.body.question = None))
        .child(section_title(format!(
            "Score  {} / {}",
            b.score,
            QUESTIONS.len()
        )));
    if let Some(&(name, prompt, _)) = QUESTIONS.get(i) {
        c = c
            .child(eyebrow(format!("QUESTION {}", i + 1)))
            .child(lead(prompt));
        if let Some(id) = b.answer {
            let got = &catalog().parts[id].name;
            c = c
                .child(para(
                    if got == name {
                        format!("Correct · {name}")
                    } else {
                        format!("You selected {got}. The answer is {name}.")
                    },
                    11.0,
                    GOLD,
                ))
                .child(chip("Continue", true, move |s| s.body.quiz(i + 1)));
        }
    } else {
        c = c.child(chip("Try again", true, |s| s.body.quiz(0)));
    }
    c
}
pub fn view(s: &AppState, cx: &mut Cx<AppState>, w: f32, h: f32) -> El {
    let b = &s.body;
    #[cfg(target_arch = "wasm32")]
    {
        crate::publish_shader_state(true, false);
        render(s, cx, w, h);
    }
    let small = w < 980.0;
    let mut stage = el().key("body-stage").w_full().h_full().fill(BG);
    if !b.ids.is_empty() {
        stage = stage.pixels(&b.pixels);
    }
    stage = stage
        .on_pointer_move_local(|s: &mut AppState, p, tx| {
            let b = &mut s.body;
            if !p.pressing && !b.dragging && b.question.is_none() {
                b.pointer = [p.x, p.y];
                let i = b.hit(p.x, p.y, p.w, p.h);
                if i != b.hover {
                    b.hover = i;
                    tx.instant();
                }
            }
        })
        .on_hover_change(|s: &mut AppState, inside, _| {
            if !inside {
                s.body.hover = None
            }
        })
        .on_wheel(|s: &mut AppState, e: WheelEvent, tx: &mut Tx| {
            let d = e.ticks.filter(|v| v.abs() > 0.001).unwrap_or(e.dy * 0.012);
            s.body.half = (s.body.half * (-0.15 * d).exp()).clamp(0.002, 3.0);
            tx.instant();
            true
        })
        .on_magnify(|s: &mut AppState, e: rune::MagnifyEvent, tx: &mut Tx| {
            s.body.half = (s.body.half / (1.0 + e.delta).max(0.2)).clamp(0.002, 3.0);
            tx.instant();
            true
        })
        .on_drag(|s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
            let b = &mut s.body;
            match d.phase {
                Phase::Down => {
                    d.data = if d.press_mods().shift || d.press_mods().alt || d.press_mods().ctrl {
                        1.0
                    } else {
                        0.0
                    };
                    b.start = if d.data > 0.0 { b.pan } else { b.angles };
                }
                Phase::Move => {
                    if d.dx.abs() + d.dy.abs() > 3.0 {
                        b.dragging = true;
                        b.hover = None;
                        if d.data > 0.0 {
                            b.pan = [b.start[0] + 2.0 * d.dx / d.w, b.start[1] - 2.0 * d.dy / d.h];
                        } else {
                            b.angles = [
                                b.start[0] - d.dx * 0.008,
                                (b.start[1] + d.dy * 0.008).clamp(-1.57, 1.57),
                            ];
                        }
                    }
                }
                Phase::Up => {
                    if !b.dragging && d.data == 0.0 {
                        let hit = b.hit(d.x, d.y, d.w, d.h);
                        if let Some(i) = hit {
                            if s.sound {
                                crate::picking::tick();
                            }
                            if let Some(q) = b.question {
                                if b.answer.is_none() && q < QUESTIONS.len() {
                                    b.score +=
                                        usize::from(catalog().parts[i].name == QUESTIONS[q].0);
                                    b.answer = Some(i);
                                }
                            } else if s.dissect {
                                b.hide(i);
                            } else {
                                if b.compare_mode && b.compare.is_none() {
                                    b.compare = Some(i);
                                }
                                b.selected = Some(i);
                                b.resources = false;
                                b.listing = false;
                                b.landmarks = false;
                                b.disclosure = if catalog().parts[i].name.ends_with(" femur") {
                                    0
                                } else if study_note(&catalog().parts[i].name).is_some() {
                                    1
                                } else {
                                    2
                                };
                                if !b.compare_mode && b.only.is_none() && b.half > 0.6 {
                                    b.focus(&[i]);
                                    b.half = b.half.max(0.36);
                                    b.hover = None;
                                }
                            }
                        } else {
                            b.selected = None;
                        }
                    }
                    b.dragging = false;
                }
            }
            tx.instant();
        });
    let mut root = el().key("app-root").w_full().h_full().fill(BG).child(stage);
    if b.landmarks {
        root = root.child(femur_labels(b, w, h));
    }
    let bar = row()
        .gap(2.0)
        .center_y()
        .padding(4.0)
        .radius(22.0)
        .fill(glass())
        .border(1.0, BORDER)
        .child(chip("3D view", b.plane == 0 && b.question.is_none(), |s| {
            s.body.plane = 0;
            s.body.question = None;
        }))
        .child(chip("Slice view", b.plane != 0, |s| {
            s.body.plane = 3;
            s.body.cut = 0.0;
            s.body.question = None;
        }));
    let nav = row()
        .gap(1.0)
        .center_y()
        .padding(4.0)
        .radius(22.0)
        .fill(glass())
        .border(1.0, BORDER)
        .child(
            chip("Explore", false, |s| {
                s.body.left = true;
                s.body.question = None;
                s.body.resources = false;
                s.body.listing = false;
            })
            .fill(CARD_HI),
        )
        .child(chip("Imaging", b.resources && b.imaging, |s| {
            s.body.resources = !s.body.resources || !s.body.imaging;
            s.body.imaging = true;
            s.body.listing = false;
        }))
        .child(chip("Library", b.resources && !b.imaging, |s| {
            s.body.resources = !s.body.resources || s.body.imaging;
            s.body.imaging = false;
            s.body.listing = false;
        }))
        .child(chip("Quiz", b.question.is_some(), |s| {
            s.dissect = false;
            s.body.quiz(0);
        }))
        .child(chip("Eye lab →", false, |s| {
            s.dissect = false;
            s.body.active = false;
            s.set_mode(Mode::Atlas);
        }));
    let header = row()
        .absolute(0.0, 0.0)
        .w_full()
        .h(64.0)
        .px(if small { 12.0 } else { 28.0 })
        .center_y()
        .gap(8.0)
        .child(
            el().size(19.0, 19.0)
                .radius(9.5)
                .border(2.0, TEXT)
                .center()
                .child(el().size(7.0, 7.0).radius(3.5).fill(GOLD)),
        )
        .child(
            txt("OCULUM", 16.0, 750.0, TEXT)
                .role("button")
                .on_press(|s: &mut AppState| s.body.load_system(0)),
        )
        .child(el().grow(1.0))
        .child(bar)
        .child(el().grow(0.67))
        .child(nav)
        .child(
            chip(if s.sound { "♫" } else { "×" }, false, |s| {
                s.sound = !s.sound;
                if s.sound {
                    crate::picking::tick();
                }
            })
            .label("Toggle sound"),
        );
    root = root.child(header);
    let side = if small { 231.0 } else { 268.0 };
    let panel_h = (h - if small { 182.0 } else { 102.0 }).max(140.0);
    if let Some(i) = b.question {
        root = root.child(sheet(16.0, 70.0, side, panel_h.min(330.0), quiz(b, i)));
    } else if b.left && (!small || b.selected.is_none()) {
        let open = b.layers
            || b.subsection != 0
            || !b.hidden.is_empty()
            || !b.search.text.is_empty()
            || b.system != 0
            || s.dissect;
        root = root.child(sheet(
            20.0,
            76.0,
            side,
            panel_h.min(if open {
                800.0
            } else if small {
                525.0
            } else {
                445.0
            }),
            explore(s),
        ));
    } else {
        root = root.child(
            row()
                .absolute(14.0, 70.0)
                .child(chip("Explore", false, |s| {
                    s.body.left = true;
                    s.body.selected = None;
                })),
        );
    }
    let rw = if small {
        260.0
    } else if w < 1320.0 {
        318.0
    } else {
        390.0
    };
    let right_panel = b.listing || b.resources || b.selected.is_some();
    if b.question.is_none() {
        let start = if b.left { side + 30.0 } else { 30.0 };
        let end = if right_panel { rw + 30.0 } else { 0.0 };
        if w - start - end > 440.0 {
            root = root.child(
                row()
                    .absolute(start, 65.0)
                    .w(w - start - end)
                    .justify_center()
                    .child(scene_bar(b, w)),
            );
        }
    }
    if b.listing {
        root = root.child(sheet(
            w - rw - 20.0,
            84.0,
            rw,
            panel_h.min(710.0),
            structure_list(b),
        ));
    } else if b.resources {
        root = root.child(sheet(
            w - rw - 20.0,
            84.0,
            rw,
            panel_h.min(530.0),
            resources(b.imaging),
        ));
    } else if let Some(i) = b.selected {
        root = root.child(sheet(
            w - rw - 20.0,
            84.0,
            rw,
            panel_h.min(580.0),
            details(b, i),
        ));
    }
    let mut tools = row()
        .center_y()
        .gap(5.0)
        .padding(5.0)
        .radius(22.0)
        .fill(glass())
        .border(1.0, BORDER);
    if b.plane != 0 {
        for (i, name) in [(2, "Axial"), (3, "Coronal"), (1, "Sagittal")] {
            tools = tools.child(chip(name, b.plane.abs() == i, move |s| {
                s.body.plane = i;
                s.body.cut = 0.0;
            }));
        }
        tools = tools
            .child(chip("Flip", false, |s| s.body.plane *= -1))
            .child(slider(
                "body-cut",
                "Plane",
                b.cut,
                -1.0,
                1.0,
                format!("{:.0} mm", 1000.0 * b.cut * b.half),
                136.0,
                |s| s.body.cut,
                |s, x| s.body.cut = x,
            ));
    } else {
        for (i, name) in ["Front", "Side", "Back"].into_iter().enumerate() {
            tools = tools.child(chip(
                name,
                (b.angles[0] - i as f32 * std::f32::consts::FRAC_PI_2).abs() < 0.01,
                move |s| s.body.angles = [i as f32 * std::f32::consts::FRAC_PI_2, 0.0],
            ));
        }
        tools = tools.child(chip(
            ["Realistic", "Textbook", "Ivory"][b.style],
            false,
            |s| s.body.style = (s.body.style + 1) % 3,
        ));
    }
    tools = tools
        .child(chip("−", false, |s| {
            s.body.half = (s.body.half * 1.3).min(3.0)
        }))
        .child(chip("+", false, |s| {
            s.body.half = (s.body.half / 1.3).max(0.002)
        }))
        .child(chip(
            if b.only.is_some() {
                "Exit isolation"
            } else {
                "Fit"
            },
            false,
            |s| {
                let b = &mut s.body;
                b.only = None;
                b.selected = None;
                b.region(b.region);
            },
        ));
    if let Some(i) = b.hover {
        let name = &catalog().parts[i].name;
        root = root.child(
            row()
                .absolute(
                    (b.pointer[0] + 17.0).min(w - 255.0),
                    (b.pointer[1] + 16.0).min(h - 76.0),
                )
                .padding(7.0)
                .radius(7.0)
                .fill(BG.alpha(0.95))
                .child(txt(name, 10.8, 600.0, TEXT).max_w(230.0).wrap()),
        );
    }
    let caption = if b.compare_mode {
        "Compare · choose two structures, then Show pair".into()
    } else if let Some(group) = &b.only {
        let name = catalog()
            .concepts
            .iter()
            .find(|c| &c.elements == group)
            .map_or("Isolated", |c| &c.name);
        format!(
            "{} · {} {}",
            name,
            group.len(),
            if group.len() == 1 {
                "structure"
            } else {
                "structures"
            }
        )
    } else if b.mask == 0 {
        "Choose a system to display".into()
    } else if b.question.is_some() {
        "Click your answer on the skeleton".into()
    } else {
        "drag   rotate       scroll   zoom       right-click   pan".into()
    };
    if b.tools || b.plane != 0 || b.only.is_some() {
        root = root.child(
            row()
                .absolute(0.0, h - 103.0)
                .w_full()
                .justify_center()
                .child(tools),
        );
    }
    root = root
        .child(
            row().absolute(w - 63.0, h - 82.0).child(
                chip("⊞", b.tools, |s| s.body.tools = !s.body.tools)
                    .label("Scene tools")
                    .size(40.0, 40.0)
                    .radius(20.0),
            ),
        )
        .child(
            row()
                .absolute(0.0, h - 45.0)
                .w_full()
                .justify_center()
                .child(txt(
                    caption,
                    11.0,
                    550.0,
                    if b.hover.is_some() { GOLD } else { MUTED },
                )),
        );
    if let Some(message) = &b.error {
        root = root.child(
            row()
                .absolute(0.0, h * 0.45)
                .w_full()
                .justify_center()
                .gap(8.0)
                .child(txt(message, 12.0, 600.0, RED))
                .child(chip("Retry", true, |s| s.body.error = None)),
        );
    } else if b.ids.is_empty() {
        root = root.child(
            row()
                .absolute(0.0, h * 0.45)
                .w_full()
                .justify_center()
                .child(txt("Preparing the skeleton…", 13.0, 600.0, GOLD)),
        );
    }
    root
}

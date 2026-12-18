//! Whole-body workspace. BodyParts3D mesh IDs, not label positions, drive interaction.
use crate::{
    state::{AppState, Mode},
    theme::*,
};
use rune::{
    Color, Cx, Drag, El, GesturePhase, Key, Phase, Pixels, ScrollSpec, TextEdit, Tx, WheelEvent,
    col, el, row, text_input,
};
use serde::Deserialize;
use std::sync::OnceLock;
mod add;
mod archive;
mod compare;
#[cfg(test)]
mod controls;
mod exams;
#[cfg(target_arch = "wasm32")]
mod film;
#[cfg(target_arch = "wasm32")]
mod gpu;
mod imaging;
mod landmarks;
mod learning;
mod library;
mod menu;
mod micro;
mod muscles;
mod notes;
mod offline;
mod phone;
mod plates;
mod practice;
mod radiograph;
#[cfg(all(feature = "review", target_arch = "wasm32"))]
mod review;
mod scans;
mod sections;
mod slice;
mod systems;
pub(crate) mod tree;
mod volumes;
mod voxels;

const LAYER_COUNT: usize = 19;
const PACK_COUNT: usize = 37;
pub const LAYERS: [(&str, &str, u32, &str); LAYER_COUNT] = [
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
        "Lymph nodes filter lymph along drainage pathways. The spleen filters blood and the thymus supports T-cell maturation.",
    ),
    (
        "sensory",
        "Special senses",
        0x91cfcd,
        "Sensory structures convert physical stimuli into neural activity. Choose Eye in the system picker for retinal layers, optics and visual fields.",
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
    (
        "peripheral",
        "Peripheral nerves",
        0xf5cd67,
        "Trace peripheral nerves from roots and plexuses toward their targets. A single nerve territory is different from a dermatome.",
    ),
    (
        "dermatomes",
        "Dermatomes",
        0xd399c7,
        "Each map shows the typical cutaneous distribution of one spinal root. Adjacent dermatomes overlap and boundaries vary.",
    ),
    (
        "territories",
        "Sensory territories",
        0x82c4d2,
        "Cutaneous branches of a peripheral nerve can carry fibres from several spinal roots. Compare this map with Dermatomes.",
    ),
    (
        "female",
        "Female genital",
        0xdc8d9f,
        "Pelvic organs and supporting structures from the female reference model. This separate model is not registered to the male pelvis.",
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
impl Part {
    pub fn detailed(&self) -> bool {
        self.id.starts_with("ZA-")
    }
    // Bits 0–15: FMA; 16–31: detail and MR-Eye; 32–36: supplemental geometry.
    pub fn pack(&self) -> usize {
        if self.id.starts_with("ZA-X-19-") {
            return 35;
        }
        if self.id.starts_with("ZA-X-20-") {
            return 36;
        }
        self.layer
            + if self.detailed() || self.id.starts_with("MR-") {
                16
            } else {
                0
            }
    }
    fn primary(&self) -> bool {
        if self.layer == 14 {
            !self.detailed()
        } else {
            self.detailed() || self.pack() == 9
        }
    }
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
        let mut data: Catalog =
            serde_json::from_str(include_str!("../../../apps/web/anatomy/catalog.json")).unwrap();
        let detail: Vec<Part> = serde_json::from_str(include_str!(
            "../../../apps/web/anatomy/detail/catalog.json"
        ))
        .unwrap();
        data.parts.extend(detail);
        let mri: Vec<Part> =
            serde_json::from_str(include_str!("../../../apps/web/anatomy/mr-eye.json")).unwrap();
        data.parts.extend(mri);
        let mut extras: Vec<Part> = serde_json::from_str(include_str!(
            "../../../apps/web/anatomy/extras/catalog.json"
        ))
        .unwrap();
        // Hearing and renal pelvis ship separately, but belong to existing switches.
        for p in &mut extras {
            p.layer = match p.layer {
                19 => 12,
                20 => 9,
                n => n,
            };
        }
        data.parts.extend(extras);
        data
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
pub struct Body {
    add: add::Added,
    pair: compare::Pair,
    imaging_ui: imaging::Workspace,
    exams: exams::Exams,
    sections: sections::Sections,
    live_motion: bool,
    slice: slice::State,
    micro: micro::Study,
    offline: bool,
    previous: Option<Box<Scene>>,
    learning: learning::Learning,
    library: library::Library,
    plates: plates::Plates,
    volumes: volumes::Volumes,
    scans: scans::Scans,
    voxels: voxels::Voxels,
    practice: practice::Practice,
    archive: archive::Archive,
    radiograph: radiograph::Radiograph,
    other: bool,
    phone: phone::Sheet,
    tree: tree::Tree,
    flight: Option<Flight>,
    last_frame: f64,
    muscle: muscles::Explorer,
    bone_opacity: f32,
    opacity: [f32; LAYER_COUNT],
    opacity_editor: Option<usize>,
    orbit: bool,
    system: usize,
    layers: bool,
    tools: bool,
    adding: bool,
    listing: bool,
    compare_mode: bool,
    subsection: usize,
    path: Vec<&'static str>,
    pointer: [f32; 2],
    disclosure: u8,
    landmarks: bool,
    labels: landmarks::Labels,
    colored: bool,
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
    cut: f32, // millimetres from the pivot, independent of zoom
    style: usize,
    left: bool,
    resources: bool,
    question: Option<usize>,
    page: usize,
    scenes: bool,
    compare: Option<usize>,
}
impl Body {
    pub fn new() -> Self {
        Self {
            phone: Default::default(),
            previous: None,
            offline: false,
            library: Default::default(),
            plates: Default::default(),
            volumes: Default::default(),
            scans: Default::default(),
            slice: Default::default(),
            live_motion: false,
            add: Default::default(),
            pair: Default::default(),
            imaging_ui: Default::default(),
            exams: Default::default(),
            sections: Default::default(),
            micro: Default::default(),
            voxels: Default::default(),
            practice: Default::default(),
            archive: Default::default(),
            radiograph: Default::default(),
            other: false,
            tree: Default::default(),
            flight: None,
            last_frame: 0.,
            orbit: false,
            muscle: Default::default(),
            bone_opacity: 1.,
            opacity: [1.; LAYER_COUNT],
            opacity_editor: None,
            system: 0,
            layers: false,
            tools: false,
            adding: false,
            listing: false,
            compare_mode: false,
            subsection: 0,
            path: Vec::new(),
            pointer: [0.0; 2],
            disclosure: 1,
            landmarks: false,
            labels: Default::default(),
            colored: false,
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
            angles: if cfg!(all(target_arch = "wasm32", not(feature = "review"))) {
                [-0.38, 0.035]
            } else {
                [0.; 2]
            },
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
            learning: Default::default(),
            page: 0,
        }
    }
    fn pose(&self) -> [f32; 8] {
        let mut to = [
            self.pivot[0],
            self.pivot[1],
            self.pivot[2],
            self.half,
            self.angles[0],
            self.angles[1],
            self.pan[0],
            self.pan[1],
        ];
        if let Some(f) = &self.flight {
            let t = f.elapsed / 0.55;
            let smooth = t * t * (3. - 2. * t);
            // Pan into a small target before zooming. Geometric zoom with
            // linear pivot interpolation can fly past the face or hands.
            let centre = if to[3] < f.from[3] {
                let weight = to[3] / f.from[3];
                smooth / (smooth + (1. - smooth) * weight)
            } else {
                smooth
            };
            for (i, v) in to.iter_mut().enumerate() {
                let mut diff = *v - f.from[i];
                if i == 4 {
                    diff = diff.sin().atan2(diff.cos());
                }
                *v = if i == 3 {
                    f.from[i]
                        * (*v / f.from[i]).powf(smooth)
                        * (1. + f.pull * (std::f32::consts::PI * t).sin())
                } else if i < 3 {
                    f.from[i] + diff * centre
                } else {
                    f.from[i] + diff * smooth
                };
            }
        }
        to
    }
    fn fly(&mut self, pull: f32) {
        if !self.ids.is_empty() {
            self.flight = Some(Flight {
                from: self.pose(),
                elapsed: 0.,
                pull,
            });
        }
    }
    fn interrupt(&mut self) {
        let [x, y, z, half, yaw, pitch, px, py] = self.pose();
        self.pivot = [x, y, z];
        self.half = half;
        self.angles = [yaw, pitch];
        self.pan = [px, py];
        self.flight = None;
    }
    /// Screen offset the renderer adds to `pan`: panel clearance and phone framing.
    fn shift(&self, w: f32) -> [f32; 2] {
        let context = self.system == 0
            && self.tree.scene.is_some()
            && self.plane == 0
            && self.mask() & 1 != 0
            && !self.landmarks;
        let wide = self.left && self.selected.is_none() && w >= 980.;
        [
            if self.plane != 0 && wide {
                198. / w
            } else if context && wide {
                286. / w
            } else {
                0.
            },
            if w < 860. && self.region == 0 && self.only.is_none() {
                0.10
            } else {
                0.
            },
        ]
    }
    /// Zooms by `factor` (> 1 magnifies) keeping window point (x, y) in place.
    fn zoom_at(&mut self, factor: f32, x: f32, y: f32, w: f32, h: f32) {
        let half = (self.half / factor.max(0.2)).clamp(0.002, 3.0);
        let f = self.half / half;
        let [sx, sy] = self.shift(w);
        let m = [2. * x / w - 1. - sx, 1. - 2. * y / h - sy];
        if m.iter().all(|v| v.is_finite()) {
            self.pan = [m[0] - f * (m[0] - self.pan[0]), m[1] - f * (m[1] - self.pan[1])];
        }
        self.half = half;
    }
    /// Two-finger touch drag moves the model with the fingers.
    fn pan_by(&mut self, dx: f32, dy: f32, w: f32, h: f32) {
        self.pan = [self.pan[0] + 2. * dx / w, self.pan[1] - 2. * dy / h];
    }
    fn region(&mut self, i: usize) {
        self.previous = None;
        self.fly(0.06);
        self.tree = Default::default();
        self.region = i;
        self.pivot = [0.0, REGIONS[i].1, 0.0];
        self.half = REGIONS[i].2;
        self.angles = [0.0; 2];
        self.pan = [0.0; 2];
        self.cut = 0.0;
        self.hover = None;
    }
    fn load_system(&mut self, index: usize) {
        self.add = Default::default();
        self.path.clear();
        self.slice = Default::default();
        if self.system != index {
            self.phone = phone::Sheet::None;
        }
        self.muscle = Default::default();
        self.error = None;
        self.bone_opacity = 1.;
        self.opacity = [1.; LAYER_COUNT];
        self.opacity_editor = None;
        self.orbit = false;
        self.question = None;
        self.system = index;
        self.subsection = 0;
        self.restore();
        self.mask = SYSTEMS[index].1;
        self.region(0);
        match index {
            3 => {
                self.pivot[1] = 1.39;
                self.half = 0.46;
                self.angles[0] = 1.25;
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
        tree::toggle(self, i);
    }
    fn focus(&mut self, group: &[usize]) {
        self.fly(0.);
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
        self.previous = None;
        self.phone = phone::Sheet::None;
        if group.is_empty() {
            return;
        }
        self.tree.original = group.clone();
        self.tree.scene = None;
        self.focus(&group);
        self.hover = None;
        self.selected = (group.len() == 1).then_some(group[0]);
        self.only = Some(group);
    }
    // Explicit isolation is temporary. Keep the preset and layer edits for Back.
    fn inspect(&mut self, ids: Vec<usize>) {
        if ids.is_empty() {
            return;
        }
        let previous = self.previous.take().unwrap_or_else(|| {
            Box::new(Scene {
                tree: std::mem::take(&mut self.tree),
                only: self.only.take(),
                hidden: std::mem::take(&mut self.hidden),
                pose: self.pose(),
                plane: self.plane,
                cut: self.cut,
            })
        });
        self.plane = 0;
        self.isolate(ids);
        self.previous = Some(previous);
    }
    fn back(&mut self) {
        let Some(scene) = self.previous.take() else {
            self.restore();
            return;
        };
        self.fly(0.);
        self.only = scene.only;
        self.hidden = scene.hidden;
        self.tree = scene.tree;
        self.selected = None;
        self.hover = None;
        self.landmarks = false;
        self.plane = scene.plane;
        self.cut = scene.cut;
        let [x, y, z, half, yaw, pitch, px, py] = scene.pose;
        self.pivot = [x, y, z];
        self.half = half;
        self.angles = [yaw, pitch];
        self.pan = [px, py];
    }
    fn mask(&self) -> u32 {
        self.only.as_ref().map_or(self.mask, |list| {
            list.iter()
                .fold(0, |m, &i| m | (1 << catalog().parts[i].layer))
        })
    }
    fn visible(&self) -> Vec<usize> {
        let mut ids = self.only.clone().unwrap_or_else(|| {
            catalog()
                .parts
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    (p.primary()
                        && self.mask & (1 << p.layer) != 0
                        && !self.hidden.contains(&i)
                        && !(self.system == 1
                            && p.name.contains("aponeurosis of external abdominal"))
                        && !(self.system == 6 && p.name == "Greater omentum")
                        && !(self.system == 3 && p.name.ends_with(" lens")))
                    .then_some(i)
                })
                .collect()
        });
        if self.previous.is_none() {
            add::extend(self, &mut ids);
        }
        ids
    }
    fn restore(&mut self) {
        self.muscle = Default::default();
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
}
struct Flight {
    from: [f32; 8],
    elapsed: f32,
    pull: f32,
}
struct Scene {
    tree: tree::Tree,
    only: Option<Vec<usize>>,
    hidden: Vec<usize>,
    pose: [f32; 8],
    plane: i32,
    cut: f32,
}

pub fn key(b: &mut Body, k: &Key, tx: &mut Tx) -> bool {
    if b.imaging_ui.active {
        return imaging::key(b, k);
    }
    match k {
        Key::Escape if b.adding => b.adding = false,
        Key::Escape if b.micro.active => b.micro.active = false,
        _ if b.micro.active => return false,
        Key::Escape if b.offline => b.offline = false,
        _ if b.offline => return false,
        Key::Escape if b.volumes.active => b.volumes.active = false,
        Key::Escape if b.scans.active => b.scans.active = false,
        Key::Escape if b.voxels.active => b.voxels.active = false,
        Key::Escape if b.practice.active => b.practice.active = false,
        Key::Escape if b.radiograph.active => b.radiograph.active = false,
        Key::Escape if b.archive.active => b.archive.active = false,
        _ if b.archive.active
            || b.volumes.active
            || b.scans.active
            || b.voxels.active
            || b.practice.active
            || b.radiograph.active =>
        {
            return false;
        }
        Key::Text(t) if t == "/" && !b.library.active && !b.volumes.active && !b.plates.active => {
            b.left = true;
            b.phone = phone::Sheet::Systems;
            b.question = None;
            b.page = 0;
            tx.focus_when_shown("body-search", true);
        }
        Key::Up if b.plane != 0 => slice::step(b, 3.),
        Key::Down if b.plane != 0 => slice::step(b, -3.),
        Key::Escape if b.library.active => b.library.active = false,
        Key::Escape if b.plates.active => b.plates.active = false,
        Key::Escape if b.other => b.other = false,
        Key::Escape if b.compare_mode => compare::toggle(b),
        Key::Escape if b.tools => b.tools = false,
        Key::Escape if b.resources || b.listing => {
            b.resources = false;
            b.listing = false;
            tx.instant();
        }
        Key::Escape if b.plane != 0 => slice::set(b, 0),
        Key::Escape if b.previous.is_some() => b.back(),
        Key::Escape if b.selected.is_some() && b.question.is_none() => {
            b.selected = None;
            b.landmarks = false;
        }
        Key::Text(t) if t == " " && b.muscle.motion.is_some() => {
            b.muscle.playing = !b.muscle.playing
        }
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
    let eligible = !cfg!(feature = "review")
        && b.muscle.motion.is_some()
        && !b.live_motion
        && !b.dragging
        && b.flight.is_none()
        && b.plane == 0
        && b.selected.is_none();
    if !eligible {
        film::clear();
    }
    let movie = eligible && !film::live();
    let factor = if b.dragging || b.flight.is_some() {
        0.52
    } else if movie {
        (1_500_000. / (w * h)).sqrt().min(1.25)
    } else if b.muscle.playing {
        0.72
    } else {
        1.25
    };
    let width = ((w * factor / 64.0).ceil() as u32).clamp(1, 48) * 64;
    let height = (h * factor).clamp(1.0, 1800.0) as u32;
    let mut visible = b.visible();
    if b.compare_mode {
        visible.extend(compare::ids(b));
        visible.sort_unstable();
        visible.dedup();
    }
    if visible.iter().any(|&i| catalog().parts[i].pack() == 36) {
        // The FMA ureters include the collecting systems. Keep those meshes
        // out of the depth buffer when dedicated renal pelves are requested.
        visible.retain(|&i| !matches!(catalog().parts[i].id.as_str(), "FJ3144" | "FJ3146"));
    }
    let context = b.system == 0
        && b.tree.scene.is_some()
        && b.plane == 0
        && b.mask() & 1 != 0
        && !b.landmarks;
    let mask = visible
        .iter()
        .fold(0u64, |m, &i| m | (1 << catalog().parts[i].pack()));
    let axis = b.plane.unsigned_abs().saturating_sub(1) as usize;
    let mut motion = b.muscle.uniform();
    if movie {
        motion[1..].fill(0.);
    }
    let [x, y, z, half, yaw, pitch, px, py] = b.pose();
    let [sx, sy] = b.shift(w);
    let view = [
        x,
        y,
        z,
        if w < 860. && b.region == 0 && b.only.is_none() {
            half * 1.03
        } else {
            half
        },
        yaw,
        pitch,
        w / h,
        b.pivot[axis] + b.cut / 1000.,
        b.plane as f32,
        if movie {
            0.
        } else {
            b.hover.map_or(0, |i| i + 1) as f32
        },
        if b.compare_mode || b.only.as_ref().is_some_and(|v| v.len() == 1) {
            0.0
        } else {
            b.selected.map_or(0, |i| i + 1) as f32
        },
        b.style as f32,
        px + sx,
        py + sy,
        if b.dragging || b.flight.is_some() {
            0.0
        } else {
            1.0
        },
        b.bone_opacity,
        motion[0],
        motion[1],
        motion[2],
        if b.compare_mode { 1. } else { motion[3] },
    ];
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    (
        width,
        height,
        mask,
        view.map(f32::to_bits),
        &b.hidden,
        &visible,
        context,
        (b.compare_mode, b.compare, b.selected),
        b.opacity.map(f32::to_bits),
    )
        .hash(&mut hash);
    let key = hash.finish();
    if movie && film::current(key) {
        if film::progress().is_some() {
            cx.wake_at_unix(cx.unix_ms() + 50);
        }
        return;
    }
    if b.key == key {
        #[cfg(feature = "review")]
        review::ready(b);
        return;
    }
    // Two parallel tables share a storage buffer. The first is also read by
    // the CPU when coalescing draw ranges; the second holds opacity by ID.
    let stride = catalog().parts.len() + 1;
    let mut colors = vec![0; stride * 2];
    let paint = |p: &Part| {
        if p.pack() == 25 {
            return crate::eye::mri::TISSUES[(p.id.as_bytes().last().unwrap() - b'0') as usize].1;
        }
        let name = p.name.to_ascii_lowercase();
        match p.layer {
            0 | 2
                if name.contains("cartilage") || name.contains("disc") || name.contains("disk") =>
            {
                0xb9cbd5
            }
            0 if name.contains("tooth") || name.contains("molar") || name.contains("incisor") => {
                0xffefd1
            }
            1 if [
                "tendon",
                "aponeurosis",
                "retinaculum",
                "fascia of",
                "expansion",
                "ligament",
                "linea alba",
                "iliotibial",
            ]
            .iter()
            .any(|k| name.contains(k)) =>
            {
                0xe7d8c5
            }
            14 if p.detailed() && name.starts_with("origin") => 0xf33932,
            14 if p.detailed() => 0x397fea,
            6 if name.ends_with(" lens") => 0xdbdeca,
            6 if name.contains("ventricle") => 0x87b7cd,
            6 if name.contains("nerve") => 0xf2c85b,
            6 => 0xd79c89,
            7 if name.contains("bronch") || name.contains("trachea") => 0xe5cdb2,
            7 => 0xd98b86,
            8 if name.contains("liver") => 0x983f38,
            8 if name.contains("duct") || name.contains("gallbladder") => 0x93aa50,
            8 if name.contains("pancrea") => 0xf2b671,
            8 if name.contains("colon") => 0xc3856a,
            10 => 0xda9862,
            11 if name.contains("spleen") => 0x954659,
            12 if name.contains("sclera") => 0xf2eee6,
            12 if name.contains("lacrimal") => 0xe4a694,
            12 if name.contains("iris") => 0x916337,
            12 if name.contains("retina") => 0xcb6940,
            16 | 17 => {
                let territory = name
                    .trim_start_matches("left ")
                    .trim_start_matches("right ");
                let palette = [
                    0xe39c8b, 0x78b5c9, 0xc3ca84, 0xb09ecd, 0xf2bd72, 0x76c4aa, 0xe587a6, 0x93a8dd,
                ];
                let index = territory
                    .bytes()
                    .fold(0usize, |x, c| x.wrapping_mul(31).wrapping_add(c as usize));
                palette[index % palette.len()]
            }
            18 if name.contains("ligament") || name.contains("fascia") => 0xeddace,
            18 if name.contains("ovary") => 0xf2cda1,
            18 if name.contains("bladder") => 0xe3aa83,
            _ => LAYERS[p.layer].2,
        }
    };
    if context {
        for (i, p) in catalog().parts.iter().enumerate() {
            if p.layer == 0 && p.detailed() && !b.hidden.contains(&i) {
                colors[i + 1] = 0x8000_0000 | paint(p);
            }
        }
    }
    for i in visible {
        let p = &catalog().parts[i];
        colors[stride + i + 1] = if p.layer == 0 {
            b.bone_opacity
        } else {
            b.opacity[p.layer]
        }
        .to_bits();
        let segment = if b.muscle.motion.is_some() {
            muscles::segment(p)
        } else {
            0
        };
        let ghost = if b.compare_mode && b.compare != Some(i) && b.selected != Some(i) {
            0x8000_0000
        } else {
            0
        };
        colors[i + 1] = ghost
            | (segment << 24)
            | if b.compare_mode && b.compare == Some(i) {
                0xf6c868
            } else if b.compare_mode && b.selected == Some(i) {
                0x71d6ff
            } else {
                paint(p)
            };
    }
    let job = gpu::Job {
        width,
        height,
        key,
        view,
        mask,
        colors,
    };
    if movie {
        film::start(b, job);
    } else {
        gpu::submit(job);
    }
    cx.wake_at_unix(cx.unix_ms() + 16);
}
pub fn poll(b: &mut Body, t: f64, tx: &mut Tx) -> bool {
    if b.micro.active {
        return micro::advance(b, t, tx);
    }
    #[cfg(target_arch = "wasm32")]
    let buffering = film::progress().is_some() && b.muscle.motion.is_some();
    #[cfg(not(target_arch = "wasm32"))]
    let buffering = false;
    let mut changed = if buffering {
        b.muscle.hold(t);
        tx.wake_after(std::time::Duration::from_millis(50));
        true
    } else {
        b.muscle.advance(t, tx)
    };
    #[cfg(all(feature = "review", target_arch = "wasm32"))]
    {
        changed |= review::poll(b, tx);
    }
    if let Some(f) = &mut b.flight {
        // The first poll can follow a long idle interval. Subsequent
        // frames use real elapsed time, including on throttled browsers.
        let delta = (t - b.last_frame).max(0.) as f32;
        f.elapsed += if f.elapsed == 0. {
            delta.min(0.04)
        } else {
            delta
        };
        if f.elapsed >= 0.55 {
            b.flight = None;
        }
        changed = true;
        tx.wake_after(std::time::Duration::from_millis(16));
    }
    b.last_frame = t;
    #[cfg(target_arch = "wasm32")]
    if let Some(result) = gpu::take() {
        match result {
            Ok(mut frame) => {
                let first = b.ids.is_empty();
                if b.muscle.motion.is_some() {
                    muscles::highlight(b, &mut frame.rgba, &frame.ids);
                }
                b.key = frame.key;
                b.ids = frame.ids;
                b.size = [frame.width, frame.height];
                b.pixels.set(frame.width, frame.height, frame.rgba);
                if first
                    && !cfg!(feature = "review")
                    && b.system == 0
                    && b.only.is_none()
                    && !b.dragging
                    && b.plane == 0
                {
                    b.fly(0.018);
                    b.angles = [0.; 2];
                    tx.wake_after(std::time::Duration::from_millis(16));
                }
            }
            Err(message) => {
                film::clear();
                b.error = Some(message);
            }
        }
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        changed |= film::present(b, tx);
    }
    changed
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
        .on_press(move |s: &mut AppState, tx: &mut Tx| {
            action(s);
            tx.instant();
        })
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
        .child(scrollable(
            format!("sheet-{}", if x < 30. { "left" } else { "right" }),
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
        ))
}
fn heading(title: &str, close: impl Fn(&mut AppState) + 'static) -> El {
    row()
        .w_full()
        .justify_between()
        .center_y()
        .child(eyebrow(title.to_owned()))
        .child(
            el().key("close-panel")
                .role("button")
                .label("Close panel")
                .focusable(true)
                .size(32., 32.)
                .center()
                .radius(16.)
                .fill(CARD)
                .hover_fill(CARD_HI)
                .child(txt("×", 14., 600., TEXT))
                .on_press(move |s: &mut AppState, tx: &mut Tx| {
                    close(s);
                    tx.instant();
                }),
        )
}
const SYSTEMS: [(&str, u32, &str); 9] = [
    (
        "Skeleton",
        1,
        "skull|tooth|vertebral column|rib cage|pelvis|hip bone|carpal bone|tarsal bone|intervertebral disk",
    ),
    (
        "Muscles",
        3,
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
        32768,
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

/// The same phone tab bar used by the body atlas, reused by the mobile Eye workspace.
pub(crate) fn phone_nav(s: &AppState, w: f32, height: f32) -> El {
    phone::nav_bar(s, w, height)
}

pub(crate) fn open_eye(s: &mut AppState) {
    #[cfg(target_arch = "wasm32")]
    film::clear();
    s.mri = None;
    s.body.orbit = false;
    s.body.active = false;
    s.body.hover = None;
    s.body.question = None;
    s.dissect = false;
    s.set_mode(Mode::Atlas);
    s.set_micro(false);
    s.left_open = true;
    s.isolate = false;
    s.hidden.clear();
    s.set_all_systems(true);
    s.set_slicer_3d(false);
    s.set_cutaway(0.0);
    s.set_explode(0.0);
    s.set_scenario(oculum_vision::ScenarioId::Healthy);
    s.right_open = false;
}

pub(crate) fn show_body(s: &mut AppState) {
    imaging::close(&mut s.body);
    crate::picking::leave(s);
    s.dissect = false;
    s.auto_rotate = false;
    s.scenario_playing = false;
    s.cell_playing = false;
    s.exit_tour();
    s.body.active = true;
    s.body.phone = phone::Sheet::None;
    s.body.orbit = false;
    s.mri = None;
    s.body.left = true;
    s.body.listing = false;
    s.body.resources = false;
    s.body.search = TextEdit::new("");
    s.body.page = 0;
}

/// The procedural eye is a peer of the mesh systems. Keep the last body scene
/// intact so the atlas brand can also return to it without reloading geometry.
pub(crate) fn system_picker(b: &Body) -> El {
    let mut systems = row().w_full().flex_wrap().gap(6.0);
    for (i, (title, _, _)) in SYSTEMS.iter().enumerate() {
        let current = b.active && !b.orbit && i == b.system;
        systems = systems.child(
            chip(
                format!("{title}  {}", if current { "⌃" } else { "⌄" }),
                current,
                move |s| {
                    show_body(s);
                    s.body.load_system(i);
                },
            )
            .px(10.0)
            .label(*title),
        );
    }
    systems = systems.child(
        chip(
            if b.active && !b.orbit {
                "Eye  ⌄"
            } else {
                "Eye  ⌃"
            },
            !b.active || b.orbit,
            open_eye,
        )
        .px(10.0)
        .label("Eye"),
    );
    col()
        .w_full()
        .gap(10.0)
        .child(block_title("1  ·  SYSTEM"))
        .child(systems)
}

pub(crate) fn atlas_brand() -> El {
    row()
        .gap(8.0)
        .center_y()
        .role("button")
        .focusable(true)
        .label("OCULUM · Full body atlas")
        .child(
            el().size(19.0, 19.0)
                .radius(9.5)
                .border(2.0, TEXT)
                .center()
                .child(el().size(7.0, 7.0).radius(3.5).fill(GOLD)),
        )
        .child(txt("OCULUM", 16.0, 750.0, TEXT))
        .on_press(|s: &mut AppState| {
            if s.body.active {
                s.body.load_system(0);
            }
            show_body(s);
        })
}

pub(crate) fn connections(s: &mut AppState, group: usize) {
    show_body(s);
    let b = &mut s.body;
    b.load_system(0);
    b.orbit = true;
    b.plane = 0;
    b.subsection = group;
    let mut ids = Vec::new();
    for (i, p) in catalog().parts.iter().enumerate() {
        if !p.detailed() {
            continue;
        }
        let n = p.name.to_lowercase();
        if group != 3 && n.starts_with("left ") {
            continue;
        }
        let contains = |terms: &[&str]| terms.iter().any(|t| n.contains(t));
        let show = match p.layer {
            12 => !contains(&[
                "segment of eyeball",
                "anterior chamber",
                "cornea",
                "vitreous body",
                "suspensory",
                "zonular",
            ]),
            1 => {
                group == 0
                    && contains(&[
                        "rectus muscle",
                        "oblique muscle",
                        "levator palpebrae",
                        "tendinous ring",
                        "trochlea",
                    ])
                    && p.bounds[0][1] > 1.54
            }
            3 | 4 => {
                group == 1
                    && contains(&[
                        "ophthalmic",
                        "retinal",
                        "posterior ciliary",
                        "lacrimal",
                        "supraorbital",
                        "supratrochlear",
                    ])
            }
            6 => n.ends_with(" lens") || (group == 3 && n.contains("geniculate")),
            15 => {
                (group == 3 && contains(&["optic tract", "optic chiasm"]))
                    || n.contains("optic nerve")
                    || (group == 2
                        && contains(&[
                            "oculomotor",
                            "trochlear nerve",
                            "abducens",
                            "ophthalmic nerve",
                            "ciliary",
                            "lacrimal nerve",
                            "nasociliary",
                            "frontal nerve",
                        ]))
            }
            _ => false,
        };
        if show {
            ids.push(i);
        }
    }
    b.isolate(ids);
    b.angles = [-0.8, 0.54];
    if group == 3 {
        b.angles = [-0.14, 1.34];
    } else {
        b.pivot = [-0.025, 1.594, 0.048];
        b.half = if group == 2 { 0.073 } else { 0.055 };
    }
}
pub(crate) fn mri_model(s: &mut AppState, female: bool) {
    show_body(s);
    let b = &mut s.body;
    b.load_system(0);
    b.orbit = true;
    b.subsection = if female { 5 } else { 4 };
    b.plane = 0;
    let prefix = if female { "MR-female" } else { "MR-male" };
    let ids = catalog()
        .parts
        .iter()
        .enumerate()
        .filter_map(|(i, p)| (p.id.starts_with(prefix) && !p.name.ends_with("fat")).then_some(i))
        .collect();
    b.isolate(ids);
    b.angles = [-0.8, 0.54];
}
fn system_tree(b: &Body) -> El {
    if b.orbit {
        let mut menu = col().w_full().gap(8.);
        let mut links = row().w_full().gap(5.).flex_wrap();
        for (i, name) in [
            "Eye muscles",
            "Orbital blood supply",
            "Motor & sensory nerves",
            "Both eyes → chiasm",
        ]
        .into_iter()
        .enumerate()
        {
            links = links.child(tree::node(name, b.subsection == i, true, move |s| {
                connections(s, i)
            }));
        }
        links = links
            .child(tree::node(
                "Orbital MRI",
                false,
                false,
                crate::eye::mri::open,
            ))
            .child(tree::node("Whole eye · 3D / 2D", false, false, open_eye));
        menu = menu
            .child(system_picker(b))
            .child(tree::level(2, "Eye connections", links));
        if b.subsection >= 4 {
            let female = b.subsection == 5;
            let prefix = if female { "MR-female" } else { "MR-male" };
            let mut tissues = row().w_full().gap(5.).flex_wrap();
            for (i, p) in catalog()
                .parts
                .iter()
                .enumerate()
                .filter(|(_, p)| p.id.starts_with(prefix))
            {
                let active = b.only.as_ref().is_some_and(|ids| ids.contains(&i));
                tissues = tissues.child(tree::node(&p.name, active, true, move |s| {
                    let group = s.body.only.get_or_insert_with(Vec::new);
                    if active {
                        group.retain(|&id| id != i);
                    } else {
                        group.push(i);
                    }
                    s.body.selected = None;
                }));
            }
            return menu.child(tree::level(3,if female{"MR-Eye · female"}else{"MR-Eye · male"},tissues))
                .child(para("Right orbit · surfaces from 1 mm consensus labels. Toggle tissues to inspect deeper structures.",10.2,MUTED))
                .child(button("2D MRI slices", false, move |s| {
                    crate::eye::mri::open_group(s, female)
                }));
        }
        return menu
            .child(para("Z-Anatomy · right orbit. Clear media omitted to expose the iris. Select a structure for detail.",10.0,MUTED));
    }
    tree::panel(
        b,
        match b.system {
            0 => tree::skeleton(b),
            1 => muscles::tree(b),
            _ => systems::menu(b),
        },
    )
}

pub(crate) fn systems_panel(s:&AppState,w:f32,h:f32,contents:El,content_h:Option<f32>)->El {
    let b=&s.body;
    if w<860. {
        return phone::systems_drawer(b,w,h,contents);
    }
    if !b.active {
        let height=(h-76.-FOOTER_H-8.).max(0.);
        return sheet(20.,76.-TOPBAR_H,system_width(w),height,contents).key("systems-panel");
    }
    // Let wrapped rows and expanded branches determine the natural height.
    let bottom = if b.plane == 0 && w < 980. { 106. } else { 20. };
    let available = (h - 76. - bottom).max(0.);
    // Include the sheet's 13px inset and 1px border on both sides.
    let height = content_h.map_or(available, |v| (v + 28.).ceil().min(available));
    sheet(20., 76., system_width(w), height, contents).key("systems-panel")
}
pub(crate) fn system_browser(s:&AppState)->El {
    let search=if s.body.active {&s.body.search}else{&s.search};
    col().key("system-browser").w_full().gap(12.).child(
        row().key("system-search")
            .w_full()
            .center_y()
            .gap(6.0)
            .child(
                text_input(search, style(11.5, 450.0))
                    .key("body-search")
                    .label("Search anatomy")
                    .placeholder("Search for a scene", MUTED)
                    .single_line()
                    .grow(1.0)
                    .min_w(0.0)
                    .h(36.0)
                    .padding(9.0)
                    .radius(10.0)
                    .fill(INSET)
                    .border(1.0, BORDER)
                    .color(TEXT)
                    .on_edit(|s: &mut AppState| if s.body.active {&mut s.body.search}else{&mut s.search}),
            )
            .child(chip("«", false, |s| {
                if s.body.active {s.body.left=false;}else{s.toggle_left_panel();}
            }).label("Close left panel").radius(9.0)),
    )
}
fn explore(s: &AppState) -> El {
    let b = &s.body;
    let mut list = system_browser(s);
    let q = b.search.text.trim().to_lowercase();
    if !q.is_empty() {
        if ["eye", "eyes", "ocular", "ophthalmology"]
            .iter()
            .any(|term| term.starts_with(&q))
        {
            list = list.child(chip("Eye · 3D, sections & cells", false, open_eye));
        }
        let mut results = vec![];
        for (i, p) in catalog().parts.iter().enumerate() {
            if p.pack() == 25 {
                continue;
            }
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
                        let ids = if group {
                            catalog().concepts[i].elements.clone()
                        } else {
                            vec![i]
                        };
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
    if b.layers {
        list = list.child(tree::layers(b)).child(rule_line());
    }
    list = list.child(
        row()
            .gap(5.0)
            .child(chip("Regions", !b.scenes, |s| s.body.scenes = false))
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
    list = list.child(rule_line()).child(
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
            "Nasal retinal fibres cross here while temporal fibres remain ipsilateral. Compression from below can cause bitemporal field loss. Explore the bilateral route in Eye → Pathway."
        }
        "optic nerve" | "optic nerve (ii)" => {
            "Retinal ganglion cell axons pass through the optic canal to the chiasm. Disease before the chiasm typically affects vision in one eye."
        }
        "lateral rectus muscle" => {
            "Abducts the eye. The abducens nerve (VI) supplies this muscle. Weakness causes limited abduction and horizontal diplopia, usually worse at distance."
        }
        "medial rectus muscle" => {
            "Adducts the eye. It is supplied by the inferior division of the oculomotor nerve (III). Together the medial recti drive convergence for near vision."
        }
        "superior rectus muscle" => {
            "Elevates, intorts and adducts the eye. Elevation is best tested in abduction. Innervation: superior division of the oculomotor nerve (III)."
        }
        "inferior rectus muscle" => {
            "Depresses, extorts and adducts the eye. Depression is best tested in abduction. Innervation: inferior division of the oculomotor nerve (III)."
        }
        "superior oblique muscle" => {
            "The tendon changes direction at the trochlea. The muscle intorts, depresses and abducts the eye. Depression in adduction tests its action. Innervation: trochlear nerve (IV)."
        }
        "inferior oblique muscle" => {
            "Arises from the anterior medial orbital floor. It extorts, elevates and abducts the eye. Elevation in adduction tests its action. Innervation: oculomotor nerve (III)."
        }
        "levator palpebrae superioris" => {
            "Elevates the upper eyelid. Its motor supply comes from the superior division of cranial nerve III. Weakness can cause ptosis."
        }
        "ophthalmic artery" => {
            "Usually a branch of the internal carotid artery. It enters the orbit through the optic canal with the optic nerve and supplies the globe and orbital contents."
        }
        "central retinal artery" => {
            "Travels within the optic nerve before emerging at the disc. It supplies the inner retina. Acute occlusion is a stroke emergency."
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
    let scene = if b.orbit {
        "Orbit"
    } else {
        b.tree
            .scene
            .or(b.muscle.scene)
            .unwrap_or(SYSTEMS[b.system].0)
    };
    let title_w = (scene.chars().count() as f32 * 7. + 24.).clamp(
        if b.system == 0 && b.tree.scene.is_some() {
            132.
        } else {
            90.
        },
        (w - 244.).clamp(134., 228.),
    );
    let mut bar = row()
        .key("scene-toolbar")
        .max_w(w)
        .gap(7.0)
        .center_y()
        .padding(6.0)
        .radius(26.0)
        .fill(glass())
        .border(1.0, BORDER)
        .shadow(4.0, 16.0, BG.alpha(0.55))
        .child(
            col()
                .key("scene-name")
                .px(7.0)
                .w(title_w)
                .min_w(title_w)
                .child(eyebrow(if b.system == 0 && b.tree.scene.is_some() {
                    "BONES BY REGION"
                } else {
                    "SCENE"
                }))
                .child(txt(scene, 10.8, 650.0, TEXT).w_full().wrap()),
        );
    let compact = w < 1000.;
    // Reserve room for the title and all actions before placing optional
    // layer shortcuts. The complete layer list remains in the left drawer.
    let mut remaining = w - title_w - 264.;
    let order: &[usize] = if b.orbit {
        &[12, 1, 15, 3, 4, 0]
    } else if b.system == 1 {
        &[1, 0, 2, 15, 3, 4]
    } else if b.system == 0 && b.tree.scene.is_some() {
        &[0, 2, 1, 15, 3, 4]
    } else {
        &[3, 4, 15, 11, 0]
    };
    for (idx, &i) in order.iter().enumerate() {
        if compact && idx == 3 && b.tree.scene.is_none() {
            continue;
        }
        let (_, title, color, _) = LAYERS[i];
        let title = match i {
            15 => "Nerves",
            2 => "Ligaments",
            _ => title,
        };
        let active = b.mask() & (1 << i) != 0;
        let cost = if compact { 54. } else { 65. }
            + (title.chars().count() as f32 + if active { 0. } else { 2. })
                * if compact { 6.5 } else { 8. };
        if cost > remaining {
            continue;
        }
        remaining -= cost;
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
            .key("scene-add")
            .focusable(true)
            .h(32.0)
            .px(13.0)
            .center()
            .radius(16.0)
            .fill(if b.adding { ACCENT_DIM } else { CARD })
            .hover_fill(if b.adding { ACCENT_DIM } else { CARD_HI })
            .border(1.0, if b.adding { GOLD.alpha(0.55) } else { BORDER })
            .label("Add")
            .child(txt(
                "+  Add",
                10.7,
                600.0,
                if b.adding { ACCENT_INK } else { PANEL_TEXT },
            ))
            .on_press(|s: &mut AppState, tx: &mut Tx| {
                tx.instant();
                if s.body.adding {
                    s.body.adding = false;
                    return;
                }
                add::open(s);
                tx.focus_when_shown("add-search", true);
                tx.instant();
            }),
    )
    .child(chip("Compare", b.compare_mode, |s| {
        s.body.adding = false;
        compare::toggle(&mut s.body)
    }))
    .child(
        chip(
            if b.only.is_some() {
                format!("☰  {}", b.visible().len())
            } else {
                "☰".into()
            },
            b.listing,
            |s| {
                s.body.adding = false;
                s.body.listing = !s.body.listing;
                s.body.resources = false;
            },
        )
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
                            s.body.phone = phone::Sheet::Detail;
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
    let layer = if p.pack() == 25 {
        (
            "mr-eye",
            "ORBITAL MRI",
            0xf4deb5,
            "Right orbit · MR-Eye population consensus. This mesh follows the segmentation grid. Voxel boundaries are not histological detail. Bounds describe this label, not a normative clinical measurement.",
        )
    } else if p.detailed() && p.layer == 14 {
        (
            "attachments",
            "BONY ATTACHMENT",
            0xf4deb5,
            "Red: muscle origin. Blue: insertion. The footprint is the modelled attachment area, not the whole muscle or its direction of pull.",
        )
    } else {
        LAYERS[p.layer]
    };
    let femur = p.name.ends_with(" femur");
    let location = if femur {
        "LOWER LIMB"
    } else if p.name.starts_with("Vertebra L") {
        "LUMBAR SPINE"
    } else if p.name.starts_with("Vertebra T") {
        "THORACIC SPINE"
    } else if p.name.starts_with("Vertebra C")
        || matches!(p.name.as_str(), "Atlas (C1)" | "Axis (C2)")
    {
        "CERVICAL SPINE"
    } else if p.pack() == 35 {
        "EAR AND HEARING"
    } else {
        layer.1
    };
    let title = p
        .name
        .strip_prefix("Vertebra ")
        .map(|level| format!("{level} vertebra"));
    let mut info = col()
        .key(format!("part-{i}"))
        .w_full()
        .gap(8.0)
        .padding(9.0)
        .child(heading(location, |s| {
            s.body.selected = None;
            s.body.landmarks = false;
        }))
        .child(
            txt(title.as_deref().unwrap_or(&p.name), 20.0, 700.0, TEXT)
                .w_full()
                .wrap(),
        )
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
                        move |s| s.body.inspect(vec![i]),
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
    if landmarks::available(i) {
        info = info.child(landmarks::controls(b, i));
    } else if femur {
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
    if p.pack() == 25 {
        let female = p.id.starts_with("MR-female");
        let id = (p.id.as_bytes().last().unwrap() - b'0') as usize;
        info = info.child(chip("Locate on T1 MRI", false, move |s| {
            crate::eye::mri::open_tissue(s, female, id)
        }));
    }
    if (p.layer == 12 && p.pack() != 35 && !p.name.contains("external ear"))
        || p.name.to_lowercase().contains("optic nerve")
    {
        info = info.child(chip("Explore Eye", false, open_eye));
    }
    if let Some(sections) = notes::sections(b, i) {
        info = info.child(sections);
    } else if femur {
        info=info
            .child(disclosure(b,8,"FRACTURES",lead("Distinguish intracapsular femoral neck fractures from extracapsular intertrochanteric and subtrochanteric fractures. The location affects the risk of femoral head ischaemia.")))
            .child(disclosure(b,16,"PITFALLS",lead("A nondisplaced hip fracture can be occult on initial radiographs. Referred pain may be felt at the knee.")))
            .child(disclosure(b,32,"ASSOCIATED INJURIES",lead("High-energy femoral shaft injuries can coexist with an ipsilateral femoral neck fracture or knee ligament injury.")))
            .child(disclosure(b,64,"IMAGING",lead("Study the femoral neck on orthogonal views. For suspected occult hip fracture after negative radiographs, MRI can reveal a fracture line and marrow oedema.")))
            .child(disclosure(b,128,"CLINICAL PEARLS",lead("The greater trochanter is a palpable lateral landmark. The lesser trochanter is posteromedial and receives the iliopsoas tendon.")));
    } else if let Some(text) = study_note(&p.name) {
        info = info.child(disclosure(b, 1, "APPLIED ANATOMY", lead(text)));
    }
    info = info.child(button("Compare with another structure", false, |s| {
        compare::toggle(&mut s.body);
        s.body.phone = phone::Sheet::Compare;
    }));
    info = info.child(disclosure(b, 2, "SYSTEM CONTEXT", lead(layer.3)));
    let dims = [0, 1, 2].map(|k| (p.bounds[1][k] - p.bounds[0][k]) * 1000.0);
    info=info.child(disclosure(b,4,"REFERENCE MESH",
        para(format!("{}  ·  {}\nWidth × height × depth: {:.1} × {:.1} × {:.1} mm\nAxis-aligned bounds in this model.",p.concept_id,p.id,dims[0],dims[1],dims[2]),10.4,MUTED)))
        .child(rule_line());
    let mut groups: Vec<_> = catalog()
        .concepts
        .iter()
        .filter(|c| c.elements.len() > 1 && c.elements.contains(&i))
        .collect();
    groups.sort_by_key(|c| c.elements.len());
    if !groups.is_empty() {
        info = info.child(block_title("RELATED GROUPS · CLICK TO EXPLORE"));
    }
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
        let (y, z) = if part.detailed() {
            (
                430.0 + (y - 446.) * 0.975,
                z + if y > 800. { 14. } else { 0. },
            )
        } else {
            (y, z)
        };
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
fn credits() -> El {
    let mut content=col().w_full().gap(14.0).child(heading("LIBRARY & CREDITS",|s|s.body.resources=false))
        .child(section_title("Z-Anatomy & BodyParts3D"))
        .child(para("Detail meshes: Z-Anatomy by Gauthier Kervyn, adapted by Easy Anat and repacked for OCULUM. CC BY-SA 4.0. Cranial nerves: University of Dundee, CAHID, CC BY 4.0.",10.8,PANEL_TEXT))
        .child(para("2,828 anatomical meshes and 841 attachment patches plus 2,234 BodyParts3D reference meshes and 3,432 FMA concepts. Different reference models are not precisely registered. Surface clipping is distinct from the MR-Eye templates.",10.4,MUTED))
        .child(para("BodyParts3D © The Database Center for Life Science, CC BY 4.0. Geometry simplified by human-atlas and repacked for OCULUM.",10.4,MUTED))
        .child(para("MR-Eye v1.0 · Barranco et al., CHUV / UNIL and CIBM. CC BY 4.0. Population averages and consensus labels rendered as 2D slices and 3D surfaces.",10.4,MUTED))
        .child(para("CT · TotalSegmentator v2.0.1, Jakob Wasserthal, University Hospital Basel (2023), CC BY 4.0. Cropped, reoriented and quantized for the viewer.",10.4,MUTED))
        .child(para("MRI · OASIS30 ANTs by B. B. Avants and N. J. Tustison via TemplateFlow; TotalSegmentator MRI by J. Wasserthal and T. Akinci D’Antonoli. CC BY 4.0. Cropped, scaled and annotated for study.",10.4,MUTED));
    for (name, url) in [
        (
            "Open Knee(s) · CC BY 4.0",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/exams/README.md",
        ),
        (
            "Visible Human · NLM",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/sections/README.md",
        ),
        (
            "CT source and changes",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/volumes/README.md",
        ),
        (
            "Radiographs · individual credits and licences",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/radiograph/README.md",
        ),
        (
            "MRI credits and changes",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/scans/README.md",
        ),
        (
            "Historical drawings · public domain",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/archive/README.md",
        ),
        (
            "Voxel models · CC BY-SA 4.0",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/voxels/README.md",
        ),
        (
            "Cutaneous maps & female pelvis · CC BY-SA 4.0",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/extras/README.md",
        ),
        (
            "Z-Anatomy mesh credits & changes",
            "https://github.com/lambdasolver2/oculum/blob/main/apps/web/anatomy/detail/DETAIL.md",
        ),
        (
            "Creative Commons BY-SA 4.0",
            "https://creativecommons.org/licenses/by-sa/4.0/",
        ),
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
/// True once the atlas has been still for a moment. Background preparation
/// (eye shaders, offline files) then never competes with the first gestures.
#[cfg(all(target_arch = "wasm32", not(feature = "review")))]
fn calm(still: bool, cx: &mut Cx<AppState>) -> bool {
    thread_local! {
        static SINCE: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
    }
    let now = cx.unix_ms() as f64;
    if !still {
        crate::eye::tiles::release_background();
        SINCE.set(None);
        return false;
    }
    // Phones and tablets get a longer quiet spell: an eye warm-up starts only
    // after the initial skeleton and its entrance rotation are clearly over.
    let delay = if crate::web::handheld() { 3500. } else { 1500. };
    let since = SINCE.get().unwrap_or(now);
    SINCE.set(Some(since));
    if now - since < delay {
        cx.wake_at_unix((since + delay) as _);
        return false;
    }
    true
}
pub fn view(s: &AppState, cx: &mut Cx<AppState>, w: f32, h: f32) -> El {
    crate::gesture::guard(body_view(s, cx, w, h))
}
fn body_view(s: &AppState, cx: &mut Cx<AppState>, w: f32, h: f32) -> El {
    let b = &s.body;
    // Keep the measured root mounted in every workspace. Without it the
    // next layout pass falls back to desktop dimensions on narrow screens.
    let workspace = |content: El| {
        el().key("app-root")
            .w_full()
            .h_full()
            .fill(BG)
            .child(content)
    };
    if b.micro.active {
        return workspace(micro::view(b, w, h));
    }
    if b.offline {
        return workspace(offline::panel(w, h, cx));
    }
    if b.library.active {
        return workspace(library::view(s, w, h));
    }
    if b.imaging_ui.active {
        return workspace(imaging::view(s, cx, w, h));
    }
    if b.voxels.active {
        return workspace(voxels::view(s, cx, w, h));
    }
    if b.practice.active {
        return workspace(practice::view(s, w, h));
    }
    if b.archive.active {
        return workspace(archive::view(s, w, h));
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::publish_shader_state(!b.ids.is_empty(), b.error.is_some());
        #[cfg(not(feature = "review"))]
        {
            let resting = calm(
                !b.ids.is_empty() && b.flight.is_none() && !b.dragging && !b.muscle.playing,
                cx,
            );
            offline::allow(resting);
            if resting {
                if !crate::web::handheld() {
                    crate::eye::tiles::prepare();
                    crate::eye::tiles::warm(s, cx, w, h);
                }
                offline::background();
            }
        }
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
        .on_wheel(move |s: &mut AppState, e: WheelEvent, tx: &mut Tx| {
            #[cfg(target_arch = "wasm32")]
            crate::eye::tiles::release_background();
            let b = &mut s.body;
            b.interrupt();
            if e.touch {
                // Two fingers moving together pan. Their spread arrives as magnify.
                b.pan_by(e.dx, e.dy, w, h);
                b.hover = None;
                b.dragging = e.phase != GesturePhase::Ended;
            } else {
                let d = e.ticks.filter(|v| v.abs() > 0.001).unwrap_or(e.dy * 0.012);
                b.half = (b.half * (-0.15 * d).exp()).clamp(0.002, 3.0);
            }
            tx.instant();
            true
        })
        .on_magnify(move |s: &mut AppState, e: rune::MagnifyEvent, tx: &mut Tx| {
            #[cfg(target_arch = "wasm32")]
            crate::eye::tiles::release_background();
            let b = &mut s.body;
            b.interrupt();
            b.zoom_at(1.0 + e.delta, e.x, e.y, w, h);
            if !e.wheel {
                b.hover = None;
                b.dragging = e.phase != GesturePhase::Ended;
            }
            tx.instant();
            true
        })
        .on_drag(|s: &mut AppState, d: &mut Drag, tx: &mut Tx| {
            let b = &mut s.body;
            match d.phase {
                Phase::Down => {
                    #[cfg(target_arch = "wasm32")]
                    crate::eye::tiles::release_background();
                    b.interrupt();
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
                    // A second finger cancels the first finger's press: that is
                    // the start of a pinch or two-finger pan, never a tap.
                    if !b.dragging && d.data == 0.0 && !d.cancelled() {
                        let hit = b.hit(d.x, d.y, d.w, d.h);
                        if let Some(i) = hit {
                            if s.sound {
                                crate::picking::tick();
                            }
                            if b.question.is_some() {
                                learning::pick(b, i);
                            } else if s.dissect {
                                b.hide(i);
                            } else {
                                if b.compare_mode {
                                    compare::choose(b, i);
                                    b.dragging = false;
                                    tx.instant();
                                    return;
                                }
                                b.selected = Some(i);
                                b.phone = phone::Sheet::Detail;
                                b.resources = false;
                                b.listing = false;
                                b.landmarks = false;
                                b.disclosure = if landmarks::available(i) {
                                    0
                                } else if study_note(&catalog().parts[i].name).is_some() {
                                    1
                                } else {
                                    2
                                };
                                if !b.compare_mode && b.muscle.motion.is_none() && b.plane == 0 {
                                    let old = b.half;
                                    b.focus(&[i]);
                                    let zoom_limit = if b.tree.scene == Some("Spine") {
                                        0.16
                                    } else {
                                        0.32
                                    };
                                    b.half = b.half.clamp(old * zoom_limit, old);
                                    b.hover = None;
                                }
                            }
                        } else if !b.compare_mode && b.question.is_none() {
                            b.selected = None;
                        }
                    }
                    b.dragging = false;
                }
            }
            tx.instant();
        });
    let mut root = el().key("app-root").w_full().h_full().fill(BG).child(stage);
    #[cfg(target_arch = "wasm32")]
    if let Some((done, total)) = film::progress() {
        let width = (w - 32.).min(256.);
        root = root.child(
            col()
                .absolute((w - width) * 0.5, if w < 860. { 114. } else { h - 166. })
                .w(width)
                .gap(8.)
                .padding(12.)
                .radius(15.)
                .fill(PANEL)
                .border(1., BORDER_HI)
                .child(txt(
                    format!("Preparing movement  ·  {done} / {total}"),
                    11.5,
                    600.,
                    TEXT,
                ))
                .child(
                    el().w_full().h(5.).radius(3.).fill(BORDER_HI).child(
                        el().w((width - 26.) * done as f32 / total as f32)
                            .h(5.)
                            .radius(3.)
                            .fill(GOLD),
                    ),
                )
                .child(button("Play live instead", false, |s| {
                    s.body.live_motion = true
                })),
        );
    }
    if b.plates.active {
        return root.child(plates::overlay(s, w, h));
    }
    if b.landmarks && b.flight.is_none() {
        root = root.child(if b.selected.is_some_and(landmarks::available) {
            landmarks::overlay(b, w, h)
        } else {
            femur_labels(b, w, h)
        });
    }
    if b.system == 1 && b.flight.is_none() {
        root = root.child(muscles::labels(b, w, h));
    }
    if w < 860. {
        return phone::view(root, s, w, h, cx);
    }
    let bar = segmented()
        .key("view-switch")
        .child(chip("3D view", b.plane == 0 && b.question.is_none(), |s| {
            slice::set(&mut s.body, 0);
        }))
        .child(chip("Slice view", b.plane != 0, |s| {
            slice::set(&mut s.body, 2);
        }));
    let nav = segmented()
        .child(
            chip("Explore", false, |s| {
                s.body.left = true;
                s.body.question = None;
                s.body.resources = false;
                s.body.listing = false;
            })
            .fill(CARD_HI),
        )
        .child(chip("Imaging", false, imaging::open))
        .child(chip("Library", false, library::open))
        .child(chip("Other", b.other, |s| s.body.other = !s.body.other))
        .child(if w >= 1140. {
            chip("Offline", false, offline::open)
        } else {
            el()
        });
    let header = row()
        .key("atlas-header")
        .absolute(0.0, 0.0)
        .w_full()
        .h(64.0)
        .px(if small { 12.0 } else { 28.0 })
        .center_y()
        .gap(8.0)
        .child(atlas_brand())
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
    let side=system_width(w);
    let panel_h = (h - if small { 182.0 } else { 102.0 }).max(140.0);
    if b.question.is_some() {
        root = root.child(sheet(
            16.0,
            70.0,
            side.max(304.),
            panel_h.min(680.),
            learning::view(b),
        ));
    } else if b.left && (!small || b.selected.is_none()) {
        let content_h = cx.layout_size("system-browser").map(|size| size[1]);
        root = root.child(systems_panel(s, w, h, explore(s), content_h));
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
    let rw = if b.adding {
        360.
    } else if b.compare_mode {
        340.
    } else if small {
        260.0
    } else if w < 1320.0 {
        318.0
    } else {
        390.0
    };
    let right_panel = b.compare_mode
        || b.adding
        || b.listing
        || b.resources
        || b.selected.is_some()
        || b.muscle.motion.is_some();
    if !b.compare_mode
        && b.question.is_none()
        && b.muscle.motion.is_none()
        && !(b.orbit && b.subsection >= 4)
    {
        let start = if b.left { side + 30.0 } else { 30.0 };
        // Add opens below this bar. Do not recenter the user's target or
        // change the available shortcuts when its panel appears.
        let end = if right_panel && !b.adding { rw + 30.0 } else { 0.0 };
        if w - start - end > 440.0 {
            root = root.child(
                row()
                    .key("scene-toolbar-anchor")
                    .absolute(start, if b.plane == 0 { 65. } else { 112. })
                    .w(w - start - end)
                    .justify_center()
                    .child(scene_bar(b, w - start - end)),
            );
        }
    }
    if b.adding {
        let top=if b.plane==0{122.}else{170.};
        root = root.child(
            sheet(
                w - rw - 20.,
                top,
                rw,
                (h-top-26.).clamp(180.,690.),
                add::panel(b),
            )
            .key("add-panel"),
        );
    } else if b.listing {
        root = root.child(sheet(
            w - rw - 20.0,
            84.0,
            rw,
            panel_h.min(710.0),
            structure_list(b),
        ));
    } else if b.resources {
        root = root.child(
            sheet(w - rw - 20.0, 84.0, rw, panel_h.min(530.0), credits()).key("credits-panel"),
        );
    } else if b.compare_mode {
        root = root.child(
            sheet(
                w - rw - 20.,
                84.,
                rw,
                panel_h.min(compare::height(b)),
                compare::panel(b),
            )
            .key("compare-panel"),
        );
    } else if let Some(i) = b.selected.filter(|_| b.question.is_none()) {
        root = root.child(sheet(
            w - rw - 20.0,
            84.0,
            rw,
            panel_h.min(580.0),
            details(b, i),
        ));
    }
    if b.muscle.motion.is_some()
        && !b.adding
        && !b.listing
        && !b.resources
        && !b.compare_mode
        && b.selected.is_none()
    {
        root = root.child(sheet(
            w - rw - 20.,
            84.,
            rw,
            // Keep the last muscle row clear of the floating scene tools.
            panel_h.min((h - 84. - 90.).clamp(140., 780.)),
            muscles::controller(b),
        ));
    }
    let mut tools = row()
        .center_y()
        .gap(5.0)
        .padding(5.0)
        .radius(22.0)
        .fill(glass())
        .border(1.0, BORDER);
    if b.plane == 0 {
        for (i, name) in ["Front", "Side", "Back"].into_iter().enumerate() {
            tools = tools.child(chip(
                name,
                (b.angles[0] - i as f32 * std::f32::consts::FRAC_PI_2).abs() < 0.01,
                move |s| {
                    s.body.fly(0.);
                    s.body.angles = [i as f32 * std::f32::consts::FRAC_PI_2, 0.0];
                },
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
            if b.orbit {
                "Reframe"
            } else if b.only.is_some() {
                "Exit isolation"
            } else {
                "Fit"
            },
            false,
            |s| {
                if s.body.previous.is_some() {
                    s.body.back();
                    return;
                }
                if s.body.orbit {
                    let scene = s.body.subsection;
                    if scene >= 4 {
                        mri_model(s, scene == 5);
                    } else {
                        connections(s, scene);
                    }
                    return;
                }
                let b = &mut s.body;
                b.muscle = Default::default();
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
    let compact_slice = b.plane != 0 && b.left && w < 1100.;
    let caption = if compact_slice {
        "↑ ↓ Slice  ·  Shift-drag for precision  ·  Click to identify".into()
    } else if b.plane != 0 {
        "↑ ↓  Next slice    ·    Shift-drag for precision    ·    Click to identify".into()
    } else if b.compare_mode {
        "Compare · pick two structures or search in either slot".into()
    } else if let Some(group) = b
        .only
        .as_ref()
        .filter(|_| b.tree.scene.is_none() && b.question.is_none())
    {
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
        "Explore the lesson or click a structure to answer".into()
    } else {
        "Drag to rotate    ·    Scroll to zoom    ·    Shift-drag to pan".into()
    };
    if b.plane != 0 && !b.compare_mode {
        root = root.child(slice::controls(
            b,
            w,
            h,
            if right_panel { rw + 18. } else { 0. },
        ));
    }
    if b.plane == 0
        && (b.tools || (b.only.is_some() && b.tree.scene.is_none() && b.muscle.motion.is_none()))
    {
        root = root.child(
            row()
                .absolute(0.0, h - 110.)
                .w_full()
                .justify_center()
                .child(tools),
        );
    }
    if b.tools {
        root = root.child(menu::tools(s, w, h));
    }
    let ink = if b.tools { BG } else { TEXT };
    let mut grid = rune::Shape::new();
    for x in [0., 11.] {
        for y in [0., 11.] {
            grid = grid.rounded_rect([x, y, 8., 8.], 2.2, ink).rounded_rect(
                [x + 1.6, y + 1.6, 4.8, 4.8],
                1.,
                if b.tools { TEXT } else { CARD },
            );
        }
    }
    root = root
        .child(
            row()
                .key("scene-tools-anchor")
                .absolute(w - 63.0, h - 82.0)
                .child(
                    el().role("button")
                        .focusable(true)
                        .label("Scene tools")
                        .size(42., 42.)
                        .radius(21.)
                        .center()
                        .fill(if b.tools { TEXT } else { CARD })
                        .border(1., BORDER_HI)
                        .hover_fill(if b.tools { TEXT } else { CARD_HI })
                        .child(rune::canvas(grid).size(19., 19.))
                        .on_press(|s: &mut AppState| s.body.tools = !s.body.tools),
                ),
        )
        .child(
            row()
                .key("scene-gesture-hint")
                .absolute(0.0, h - 62.0)
                .w_full()
                .pl(if compact_slice { side + 30. } else { 0. })
                .pr(if compact_slice { 80. } else { 0. })
                .justify_center()
                .child(
                    row()
                        .key("scene-gesture-pill")
                        .px(15.)
                        .h(32.)
                        .center_y()
                        .radius(16.)
                        .fill(BG.alpha(0.72))
                        .child(
                            txt(caption, 11.4, 550., PANEL_TEXT)
                                .key("scene-gesture-text")
                                .max_w(w - 180.)
                                .single_line(),
                        ),
                ),
        );
    if b.other {
        root = root.child(menu::other(w, h).key("other-menu"));
    }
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

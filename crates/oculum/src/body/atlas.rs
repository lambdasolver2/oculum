//! Reference-style atlas surface for the whole-body workspace: minimal masthead with
//! Male/Female reference switch, transparent SYSTEMS rail, map markers/labels, editorial reading
//! card, floating hint, scale ruler and zoom/recenter pill. Legacy study workspaces still render
//! through `body/phone.rs` / the legacy body view when `Body::overview` is false.

use super::*;
use crate::shell::icons::{
    BACK, BRAIN_ORGAN, BRAND, CHEVRON_DOWN, CHEVRON_RIGHT, CLOSE, CONNECTIVE_ORGAN, EYE_ORGAN,
    FULLSCREEN, GLAND_ORGAN, HEART_ORGAN, HELP, KIDNEY_ORGAN, LAYERS as ICON_LAYERS,
    LUNG_ORGAN, LYMPH_ORGAN, MINUS, MORE, MUSCLE_ORGAN, PLUS, REPRO_ORGAN, RESTORE, SEARCH,
    SIDE_PANEL, SKIN_ORGAN, SKULL_ORGAN, SPLEEN_ORGAN, STOMACH_ORGAN,
};
use crate::shell::SheetKind;
use crate::state::AppState;
use rune::{Color, El, Family, ScrollSpec, TextStyle, col, el, icon, row, text};
use std::sync::OnceLock;

fn sans(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Source Sans 3"))
}
fn sans_lh(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Source Sans 3")).lh(size * 1.48)
}
fn serif(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named("Newsreader")).tracking(-size * 0.036)
}
fn ink() -> Color { Color::srgb(0xf8f5ef) }
fn quiet() -> Color { Color::srgb(0xa0a6b0) }
fn tint() -> Color { Color::srgb(0xf2c2a4) }
fn rim() -> Color { Color::srgb(0xcdd8e6).alpha(0.155) }
fn float_fill() -> Color { Color::srgb(0x12141a).alpha(0.72) }
fn btn_round(glyph: &'static rune::Icon, label: &'static str, size: f32, on_press: impl Fn(&mut AppState) + 'static) -> El {
    el()
        .role("button")
        .label(label)
        .focusable(true)
        .size(size, size)
        .center()
        .radius(size * 0.5)
        .hover_fill(Color::srgb(0xfff2e4).alpha(0.14))
        .press_fill(Color::srgb(0xfff2e4).alpha(0.07))
        .child(icon(glyph, (size * 0.50).clamp(16.0, 21.0)).color(Color::srgb(0xccd0d8)))
        .on_press(move |s: &mut AppState| on_press(s))
}

fn side_inset(w: f32) -> f32 {
    if w < 760.0 { 10.0 } else if w <= 1120.0 { 17.0 } else { 31.0 }
}

/* ----------------------------- geometry helpers --------------------------- */

/// Mirrors `rotate()` in `body/model.wgsl` so labels track the rendered model.
fn rotate_vec(v: [f32; 3], yaw: f32, pitch: f32) -> [f32; 3] {
    let c = yaw.cos();
    let s = yaw.sin();
    let p = pitch.cos();
    let q = pitch.sin();
    let z = v[0] * s + v[2] * c;
    [c * v[0] - s * v[2], p * v[1] - q * z, q * v[1] + p * z]
}

fn project(s: &AppState, anchor: [f32; 3], w: f32, h: f32) -> (f32, f32) {
    let b = &s.body;
    let [px, py, pz, half, yaw, pitch, panx, pany] = b.pose();
    let half = b.view_half(half, w, h);
    let [sx, sy] = b.shift(w);
    let v = rotate_vec([anchor[0] - px, anchor[1] - py, anchor[2] - pz], yaw, pitch);
    let x = v[0] / (half * (w / h).max(0.2)) + panx + sx;
    let y = v[1] / half + pany + sy;
    ((x * 0.5 + 0.5) * w, (0.5 - y * 0.5) * h)
}

/* --------------------------- catalog group helpers ------------------------ */

fn select_parts(
    layers: &[usize],
    require: &[&str],
    any: &[&str],
    exclude: &[&str],
    y_min: f32,
    y_max: f32,
) -> Vec<usize> {
    catalog()
        .parts
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            if !p.primary() || !layers.contains(&p.layer) {
                return None;
            }
            let name = p.name.to_ascii_lowercase();
            if !require.iter().all(|t| name.contains(t)) {
                return None;
            }
            if !any.is_empty() && !any.iter().any(|t| name.contains(t)) {
                return None;
            }
            if exclude.iter().any(|t| name.contains(t)) {
                return None;
            }
            let cy = (p.bounds[0][1] + p.bounds[1][1]) * 0.5;
            ((y_min..=y_max).contains(&cy)).then_some(i)
        })
        .collect()
}

fn bounds_center(parts: &[usize]) -> Option<[f32; 3]> {
    if parts.is_empty() {
        return None;
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for &i in parts {
        let b = catalog().parts.get(i)?.bounds;
        for k in 0..3 {
            lo[k] = lo[k].min(b[0][k]);
            hi[k] = hi[k].max(b[1][k]);
        }
    }
    Some([
        (lo[0] + hi[0]) * 0.5,
        (lo[1] + hi[1]) * 0.5,
        (lo[2] + hi[2]) * 0.5,
    ])
}

fn beautify(name: &str) -> String {
    let mut out = name.to_string();
    if let Some(c) = out.get_mut(0..1) {
        c.make_ascii_uppercase();
    }
    out
}

/* ---------------------------------- labels -------------------------------- */

struct LabelSpec {
    title: &'static str,
    left: bool,
    rep: Option<usize>,
    group: Vec<usize>,
    anchor: Option<[f32; 3]>,
}

fn labels_cache() -> &'static Vec<LabelSpec> {
    static CACHE: OnceLock<Vec<LabelSpec>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let defs: Vec<(&'static str, bool, Vec<usize>)> = vec![
            ("Brain", true, select_parts(&[6], &[], &[], &[], 1.48, 3.0)),
            ("Right eye", true, select_parts(&[12], &["right"], &["eyeball", "retina", "cornea", "iris", "sclera", "lacrimal", "vue", "chamber", "segment of eyeball"], &[], 1.40, 1.85)),
            ("Lungs", true, select_parts(&[7], &[], &["lobe of left lung", "lobe of right lung", "lobe of right lung"], &[], 0.8, 1.7)),
            ("Heart", false, select_parts(&[5], &[], &[], &[], 0.8, 1.7)),
            ("Liver", true, select_parts(&[8], &[], &["liver", "hepat", "gall"], &[], 0.8, 1.6)),
            ("Stomach", false, select_parts(&[8], &["stomach"], &[], &[], 0.8, 1.6)),
            ("Left kidney", false, select_parts(&[9], &["left kidney"], &[], &[], 0.7, 1.5)),
            ("Small intestine", true, select_parts(&[8], &[], &["jejun", "ileum", "duodenum"], &[], 0.6, 1.5)),
            ("Large intestine", false, select_parts(&[8], &[], &["colon", "caecum", "cecum", "rectum", "appendix"], &[], 0.5, 1.5)),
            ("Urinary bladder", false, select_parts(&[9], &["urinary bladder"], &[], &[], 0.4, 1.3)),
        ];
        defs.into_iter()
            .map(|(title, left, group)| {
                let rep = group.first().copied();
                let anchor = bounds_center(&group);
                LabelSpec { title, left, rep, group, anchor }
            })
            .collect()
    })
}

/// Vertical packing of label pills `(x, width, wanted_y)`: each stays at its marker height
/// when it can, moves below earlier pills it overlaps horizontally, and is dropped (`None`)
/// rather than pushed past `bottom` or over another pill.
pub(super) fn pack_labels(slots: &[(f32, f32, f32)], top: f32, bottom: f32, row_h: f32) -> Vec<Option<f32>> {
    const GAP: f32 = 4.0;
    let mut order: Vec<usize> = (0..slots.len()).collect();
    order.sort_by(|&a, &b| slots[a].2.total_cmp(&slots[b].2).then(a.cmp(&b)));
    let mut out = vec![None; slots.len()];
    let mut placed: Vec<(f32, f32, f32)> = Vec::new();
    for i in order {
        let (x, width, wanted) = slots[i];
        let mut y = wanted.max(top);
        // Placed pills are visited in rising y, so one pass settles each move.
        placed.sort_by(|a, b| a.2.total_cmp(&b.2));
        for &(px, pw, py) in &placed {
            let beside = x + width + GAP <= px || px + pw + GAP <= x;
            if !beside && y < py + row_h && py < y + row_h {
                y = py + row_h;
            }
        }
        if y <= bottom {
            out[i] = Some(y);
            placed.push((x, width, y));
        }
    }
    out
}

fn labels_els(s: &AppState, w: f32, h: f32, compact: bool) -> Vec<El> {
    let center_x = w * 0.5;
    struct Placed<'a> {
        spec: &'a LabelSpec,
        px: f32,
        py: f32,
        x: f32,
        y: f32,
        width: f32,
    }
    let mut placed: Vec<Placed> = Vec::new();
    for spec in labels_cache() {
        let Some(anchor) = spec.anchor else { continue };
        let (px, py) = project(s, anchor, w, h);
        if !px.is_finite() || !py.is_finite() || px < -40.0 || px > w + 40.0 || py < 40.0 || py > h - 16.0 {
            continue;
        }
        let title = spec.title;
        let est_w = if compact {
            (title.len() as f32 * 8.2 + 14.0).clamp(58.0, 132.0)
        } else {
            (title.len() as f32 * 9.8 + 18.0).clamp(64.0, 190.0)
        };
        let x = if compact {
            (px + 10.0).min(w - est_w - 6.0).max(6.0)
        } else if spec.left {
            (center_x - 88.0 - est_w).max(side_inset(w) + 8.0)
        } else {
            (center_x + 92.0).min(w - est_w - side_inset(w) - 8.0)
        };
        placed.push(Placed { spec, px, py, x, y: py - 16.0, width: est_w });
    }
    // Keep labels near their markers without overlaps; labels that cannot fit are left out.
    let row_h = if compact { 30.0 } else { 31.0 };
    let top_limit = if compact { 94.0 } else { 72.0 };
    let bottom_limit = h - if compact { 124.0 } else { 88.0 };
    let slots: Vec<(f32, f32, f32)> = placed.iter().map(|p| (p.x, p.width, p.y)).collect();
    let packed = pack_labels(&slots, top_limit, bottom_limit, row_h);
    let placed: Vec<Placed> = placed
        .into_iter()
        .zip(packed)
        .filter_map(|(p, y)| y.map(|y| Placed { y, ..p }))
        .collect();
    let mut out = Vec::new();
    for p in placed {
        let title = p.spec.title;
        let group = p.spec.group.clone();
        let rep = p.spec.rep;
        let dot = el()
            .absolute(p.px - 2.0, p.py - 2.0)
            .w(4.0)
            .h(4.0)
            .radius(2.0)
            .fill(Color::srgb(0xede3d4).alpha(0.85));
        let pill = el()
            .role("button")
            .label(title)
            .focusable(true)
            .absolute(p.x, p.y)
            .h(30.0)
            .px(4.0)
            .center_y()
            .hover_fill(Color::srgb(0xfff2e4).alpha(0.06))
            .child(
                text(title)
                    .font(serif(if compact { 15.0 } else { (w * 0.0128).clamp(16.5, 20.0) }, 410.0))
                    .color(Color::srgb(0xfffaf3))
                    .single_line(),
            )
            .on_press(move |s: &mut AppState, tx: &mut rune::Tx| {
                if let Some(i) = rep {
                    crate::body::atlas_open_group(s, group.clone(), title.to_string(), Some(i));
                }
                tx.instant();
            });
        out.push(dot);
        out.push(pill);
    }
    out
}

/* ------------------------------ system entries ---------------------------- */

struct EntrySpec {
    title: &'static str,
    layers: &'static [usize],
    require: &'static [&'static str],
    any: &'static [&'static str],
    exclude: &'static [&'static str],
    y: (f32, f32),
}

const fn e(title: &'static str, layers: &'static [usize], any: &'static [&'static str]) -> EntrySpec {
    EntrySpec { title, layers, require: &[], any, exclude: &[], y: (0.0, 3.0) }
}
const fn er(title: &'static str, layers: &'static [usize], require: &'static [&'static str], any: &'static [&'static str]) -> EntrySpec {
    EntrySpec { title, layers, require, any, exclude: &[], y: (0.0, 3.0) }
}

fn entries_for(key: &str, variant: u8) -> Vec<(String, Vec<usize>)> {
    let specs: Vec<EntrySpec> = match key {
        "cardiovascular" => vec![
            e("Heart", &[5], &[]),
            e("Aorta", &[3], &["abdominal aorta", "ascending aorta"]),
            e("Inferior vena cava", &[4], &["inferior vena cava"]),
            e("Left femoral artery", &[3], &["left femoral artery"]),
            e("Superior vena cava", &[4], &["superior vena cava"]),
            e("Right pulmonary artery", &[3], &["right pulmonary artery"]),
            e("Left pulmonary artery", &[3], &["left pulmonary artery"]),
            e("Left upper pulmonary vein", &[4], &["left superior pulmonary vein"]),
            e("Portal vein", &[4], &["hepatic portal vein", "portal vein"]),
        ],
        "respiratory" => vec![
            e("Trachea", &[7], &["trachea"]),
            e("Superior lobe of left lung", &[7], &["superior lobe of left lung"]),
            e("Inferior lobe of left lung", &[7], &["inferior lobe of left lung"]),
            e("Superior lobe of right lung", &[7], &["superior lobe of right lung"]),
            e("Middle lobe of right lung", &[7], &["middle lobe of right lung"]),
            e("Inferior lobe of right lung", &[7], &["inferior lobe of right lung"]),
            e("Left main bronchus", &[7], &["left main bronchus"]),
            e("Right main bronchus", &[7], &["right main bronchus"]),
            e("Pleura", &[7], &["pleura"]),
            e("Epiglottis", &[7], &["epiglottis"]),
        ],
        "nervous" => vec![
            EntrySpec { title: "Brain", layers: &[6], require: &[], any: &[], exclude: &[], y: (1.48, 3.0) },
            EntrySpec { title: "Spinal cord", layers: &[6], require: &[], any: &[], exclude: &[], y: (0.0, 1.48) },
            e("Cranial nerves", &[15], &["cranial", "olfactory", "optic nerve", "oculomotor", "trigeminal", "facial nerve", "vagus", "glossopharyngeal", "hypoglossal", "accessory nerve", "abducens", "trochlear"]),
            e("Brachial plexus", &[15], &["brachial"]),
            e("Median nerve", &[15], &["median nerve"]),
            e("Ulnar nerve", &[15], &["ulnar nerve"]),
            e("Radial nerve", &[15], &["radial nerve"]),
            e("Femoral nerve", &[15], &["femoral nerve"]),
            e("Sciatic nerve", &[15], &["sciatic"]),
            e("Tibial nerve", &[15], &["tibial nerve"]),
        ],
        "muscular" => vec![
            e("Trapezius", &[1], &["trapezius"]),
            e("Deltoid", &[1], &["deltoid"]),
            e("Pectoralis major", &[1], &["pectoralis major"]),
            e("Biceps brachii", &[1], &["biceps brachii"]),
            e("Triceps brachii", &[1], &["triceps brachii"]),
            e("Rectus abdominis", &[1], &["rectus abdominis"]),
            e("External oblique", &[1], &["external abdominal oblique"]),
            e("Gluteus maximus", &[1], &["gluteus maximus"]),
            e("Rectus femoris", &[1], &["rectus femoris"]),
            e("Gastrocnemius", &[1], &["gastrocnemius"]),
        ],
        "skeletal" => vec![
            e("Skull", &[0], &["skull", "frontal bone", "parietal bone", "temporal bone", "occipital bone", "sphenoid", "ethmoid", "maxilla", "zygomatic"]),
            e("Mandible", &[0], &["mandible"]),
            e("Vertebral column", &[0], &["vertebra", "atlas", "axis", "sacrum", "coccyx"]),
            e("Rib cage", &[0], &["rib", "sternum", "costal cartilage"]),
            e("Pelvis", &[0], &["hip bone", "sacrum", "coccyx"]),
            e("Left femur", &[0], &["left femur"]),
            e("Right femur", &[0], &["right femur"]),
            e("Left humerus", &[0], &["left humerus"]),
            e("Right humerus", &[0], &["right humerus"]),
            e("Left tibia", &[0], &["left tibia"]),
            e("Right tibia", &[0], &["right tibia"]),
        ],
        "digestive" => vec![
            e("Liver", &[8], &["liver"]),
            e("Stomach", &[8], &["stomach"]),
            e("Pancreas", &[8], &["pancreas"]),
            e("Gallbladder", &[8], &["gallbladder"]),
            e("Duodenum", &[8], &["duodenum"]),
            e("Jejunum", &[8], &["jejunum"]),
            e("Ileum", &[8], &["ileum"]),
            e("Ascending colon", &[8], &["ascending colon"]),
            e("Transverse colon", &[8], &["transverse colon"]),
            e("Descending colon", &[8], &["descending colon"]),
            e("Rectum", &[8], &["rectum"]),
            e("Oesophagus", &[8], &["oesophagus"]),
            e("Tongue", &[8], &["tongue"]),
        ],
        "urinary" => vec![
            er("Left kidney", &[9], &["left kidney"], &[]),
            er("Right kidney", &[9], &["right kidney"], &[]),
            er("Left ureter", &[9], &["left ureter"], &[]),
            er("Right ureter", &[9], &["right ureter"], &[]),
            er("Urinary bladder", &[9], &["urinary bladder"], &[]),
            er("Urethra", &[9], &["urethra"], &[]),
        ],
        "sensory" => vec![
            er("Right eye", &[12], &["right"], &["eyeball", "retina", "cornea", "iris", "sclera", "lacrimal", "lens", "vitreous", "chamber", "segment of eyeball", "zonular"]),
            er("Left eye", &[12], &["left"], &["eyeball", "retina", "cornea", "iris", "sclera", "lacrimal", "lens", "vitreous", "chamber", "segment of eyeball", "zonular"]),
            er("Right ear", &[12], &["right"], &["ear", "cochlear", "tympanic", "auditory", "vestibulo"]),
            er("Left ear", &[12], &["left"], &["ear", "cochlear", "tympanic", "auditory", "vestibulo"]),
            er("Lacrimal glands", &[12], &[], &["lacrimal gland", "lacrimal sac", "nasolacrimal"]),
            er("Extraocular muscles", &[12], &[], &["rectus", "oblique"]),
        ],
        "endocrine" => vec![
            e("Thyroid gland", &[10], &["thyroid"]),
            e("Pituitary gland", &[10], &["pituitary", "adenohypophysis", "neurohypophysis", "hypophysis"]),
            e("Pineal gland", &[10], &["pineal"]),
            e("Left suprarenal gland", &[10], &["left suprarenal", "left adrenal"]),
            e("Right suprarenal gland", &[10], &["right suprarenal", "right adrenal"]),
            e("Parathyroid glands", &[10], &["parathyroid"]),
        ],
        "lymphatic" => vec![
            e("Spleen", &[11], &["spleen"]),
            e("Thymus", &[11], &["thymus"]),
            e("Palatine tonsils", &[11], &["palatine tonsil"]),
            EntrySpec { title: "Lymph nodes", layers: &[11], require: &[], any: &["node", "nodes"], exclude: &[], y: (0.0, 3.0) },
        ],
        "immune" => vec![
            e("Spleen", &[11], &["spleen"]),
            e("Thymus", &[11], &["thymus"]),
            e("Tonsils", &[11], &["tonsil"]),
            EntrySpec { title: "Immune lymph nodes", layers: &[11], require: &[], any: &["node", "nodes"], exclude: &[], y: (0.0, 3.0) },
        ],
        "reproductive" => {
            if variant == 1 {
                vec![
                    e("Uterus", &[18], &["uterus", "uterine"]),
                    e("Ovaries", &[18], &["ovar"]),
                    e("Uterine tubes", &[18], &["uterine tube", "uterine"]),
                    e("Cervix", &[18], &["cervix"]),
                    e("Vagina", &[18], &["vagina"]),
                    e("Clitoris", &[18], &["clitoris"]),
                    e("Vestibular bulbs", &[18], &["bulb of vestibule", "vestibule"]),
                    e("Pelvic floor", &[18], &["levator ani", "coccygeus", "sphincter"]),
                    e("Hip bones", &[18], &["hip bone"]),
                    e("Pelvic vessels", &[18], &["iliac", "rectal", "mesenteric"]),
                ]
            } else {
                vec![
                    e("Left testis", &[13], &["left testis"]),
                    e("Right testis", &[13], &["right testis"]),
                    e("Epididymis", &[13], &["epididym"]),
                    e("Ductus deferens", &[13], &["ductus deferens", "deferent duct"]),
                    e("Prostate", &[13], &["prostate"]),
                    e("Seminal glands", &[13], &["seminal gland", "seminal vesicle"]),
                    e("Ejaculatory ducts", &[13], &["ejaculatory duct"]),
                    e("Glans penis", &[13], &["glans penis"]),
                    e("Corpus cavernosum", &[13], &["corpus cavernosum"]),
                    e("Corpus spongiosum", &[13], &["corpus spongiosum"]),
                ]
            }
        }
        "connective" => vec![
            e("Ligaments", &[2], &["ligament"]),
            e("Tendons", &[2], &["tendon"]),
            e("Fascia", &[2], &["fascia", "retinaculum", "aponeurosis"]),
            e("Joint capsules & discs", &[2], &["capsule", "disc", "disk", "meniscus", "labrum"]),
            e("Attachments", &[14], &["origin", "insertion"]),
        ],
        "integumentary" => vec![
            EntrySpec { title: "Skin", layers: &[14], require: &[], any: &[], exclude: &["origin", "insertion", "hair", "eyebrow", "lip"], y: (0.0, 3.0) },
            e("Hair", &[14], &["hair"]),
            e("Eyebrow", &[14], &["eyebrow"]),
            e("Lips", &[14], &["lip"]),
        ],
        _ => vec![],
    };
    let mut out = Vec::new();
    for spec in specs {
        let group = if spec.layers == [14] && spec.title == "Skin" {
            select_parts(&[14], &[], &[], &["origin", "insertion"], 0.0, 3.0)
        } else {
            select_parts(spec.layers, spec.require, spec.any, spec.exclude, spec.y.0, spec.y.1)
        };
        if !group.is_empty() && !out.iter().any(|(t, _)| t == spec.title) {
            out.push((spec.title.to_string(), group));
        }
    }
    // Fill with additional unique primary names if a curated system had few entries.
    if out.len() < 6 {
        let sys = ATLAS_SYSTEMS.iter().find(|s| s.key == key);
        if let Some(sys) = sys {
            let mut seen: Vec<String> = out.iter().map(|(t, _)| t.to_ascii_lowercase()).collect();
            for (i, p) in catalog().parts.iter().enumerate() {
                if !p.primary() {
                    continue;
                }
                let bit = 1 << p.layer;
                if sys.mask & bit == 0 || (key == "reproductive" && variant == 1 && p.layer != 18) {
                    continue;
                }
                let n = p.name.to_ascii_lowercase();
                if seen.iter().any(|t| t == &n) {
                    continue;
                }
                seen.push(n);
                out.push((beautify(&p.name), vec![i]));
                if out.len() >= 12 {
                    break;
                }
            }
        }
    }
    out
}

fn system_cache() -> &'static [Vec<Vec<(String, Vec<usize>)>>; 2] {
    static CACHE: OnceLock<[Vec<Vec<(String, Vec<usize>)>>; 2]> = OnceLock::new();
    CACHE.get_or_init(|| {
        let build = |variant: u8| {
            ATLAS_SYSTEMS
                .iter()
                .map(|s| entries_for(s.key, variant))
                .collect::<Vec<_>>()
        };
        [build(0), build(1)]
    })
}

/// Curated rail entries (title, parts) of atlas system `system` for a body variant.
pub(super) fn system_entries(variant: u8, system: usize) -> &'static [(String, Vec<usize>)] {
    let cache = &system_cache()[usize::from(variant.min(1))];
    cache.get(system).map_or(&[], Vec::as_slice)
}

/// A structure row of a system rail or tray: rendered preview, title, opens the structure.
fn entry_row(s: &AppState, system: usize, entry: usize, title: &str, group: &'static [usize], compact: bool) -> El {
    let color = system_color(ATLAS_SYSTEMS[system].key);
    let preview = match super::thumbs::get(s.body.variant, system, entry) {
        Some(pixels) => el().size(super::thumbs::SIDE, super::thumbs::SIDE).pixels(&pixels),
        // Until the studio has rendered it: a quiet placeholder in the system colour.
        None => el()
            .size(super::thumbs::SIDE, super::thumbs::SIDE)
            .center()
            .child(el().size(7.0, 7.0).radius(3.5).fill(color.alpha(0.55))),
    };
    let title_owned = title.to_string();
    row()
        .role("button")
        .label(title.to_string())
        .focusable(true)
        .w_full()
        .min_h(if compact { 46.0 } else { 40.0 })
        .py(4.0)
        .px(if compact { 10.0 } else { 6.0 })
        .gap(if compact { 12.0 } else { 10.0 })
        .center_y()
        .radius(11.0)
        .hover_fill(Color::srgb(0xfff2e4).alpha(0.07))
        .child(preview)
        .child(
            text(title.to_string())
                .font(serif(if compact { 16.0 } else { 15.6 }, 400.0))
                .color(Color::srgb(0xe8e5df))
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
        .on_press(move |s: &mut AppState, tx: &mut rune::Tx| {
            s.ui.atlas_tray = false;
            crate::body::atlas_open_group(s, group.to_vec(), title_owned.clone(), group.first().copied());
            tx.instant();
        })
}

/* ------------------------------ icon / colors ----------------------------- */

fn system_icon(key: &str) -> &'static rune::Icon {
    match key {
        "cardiovascular" => &HEART_ORGAN,
        "respiratory" => &LUNG_ORGAN,
        "nervous" => &BRAIN_ORGAN,
        "muscular" => &MUSCLE_ORGAN,
        "skeletal" => &SKULL_ORGAN,
        "digestive" => &STOMACH_ORGAN,
        "urinary" => &KIDNEY_ORGAN,
        "sensory" => &EYE_ORGAN,
        "endocrine" => &GLAND_ORGAN,
        "lymphatic" => &LYMPH_ORGAN,
        "immune" => &SPLEEN_ORGAN,
        "reproductive" => &REPRO_ORGAN,
        "connective" => &CONNECTIVE_ORGAN,
        _ => &SKIN_ORGAN,
    }
}
fn system_color(key: &str) -> Color {
    Color::srgb(match key {
        "cardiovascular" => 0xd9756b,
        "respiratory" => 0xe5a59b,
        "nervous" => 0xd6b39a,
        "muscular" => 0xc96f62,
        "skeletal" => 0xe7dcc2,
        "digestive" => 0xde9a82,
        "urinary" => 0xc98673,
        "sensory" => 0xb7b2aa,
        "endocrine" => 0xdaa581,
        "lymphatic" => 0xb3c9a1,
        "immune" => 0xc596a8,
        "reproductive" => 0xcf96a0,
        "connective" => 0xd9cbb9,
        _ => 0x9db0bd,
    })
}

fn system_title_for_layer(layer: usize) -> &'static str {
    match layer {
        3 | 4 | 5 => "Cardiovascular",
        7 => "Respiratory",
        6 | 15 => "Nervous",
        1 => "Muscular",
        0 => "Skeletal",
        8 => "Digestive",
        9 => "Urinary",
        12 => "Senses",
        10 => "Endocrine",
        11 => "Lymphatic & immune",
        13 | 18 => "Reproductive",
        2 => "Connective tissue",
        14 => "Skin & hair",
        _ => "Anatomy",
    }
}

/// The one-line description of an atlas system, by key.
fn system_description(key: &str) -> String {
    ATLAS_SYSTEMS.iter().find(|s| s.key == key).map_or("", |s| s.description).to_string()
}

fn organ_summary(title: &str, layer: usize) -> String {
    let t = title.to_ascii_lowercase();
    if t == "heart" {
        return "Four chambers and four valves: the right side pumps blood through the lungs, the left side out to the whole body.".into();
    }
    if t.contains("lung") || t == "respiratory" {
        return "The lungs bring air within a hair's breadth of the blood, trading oxygen for carbon dioxide.".into();
    }
    if t == "brain" {
        return "The brain weighs sensation, memory and intent and sends out the commands that move the body.".into();
    }
    if t.contains("spinal") {
        return "The spinal cord relays signals between the brain and the body and organises reflexes.".into();
    }
    if t.contains("liver") {
        return "The liver processes nutrients, makes bile and clears many substances from the blood.".into();
    }
    if t.contains("stomach") {
        return "The stomach stores and breaks down food before it passes to the small intestine.".into();
    }
    if t.contains("pancrea") {
        return "The pancreas releases digestive enzymes and hormones that regulate blood glucose.".into();
    }
    if t.contains("small intest") {
        return "Most digestion and absorption happen along the coiled small intestine.".into();
    }
    if t.contains("large intest") || t == "colon" {
        return "The colon absorbs water and electrolytes and forms stool.".into();
    }
    if t.contains("kidney") || t.contains("renal") {
        return "The kidneys filter the blood, keep what the body needs and pass the rest on as urine.".into();
    }
    if t.contains("bladder") {
        return "The bladder's muscular wall stretches to hold urine and contracts to empty it.".into();
    }
    if t.contains("spleen") {
        return "The spleen filters blood and helps mount immune responses.".into();
    }
    if t.contains("thymus") {
        return "The thymus supports T-cell maturation.".into();
    }
    if t.contains("thyroid") {
        return "Thyroid hormones regulate metabolism throughout the body.".into();
    }
    if t.contains("pituitary") || t.contains("hypophys") {
        return "The pituitary gland links the brain to hormone-producing glands throughout the body.".into();
    }
    if t.contains("uter") || t.contains("ovar") || t.contains("reproduct") {
        return system_description("reproductive");
    }
    if t.contains("eye") || t.contains("retina") || t.contains("cornea") {
        return "The eye focuses light on the retina, where photoreceptors convert it into neural signals.".into();
    }
    if t.contains("ear") || t.contains("cochlea") {
        return "The ear turns sound and head movement into nerve signals for hearing and balance.".into();
    }
    if t.contains("skin") || t.contains("hair") {
        return system_description("integumentary");
    }
    if t.contains("bone") || t.contains("skeleton") || t.contains("femur") || t.contains("skull") || t.contains("vertebra") || t.contains("rib") || t.contains("humerus") {
        return system_description("skeletal");
    }
    if t.contains("muscle") || t == "muscular" {
        return "Muscles shorten on command and pull on their tendons to move the joints.".into();
    }
    if t.contains("nerve") || t == "nervous" {
        return "Nerves carry signals between the brain or spinal cord and every part of the body.".into();
    }
    if t.contains("artery") || t.contains("vein") || t.contains("aorta") || t.contains("vena cava") {
        return "Blood vessels carry blood between the heart and tissues throughout the body.".into();
    }
    if t.contains("ligament") || t.contains("tendon") || t.contains("fascia") || t.contains("connective") {
        return system_description("connective");
    }
    if t.contains("lymph") || t.contains("immune") || t.contains("tonsil") {
        return system_description("immune");
    }
    if t.contains("gland") || t == "endocrine" {
        return system_description("endocrine");
    }
    LAYERS.get(layer).map(|l| l.3.to_string()).unwrap_or_else(|| ATLAS_SYSTEMS[0].description.to_string())
}

fn cta_label(title: &str) -> &'static str {
    let t = title.to_ascii_lowercase();
    if t == "heart" { "Heart chambers" }
    else if t.contains("lung") || t == "respiratory" { "Airways & lobes" }
    else if t == "brain" { "Brain regions" }
    else if t.contains("liver") { "Liver segments" }
    else if t.contains("kidney") { "Kidney structures" }
    else if t.contains("uter") || t.contains("ovar") { "Pelvic structures" }
    else if t.contains("eye") { "Eye structures" }
    else { "Explore structures" }
}

/* --------------------------------- actions -------------------------------- */

fn open_search(s: &mut AppState, tx: &mut rune::Tx) {
    s.open_sheet(SheetKind::Search);
    tx.focus("shell-search-input", true);
    tx.instant();
}

fn open_sheet(s: &mut AppState, sheet: SheetKind) {
    s.ui.sheet = if s.ui.sheet == Some(sheet) { None } else { Some(sheet) };
}

/* ---------------------------------- chrome -------------------------------- */

/// Brand intro: the mark turns in, then OCULUM writes on letter by letter. Timed from the
/// first atlas render; the boot overlay fades out over the first few hundred milliseconds.
mod intro {
    use std::cell::Cell;
    thread_local! {
        /// Last frame time (0 before the first atlas render).
        static LAST: Cell<i64> = const { Cell::new(0) };
        /// Intro time played so far.
        static PLAYED: Cell<f32> = const { Cell::new(0.0) };
    }
    /// Longest step one frame may advance: a busy startup pauses the intro instead of
    /// skipping it.
    const MAX_STEP_MS: f32 = 120.0;
    /// Wait for the boot overlay to start fading, in milliseconds.
    pub const DELAY: f32 = 280.0;
    /// Total length in milliseconds, delay included.
    pub const LENGTH: f32 = DELAY + 1500.0;
    /// Records the frame time; returns true while the intro still needs frames.
    pub fn tick(now_ms: i64) -> bool {
        let last = LAST.replace(now_ms);
        if last != 0 && PLAYED.get() < LENGTH {
            let step = ((now_ms - last) as f32).clamp(0.0, MAX_STEP_MS);
            PLAYED.set((PLAYED.get() + step).min(LENGTH));
        }
        PLAYED.get() < LENGTH
    }
    /// Intro milliseconds played.
    pub fn elapsed() -> f32 {
        PLAYED.get()
    }
    pub fn started() -> bool {
        LAST.get() != 0
    }
    /// Eased 0..1 progress of a phase starting at `delay` lasting `length` ms.
    pub fn phase(delay: f32, length: f32) -> f32 {
        if !started() {
            return if cfg!(target_arch = "wasm32") { 0.0 } else { 1.0 };
        }
        let t = ((elapsed() - DELAY - delay) / length).clamp(0.0, 1.0);
        1.0 - (1.0 - t).powi(3)
    }
}

/// Advances the brand intro; true while it needs another frame.
pub(super) fn intro_tick(now_ms: i64) -> bool {
    intro::tick(now_ms)
}

fn brand(s: &AppState, compact: bool) -> El {
    let _ = s;
    let mark_size = if compact { 19.0 } else { 28.0 };
    let mark = intro::phase(0.0, 820.0);
    let turn = -std::f32::consts::FRAC_PI_2 * 1.5 * (1.0 - mark);
    let font = if compact { sans(16.0, 500.0) } else { serif(23.4, 430.0) };
    // Cap height sits above the line box centre: nudge the wordmark onto the mark's centre.
    let optical = if compact { 0.5 } else { 1.5 };
    let mut word = row().gap(0.0).center_y().mt(optical * 2.0);
    for (i, letter) in "OCULUM".chars().enumerate() {
        let p = intro::phase(240.0 + 85.0 * i as f32, 560.0);
        word = word.child(
            text(letter.to_string())
                .font(font.clone())
                .color(Color::srgb(0xf7f4ed).alpha(p))
                .single_line()
                .transform_matrix([1.0, 0.0, 0.0, 1.0, 5.0 * (1.0 - p), 7.0 * (1.0 - p)]),
        );
    }
    row()
        .key("brand")
        .role("button")
        .label("OCULUM · return to the whole-body atlas")
        .focusable(true)
        .h(if compact { 34.0 } else { 36.0 })
        .gap(if compact { 6.0 } else { 11.0 })
        .center_y()
        .hover_fill(Color::srgb(0xfff2e4).alpha(0.08))
        .child(
            icon(&BRAND, mark_size)
                .color(tint().alpha(mark))
                .rotate(turn)
                .scale(0.55 + 0.45 * mark),
        )
        .child(word)
        .on_press(|s: &mut AppState| crate::body::atlas_home(s))
}

fn reference_choice(label: &'static str, variant: u8, active: bool, compact: bool) -> El {
    let size = if compact { 12.0 } else { 15.0 };
    let _ = size;
    col()
        .role("button")
        .label(label)
        .focusable(true)
        // 34 pt tall even on phones: comfortable touch targets.
        .h(34.0)
        .gap(0.0)
        .center()
        .px(if compact { 4.0 } else { 5.0 })
        .hover_fill(Color::srgb(0xfff2e4).alpha(0.06))
        .child(
            text(label)
                .font(sans(if compact { 11.6 } else { 15.0 }, if active { 520.0 } else { 448.0 }))
                .color(if active { Color::srgb(0xf2eee8) } else { Color::srgb(0xc0c0c8) })
                .single_line(),
        )
        .child(el().w_full().h(1.0).mt(2.0).fill(if active { tint() } else { Color::TRANSPARENT }))
        .on_press(move |s: &mut AppState, tx: &mut rune::Tx| {
            crate::body::atlas_set_variant(s, variant);
            tx.instant();
        })
}

fn reference_switch(s: &AppState, compact: bool) -> El {
    let male = s.body.variant == 0;
    row()
        .h(34.0)
        .gap(if compact { 4.0 } else { 10.0 })
        .center_y()
        // Keep the divider clear of the wordmark's last letter.
        .ml(if compact { 8.0 } else { 18.0 })
        .pl(if compact { 7.0 } else { 18.0 })
        .child(el().absolute(0.0, 8.0).w(1.0).h(18.0).fill(Color::srgb(0xf2ede3).alpha(0.22)))
        .child(reference_choice("Male", 0, male, compact))
        .child(reference_choice("Female", 1, !male, compact))
}

fn utility(s: &AppState, w: f32, compact: bool) -> El {
    let _ = s;
    let search: El = if compact {
        btn_round(&SEARCH, "Search anatomy", 34.0, |s| s.open_sheet(SheetKind::Search))
    } else {
        let width = (w * 0.159).clamp(205.0, 290.0);
        row()
            .key("search-pill")
            .role("button")
            .label("Search anatomy")
            .focusable(true)
            .h(41.0)
            .w(width)
            .px(14.0)
            .gap(10.0)
            .center_y()
            .radius(21.0)
            .fill(Color::srgb(0xd9e2fb).alpha(0.043))
            .backdrop_blur(22.0)
            .border(1.0, rim())
            .hover_fill(Color::srgb(0xfff2e4).alpha(0.08))
            .child(icon(&SEARCH, 18.0).color(Color::srgb(0xaeb4c0)))
            .child(text("Search anatomy").font(sans(13.7, 430.0)).color(Color::srgb(0xafb4bf)).grow(1.0).min_w(0.0).single_line())
            .child(
                el().h(21.0).px(7.0).center().radius(6.0).fill(Color::srgb(0xe4eef8).alpha(0.06))
                    .child(text("Ctrl K").font(sans(10.7, 430.0)).color(Color::srgb(0xb8bec9)).single_line()),
            )
            .on_press(|s: &mut AppState, tx: &mut rune::Tx| open_search(s, tx))
    };
    let mut row_ = row()
        .h(41.0)
        .gap(if compact { 2.0 } else { 4.0 })
        .center_y()
        .child(search);
    if !compact {
        row_ = row_.child(btn_round(&HELP, "How to explore", 39.0, |s| open_sheet(s, SheetKind::Help)));
        row_ = row_.child(btn_round(&FULLSCREEN, "Full screen", 39.0, |s| {
            s.ui.sheet = None;
            crate::toggle_fullscreen_native_safe();
        }));
        row_ = row_.child(btn_round(&MORE, "More options", 39.0, |s| open_sheet(s, SheetKind::More)));
    } else {
        row_ = row_.child(btn_round(&HELP, "How to explore", 34.0, |s| s.open_sheet(SheetKind::Help)));
        row_ = row_.child(btn_round(&MORE, "More options", 34.0, |s| s.open_sheet(SheetKind::More)));
    }
    row_
}

fn top_bar(s: &AppState, w: f32, compact: bool) -> El {
    let side = side_inset(w);
    row()
        .key("atlas-top")
        .absolute(if compact { 0.0 } else { side }, if compact { 14.0 } else { 20.0 })
        .w(if compact { w } else { w - side * 2.0 })
        .h(if compact { 38.0 } else { 41.0 })
        .px(if compact { 10.0 } else { 0.0 })
        .center_y()
        .child(brand(s, compact))
        .child(reference_switch(s, compact))
        .child(el().grow(1.0))
        .child(utility(s, w, compact))
}

/* ---------------------------------- rail ---------------------------------- */

fn rail_shell(w: f32, h: f32, x: f32, width: f32, content: El) -> El {
    let top = if w < 760.0 { 54.0 } else { (h * 0.4925 - 315.0).clamp(70.0, 132.0) };
    col()
        .key("atlas-rail")
        .absolute(x, top)
        .w(width)
        .min_w(0.0)
        .gap(4.0)
        .child(content)
}

fn rail_toggle() -> El {
    el()
        .role("button")
        .label("Hide navigation")
        .focusable(true)
        .size(31.0, 31.0)
        .center()
        .radius(16.0)
        .hover_fill(Color::srgb(0xfff2e4).alpha(0.10))
        .child(icon(&SIDE_PANEL, 16.0).color(Color::srgb(0xe5e4e1).alpha(0.78)))
        .on_press(|s: &mut AppState, tx: &mut rune::Tx| {
            s.ui.atlas_rail_folded = !s.ui.atlas_rail_folded;
            tx.instant();
        })
}

fn whole_body_row(compact: bool) -> El {
    back_row("Whole body", compact).on_press(|s: &mut AppState| crate::body::atlas_home(s))
}

/// Inside a structure: back to the system it was opened from, else to the whole body.
fn up_row(s: &AppState, compact: bool) -> El {
    match s.body.atlas_parent.and_then(|i| ATLAS_SYSTEMS.get(i)) {
        Some(sys) => back_row(sys.title, compact).on_press(|s: &mut AppState| crate::body::atlas_up(s)),
        None => whole_body_row(compact),
    }
}

fn back_row(label: &'static str, compact: bool) -> El {
    row()
        .role("button")
        .label(label)
        .focusable(true)
        .h(if compact { 34.0 } else { 36.0 })
        .gap(6.0)
        .center_y()
        .px(4.0)
        .radius(10.0)
        .hover_fill(Color::srgb(0xfff2e4).alpha(0.08))
        .child(icon(&BACK, 14.0).color(Color::srgb(0xc1c5ce)))
        .child(text(label).font(sans(if compact { 12.0 } else { 12.6 }, 430.0)).color(Color::srgb(0xc1c5ce)).single_line())
}

fn overview_rail(s: &AppState, w: f32, h: f32) -> El {
    let compact = w < 760.0;
    if s.ui.atlas_rail_folded && !compact {
        let side = side_inset(w);
        return el()
            .absolute((side - 11.0).max(6.0), 82.0)
            .child(
                row()
                    .role("button")
                    .label("Show Body systems")
                    .focusable(true)
                    .key("choose-system")
                    .h(36.0)
                    .px(15.0)
                    .gap(9.0)
                    .center_y()
                    .radius(18.0)
                    .fill(float_fill())
                    .backdrop_blur(20.0)
                    .border(1.0, rim())
                    .hover_fill(Color::srgb(0x201d1c).alpha(0.9))
                    .child(icon(&ICON_LAYERS, 16.0).color(Color::srgb(0xedeff5)))
                    .child(text("Systems").font(sans(13.0, 430.0)).color(Color::srgb(0xedeff5)).single_line())
                    .child(icon(&CHEVRON_DOWN, 13.0).color(Color::srgb(0xaeb4c0)))
                    .on_press(|s: &mut AppState, tx: &mut rune::Tx| {
                        s.ui.atlas_rail_folded = false;
                        tx.instant();
                    }),
            );
    }
    let width = if compact { w - 20.0 } else { (w * 0.152).clamp(170.0, 236.0) };
    let x = if compact { 10.0 } else { (side_inset(w) - 11.0).max(4.0) };
    let row_h = if compact { 40.0 } else { (h * 0.052).clamp(36.0, 46.0) };
    // Short windows (landscape phones) scroll the list instead of clipping the lower systems.
    let top = if compact { 54.0 } else { (h * 0.4925 - 315.0).clamp(70.0, 132.0) };
    let list_h = (h - top - 35.0 - 16.0).max(row_h * 3.0);
    let mut list = col().w_full().gap(0.0).max_h(list_h).scroll(ScrollSpec { stick_bottom: false });
    for (i, sys) in ATLAS_SYSTEMS.iter().enumerate() {
        let active = s.body.atlas_system == Some(i) && s.body.only.is_none();
        list = list.child(
            row()
                .role("button")
                .label(sys.title)
                .focusable(true)
                .w_full()
                .h(row_h)
                .px(if compact { 12.0 } else { 11.0 })
                .gap(if compact { 12.0 } else { 14.0 })
                .center_y()
                .radius(13.0)
                .fill(if active { Color::srgb(0xfff2e4).alpha(0.07) } else { Color::TRANSPARENT })
                .hover_fill(Color::srgb(0xfff2e4).alpha(0.065))
                .child(icon(system_icon(sys.key), if compact { 22.0 } else { 25.0 }).color(system_color(sys.key)))
                .child(
                    text(sys.title)
                        .font(sans(if compact { 14.4 } else { (w * 0.0118).clamp(13.4, 15.0) }, 425.0))
                        .color(Color::srgb(0xd6d8dd))
                        .single_line(),
                )
                .a11y_selected(active)
                .on_press(move |s: &mut AppState, tx: &mut rune::Tx| {
                    crate::body::atlas_open_system(s, i);
                    tx.instant();
                }),
        );
    }
    let heading = row()
        .w_full()
        .h(35.0)
        .px(if compact { 12.0 } else { 7.0 })
        .center_y()
        .child(
            text("SYSTEMS").font(sans(10.8, 570.0).tracking(1.55)).color(Color::srgb(0x9aa0aa)).grow(1.0).single_line(),
        );
    let heading = if compact {
        // Mobile overview uses the compact Systems pill instead of the full rail.
        return el();
    } else {
        heading.child(rail_toggle())
    };
    rail_shell(w, h, x, width, col().w_full().gap(3.0).child(heading).child(list))
}

fn system_view_rail(s: &AppState, w: f32, h: f32) -> El {
    let compact = w < 760.0;
    let idx = s.body.atlas_system.unwrap_or(0).min(ATLAS_SYSTEMS.len() - 1);
    let sys = &ATLAS_SYSTEMS[idx];
    let entries = system_entries(s.body.variant, idx);
    let width = if compact { w - 20.0 } else { (w * 0.152).clamp(170.0, 236.0) };
    let x = if compact { 10.0 } else { (side_inset(w) - 11.0).max(4.0) };
    let header = row()
        .w_full()
        .h(38.0)
        .center_y()
        .gap(6.0)
        .child(el().grow(1.0).child(whole_body_row(compact)))
        .child(rail_toggle());
    let mut list = col().w_full().gap(0.0).scroll(ScrollSpec { stick_bottom: false });
    for (entry, (title, group)) in entries.iter().enumerate() {
        list = list.child(entry_row(s, idx, entry, title, group, compact));
    }
    let content = col()
        .w_full()
        .gap(6.0)
        .child(header)
        .child(
            text(sys.title)
                .font(serif(if compact { 24.0 } else { (w * 0.0215).clamp(24.0, 29.0) }, 420.0))
                .color(ink())
                .single_line(),
        )
        .child(el().h(2.0))
        .child(list.max_h((h * 0.55).max(200.0)));
    let top = if compact { 52.0 } else { (h * 0.4925 - 300.0).clamp(66.0, 126.0) };
    el()
        .key("atlas-rail")
        .absolute(x, top)
        .w(width - 12.0)
        .min_w(0.0)
        .px(6.0)
        .child(content)
}

fn inside_rail(s: &AppState, w: f32, h: f32) -> El {
    let compact = w < 760.0;
    let b = &s.body;
    // With the card closed the open structure still defines the rail.
    let layer = b
        .selected
        .or_else(|| b.only.as_ref().and_then(|g| g.first().copied()))
        .and_then(|i| catalog().parts.get(i).map(|p| p.layer))
        .unwrap_or(0);
    let title = b
        .atlas_title
        .clone()
        .unwrap_or_else(|| system_title_for_layer(layer).to_string());
    let group = b.only.clone().unwrap_or_default();
    let mut related: Vec<(String, usize)> = Vec::new();
    if layer == 5 {
        for (label, term) in [
            ("Left ventricle", "left ventricle"),
            ("Right ventricle", "right ventricle"),
            ("Left atrium", "left atrium"),
            ("Right atrium", "right atrium"),
            ("Heart valves", "leaflet"),
            ("Papillary muscles", "papillary"),
        ] {
            if let Some(&i) = group.iter().find(|&&i| {
                let n = catalog().parts[i].name.to_ascii_lowercase();
                catalog().parts[i].layer == 5 && n.contains(term)
            }) {
                related.push((label.to_string(), i));
            }
        }
    }
    if related.is_empty() {
        let mut parts: Vec<usize> = group
            .iter()
            .copied()
            .filter(|&i| catalog().parts[i].layer == layer)
            .filter(|&i| Some(i) != b.selected)
            .collect();
        parts.sort_by(|&a, &c| bounds_volume(c).total_cmp(&bounds_volume(a)));
        let mut seen = std::collections::BTreeSet::new();
        for i in parts {
            let raw = beautify(&catalog().parts[i].name);
            let name = if raw.chars().count() > 30 {
                raw.chars().take(27).collect::<String>() + "…"
            } else {
                raw
            };
            if seen.insert(name.to_ascii_lowercase()) {
                related.push((name, i));
                if related.len() >= 6 {
                    break;
                }
            }
        }
    }
    let width = if compact { w - 20.0 } else { (w * 0.168).clamp(176.0, 232.0) };
    let x = if compact { 10.0 } else { (side_inset(w) - 8.0).max(6.0) };
    let heading = row()
        .w_full()
        .h(38.0)
        .center_y()
        .gap(6.0)
        .child(el().grow(1.0).child(up_row(s, compact)))
        .child(rail_toggle());
    let group_title = if layer == 5 {
        "HEART ANATOMY".to_string()
    } else {
        format!("{} ANATOMY", system_title_for_layer(layer).to_uppercase())
    };
    let mut list = col().w_full().gap(0.0);
    let has_related = !related.is_empty();
    for (name, idx) in related {
        let name2 = name.clone();
        list = list.child(
            row()
                .role("button")
                .label(name.clone())
                .focusable(true)
                .w_full()
                .min_h(36.0)
                .py(5.0)
                .px(9.0)
                .gap(8.0)
                .center_y()
                .radius(10.0)
                .hover_fill(Color::srgb(0xfff2e4).alpha(0.07))
                .child(el().size(4.0, 4.0).radius(2.0).fill(Color::srgb(0xcdd8e6).alpha(0.55)))
                .child(
                    text(name)
                        .font(sans(if compact { 14.0 } else { 14.2 }, 425.0))
                        .color(Color::srgb(0xe2e5ec))
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap(),
                )
                .on_press(move |s: &mut AppState, tx: &mut rune::Tx| {
                    crate::body::atlas_open_part(s, idx, Some(name2.clone()), false);
                    tx.instant();
                }),
        );
    }
    let mut content = col()
        .w_full()
        .gap(6.0)
        .child(heading)
        .child(
            text(title)
                .font(serif(if compact { 24.0 } else { (w * 0.0215).clamp(24.0, 29.0) }, 420.0))
                .color(ink())
                .wrap(),
        )
        .child(el().h(4.0));
    if has_related {
        content = content
            .child(text(group_title).font(sans(10.8, 570.0).tracking(1.5)).color(Color::srgb(0x9aa0aa)).single_line())
            .child(list.max_h((h * 0.46).max(160.0)));
    }
    let top = if compact { 120.0 } else { (h * 0.4925 - 220.0).clamp(100.0, 236.0) };
    el()
        .key("atlas-rail")
        .absolute(x, top)
        .w(width)
        .min_w(0.0)
        .px(6.0)
        .child(content)
}

fn bounds_volume(i: usize) -> f32 {
    let b = catalog().parts[i].bounds;
    ((b[1][0] - b[0][0]) * (b[1][1] - b[0][1]) * (b[1][2] - b[0][2])).abs()
}

/* ---------------------------- reading card / hints ------------------------ */

fn reading_card(s: &AppState, w: f32, h: f32) -> Option<El> {
    let b = &s.body;
    let idx = b.selected?;
    let p = catalog().parts.get(idx)?;
    let compact = w < 760.0;
    let title = b
        .atlas_title
        .clone()
        .unwrap_or_else(|| beautify(&p.name));
    let kicker = system_title_for_layer(p.layer).to_uppercase();
    let mut summary = organ_summary(&title, p.layer);
    if title.eq_ignore_ascii_case(&p.name) || p.name.to_ascii_lowercase().contains(&title.to_ascii_lowercase()) {
        if let Some(note) = study_note(&p.name) {
            summary = note.to_string();
        }
    }
    let cta = cta_label(&title);
    let kicker_row = row()
        .w_full()
        .center_y()
        .child(
            text(kicker)
                .font(sans(if compact { 10.4 } else { 11.2 }, 580.0).tracking(1.45))
                .color(tint())
                .grow(1.0)
                .single_line(),
        )
        .child(
            el()
                .role("button")
                .label("Hide information")
                .focusable(true)
                .size(30.0, 30.0)
                .center()
                .radius(15.0)
                .hover_fill(Color::srgb(0xfff2e4).alpha(0.10))
                .child(icon(&CLOSE, 15.0).color(Color::srgb(0xc9ccd3)))
                .on_press(|s: &mut AppState, tx: &mut rune::Tx| {
                    crate::body::atlas_close_reading(s);
                    tx.instant();
                }),
        );
    let cta_btn = row()
        .role("button")
        .label(format!("Explore {cta}"))
        .focusable(true)
        .gap(8.0)
        .center_y()
        .py(4.0)
        .child(
            text(cta)
                .font(sans(if compact { 14.4 } else { 15.0 }, 450.0))
                .color(tint())
                .single_line(),
        )
        .child(icon(&CHEVRON_RIGHT, 18.0).color(tint()))
        .on_press(|s: &mut AppState, tx: &mut rune::Tx| {
            crate::body::atlas_deeper(s);
            tx.instant();
        });
    if compact {
        let card = col()
            .key("reading-card")
            .absolute(8.0, h - MOBILE_CARD_H)
            .w(w - 16.0)
            .max_h(MOBILE_CARD_H - 8.0)
            .gap(8.0)
            .padding(16.0)
            .pb(18.0)
            .radius(22.0)
            .fill(Color::srgb(0x141619).alpha(0.94))
            .backdrop_blur(26.0)
            .border(1.0, rim())
            .shadow(4.0, 24.0, Color::srgb(0x000000).alpha(0.45))
            .child(kicker_row)
            .child(text(title.clone()).font(serif(28.0, 420.0)).color(ink()).w_full().wrap())
            .child(text(summary).font(sans_lh(13.2, 410.0)).color(Color::srgb(0xd9d5cf)).w_full().wrap())
            .child(cta_btn);
        return Some(card);
    }
    let side = side_inset(w);
    let card_w = (w * 0.23).clamp(218.0, 300.0);
    let x = w - side - card_w;
    let y = (h * 0.33).max(116.0);
    let card = col()
        .key("reading-card")
        .absolute(x, y)
        .w(card_w)
        .gap(8.0)
        .child(kicker_row)
        .child(
            text(title)
                .font(serif((w * 0.039).clamp(33.0, 48.0), 420.0))
                .color(ink())
                .w_full()
                .wrap(),
        )
        .child(
            text(summary)
                .font(sans_lh((w * 0.0136).clamp(13.4, 15.2), 405.0))
                .color(Color::srgb(0xdfdad3))
                .w_full()
                .wrap(),
        )
        .child(el().h(2.0))
        .child(cta_btn);
    Some(card)
}

fn hint_el(s: &AppState, w: f32, h: f32, compact: bool) -> El {
    let inside = s.body.selected.is_some() || s.body.only.is_some() || s.body.atlas_system.is_some();
    if inside {
        return el().size(0.0, 0.0);
    }
    if compact {
        let line1 = if s.ui.atlas_labels { "Tap a label or part to explore" } else { "Tap a part or zoom in to explore" };
        return col()
            .key("atlas-hint")
            .absolute(12.0, h - 116.0)
            .gap(4.0)
            .child(text(line1).font(sans(13.2, 430.0)).color(Color::srgb(0xe9e6e1)).single_line())
            .child(text("Drag to rotate").font(sans(13.2, 430.0)).color(Color::srgb(0xe9e6e1)).single_line());
    }
    let side = side_inset(w);
    row()
        .key("atlas-hint")
        .absolute(0.0, h - 64.0)
        .w_full()
        .justify_center()
        .gap(8.0)
        .child(text("Click a part or zoom in to explore").font(sans(14.0, 430.0)).color(Color::srgb(0xe9e6e1)).single_line())
        .child(text("·").font(sans(14.0, 430.0)).color(Color::srgb(0xbdb2a8)).single_line())
        .child(text("Drag to rotate").font(sans(14.0, 430.0)).color(Color::srgb(0xe9e6e1)).single_line())
        .child(el().absolute(side, 0.0).w(0.0).h(0.0))
}

fn scale_readout(s: &AppState, w: f32, h: f32) -> (String, String, f32) {
    // The half-height actually rendered (flights and phone framing included).
    let half = s.body.view_half(s.body.pose()[3], w, h).max(0.002);
    let m_per_px = 2.0 * half / h.max(1.0);
    let target = m_per_px * 86.0;
    let pow = 10f32.powf(target.max(1e-6).log10().floor());
    let n = target / pow;
    let nice = if n < 1.5 { 1.0 } else if n < 3.5 { 2.0 } else if n < 7.5 { 5.0 } else { 10.0 } * pow;
    let px = nice / m_per_px;
    let label = if nice >= 1.0 {
        format!("Scale {:.0} m", nice)
    } else if nice >= 0.01 {
        format!("Scale {:.0} cm", nice * 100.0)
    } else if nice >= 0.001 {
        format!("Scale {:.0} mm", nice * 1000.0)
    } else {
        format!("Scale {:.1} mm", nice * 1000.0)
    };
    let physical = nice * 100.0 / 2.54 * 96.0;
    let mag = px / physical.max(1.0);
    let mag_label = if mag < 1.0 {
        format!("1 ∶ {:.1}", (1.0 / mag).max(1.0))
    } else {
        format!("{:.1}×", mag)
    };
    (label, mag_label, px.max(28.0))
}

/// Top of the phone reading sheet, when one is showing.
fn mobile_card_top(s: &AppState, h: f32) -> Option<f32> {
    (s.body.selected.is_some() && s.ui.sheet.is_none()).then_some(h - MOBILE_CARD_H)
}

/// Phone reading sheet height (the sheet hugs the bottom edge).
const MOBILE_CARD_H: f32 = 260.0;

fn zoom_controls(s: &AppState, w: f32, h: f32, compact: bool) -> El {
    let inside = s.body.selected.is_some() || s.body.only.is_some();
    let scale = inside.then(|| {
        let (label, mag, px) = scale_readout(s, w, h);
        col()
            .key("scale-readout")
            .gap(3.0)
            .items_center()
            .child(
                row()
                    .gap(8.0)
                    .child(text(label).font(sans(10.2, 430.0)).color(Color::srgb(0xeaecf0)).single_line())
                    .child(text(mag).font(sans(10.2, 430.0)).color(Color::srgb(0xeaecf0)).single_line()),
            )
            .child(el().w(px).h(1.0).fill(Color::srgb(0xeaecf0).alpha(0.86)))
    });
    let mut content = col().gap(8.0).items_center();
    if !compact {
        if let Some(scale) = scale.clone() {
            content = content.child(scale);
        }
    }
    let zoom_pill = row()
        .h(40.0)
        .px(1.0)
        .gap(1.0)
        .center_y()
        .radius(21.0)
        .fill(float_fill())
        .backdrop_blur(21.0)
        .border(1.0, rim())
        .child(
            el().role("button").label("Zoom out").focusable(true).size(38.0, 38.0).center().radius(19.0)
                .hover_fill(Color::srgb(0xfff2e4).alpha(0.10))
                .child(icon(&MINUS, 18.0).color(Color::srgb(0xccd0d8)))
                .on_press(|s: &mut AppState, tx: &mut rune::Tx| { crate::body::atlas_zoom(s, false); tx.instant(); }),
        )
        .child(el().w(1.0).h(16.0).fill(Color::srgb(0xcdd8e6).alpha(0.18)))
        .child(
            el().role("button").label("Zoom in").focusable(true).size(38.0, 38.0).center().radius(19.0)
                .hover_fill(Color::srgb(0xfff2e4).alpha(0.10))
                .child(icon(&PLUS, 18.0).color(Color::srgb(0xccd0d8)))
                .on_press(|s: &mut AppState, tx: &mut rune::Tx| { crate::body::atlas_zoom(s, true); tx.instant(); }),
        );
    let recenter = el()
        .role("button")
        .label("Recenter this view")
        .focusable(true)
        .size(42.0, 42.0)
        .center()
        .radius(21.0)
        .fill(float_fill())
        .backdrop_blur(21.0)
        .border(1.0, rim())
        .hover_fill(Color::srgb(0x201d1c).alpha(0.92))
        .child(icon(&RESTORE, 19.0).color(Color::srgb(0xccd0d8)))
        .on_press(|s: &mut AppState, tx: &mut rune::Tx| { crate::body::atlas_recenter(s); tx.instant(); });
    let controls = row().gap(9.0).center_y().child(zoom_pill).child(recenter);
    content = content.child(controls);
    if compact {
        // Reference phone layout: ruler on the left and zoom on the right, both resting on
        // the reading sheet when one is open.
        let bottom = mobile_card_top(s, h).map_or(h - 20.0, |top| top - 10.0);
        let mut layer = el().key("atlas-mobile-controls").absolute(0.0, bottom - 42.0).w(w).h(42.0);
        if let Some(scale) = scale {
            layer = layer.child(scale.absolute(14.0, 14.0));
        }
        layer.child(content.absolute(w - 10.0 - 139.0, 0.0))
    } else {
        let side = side_inset(w);
        content.absolute(w - side - 139.0, if inside { h - 114.0 } else { h - 77.0 })
    }
}

fn hover_tip(s: &AppState, w: f32, h: f32, compact: bool) -> Option<El> {
    if compact || s.ui.sheet.is_some() || s.body.dragging {
        return None;
    }
    let i = s.body.hover?;
    let p = catalog().parts.get(i)?;
    let name = beautify(&p.name);
    let name: String = if name.chars().count() > 36 {
        name.chars().take(35).collect::<String>() + "…"
    } else {
        name
    };
    let x = (s.body.pointer[0] + 17.0).min((w - 240.0).max(12.0));
    let y = (s.body.pointer[1] + 18.0).min((h - 80.0).max(12.0));
    Some(
        el()
            .absolute(x, y)
            .h(26.0)
            .px(9.0)
            .center()
            .radius(8.0)
            .fill(Color::srgb(0x14171d).alpha(0.95))
            .border(1.0, rim())
            .child(text(name).font(sans(12.0, 430.0)).color(ink()).single_line()),
    )
}

/* ------------------------------- mobile tray ------------------------------ */

/// A floating pill under the phone masthead (reference: "← Whole body", "≋ Systems ⌄").
fn pill(key: &'static str, label: String, lead: &'static rune::Icon, chevron: bool, expanded: Option<bool>) -> El {
    let mut p = row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .h(36.0)
        .min_w(44.0)
        .px(13.0)
        .gap(8.0)
        .center_y()
        .radius(18.0)
        .fill(float_fill())
        .backdrop_blur(20.0)
        .border(1.0, rim())
        .hover_fill(Color::srgb(0x201d1c).alpha(0.92))
        .child(icon(lead, 16.0).color(ink()))
        .child(text(label).font(sans(13.0, 430.0)).color(ink()).single_line().min_w(0.0));
    if chevron {
        p = p.child(icon(&CHEVRON_DOWN, 13.0).color(quiet()));
    }
    if let Some(open) = expanded {
        p = p.expanded(open);
    }
    p
}

/// Phone navigation under the masthead: Systems on the whole body; Whole body plus the
/// open system (which lists its structures) inside a system or a structure.
fn mobile_pills(s: &AppState, w: f32) -> El {
    let b = &s.body;
    let toggle_tray = |s: &mut AppState, tx: &mut rune::Tx| {
        s.ui.atlas_tray = !s.ui.atlas_tray;
        tx.instant();
    };
    let home = b.atlas_system.is_none() && b.only.is_none();
    let mut bar = row().key("atlas-mobile-pills").absolute(10.0, 52.0).w(w - 20.0).center_y().gap(8.0);
    if home {
        return bar.child(
            pill("atlas-systems-pill", "Systems".into(), &ICON_LAYERS, true, Some(s.ui.atlas_tray))
                .on_press(toggle_tray),
        );
    }
    bar = bar.child(
        pill("atlas-home-pill", "Whole body".into(), &BACK, false, None)
            .on_press(|s: &mut AppState| crate::body::atlas_home(s)),
    );
    let system = b.atlas_system.or(b.atlas_parent).or_else(|| {
        b.selected
            .or_else(|| b.only.as_ref().and_then(|g| g.first().copied()))
            .and_then(|i| catalog().parts.get(i))
            .map(|p| system_title_for_layer(p.layer))
            .and_then(|title| ATLAS_SYSTEMS.iter().position(|sys| sys.title == title))
    });
    let title = system.map_or("Systems", |i| ATLAS_SYSTEMS[i].title);
    bar.child(el().grow(1.0)).child(
        pill("atlas-system-pill", title.into(), &ICON_LAYERS, true, Some(s.ui.atlas_tray))
            .max_w((w * 0.55).max(140.0))
            .on_press(toggle_tray),
    )
}

/// Phone bottom tray: the open system's structures (with previews), then every system.
fn systems_tray(s: &AppState, w: f32, h: f32) -> El {
    let current = s.body.atlas_system.or(s.body.atlas_parent);
    let mut list = col().w_full().gap(2.0);
    if let Some(idx) = current {
        for (entry, (title, group)) in system_entries(s.body.variant, idx).iter().enumerate() {
            list = list.child(entry_row(s, idx, entry, title, group, true));
        }
        list = list.child(
            text("ALL SYSTEMS")
                .font(sans(10.8, 570.0).tracking(1.55))
                .color(Color::srgb(0x9aa0aa))
                .single_line()
                .mt(14.0)
                .mb(4.0)
                .px(10.0),
        );
    }
    for (i, sys) in ATLAS_SYSTEMS.iter().enumerate() {
        let active = current == Some(i) && s.body.only.is_none();
        let title = sys.title;
        list = list.child(
            row()
                .role("button")
                .label(title)
                .focusable(true)
                .a11y_selected(active)
                .w_full()
                .min_h(44.0)
                .px(12.0)
                .gap(12.0)
                .center_y()
                .radius(12.0)
                .fill(if active { Color::srgb(0xfff2e4).alpha(0.09) } else { Color::TRANSPARENT })
                .hover_fill(Color::srgb(0xfff2e4).alpha(0.07))
                .child(icon(system_icon(sys.key), 23.0).color(system_color(sys.key)))
                .child(text(title).font(sans(14.4, 425.0)).color(Color::srgb(0xe2e5ec)).grow(1.0).min_w(0.0).single_line())
                .on_press(move |s: &mut AppState, tx: &mut rune::Tx| {
                    s.ui.atlas_tray = false;
                    crate::body::atlas_open_system(s, i);
                    tx.instant();
                }),
        );
    }
    let heading = current.map_or("Systems", |i| ATLAS_SYSTEMS[i].title);
    let panel_h = (h - 96.0).min(620.0).max(260.0);
    el()
        .key("systems-tray")
        .absolute(0.0, 0.0)
        .w(w)
        .h(h)
        .child(
            el().absolute(0.0, 0.0).w(w).h(h)
                .fill(Color::srgb(0x020305).alpha(0.55))
                .on_press(|s: &mut AppState, tx: &mut rune::Tx| {
                    s.ui.atlas_tray = false;
                    tx.instant();
                }),
        )
        .child(
            col()
                .absolute(8.0, h - panel_h - 8.0)
                .w(w - 16.0)
                .max_h(panel_h)
                .gap(6.0)
                .padding(12.0)
                .pb(16.0)
                .radius(24.0)
                .fill(Color::srgb(0x141619).alpha(0.97))
                .backdrop_blur(28.0)
                .border(1.0, rim())
                .child(
                    row().w_full().center_y().gap(6.0)
                        .child(text(heading).font(serif(22.0, 420.0)).color(ink()).grow(1.0))
                        .child(
                            btn_round(&CLOSE, "Close systems", 34.0, |s| s.ui.atlas_tray = false),
                        ),
                )
                .child(list.max_h((panel_h - 60.0).max(150.0)).scroll(ScrollSpec { stick_bottom: false })),
        )
}

/* ---------------------------------- render -------------------------------- */

pub(super) fn render(s: &AppState, w: f32, h: f32, root: El) -> El {
    let compact = w < 760.0;
    let mut stack = root;
    if s.ui.clean {
        if let Some(card) = reading_card(s, w, h) {
            stack = stack.child(card.inert());
        }
        return stack;
    }
    // Loading / error overlays from the legacy workspace remain useful while the first frame loads.
    if let Some(message) = &s.body.error {
        stack = stack.child(
            row()
                .absolute(0.0, h * 0.45)
                .w_full()
                .justify_center()
                .gap(8.0)
                .child(text(message.clone()).font(sans(12.0, 500.0)).color(Color::srgb(0xff9b93)))
                .child(
                    el().role("button").label("Retry").focusable(true).h(32.0).px(12.0).center().radius(16.0)
                        .fill(Color::srgb(0xedb694)).child(text("Retry").font(sans(11.5, 550.0)).color(Color::srgb(0x1c1919)))
                        .on_press(|s: &mut AppState| s.body.error = None),
                ),
        );
    } else if s.body.ids.is_empty() {
        stack = stack.child(
            row()
                .absolute(0.0, h * 0.45)
                .w_full()
                .justify_center()
                .child(text("Preparing the anatomy…").font(sans(13.0, 450.0)).color(tint())),
        );
    }
    stack = stack.child(top_bar(s, w, compact));
    if compact {
        stack = stack.child(mobile_pills(s, w));
        if s.ui.sheet.is_none() {
            if let Some(card) = reading_card(s, w, h) {
                stack = stack.child(card);
            }
        }
    } else if s.body.atlas_system.is_some() {
        stack = stack.child(system_view_rail(s, w, h));
    } else if s.body.only.is_some() || s.body.selected.is_some() {
        stack = stack.child(inside_rail(s, w, h));
    } else {
        stack = stack.child(overview_rail(s, w, h));
    }
    // Labels name the composite whole body; system and structure views have their rails.
    let home = s.body.atlas_system.is_none() && s.body.only.is_none();
    if s.ui.atlas_labels && home && !s.ui.atlas_tray {
        for el_ in labels_els(s, w, h, compact) {
            stack = stack.child(el_);
        }
    }
    if !compact && s.ui.sheet.is_none() {
        if let Some(card) = reading_card(s, w, h) {
            stack = stack.child(card);
        }
    }
    if !compact && s.ui.sheet.is_none() {
        stack = stack.child(hint_el(s, w, h, compact));
    }
    stack = stack.child(zoom_controls(s, w, h, compact));
    if s.ui.sheet.is_none() {
        if let Some(tip) = hover_tip(s, w, h, compact) {
            stack = stack.child(tip);
        }
    }
    if compact && s.ui.atlas_tray {
        stack = stack.child(systems_tray(s, w, h));
    }
    stack
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_never_overlap_and_stay_in_bounds() {
        // Two phone labels beside nearby markers (Lungs, Heart) plus a far one.
        let slots = [(100.0, 80.0, 300.0), (110.0, 80.0, 305.0), (300.0, 60.0, 302.0), (100.0, 80.0, 990.0)];
        let packed = pack_labels(&slots, 90.0, 700.0, 30.0);
        assert_eq!(packed[0], Some(300.0));
        assert_eq!(packed[1], Some(330.0), "overlapping pill moves below");
        assert_eq!(packed[2], Some(302.0), "a pill beside them keeps its height");
        assert_eq!(packed[3], None, "past the bottom: dropped, not stacked over others");
        for (i, a) in packed.iter().enumerate() {
            for (j, b) in packed.iter().enumerate().skip(i + 1) {
                let (Some(ya), Some(yb)) = (a, b) else { continue };
                let (sa, sb) = (slots[i], slots[j]);
                let beside = sa.0 + sa.1 + 4.0 <= sb.0 || sb.0 + sb.1 + 4.0 <= sa.0;
                assert!(beside || (ya - yb).abs() >= 30.0, "{i} and {j} overlap");
            }
        }
    }

    #[test]
    fn labels_respect_the_top_edge() {
        assert_eq!(pack_labels(&[(0.0, 50.0, 10.0)], 72.0, 500.0, 31.0), vec![Some(72.0)]);
    }
}

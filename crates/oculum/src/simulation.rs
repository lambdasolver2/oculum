//! Case teaching films. A single seekable clock drives the camera, tissue and
//! perceived field. The independent timeline never edits the student's atlas.
use crate::{
    body, cells, eye_shader as eye,
    state::{AppState, CameraPreset, Mode, VisionScene},
    theme::*,
};
use oculum_core::library::PATIENT_CASE_ANALYSIS;
use rune::{
    Cx, El, ElementShader, LineCap, ScrollSpec, ShaderSpec, ShaderStatus, ShaderUniforms, Shape,
    Tx, canvas, col, el, row,
};
use std::{cell::Cell, time::Duration};

const CHAPTER: f32 = 8.0;
pub const DURATION: f32 = 4.0 * CHAPTER;
const DETAIL: &str = include_str!("simulation.wgsl");

#[derive(Clone, Copy, PartialEq)]
enum Mechanism {
    Embolus,
    Spasm,
    Outer,
    Pamm,
    Occipital,
    Zoster,
    Aura,
}
use Mechanism::*;
struct Film {
    id: &'static str,
    title: &'static str,
    tier: &'static str,
    mechanism: Mechanism,
    captions: [&'static str; 4],
}
const FILMS: &[Film] = &[
    Film {
        id: "amaurosis-fugax",
        title: "Retinal embolism",
        tier: "Urgent exclusion · candidate",
        mechanism: Embolus,
        captions: [
            "Follow the central retinal artery from the disc. A small embolus from an upstream artery or the heart can lodge in a retinal branch.",
            "The embolus moves with the blood and wedges in the narrowing lumen. Red cells stop reaching the downstream retina.",
            "Less oxygen means less ATP for ion pumps. Inner retinal signalling can fail before the cells die. Prompt reperfusion may restore function.",
            "One possible outcome: a dark patch in one eye clears as flow returns. Persistent blockage can cause retinal infarction. Shimmer alone does not establish this mechanism.",
        ],
    },
    Film {
        id: "retinal-vasospasm",
        title: "Retinal vasospasm",
        tier: "Candidate · diagnosis of exclusion",
        mechanism: Spasm,
        captions: [
            "Find the lower retinal arcade. Reduced flow here can disturb the upper visual field of the same eye.",
            "Smooth muscle contracts in the vessel wall. The opening narrows without a clot, reducing flow. The wall then relaxes.",
            "The oxygen overlay shows a temporary fall in inner retinal supply and recovery. No permanent tissue loss is assumed in this example.",
            "A temporary grey patch fades. A shimmer at the edge is a hypothesis, not proof of spasm. Exclude embolic and inflammatory causes first.",
        ],
    },
    Film {
        id: "azoor",
        title: "Outer retinopathy · AZOOR",
        tier: "Candidate · photopsia and fixed loss",
        mechanism: Outer,
        captions: [
            "The fundus can appear nearly normal despite dysfunction around the optic disc. The next view magnifies the photoreceptors.",
            "Rod and cone outer segments contain the light-sensitive discs. In this example their integrity deteriorates in a spreading zone.",
            "A 2D section shows shorter outer segments and patchy receptor loss. Outer retinal injury may cause photopsias even when routine imaging is unrevealing.",
            "An illustrative enlarged blind spot persists after flicker subsides. Compare the field with targeted OCT, autofluorescence and functional testing.",
        ],
    },
    Film {
        id: "pamm",
        title: "PAMM · middle retinal injury",
        tier: "Possible explanation for a fixed spot",
        mechanism: Pamm,
        captions: [
            "A small paracentral defect can arise from middle retinal ischaemia. PAMM describes an OCT pattern, not a single underlying disease.",
            "Flow falls in the deep retinal circulation. Nearby bipolar and horizontal cells receive less oxygen than they need.",
            "The middle retinal layer is injured. Acute inner nuclear layer hyperreflectivity on OCT may later give way to focal thinning.",
            "A small paracentral spot may remain. Normal scans through the symptomatic sites would weigh against repeated infarcts.",
        ],
    },
    Film {
        id: "occipital-tia",
        title: "Occipital ischaemia",
        tier: "Emergency · half-field loss",
        mechanism: Occipital,
        captions: [
            "Both eyes send the right half of the visual field to the left hemisphere. The side shown is an example, not a known detail of the case.",
            "Interruption of an artery supplying the left occipital cortex deprives the visual map of oxygen. The eyes themselves may be normal.",
            "Darkening represents loss of cortical response. The defect respects the vertical midline because one hemisphere processes the opposite half-field.",
            "The same half is missing with either eye covered. The patient woke with homonymous loss; duration and recovery are unknown. This cannot distinguish TIA from stroke.",
        ],
    },
    Film {
        id: "vzv-vasculopathy",
        title: "VZV vasculopathy",
        tier: "Urgent exclusion · after meningitis",
        mechanism: Zoster,
        captions: [
            "After varicella-zoster infection, cerebral arteries may become inflamed. This is a separate possibility for the later half-field event.",
            "Inflammation and wall remodelling can narrow the lumen and favour thrombosis. The diagram shows one possible arterial lesion.",
            "If occipital perfusion fails, visual cortex can be injured. A history of meningitis alone does not establish cerebral vasculopathy.",
            "A homonymous deficit could follow. This does not account for the entire history: the earlier episodes predated meningitis.",
        ],
    },
    Film {
        id: "migraine-aura-typical",
        title: "Migraine aura",
        tier: "Comparator · spreading symptoms",
        mechanism: Aura,
        captions: [
            "Follow the pathways to the occipital cortex. A cortical event can be mistaken for a problem in one eye.",
            "A spreading depolarisation moves across visual cortex. The bright band marks the leading edge and the darker area represents suppression behind it.",
            "The wave advances across the cortical map. Central vision occupies more cortex per degree, so the apparent border can speed up toward the periphery.",
            "A shimmering arc expands in the same hemifield of both eyes and recovers behind the front. A sudden negative half-field loss still requires emergency assessment.",
        ],
    },
];

#[derive(Default)]
pub struct Player {
    film: usize,
    pub elapsed: f32,
    pub playing: bool,
    ready: Cell<bool>,
    fast: bool,
}
impl Player {
    fn chapter(&self) -> usize {
        ((self.elapsed / CHAPTER) as usize).min(3)
    }
    fn seek(&mut self, time: f32) {
        let old = self.chapter();
        self.elapsed = time.clamp(0.0, DURATION);
        if self.chapter() != old {
            self.ready.set(false);
        }
        if self.elapsed >= DURATION {
            self.playing = false;
        }
    }
    pub fn toggle(&mut self) {
        if self.elapsed >= DURATION {
            self.seek(0.0);
        }
        self.playing = !self.playing;
    }
}
pub fn poll(s: &mut AppState, dt: f32, tx: &mut Tx) -> bool {
    let p = &mut s.simulation;
    if s.help_open || (!p.playing && p.ready.get()) {
        return false;
    }
    if p.playing && p.ready.get() {
        p.seek(p.elapsed + dt * if p.fast { 2.0 } else { 1.0 });
    }
    tx.wake_after(Duration::from_millis(if p.ready.get() { 33 } else { 120 }));
    true
}

pub fn transport(s: &AppState, w: f32) -> El {
    let p = &s.simulation;
    row()
        .h(FOOTER_H)
        .w_full()
        .px(14.0)
        .center_y()
        .gap(9.0)
        .fill(PANEL)
        .child(
            button(
                if p.elapsed >= DURATION {
                    "Replay"
                } else if p.playing {
                    "Pause"
                } else {
                    "Play"
                },
                true,
                |s| s.simulation.toggle(),
            )
            .w(74.0),
        )
        .child(button("Restart", false, |s| {
            s.simulation.seek(0.0);
            s.simulation.playing = true;
        }))
        .child(slider(
            "case-film",
            "Teaching timeline",
            p.elapsed,
            0.0,
            DURATION,
            format!("{:.1} / {DURATION:.0} s", p.elapsed),
            (w - 350.0).max(80.0),
            |s| s.simulation.elapsed,
            |s, t| {
                s.simulation.playing = false;
                s.simulation.seek(t);
            },
        ))
        .child(button(if p.fast { "2×" } else { "1×" }, false, |s| {
            s.simulation.fast = !s.simulation.fast
        }))
        .child(button("Patient case", false, |s| s.set_mode(Mode::Case)))
}

fn choose(s: &AppState, m: &Metrics) -> El {
    let mut list=col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec{stick_bottom:false})
        .padding(12.0).gap(8.0)
        .child(eyebrow("THE PATIENT · MECHANISM UNKNOWN"))
        .child(para("Choose a possibility to watch it unfold. The first three are co-equal candidates. The reported one-eye pattern is unconfirmed.",10.2,PANEL_TEXT));
    for (i, f) in FILMS.iter().enumerate() {
        if i == 0 || i == 4 {
            list = list.child(block_title(if i == 0 {
                "SHIMMER & FIXED SPOTS"
            } else {
                "HALF-FIELD EVENT"
            }));
        }
        list = list.child(crate::cells_ui::list_row(
            f.title,
            f.tier,
            if matches!(f.mechanism, Embolus | Occipital | Zoster) {
                RED
            } else {
                GOLD
            },
            s.simulation.film == i,
            move |s| {
                s.simulation.film = i;
                s.phone_sheet=0;
                s.simulation.seek(0.0);
                s.simulation.playing = true;
                if s.sound {
                    crate::picking::tick();
                }
            },
        ));
    }
    list = list.child(rule_line()).child(body::system_picker(&s.body));
    flat_panel(
        m.left_x(),
        8.,
        m.left_w,
        m.panel_h(),
        "SIMULATION",
        None,
        None,
        list,
    )
}

fn reasoning(f: &Film, m: &Metrics) -> El {
    let cause = PATIENT_CASE_ANALYSIS
        .ranked
        .iter()
        .find(|c| c.condition_id == f.id)
        .unwrap();
    let mut c=col().key(f.id).w_full().grow(1.).min_h(0.).scroll(ScrollSpec{stick_bottom:false}).padding(13.).gap(10.)
        .child(note("New or recurrent sudden visual loss requires emergency stroke and eye assessment, even if it clears.",RED))
        .child(eyebrow("WHY CONSIDER IT?"));
    for item in cause.supports {
        c = c.child(bullet(item.to_string(), GREEN));
    }
    c = c.child(eyebrow("WHAT WEIGHS AGAINST IT?"));
    for item in cause.against {
        c = c.child(bullet(item.to_string(), GOLD));
    }
    c = c
        .child(eyebrow("WHAT COULD DISTINGUISH IT?"))
        .child(para(cause.best_next_test, 10.5, PANEL_TEXT))
        .child(button("Open differential", false, |s| {
            s.set_mode(Mode::Decision)
        }));
    flat_panel(
        m.right_x(),
        8.,
        m.right_w,
        m.panel_h(),
        "CASE EVIDENCE",
        None,
        None,
        c,
    )
}

fn uniforms(values: &[f32]) -> ShaderUniforms {
    values.iter().fold(ShaderUniforms::new(), |u, &x| u.f32(x))
}

// Each shot has one moving annotation. Its anchor uses the same camera as the GPU.
struct Shot {
    source: &'static str,
    shader: ElementShader,
    label: &'static str,
    point: Option<(f32, f32)>,
}
fn shot(s: &AppState, w: f32, h: f32) -> Shot {
    let player = &s.simulation;
    let film = &FILMS[player.film];
    let kind = film.mechanism;
    let phase = player.chapter();
    let t = (player.elapsed / CHAPTER - phase as f32).clamp(0., 1.);
    let ease = t * t * (3. - 2. * t);
    let aspect = w / h;
    let brain = matches!(kind, Occipital | Zoster | Aura);
    if phase == 0 || (phase == 2 && brain) {
        let zoom = if phase == 2 {
            1.2 + 0.9 * ease
        } else if brain {
            0.87 + 0.13 * ease
        } else {
            0.94 + 0.55 * ease
        };
        let mut cfg = eye::camera_cfg(
            if brain {
                CameraPreset::Pathway
            } else {
                CameraPreset::Fundus
            },
            if brain { 0.24 * ease } else { -0.14 * ease },
            if brain { 0.0 } else { -0.09 * ease },
            0.,
            zoom,
        );
        if phase == 2 {
            cfg.target = [-31., 20., -126.];
        }
        let mut u = [0.; 36];
        u[..10].copy_from_slice(&[
            aspect,
            player.elapsed,
            cfg.yaw,
            cfg.pitch,
            cfg.dist,
            cfg.target[0],
            cfg.target[1],
            cfg.target[2],
            1. / (cfg.fov_deg.to_radians() * 0.5).tan(),
            cfg.view_mode,
        ]);
        u[12] = 2.;
        u[14] = 1.;
        u[15] = -1.;
        u[16] = -1.;
        u[19..22].copy_from_slice(&[63., 16383., 16383.]);
        u[29] = 16383.;
        if phase == 2 {
            u[23] = 3.;
            u[24] = t * 1320.;
            u[26] = (t * 5.).min(1.);
            u[27] = if kind == Aura { 0. } else { 1. };
            u[28] = 1.;
        }
        let (point, label) = if brain {
            ([-38., 22., -134.], "Left visual cortex")
        } else if kind == Outer {
            ([-4.07, 0.5, -10.14], "Optic disc")
        } else {
            ([-2.59, -1.87, -10.46], "Inferior arcade")
        };
        Shot {
            source: eye::EYE_WGSL,
            shader: ElementShader::new(eye::EYE_WGSL).uniforms(uniforms(&u)),
            label,
            point: eye::project_point(&cfg, aspect, point, w, h),
        }
    } else if phase == 2 || (kind == Outer && phase == 1) {
        let section = phase == 2 && matches!(kind, Outer | Pamm);
        let (stress, cell, label) = match kind {
            Outer => (11., 6, "Rod outer segments"),
            Pamm => (10., 13, "Bipolar cell layer"),
            _ => (2., 15, "Ganglion cells"),
        };
        let severity = match kind {
            Outer => {
                if section {
                    0.46 + 0.44 * ease
                } else {
                    0.46 * ease
                }
            }
            Pamm => ease,
            _ => 0.39 * (std::f32::consts::PI * t).sin().max(0.),
        };
        let anchor = cells::anchor_world(cells::cell_type(cell).unwrap(), s);
        // Integrate over the chapter so seeking and playback have identical flow.
        let mut blood=cells::Circulation::default();
        for n in 0..48{
            let x=(n as f32+0.5)*t/48.;
            let sev=if kind==Pamm{x*x*(3.-2.*x)}else{0.39*(std::f32::consts::PI*x).sin()};
            blood.advance(f64::from(t*CHAPTER/48.),stress as usize,sev);
        }
        let half = (176. / aspect).max(75.);
        let cfg = eye::CamCfg {
            yaw: 0.36 - 0.58 * ease,
            pitch: 0.1 + 0.14 * ease,
            dist: (430. - 65. * ease) / aspect.min(1.1),
            target: [anchor[0] * 0.55, 0., -5.],
            view_mode: 0.,
            fov_deg: 34.,
        };
        let u = [
            aspect,
            player.elapsed,
            cfg.yaw,
            cfg.pitch,
            if section { half } else { cfg.dist },
            cfg.target[0],
            0.,
            -5.,
            1. / 17_f32.to_radians().tan(),
            if section { 1. } else { 0. },
            stress,
            severity,
            if kind == Outer { 0. } else { 1. },
            0.,
            cell as f32,
            -1.,
            0.,
            0.,
            0.,
            blood.travel[0] as f32,blood.travel[1] as f32,blood.travel[2] as f32,
        ];
        let point = if section {
            Some((
                w * 0.5 + anchor[0] * h / (2. * half),
                h * 0.5 - anchor[1] * h / (2. * half),
            ))
        } else {
            eye::project_point_m(&cfg, aspect, anchor, w, h, false)
        };
        Shot {
            source: cells::CELLS_WGSL,
            shader: ElementShader::new(cells::CELLS_WGSL).uniforms(uniforms(&u)),
            label,
            point,
        }
    } else {
        let shader = ElementShader::new(DETAIL)
            .texture(&s.caches.scene_base[VisionScene::Night.idx()])
            .uniforms(uniforms(&[aspect, t, kind as u8 as f32, phase as f32]));
        let (label, x) = match kind {
            Spasm => ("Vessel wall", 0.5),
            Zoster => ("Inflamed wall", 0.5),
            Aura => ("Wave front", 0.12 + 0.76 * t),
            Pamm => ("Reduced flow", 0.5),
            _ => ("Embolus", 0.06 + 0.44 * (t / 0.43).min(1.)),
        };
        Shot {
            source: DETAIL,
            shader,
            label,
            point: (phase == 1).then_some((
                w * x,
                h * if matches!(kind, Spasm | Zoster) {
                    0.38
                } else {
                    0.5
                },
            )),
        }
    }
}

pub fn panels(s: &AppState, cx: &mut Cx<AppState>, m: &Metrics) -> (El, El, El) {
    let p = &s.simulation;
    let f = &FILMS[p.film];
    let step = p.chapter();
    let w = m.center_w;
    let h = (m.main_h - if w < 530. { 254. } else { 212. }).max(120.);
    let scene = shot(s, w, h);
    let status = cx.shader_status(&ShaderSpec::new(scene.source));
    p.ready.set(status == ShaderStatus::Ready);
    let mut image = el()
        .size(w, h)
        .fill(STAGE)
        .radius(15.)
        .clip_rounded(15.)
        .child(eye::raster_layer(scene.shader,w,h,
            if !p.playing || scene.source==DETAIL {f32::INFINITY}
            else if scene.source==cells::CELLS_WGSL {200_000.}else{360_000.}).key("case-shot"));
    if !p.ready.get() {
        image = image.child(
            row()
                .absolute(0., h * 0.45)
                .w(w)
                .justify_center()
                .child(txt(
                    if status == ShaderStatus::Failed {
                        "View unavailable · choose another chapter"
                    } else {
                        "Preparing this view…"
                    },
                    12.,
                    600.,
                    GOLD,
                )),
        );
    } else if let Some((x, y)) = scene.point {
        let r = 9. + 3. * (p.elapsed * 4.).sin();
        let end = if x > w * 0.5 { 16. } else { w - 174. };
        let line = Shape::new()
            .line([x, y], [end + 76., 44.], 1.6, LineCap::Round, GOLD)
            .rounded_rect([x - r, y - r, 2. * r, 2. * r], r, GOLD.alpha(0.34))
            .rounded_rect([x - 3., y - 3., 6., 6.], 3., GOLD);
        image = image.child(canvas(line).absolute(0., 0.).size(w, h)).child(
            el().absolute(end, 16.)
                .w(158.)
                .h(30.)
                .center()
                .fill(BG.alpha(0.93))
                .radius(9.)
                .child(txt(scene.label, 10.5, 650., GOLD)),
        );
    }
    let mut chapters = row().gap(5.).w_full().flex_wrap();
    for (i, title) in [
        "1 · Site",
        "2 · Trigger",
        "3 · Injury / signal",
        "4 · Perception",
    ]
    .iter()
    .enumerate()
    {
        chapters = chapters.child(button(*title, i == step, move |s| {
            s.simulation.seek(i as f32 * CHAPTER)
        }));
    }
    let stage = el().w_full().h_full().fill(BG).child(
        col()
            .absolute(m.center_x, 12.)
            .w(w)
            .gap(9.)
            .child(eyebrow(
                "PATIENT CASE  /  ILLUSTRATIVE MODEL · TIME COMPRESSED",
            ))
            .child(section_title(f.title))
            .child(chapters)
            .child(image)
            .child(
                col()
                    .w_full()
                    .gap(6.)
                    .padding(12.)
                    .radius(12.)
                    .fill(PANEL)
                    .child(eyebrow(if step == 3 {
                        "POSSIBLE EXPERIENCE · NOT A RECORDED FIELD"
                    } else {
                        f.tier
                    }))
                    .child(para(f.captions[step], 11.6, TEXT)),
            ),
    );
    (choose(s, m), stage, reasoning(f, m))
}

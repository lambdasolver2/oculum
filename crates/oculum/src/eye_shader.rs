//! Uniform packing, camera presets and label projection for the procedural eye shader.

use oculum_core::STRUCTURES;
use oculum_vision::{AuraMode, ScenarioId, clamp, smoothstep, vasospasm_envelope};
use rune::{ElementShader, ShaderUniforms};

use crate::state::{AppState, CameraPreset, pupil_radius_for_light};

pub const EYE_WGSL: &str = include_str!("eye.wgsl");

#[derive(Clone, Copy, Debug)]
pub struct CamCfg {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: [f32; 3],
    pub view_mode: f32,
    pub fov_deg: f32,
}

pub fn camera_cfg(
    preset: CameraPreset,
    orbit_yaw: f32,
    orbit_pitch: f32,
    explode: f32,
    zoom: f32,
) -> CamCfg {
    let (by, bp, dist, target, mode, fov) = match preset {
        CameraPreset::Home => (0.35, 0.10, 58.0, [0.0, -0.20, -1.0], 0.0, 34.0),
        CameraPreset::Anterior => (0.04, 0.03, 52.0, [0.0, 0.0, 0.6], 0.0, 36.0),
        CameraPreset::Lateral => (1.42, 0.06, 56.0, [0.0, 0.0, -1.0], 0.0, 36.0),
        CameraPreset::Cutaway => (0.78, 0.22, 50.0, [0.0, 0.0, 0.0], 0.0, 36.0),
        CameraPreset::Fundus => (0.0, 0.0, 0.0, [0.0, 0.0, 0.0], 1.0, 55.0),
        CameraPreset::OpticNerve => (2.52, 0.14, 62.0, [0.0, 0.0, -7.0], 0.0, 36.0),
        CameraPreset::Orbit => (0.95, 0.24, 92.0, [0.0, -1.5, -9.0], 0.0, 37.0),
        CameraPreset::Pathway => (0.34, 0.36, 132.0, [0.0, -0.5, -34.0], 2.0, 42.0),
    };
    let zoom = zoom.clamp(0.45, 2.6);
    if mode > 0.5 && mode < 1.5 {
        // Inside the vitreous there is no camera distance to dolly; zoom narrows the fundus FOV.
        CamCfg {
            yaw: (by + orbit_yaw).clamp(-0.75, 0.75),
            pitch: (bp + orbit_pitch).clamp(-0.55, 0.55),
            dist,
            target,
            view_mode: mode,
            fov_deg: fov / zoom,
        }
    } else {
        // Exploding an anterior segment forward along +Z needs a wider, slightly forward-aimed view.
        // Zoom is a perspective dolly (wheel / pinch), shared by labels and picking.
        let ex = explode.clamp(0.0, 1.0);
        CamCfg {
            yaw: by + orbit_yaw,
            pitch: (bp + orbit_pitch).clamp(-1.25, 1.25),
            dist: (dist + ex * 27.0) / zoom,
            target: [target[0], target[1], target[2] + ex * 7.5],
            view_mode: mode,
            fov_deg: fov,
        }
    }
}

pub fn scenario_env(state: &AppState) -> f32 {
    let t = state.scenario_t;
    match state.scenario_id {
        ScenarioId::Healthy => 0.0,
        ScenarioId::Baseline => 0.55,
        ScenarioId::Vasospasm => vasospasm_envelope(t, 600.0) as f32,
        ScenarioId::MigraineAura => {
            if state.aura_mode == AuraMode::Tia {
                1.0
            } else {
                let t_min = t / 60.0;
                let env = smoothstep(clamp(t_min / 2.5, 0.0, 1.0))
                    * (1.0 - smoothstep(clamp((t_min - 32.0) / 8.0, 0.0, 1.0)));
                env as f32
            }
        }
        ScenarioId::Susac => 0.85,
        ScenarioId::Vzv => 0.92,
        ScenarioId::Immune => 0.75,
        ScenarioId::Mitochondrial => {
            let hours = t / 3600.0;
            (0.35 + 0.5 * smoothstep(clamp((hours - 6.0) / 14.0, 0.0, 1.0))) as f32
        }
        ScenarioId::Infectious => 1.0,
    }
}

pub fn scenario_index(id: ScenarioId) -> f32 {
    match id {
        ScenarioId::Healthy => 0.0,
        ScenarioId::Baseline => 1.0,
        ScenarioId::Vasospasm => 2.0,
        ScenarioId::MigraineAura => 3.0,
        ScenarioId::Susac => 4.0,
        ScenarioId::Vzv => 5.0,
        ScenarioId::Immune => 6.0,
        ScenarioId::Mitochondrial => 7.0,
        ScenarioId::Infectious => 8.0,
    }
}

fn struct_index(id: &str) -> i32 {
    STRUCTURES
        .iter()
        .position(|s| s.id == id)
        .map_or(-1, |i| i as i32)
}

pub fn eye_shader(state: &AppState, aspect: f32) -> ElementShader {
    let cfg = camera_cfg(
        state.camera,
        state.orbit_yaw,
        state.orbit_pitch,
        state.explode,
        state.zoom,
    );
    let fovs = 1.0 / (cfg.fov_deg.to_radians() * 0.5).tan();
    let mut systems_mask: u32 = 0;
    for (i, v) in state.system_visible.iter().enumerate() {
        if *v {
            systems_mask |= 1 << i;
        }
    }
    let mut lo: u32 = 0;
    let mut hi: u32 = 0;
    let mut extra: u32 = 0;
    for (idx, st) in STRUCTURES.iter().enumerate() {
        let sys_ok = state.system_visible[st.system as usize];
        let hidden = state.hidden.contains(&st.id);
        let mut vis = sys_ok && !hidden;
        if state.isolate {
            vis = state.selected == Some(st.id);
        }
        if vis {
            if idx < 14 {
                lo |= 1 << idx;
            } else if idx < 28 {
                hi |= 1 << (idx - 14);
            } else {
                extra |= 1 << (idx - 28);
            }
        }
    }
    let selected = state.selected.map_or(-1.0, |id| struct_index(id) as f32);
    let hovered = state.hovered.map_or(-1.0, |id| struct_index(id) as f32);
    let floats: [f32; 30] = [
        aspect.max(0.2),
        state.shader_time,
        cfg.yaw,
        cfg.pitch,
        cfg.dist,
        cfg.target[0],
        cfg.target[1],
        cfg.target[2],
        fovs,
        cfg.view_mode,
        state.cutaway,
        state.explode,
        pupil_radius_for_light(state.light),
        state.accommodation,
        state.flow,
        selected,
        hovered,
        if state.ray_tracing { 1.0 } else { 0.0 },
        state.quality.value(),
        systems_mask as f32,
        (lo & 0x3fff) as f32,
        (hi & 0x3fff) as f32,
        if state.isolate { 1.0 } else { 0.0 },
        scenario_index(state.scenario_id),
        state.scenario_t as f32,
        match state.scenario_eye {
            oculum_vision::MonocularEye::OD => 0.0,
            oculum_vision::MonocularEye::OS => 1.0,
        },
        scenario_env(state),
        if state.aura_mode == AuraMode::Tia { 1.0 } else { 0.0 },
        // 28: affected visual-field side (+1 right hemifield loss -> left V1, -1 left -> right V1).
        if state.aura_side == oculum_vision::Side::Right { 1.0 } else { -1.0 },
        // 29: visibility bits for structures 28+ (short ciliary nerves).
        (extra & 0x3fff) as f32,
    ];
    let mut u = ShaderUniforms::new();
    for v in floats {
        u = u.f32(v);
    }
    ElementShader::new(EYE_WGSL).uniforms(u)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-6);
    scale(a, 1.0 / l)
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn project_point(cfg: &CamCfg, aspect: f32, p: [f32; 3], w: f32, h: f32) -> Option<(f32, f32)> {
    if (cfg.view_mode - 1.0).abs() < 0.5 {
        return None;
    }
    let fovs = 1.0 / (cfg.fov_deg.to_radians() * 0.5).tan();
    let dir = [
        cfg.yaw.sin() * cfg.pitch.cos(),
        cfg.pitch.sin(),
        cfg.yaw.cos() * cfg.pitch.cos(),
    ];
    let ro = add(cfg.target, scale(dir, cfg.dist));
    let fwd = norm(sub(cfg.target, ro));
    let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
    let up = cross(right, fwd);
    let v = sub(p, ro);
    let z = dot(v, fwd);
    if z <= 0.2 {
        return None;
    }
    let nx = dot(v, right) / (z * fovs * aspect);
    let ny = dot(v, up) / (z * fovs);
    let u = (nx + 1.0) * 0.5;
    let vv = (1.0 - ny) * 0.5;
    if !(-0.08..=1.08).contains(&u) || !(-0.08..=1.08).contains(&vv) {
        return None;
    }
    Some((u * w, vv * h))
}

fn tag_points(p: [f32; 3], ex: f32) -> [f32; 3] {
    [p[0], p[1], p[2] + ex * 8.5]
}

pub fn anchor_for(id: &str, explode: f32) -> Option<[f32; 3]> {
    // Some anchors follow the exploded anterior segment so labels stay attached to their geometry.
    let p = match id {
        "sclera" => [-8.3, 6.3, 2.0],
        "cornea" => tag_points([0.0, 2.8, 12.2], explode * 1.76),
        "tear-film" => tag_points([2.0, 4.0, 12.4], explode * 2.1),
        "limbus" => [4.2, 4.2, 10.0],
        "anterior-chamber" => [2.8, 2.6, 10.7],
        "iris" => tag_points([3.0, 1.6, 9.2], explode),
        "pupil" => tag_points([0.0, -0.2, 9.3], explode),
        "lens" => tag_points([0.0, 0.0, 6.45], explode * 0.54),
        "ciliary-body" => tag_points([4.2, 3.6, 8.15], explode * 0.26),
        "zonules" => tag_points([3.5, 3.0, 7.2], explode * 0.38),
        "aqueous" => [1.5, 2.2, 10.4],
        "vitreous" => [0.0, 1.5, 0.0],
        "retina" => [5.2, -4.5, -8.3],
        "macula" => [1.6, 0.6, -10.3],
        "fovea" => [0.0, 0.0, -10.9],
        "rpe" => [-5.6, -4.2, -8.7],
        "choroid" => [6.9, -3.2, -7.6],
        "optic-disc" => [-3.9, 0.2, -9.8],
        "optic-nerve" => [-4.5, 0.4, -17.5],
        "retinal-arteries" => [4.4, 4.2, -8.2],
        "retinal-veins" => [-1.8, 5.8, -7.8],
        "central-retinal-vessels" => [-4.3, 0.4, -13.0],
        "posterior-ciliary-arteries" => [-5.0, 2.6, -8.2],
        "vortex-veins" => [8.6, 8.4, -1.0],
        "episcleral-vessels" => [7.2, 5.2, 7.2],
        "extraocular-muscles" => [5.6, 10.6, -5.5],
        "visual-pathway" => [0.5, 0.5, -40.0],
        "v1" => [8.2, 4.2, -68.0],
        "short-ciliary-nerves" => [-6.1, 1.5, -15.5],
        _ => return None,
    };
    Some(p)
}

/// Pick the visible structure whose projected anchor is closest to the click.
pub fn pick_structure(state: &AppState, aspect: f32, w: f32, h: f32, x: f32, y: f32) -> Option<&'static str> {
    let cfg = camera_cfg(
        state.camera,
        state.orbit_yaw,
        state.orbit_pitch,
        state.explode,
        state.zoom,
    );
    if (cfg.view_mode - 1.0).abs() < 0.5 {
        return None;
    }
    let mut best: Option<(&'static str, f32)> = None;
    for st in STRUCTURES {
        if !st.pickable || !state.structure_visible(st.id) {
            continue;
        }
        let Some(anchor) = anchor_for(st.id, state.explode) else { continue };
        let Some((px, py)) = project_point(&cfg, aspect, anchor, w, h) else { continue };
        let d = (px - x).hypot(py - y);
        if d < 30.0 && best.is_none_or(|(_, bd)| d < bd) {
            best = Some((st.id, d));
        }
    }
    best.map(|(id, _)| id)
}

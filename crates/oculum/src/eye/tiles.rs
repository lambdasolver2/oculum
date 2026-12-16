//! Independent single-flight preview and model queues. Cold model compilation
//! must not own the preview's device, readback buffer or completion mailbox.
use crate::{
    eye::{self, EYE_WGSL, PREVIEW_WGSL},
    state::{AppState, CameraPreset, Mode, RenderStyle},
};
use rune::{Cx, El, Pixels, ShaderStatus, Tx, el};
use std::{
    cell::{Cell, RefCell},
    time::Duration,
};
use wasm_bindgen_futures::spawn_local;
use wgpu::*;

const CAPACITY: u32 = 512 * 1024;
const MODEL: usize = 0;
const PREVIEW: usize = 1;
#[derive(Clone, Copy, PartialEq)]
struct Scene {
    camera: CameraPreset,
    params: [f32; 36],
    w: u32,
    h: u32,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Quality {
    Preview,
    Moving,
    Still,
}
impl Quality {
    fn lane(self) -> usize {
        (self == Self::Preview) as usize
    }

    fn class(self, camera: CameraPreset) -> usize {
        if self == Self::Preview {
            0
        } else if camera == CameraPreset::Fundus {
            1
        } else {
            2
        }
    }
}
struct Frame {
    scene: Scene,
    quality: Quality,
    w: u32,
    h: u32,
    rgba: Vec<u8>,
    started: f64,
    strip: f32,
}
#[derive(Default)]
struct View {
    image: Pixels,
    spare: Vec<u8>,
    frame: Option<Frame>,
    hover: i32,
    requested: Option<Scene>,
    settle: i64,
    busy: [bool; 2],
    failed: [bool; 2],
    moving: bool,
    adjusting: bool,
    budgets: [Option<f32>; 3],
}
thread_local! {
    static VIEW:RefCell<View>=RefCell::new(View::default());
    static GPU: [Cell<Option<Renderer>>;2] = const { [const { Cell::new(None) }; 2] };
    static READY: [Cell<Option<Result<Option<Frame>,String>>>;2] = const { [const { Cell::new(None) }; 2] };
}
fn params(s: &AppState, aspect: f32) -> [f32; 36] {
    let mut p = eye::params(s, aspect, 0);
    p[16] = -1.; // Hover is composited from the completed ID plane.
    p[1] = (p[1] * 12.).floor() / 12.;
    if !s.slicer_3d {
        p[32..34].fill(0.);
    }
    p
}

impl Frame {
    fn wanted(&self, v: &View) -> bool {
        let Some(scene) = v.requested else {
            return false;
        };
        if scene == self.scene {
            return true;
        }
        // Continuous motion can outrun readback. Permit a recent camera/time
        // or active slider sample, never a different camera, mask or style.
        let a = self.scene.params;
        let b = scene.params;
        v.moving
            && self.quality != Quality::Still
            && self.started > 0.
            && crate::perf::now() - self.started < 100.
            && self.scene.camera == scene.camera
            && self.scene.w == scene.w
            && self.scene.h == scene.h
            && a[0] == b[0]
            && a[9] == b[9]
            && (v.adjusting || (a[10..15] == b[10..15] && a[33] == b[33]))
            && a[15..24] == b[15..24]
            && a[25] == b[25]
            && a[27..33] == b[27..33]
            && a[34..] == b[34..]
    }
}

pub fn pick(x: f32, y: f32) -> Option<i32> {
    VIEW.with_borrow(|v| {
        let frame = v.frame.as_ref()?;
        if !frame.wanted(v) || !(0.0..1.0).contains(&x) || !(0.0..1.0).contains(&y) {
            return None;
        }
        let u = ((x * frame.w as f32) as u32).min(frame.w - 1);
        let t = ((y * frame.h as f32) as u32).min(frame.h - 1);
        Some(frame.rgba[((t * frame.w + u) * 4 + 3) as usize] as i32 - 1)
    })
}
impl View {
    fn present(&mut self, hover: i32) {
        let Some(f) = &self.frame else { return };
        let mut pixels = std::mem::take(&mut self.spare);
        pixels.clear();
        pixels.reserve(f.rgba.len());
        let id = (hover + 1) as u8;
        for mut pixel in f.rgba.as_chunks::<4>().0.iter().copied() {
            if id != 0 && pixel[3] == id {
                for (value, tint) in pixel.iter_mut().zip([255u16, 201, 87]) {
                    *value = ((u16::from(*value) * 2 + tint) / 3) as u8;
                }
            }
            pixel[3] = 255;
            pixels.extend_from_slice(&pixel);
        }
        self.spare = self.image.replace(f.w, f.h, pixels);
        self.hover = hover;
    }
}
pub fn surface(
    s: &AppState,
    cx: &mut Cx<AppState>,
    w: f32,
    h: f32,
    aspect: f32,
) -> (El, ShaderStatus) {
    let params = params(s, aspect);
    let hover = s
        .hovered
        .and_then(|id| oculum_core::STRUCTURES.iter().position(|st| st.id == id))
        .map_or(-1, |i| i as i32);
    let scene = Scene {
        camera: s.camera,
        params,
        w: w.ceil().max(1.) as u32,
        h: h.ceil().max(1.) as u32,
    };
    VIEW.with_borrow_mut(|v| {
        let now = cx.unix_ms();
        v.moving = s.pointer_drag || s.auto_rotate || s.scenario_playing || s.slider_active;
        v.adjusting = s.slider_active;
        if v.requested != Some(scene) {
            v.requested = Some(scene);
            v.settle = now + 190;
        }
        if v.hover != hover {
            v.present(hover);
        }
        {
            let current = v.frame.as_ref().filter(|f| f.scene == scene);
            let intact = s.style == RenderStyle::Realistic
                && !s.slicer_3d
                && !s.isolate_active()
                && s.cutaway == 0.
                && s.explode == 0.
                && s.hidden.is_empty()
                && s.system_visible.iter().all(|on| *on)
                && matches!(
                    s.camera,
                    CameraPreset::Home | CameraPreset::Anterior | CameraPreset::Lateral
                );
            let cold = v.budgets[2].is_none();
            let quality = if current.is_none() {
                Some(
                    if intact
                        && !v.failed[PREVIEW]
                        && (s.draft_kind() == 2
                            || v.frame.is_none()
                            || cold && (v.busy[MODEL] || !s.scenario_playing)
                            || v.failed[MODEL])
                    {
                        Quality::Preview
                    } else {
                        Quality::Moving
                    },
                )
            } else if current.is_some_and(|f| f.quality != Quality::Still) && !v.moving {
                if now >= v.settle {
                    // Give a cold model a small first dispatch before starting
                    // a potentially long supersampled refinement.
                    Some(
                        if current.is_some_and(|f| f.quality == Quality::Preview) && cold {
                            Quality::Moving
                        } else {
                            Quality::Still
                        },
                    )
                } else {
                    cx.wake_at_unix(v.settle);
                    None
                }
            } else {
                None
            };
            if let Some(quality) = quality {
                let lane = quality.lane();
                if !v.busy[lane] && !v.failed[lane] {
                    let class = quality.class(s.camera);
                    let budget = match quality {
                        Quality::Still if params[18] == 0. => 480_000.,
                        Quality::Still => 2_400_000.,
                        _ => v.budgets[class].unwrap_or([240_000., 125_000., 48_000.][class]),
                    };
                    let scale = (budget / (w * h).max(1.)).sqrt().min(1.);
                    let w = (w * scale).ceil().max(1.) as u32;
                    let h = (h * scale).ceil().max(1.) as u32;
                    let strip = match quality {
                        Quality::Still if params[17] > 0. || params[18] > 1. => 8192.,
                        Quality::Still => 32768.,
                        _ => budget,
                    };
                    v.busy[lane] = true;
                    spawn_local(async move {
                        let result = begin(Frame {
                            scene,
                            quality,
                            w,
                            h,
                            rgba: Vec::with_capacity((w * h * 4) as usize),
                            started: 0.,
                            strip,
                        })
                        .await;
                        if let Err(e) = result {
                            READY.with(|r| r[lane].set(Some(Err(e))));
                        }
                    });
                }
            }
        }
        if v.busy.contains(&true) {
            cx.wake_at_unix(now + 12);
        }
        let layer = el().absolute(0., 0.).size(w, h);
        if v.failed[MODEL] && v.frame.as_ref().is_none_or(|f| f.scene != scene) && !v.busy[PREVIEW]
        {
            (layer, ShaderStatus::Failed)
        } else if v
            .frame
            .as_ref()
            .is_some_and(|f| f.scene.camera == scene.camera)
        {
            (layer.pixels(&v.image), ShaderStatus::Ready)
        } else {
            (layer, ShaderStatus::Pending)
        }
    })
}
pub fn poll(s: &AppState, tx: &mut Tx) -> bool {
    let active = s.mode == Mode::Atlas
        && !s.body.active
        && !s.micro
        && s.mri.is_none()
        && s.camera != CameraPreset::Section;
    VIEW.with_borrow_mut(|v| {
        if !active {
            v.requested = None;
        }
        let mut changed = false;
        for lane in [PREVIEW, MODEL] {
            if !v.busy[lane] {
                continue;
            }
            let Some(result) = READY.with(|r| r[lane].take()) else {
                if active {
                    tx.wake_after(Duration::from_millis(12));
                }
                continue;
            };
            v.busy[lane] = false;
            changed = true;
            match result {
                Ok(Some(f)) if active && f.wanted(v) && f.scene.camera == s.camera => {
                    // Input can change before Rune calls surface again.
                    if v.requested
                        .is_some_and(|r| r.params == params(s, r.params[0]))
                        && !v.frame.as_ref().is_some_and(|old| {
                            (old.scene == f.scene && old.quality >= f.quality)
                                || (Some(old.scene) == v.requested && f.scene != old.scene)
                                || (old.started > f.started && Some(f.scene) != v.requested)
                        })
                    {
                        let start = f.started;
                        let label = match f.quality {
                            Quality::Preview => "eye-preview",
                            Quality::Moving => "eye-moving",
                            Quality::Still => "eye-still",
                        };
                        v.frame = Some(f);
                        v.present(v.hover);
                        crate::perf::mark(label, crate::perf::now() - start);
                    }
                }
                Err(message) => {
                    web_sys::console::error_1(&message.into());
                    v.failed[lane] = true;
                }
                _ => {}
            }
        }
        active && changed
    })
}
struct Renderer {
    dev: Device,
    q: Queue,
    params: Buffer,
    output: Buffer,
    read: Buffer,
    pipeline: ComputePipeline,
    bind: BindGroup,
}
async fn begin(frame: Frame) -> Result<(), String> {
    let lane = frame.quality.lane();
    let gpu = if let Some(gpu) = GPU.with(|g| g[lane].take()) {
        gpu
    } else {
        let cold = crate::perf::now();
        let mut desc = InstanceDescriptor::new_without_display_handle();
        desc.backends = Backends::BROWSER_WEBGPU;
        let a = Instance::new(desc)
            .request_adapter(&Default::default())
            .await
            .map_err(|e| e.to_string())?;
        let (dev, q) = a
            .request_device(&DeviceDescriptor::default())
            .await
            .map_err(|e| e.to_string())?;
        let buffer = |size, usage| {
            dev.create_buffer(&BufferDescriptor {
                label: None,
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let bytes = u64::from(CAPACITY) * 4;
        let params = buffer(160, BufferUsages::STORAGE | BufferUsages::COPY_DST);
        let output = buffer(bytes, BufferUsages::STORAGE | BufferUsages::COPY_SRC);
        let read = buffer(bytes, BufferUsages::MAP_READ | BufferUsages::COPY_DST);
        let preview = lane == PREVIEW;
        let scope = dev.push_error_scope(ErrorFilter::Validation);
        let src = if preview { PREVIEW_WGSL } else { EYE_WGSL };
        let module = dev.create_shader_module(ShaderModuleDescriptor {
            label: Some("Eye tiles"),
            source: ShaderSource::Wgsl(crate::picking::shader::tiles(src, preview).into()),
        });
        let pipe = dev.create_compute_pipeline(&ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: Some("render_tile"),
            compilation_options: Default::default(),
            cache: None,
        });
        if let Some(err) = scope.pop().await {
            return Err(err.to_string());
        }
        let bind = dev.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: params.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        crate::perf::mark(
            if preview {
                "eye-preview-setup"
            } else {
                "eye-model-setup"
            },
            crate::perf::now() - cold,
        );
        Renderer {
            dev,
            q,
            params,
            output,
            read,
            pipeline: pipe,
            bind,
        }
    };
    gpu.next(frame);
    Ok(())
}
impl Renderer {
    fn next(self, mut frame: Frame) {
        let lane = frame.quality.lane();
        let y = frame.rgba.len() as u32 / (4 * frame.w);
        let cancelled = !VIEW.with_borrow(|v| frame.wanted(v));
        if cancelled || y == frame.h {
            GPU.with(|g| g[lane].set(Some(self)));
            READY.with(|r| r[lane].set(Some(Ok((!cancelled).then_some(frame)))));
            return;
        }
        let start = crate::perf::now();
        if y == 0 {
            frame.started = start;
        }
        let mut p = frame.scene.params;
        if frame.quality == Quality::Moving {
            p[18] = -2.;
            p[17] = 0.;
        }
        let pixels = if frame.quality == Quality::Still {
            frame.strip as u32
        } else {
            CAPACITY
        };
        let rows = (pixels / frame.w).max(1).min(frame.h - y);
        let bytes = u64::from(rows * frame.w) * 4;
        let params: Vec<_> = p
            .into_iter()
            .chain([frame.w as f32, frame.h as f32, y as f32, rows as f32])
            .flat_map(f32::to_le_bytes)
            .collect();
        self.q.write_buffer(&self.params, 0, &params);
        let mut enc = self.dev.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.dispatch_workgroups(frame.w.div_ceil(8), rows.div_ceil(8), 1);
        }
        enc.copy_buffer_to_buffer(&self.output, 0, &self.read, 0, bytes);
        self.q.submit([enc.finish()]);
        self.read
            .clone()
            .map_async(MapMode::Read, ..bytes, move |result| {
                if result.is_err() {
                    READY.with(|r| r[lane].set(Some(Err("GPU readback failed".into()))));
                    return;
                }
                {
                    let Ok(data) = self.read.get_mapped_range(..bytes) else {
                        READY.with(|r| r[lane].set(Some(Err("GPU mapping failed".into()))));
                        return;
                    };
                    frame.rgba.extend_from_slice(&data);
                }
                self.read.unmap();
                // Measure submission through map/copy, excluding pipeline setup.
                // Bound changes so a single delayed callback cannot ruin quality.
                let ms = (crate::perf::now() - start).max(1.) as f32;
                if frame.quality == Quality::Still {
                    frame.strip = (frame.strip * (12. / ms).clamp(0.5, 1.5)).clamp(4096., 131072.);
                } else {
                    let class = frame.quality.class(frame.scene.camera);
                    let count = (frame.w * frame.h) as f32;
                    let target = [16., 24., 28.][class];
                    // A fixed raster size lets Rune reuse its atlas slot.
                    let ratio = target / ms;
                    if (0.9..=1.1).contains(&ratio) {
                        VIEW.with_borrow_mut(|v| {
                            v.budgets[class].get_or_insert(count);
                        });
                    } else {
                        let next = count * ratio.clamp(0.45, 1.25);
                        let budget = next.clamp(
                            [48000., 24000., 12000.][class],
                            [480000., 430000., 105000.][class],
                        );
                        VIEW.with_borrow_mut(|v| v.budgets[class] = Some(budget));
                    }
                }
                self.next(frame);
            });
    }
}

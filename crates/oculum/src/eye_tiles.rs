//! The UI only presents completed frames. A bounded, single-flight GPU job
//! yields after every strip, with a one-slot mailbox for the latest camera.
use crate::{
    eye_shader::{self, EYE_WGSL, PREVIEW_WGSL},
    state::{AppState, CameraPreset, Mode, RenderStyle},
};
use rune::{Cx, El, Pixels, ShaderStatus, Tx, el};
use std::{
    cell::{Cell, RefCell},
    time::Duration,
};
use wasm_bindgen_futures::spawn_local;
use wgpu::*;

const CAPACITY: u32 = 96 * 1024;
#[derive(Clone, Copy, PartialEq)]
struct Scene {
    params: [f32; 36],
    w: u32,
    h: u32,
}
#[derive(Clone, Copy, PartialEq)]
enum Quality {
    Preview,
    Moving,
    Still,
}
struct Frame {
    scene: Scene,
    quality: Quality,
    w: u32,
    h: u32,
    rgba: Vec<u8>,
}
#[derive(Default)]
struct View {
    image: Pixels,
    frame: Option<Frame>,
    hover: i32,
    requested: Option<Scene>,
    settle: i64,
    busy: bool,
    failed: bool,
}
thread_local! {
    static VIEW:RefCell<View>=RefCell::new(View::default());
    static GPU:Cell<Option<Renderer>>=const{Cell::new(None)};
    static READY:Cell<Option<Result<Option<Frame>,String>>>=const{Cell::new(None)};
}
pub fn pick(x: f32, y: f32) -> Option<i32> {
    VIEW.with_borrow(|v| {
        let frame = v.frame.as_ref()?;
        let u = ((x * frame.w as f32) as u32).min(frame.w - 1);
        let t = ((y * frame.h as f32) as u32).min(frame.h - 1);
        Some(frame.rgba[((t * frame.w + u) * 4 + 3) as usize] as i32 - 1)
    })
}
impl View {
    fn present(&mut self, hover: i32) {
        let Some(f) = &self.frame else { return };
        let mut pixels = f.rgba.clone();
        let id = (hover + 1) as u8;
        for pixel in pixels.chunks_exact_mut(4) {
            if id != 0 && pixel[3] == id {
                for (value, tint) in pixel.iter_mut().zip([255u16, 201, 87]) {
                    *value = ((u16::from(*value) * 2 + tint) / 3) as u8;
                }
            }
            pixel[3] = 255;
        }
        self.image.set(f.w, f.h, pixels);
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
    let mut params = eye_shader::params(s, aspect, 0);
    let hover = params[16] as i32;
    params[16] = -1.;
    if s.auto_rotate || s.scenario_playing {
        params[1] = (params[1] * 12.).floor() / 12.;
    }
    let scene = Scene {
        params,
        w: w.ceil().max(1.) as u32,
        h: h.ceil().max(1.) as u32,
    };
    VIEW.with_borrow_mut(|v| {
        let now = cx.unix_ms();
        if v.requested != Some(scene) {
            v.requested = Some(scene);
            v.settle = now + 190;
        }
        if v.hover != hover {
            v.present(hover);
        }
        if !v.busy && !v.failed {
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
            let quality = if current.is_none() {
                Some(if intact && (v.frame.is_none() || s.draft_kind() == 2) {
                    Quality::Preview
                } else {
                    Quality::Moving
                })
            } else if current.is_some_and(|f| f.quality != Quality::Still)
                && !s.pointer_drag
                && !s.auto_rotate
                && !s.scenario_playing
            {
                if now >= v.settle {
                    Some(Quality::Still)
                } else {
                    cx.wake_at_unix(v.settle);
                    None
                }
            } else {
                None
            };
            if let Some(quality) = quality {
                let budget = match quality {
                    Quality::Preview => 480_000.,
                    Quality::Moving if s.camera == CameraPreset::Fundus => 430_000.,
                    Quality::Moving => 105_000.,
                    Quality::Still if params[18] == 0. => 480_000.,
                    Quality::Still => 2_400_000.,
                };
                let scale = (budget / (w * h).max(1.)).sqrt().min(1.);
                let (w, h) = (
                    (w * scale).ceil().max(1.) as u32,
                    (h * scale).ceil().max(1.) as u32,
                );
                v.busy = true;
                spawn_local(async move {
                    let result = begin(Frame {
                        scene,
                        quality,
                        w,
                        h,
                        rgba: Vec::with_capacity((w * h * 4) as usize),
                    })
                    .await;
                    if let Err(e) = result {
                        READY.set(Some(Err(e)));
                    }
                });
            }
        }
        if v.busy {
            cx.wake_at_unix(now + 16);
        }
        let layer = el().absolute(0., 0.).size(w, h);
        if v.failed {
            (layer, ShaderStatus::Failed)
        } else if v.frame.is_some() {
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
        if !v.busy {
            return false;
        }
        let Some(result) = READY.take() else {
            if active {
                tx.wake_after(Duration::from_millis(12));
            }
            return false;
        };
        v.busy = false;
        match result {
            Ok(Some(f))
                if active && (f.quality != Quality::Still || v.requested == Some(f.scene)) =>
            {
                v.frame = Some(f);
                v.present(v.hover);
            }
            Err(message) => {
                web_sys::console::error_1(&message.into());
                v.failed = true;
            }
            _ => {}
        }
        active
    })
}
struct Renderer {
    dev: Device,
    q: Queue,
    params: Buffer,
    output: Buffer,
    read: Buffer,
    pipes: [Option<(ComputePipeline, BindGroup)>; 2],
}
async fn begin(frame: Frame) -> Result<(), String> {
    let mut gpu = if let Some(gpu) = GPU.take() {
        gpu
    } else {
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
        Renderer {
            params: buffer(160, BufferUsages::STORAGE | BufferUsages::COPY_DST),
            output: buffer(bytes, BufferUsages::STORAGE | BufferUsages::COPY_SRC),
            read: buffer(bytes, BufferUsages::MAP_READ | BufferUsages::COPY_DST),
            dev,
            q,
            pipes: [None, None],
        }
    };
    let preview = frame.quality == Quality::Preview;
    if gpu.pipes[preview as usize].is_none() {
        let scope = gpu.dev.push_error_scope(ErrorFilter::Validation);
        let src = if preview { PREVIEW_WGSL } else { EYE_WGSL };
        let module = gpu.dev.create_shader_module(ShaderModuleDescriptor {
            label: Some("Eye tiles"),
            source: ShaderSource::Wgsl(crate::pick_shader::tiles(src, preview).into()),
        });
        let pipe = gpu.dev.create_compute_pipeline(&ComputePipelineDescriptor {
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
        let bind = gpu.dev.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: gpu.params.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: gpu.output.as_entire_binding(),
                },
            ],
        });
        gpu.pipes[preview as usize] = Some((pipe, bind));
    }
    gpu.next(frame);
    Ok(())
}
impl Renderer {
    fn next(self, mut frame: Frame) {
        let wanted = VIEW.with_borrow(|v| v.requested);
        let y = frame.rgba.len() as u32 / (4 * frame.w);
        let cancelled =
            wanted.is_none() || (frame.quality == Quality::Still && wanted != Some(frame.scene));
        if cancelled || y == frame.h {
            GPU.set(Some(self));
            READY.set(Some(Ok((!cancelled).then_some(frame))));
            return;
        }
        let mut p = frame.scene.params;
        let pixels = match frame.quality {
            Quality::Preview => CAPACITY,
            Quality::Moving => {
                p[18] = -2.;
                p[17] = 0.;
                CAPACITY / 2
            }
            Quality::Still if p[17] > 0. || p[18] > 1. => CAPACITY / 12,
            Quality::Still => CAPACITY / 3,
        };
        let rows = (pixels / frame.w).max(1).min(frame.h - y);
        let bytes = u64::from(rows * frame.w) * 4;
        let params: Vec<_> = p
            .into_iter()
            .chain([frame.w as f32, frame.h as f32, y as f32, rows as f32])
            .flat_map(f32::to_le_bytes)
            .collect();
        self.q.write_buffer(&self.params, 0, &params);
        let (pipe, bind) = self.pipes[(frame.quality == Quality::Preview) as usize]
            .as_ref()
            .unwrap();
        let mut enc = self.dev.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, bind, &[]);
            pass.dispatch_workgroups(frame.w.div_ceil(8), rows.div_ceil(8), 1);
        }
        enc.copy_buffer_to_buffer(&self.output, 0, &self.read, 0, bytes);
        self.q.submit([enc.finish()]);
        self.read
            .clone()
            .map_async(MapMode::Read, ..bytes, move |result| {
                if result.is_err() {
                    READY.set(Some(Err("GPU readback failed".into())));
                    return;
                }
                {
                    let Ok(data) = self.read.get_mapped_range(..bytes) else {
                        READY.set(Some(Err("GPU mapping failed".into())));
                        return;
                    };
                    frame.rgba.extend_from_slice(&data);
                }
                self.read.unmap();
                self.next(frame);
            });
    }
}

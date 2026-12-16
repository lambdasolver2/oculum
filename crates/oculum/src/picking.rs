//! Pointer picking for Rune's procedural atlas. Only four bytes come back from the GPU.
pub(crate) mod shader;

use crate::state::{AppState, Mode};
use rune::Tx;
use std::time::Duration;

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use std::cell::{Cell, RefCell};
    use wgpu::*;

    struct Picker {
        device: Device,
        queue: Queue,
        pipelines: [Option<(ComputePipeline, BindGroup)>; 2],
        input: Buffer,
        output: Buffer,
        read: Buffer,
    }

    #[derive(Clone, Copy)]
    struct Request {
        params: [f32; 39],
        micro: bool,
        click: bool,
        scene: u64,
        serial: u64,
    }

    thread_local! {
        static GPU: RefCell<Option<Picker>> = const { RefCell::new(None) };
        static BUSY: Cell<bool> = const { Cell::new(false) };
        static PENDING: Cell<Option<Request>> = const { Cell::new(None) };
        static DONE: Cell<Option<(Request,i32)>> = const { Cell::new(None) };
        static SERIAL: Cell<u64> = const { Cell::new(0) };
        static LAST_CLICK: Cell<u64> = const { Cell::new(0) };
        static AUDIO: Option<web_sys::AudioContext> = web_sys::AudioContext::new().ok();
    }

    pub fn tick() {
        AUDIO.with(|ctx| {
            let Some(ctx) = ctx else { return };
            let _ = ctx.resume();
            let Ok(buf) = ctx.create_buffer(1, 1200, 24000.0) else {
                return;
            };
            let mut samples = [0.0; 1200];
            for (i, sample) in samples.iter_mut().enumerate() {
                let t = i as f32 / 24000.0;
                *sample =
                    0.13 * (-155.0 * t).exp() * ((5300.0 * t).sin() + 0.45 * (11700.0 * t).sin());
            }
            let _ = buf.copy_to_channel(&samples, 0);
            if let Ok(node) = ctx.create_buffer_source() {
                node.set_buffer(Some(&buf));
                let _ = node.connect_with_audio_node(&ctx.destination());
                let _ = node.start();
            }
        });
    }

    impl Picker {
        async fn new() -> Option<Self> {
            let mut desc = InstanceDescriptor::new_without_display_handle();
            desc.backends = Backends::BROWSER_WEBGPU;
            let adapter = Instance::new(desc)
                .request_adapter(&Default::default())
                .await
                .ok()?;
            let (device, queue) = adapter
                .request_device(&DeviceDescriptor::default())
                .await
                .ok()?;
            let buffer = |size, usage| {
                device.create_buffer(&BufferDescriptor {
                    size,
                    usage,
                    label: None,
                    mapped_at_creation: false,
                })
            };
            Some(Self {
                input: buffer(39 * 4, BufferUsages::STORAGE | BufferUsages::COPY_DST),
                output: buffer(4, BufferUsages::STORAGE | BufferUsages::COPY_SRC),
                read: buffer(4, BufferUsages::MAP_READ | BufferUsages::COPY_DST),
                device,
                queue,
                pipelines: [None, None],
            })
        }

        fn run(&mut self, r: Request) {
            let dev = &self.device;
            let (pipeline, group) = self.pipelines[r.micro as usize].get_or_insert_with(|| {
                let body = if r.micro {
                    crate::cells::CELLS_WGSL
                } else {
                    crate::eye::EYE_WGSL
                };
                let module = dev.create_shader_module(ShaderModuleDescriptor {
                    label: Some("Atlas pointer ray"),
                    source: ShaderSource::Wgsl(
                        crate::picking::shader::source(body, r.micro).into(),
                    ),
                });
                let pipeline = dev.create_compute_pipeline(&ComputePipelineDescriptor {
                    label: Some("Atlas pick"),
                    layout: None,
                    module: &module,
                    entry_point: Some("pick"),
                    compilation_options: Default::default(),
                    cache: None,
                });
                let group = dev.create_bind_group(&BindGroupDescriptor {
                    label: None,
                    layout: &pipeline.get_bind_group_layout(0),
                    entries: &[
                        BindGroupEntry {
                            binding: 0,
                            resource: self.input.as_entire_binding(),
                        },
                        BindGroupEntry {
                            binding: 1,
                            resource: self.output.as_entire_binding(),
                        },
                    ],
                });
                (pipeline, group)
            });
            let data: Vec<_> = r.params.iter().flat_map(|x| x.to_le_bytes()).collect();
            self.queue.write_buffer(&self.input, 0, &data);
            let mut encoder = dev.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_compute_pass(&Default::default());
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &*group, &[]);
                pass.dispatch_workgroups(1, 1, 1);
            }
            encoder.copy_buffer_to_buffer(&self.output, 0, &self.read, 0, 4);
            self.queue.submit([encoder.finish()]);
            let mapped = self.read.clone();
            self.read.map_async(MapMode::Read, .., move |status| {
                if status.is_ok() {
                    if let Ok(data) = mapped.get_mapped_range(..) {
                        let id = i32::from_le_bytes(data[..4].try_into().unwrap());
                        DONE.set(Some((r, id)));
                    }
                    mapped.unmap();
                }
                BUSY.set(false);
            });
        }
    }

    fn start() {
        if BUSY.get() || DONE.get().is_some() {
            return;
        }
        let Some(r) = PENDING.take() else { return };
        BUSY.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            if GPU.with_borrow(Option::is_none) {
                GPU.set(Picker::new().await);
            }
            if !r.current() {
                BUSY.set(false);
                return;
            }
            GPU.with_borrow_mut(|gpu| match gpu {
                Some(gpu) => gpu.run(r),
                None => BUSY.set(false),
            });
        });
    }

    impl Request {
        fn current(self) -> bool {
            self.serial
                == if self.click {
                    LAST_CLICK.get()
                } else {
                    SERIAL.get()
                }
        }
    }

    fn invalidate() {
        PENDING.take();
        SERIAL.set(SERIAL.get() + 1);
        LAST_CLICK.set(0);
    }

    pub fn leave(s: &mut AppState) {
        invalidate();
        s.hovered = None;
        s.cell_hovered = None;
    }

    pub fn request(s: &mut AppState, tx: &mut Tx, w: f32, h: f32, x: f32, y: f32, click: bool) {
        if !(0.0..w).contains(&x) || !(0.0..h).contains(&y) {
            return;
        }
        if !s.micro && s.camera != crate::state::CameraPreset::Section {
            invalidate();
            let Some(id) = crate::eye::tiles::pick(x / w, y / h) else {
                return;
            };
            let key = oculum_core::STRUCTURES
                .get(id as usize)
                .filter(|st| st.pickable && s.structure_visible(st.id))
                .map(|p| p.id);
            if !click && s.hovered == key {
                return;
            }
            s.hovered = key;
            if click {
                s.select_structure(key);
            }
            tx.instant();
            return;
        }
        if !click && PENDING.get().is_some_and(|r| r.click) {
            return;
        }
        if click && s.sound {
            AUDIO.with(|a| {
                if let Some(a) = a {
                    let _ = a.resume();
                }
            });
        }
        let aspect = (w / h).clamp(0.35, 3.0);
        let mut params = [0.0; 39];
        if s.micro {
            params[..22].copy_from_slice(&crate::cells::params(s, aspect, false));
        } else {
            params[..36].copy_from_slice(&crate::eye::params(s, aspect, 0));
        }
        params[36..].copy_from_slice(&[x / w, y / h, 2.0 / h]);
        SERIAL.set(SERIAL.get() + 1);
        if click {
            LAST_CLICK.set(SERIAL.get());
        }
        PENDING.set(Some(Request {
            params,
            micro: s.micro,
            click,
            scene: crate::eye::view::scene_sig(s, aspect),
            serial: SERIAL.get(),
        }));
        start();
        tx.wake_after(Duration::from_millis(12));
    }

    pub fn poll(s: &mut AppState, tx: &mut Tx) -> bool {
        let result = DONE.take();
        if s.mode != Mode::Atlas
            || s.body.active
            || s.mri.is_some()
            || s.pointer_drag
            || (!s.micro && s.camera != crate::state::CameraPreset::Section)
        {
            if BUSY.get() || PENDING.get().is_some() {
                invalidate();
            }
            return false;
        }
        start();
        if BUSY.get() {
            tx.wake_after(Duration::from_millis(16));
        }
        let Some((r, id)) = result else { return false };
        if r.micro != s.micro
            || !r.current()
            || crate::eye::view::scene_sig(s, r.params[0]) != r.scene
        {
            return false;
        }
        if r.micro {
            let kind = crate::cells::cell_type(id).map(|c| c.kind);
            if r.click {
                s.select_cell(kind);
            } else if kind == s.cell_hovered {
                return false;
            }
            s.cell_hovered = kind;
        } else {
            let key = oculum_core::STRUCTURES
                .get(id as usize)
                .filter(|st| st.pickable && s.structure_visible(st.id))
                .map(|st| st.id);
            if r.click {
                s.select_structure(key);
            } else if key == s.hovered {
                return false;
            }
            s.hovered = key;
        }
        true
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::*;

#[cfg(not(target_arch = "wasm32"))]
pub fn tick() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn poll(_: &mut AppState, _: &mut Tx) -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
pub fn leave(s: &mut AppState) {
    s.hovered = None;
    s.cell_hovered = None;
}
#[cfg(not(target_arch = "wasm32"))]
pub fn request(s: &mut AppState, _: &mut Tx, w: f32, h: f32, x: f32, y: f32, click: bool) {
    let hit = crate::eye::pick_structure(s, w / h, w, h, x, y);
    if click {
        s.select_structure(hit);
    } else {
        s.hovered = hit;
    }
}

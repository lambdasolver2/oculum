//! Mesh rendering is offscreen. Rune owns presentation, overlays and input; colour and
//! structure IDs are delivered together so a pointer always picks the displayed frame.
use crate::body::{LAYERS, PACK_COUNT, catalog};
use std::{
    cell::{Cell, RefCell},
    io::Read,
};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use wgpu::{util::DeviceExt, *};

struct Layer {
    vertices: Buffer,
    indices: Buffer,
    ranges: Vec<(usize, std::ops::Range<u32>)>,
}
struct Studio {
    dev: Device,
    queue: Queue,
    geometry: RenderPipeline,
    contacts: RenderPipeline,
    lighting: RenderPipeline,
    fibres: Buffer,
    layers: [Option<Layer>; PACK_COUNT],
}
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub ids: Vec<u8>,
    pub key: u64,
}
#[derive(Clone)]
pub struct Job {
    pub key: u64,
    pub width: u32,
    pub height: u32,
    pub view: [f32; 20],
    // Per part: 0 hidden, bit 31 non-pickable regional context, bits 24..30
    // pose segment, low 24 bits RGB. Context shares the ordinary mesh draw.
    pub colors: Vec<u32>,
    pub mask: u64,
}
thread_local! {
    static GPU: RefCell<Option<Studio>> = const { RefCell::new(None) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static FRAME: Cell<Option<Result<Frame,String>>> = const { Cell::new(None) };
    static STARTED: Cell<f64> = const { Cell::new(0.) };
    static LOADING: Cell<bool> = const { Cell::new(false) };
}
/// A mesh pack is downloading for the current view.
pub(super) fn loading() -> bool {
    LOADING.get()
}
/// Inflated pack contents, kept in the browser's memory when it can inflate them.
enum Mesh {
    Js(js_sys::Uint8Array),
    Wasm(Vec<u8>),
}
pub fn take() -> Option<Result<Frame, String>> {
    FRAME.take()
}
pub fn submit(job: Job) {
    if BUSY.replace(true) {
        return;
    }
    STARTED.set(crate::perf::now());
    spawn_local(async move {
        let result = prepare(&job).await;
        if let Err(message) = result {
            finish(Err(message));
        } else {
            GPU.with_borrow(|gpu| gpu.as_ref().unwrap().draw(job));
        }
    });
}
fn finish(frame: Result<Frame, String>) {
    BUSY.set(false);
    crate::perf::mark("body-frame", crate::perf::now() - STARTED.get());
    if let Ok(ref f) = frame {
        if super::film::capture(f) {
            return;
        }
    }
    FRAME.set(Some(frame));
}
pub(super) fn idle() -> bool {
    !BUSY.get()
        && FRAME.with(|f| {
            let v = f.take();
            let idle = v.is_none();
            f.set(v);
            idle
        })
}
async fn prepare(job: &Job) -> Result<(), String> {
    if GPU.with_borrow(Option::is_none) {
        let mut desc = InstanceDescriptor::new_without_display_handle();
        desc.backends = Backends::BROWSER_WEBGPU;
        let adapter = Instance::new(desc)
            .request_adapter(&Default::default())
            .await
            .map_err(|e| e.to_string())?;
        let (dev, queue) = adapter
            .request_device(&DeviceDescriptor::default())
            .await
            .map_err(|e| e.to_string())?;
        GPU.set(Some(Studio::new(dev, queue)));
    }
    for i in 0..PACK_COUNT {
        let layer = LAYERS[match i {
            35 => 12,
            36 => 9,
            16.. => i - 16,
            _ => i,
        }];
        if job.mask & (1 << i) == 0 || GPU.with_borrow(|g| g.as_ref().unwrap().layers[i].is_some())
        {
            continue;
        }
        let error = || {
            format!(
                "Could not load {}. Check the connection and retry.",
                layer.1
            )
        };
        let (v, n) = catalog()
            .parts
            .iter()
            .filter(|p| p.pack() == i)
            .fold((0, 0), |(v, n), p| {
                (v + p.vertex_count * 24, n + p.index_count)
            });
        let load = |attempt| async move {
            let folder = if i >= 32 {
                "extras/"
            } else if i >= 16 && i != 25 {
                "detail/"
            } else {
                ""
            };
            let file = match i {
                35 => "ear",
                36 => "pelvis",
                30 => "attachments",
                25 => "mr-eye",
                _ => layer.0,
            };
            let url = format!("anatomy/{folder}{file}.mesh?pack=4&attempt={attempt}");
            let response: web_sys::Response =
                JsFuture::from(web_sys::window().unwrap().fetch_with_str(&url))
                    .await
                    .ok()?
                    .unchecked_into();
            if !response.ok() {
                return None;
            }
            // Native inflation keeps the page responsive while a large pack
            // arrives and never copies the archive into wasm memory.
            if let Some(inflated) = crate::web::gunzip(&response).await {
                let data = inflated.ok()?;
                return (data.length() as usize == v + n * 4).then_some(Mesh::Js(data));
            }
            let bytes = JsFuture::from(response.array_buffer().ok()?).await.ok()?;
            let bytes = js_sys::Uint8Array::new(&bytes).to_vec();
            let mut raw = Vec::with_capacity(v + n * 4);
            flate2::read::GzDecoder::new(&bytes[..])
                .take((v + n * 4 + 1) as u64)
                .read_to_end(&mut raw)
                .ok()?;
            (raw.len() == v + n * 4).then_some(Mesh::Wasm(raw))
        };
        LOADING.set(true);
        let mesh = match load(0).await {
            Some(mesh) => Some(mesh),
            None => load(1).await,
        };
        LOADING.set(false);
        let mesh = mesh.ok_or_else(error)?;
        GPU.with_borrow_mut(|g| {
            let g = g.as_mut().unwrap();
            let (vertices, indices) = match &mesh {
                Mesh::Js(data) => (
                    g.upload_js(data, 0, v, BufferUsages::VERTEX),
                    g.upload_js(data, v, n * 4, BufferUsages::INDEX),
                ),
                Mesh::Wasm(raw) => (
                    g.upload(&raw[..v], BufferUsages::VERTEX),
                    g.upload(&raw[v..], BufferUsages::INDEX),
                ),
            };
            g.layers[i] = Some(Layer {
                vertices,
                indices,
                ranges: catalog()
                    .parts
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.pack() == i)
                    .scan(0u32, |offset, (id, p)| {
                        let start = *offset;
                        *offset += p.index_count as u32;
                        Some((id + 1, start..*offset))
                    })
                    .collect(),
            });
        });
    }
    Ok(())
}
impl Studio {
    fn new(dev: Device, queue: Queue) -> Self {
        let module = dev.create_shader_module(ShaderModuleDescriptor {
            label: Some("Anatomy studio"),
            source: ShaderSource::Wgsl(include_str!("model.wgsl").into()),
        });
        let make = |entry: &str, format: TextureFormat| {
            let mesh = entry == "geometry";
            let attrs = vertex_attr_array![0=>Float32x3,1=>Snorm16x4,2=>Uint32];
            let buffers = [Some(VertexBufferLayout {
                array_stride: 24,
                step_mode: VertexStepMode::Vertex,
                attributes: &attrs,
            })];
            let targets = [Some(format.into()), Some(TextureFormat::R32Uint.into())];
            dev.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: None,
                cache: None,
                multiview_mask: None,
                vertex: VertexState {
                    module: &module,
                    entry_point: Some(if mesh { "model" } else { "screen" }),
                    compilation_options: Default::default(),
                    buffers: if mesh { &buffers } else { &[] },
                },
                primitive: Default::default(),
                multisample: Default::default(),
                depth_stencil: mesh.then_some(DepthStencilState {
                    format: TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                fragment: Some(FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: if mesh { &targets } else { &targets[..1] },
                }),
            })
        };
        let geometry = make("geometry", TextureFormat::Rgba8Unorm);
        let contacts = make("contacts", TextureFormat::Rg8Unorm);
        let lighting = make("studio", TextureFormat::Rgba8Unorm);
        let fibres = dev.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Muscle rest frames"),
            contents: include_bytes!("../../../../apps/web/anatomy/detail/fibres.bin"),
            usage: BufferUsages::STORAGE,
        });
        Self {
            fibres,
            dev,
            queue,
            geometry,
            contacts,
            lighting,
            layers: std::array::from_fn(|_| None),
        }
    }
    fn upload(&self, contents: &[u8], usage: BufferUsages) -> Buffer {
        self.dev.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            contents,
            usage,
        })
    }
    /// Uploads `data[offset..offset + size]` straight from the browser's buffer.
    fn upload_js(&self, data: &js_sys::Uint8Array, offset: usize, size: usize, usage: BufferUsages) -> Buffer {
        let buffer = self.dev.create_buffer(&BufferDescriptor {
            label: None,
            size: size.max(4) as u64,
            usage: usage | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if size > 0 && !crate::web::write(&self.queue, &buffer, data, offset as u32, size as u32) {
            let bytes = data.subarray(offset as u32, (offset + size) as u32).to_vec();
            self.queue.write_buffer(&buffer, 0, &bytes);
        }
        buffer
    }
    fn draw(&self, mut job: Job) {
        let Job {
            width, height, key, ..
        } = job;
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = |format| {
            self.dev.create_texture(&TextureDescriptor {
                label: None,
                size,
                format,
                dimension: TextureDimension::D2,
                mip_level_count: 1,
                sample_count: 1,
                usage: TextureUsages::RENDER_ATTACHMENT
                    | TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        let output = texture(TextureFormat::Rgba8Unorm);
        let ids = texture(TextureFormat::R32Uint);
        let out = output.create_view(&Default::default());
        let id = ids.create_view(&Default::default());
        let normal = texture(TextureFormat::Rgba8Unorm).create_view(&Default::default());
        let depth = texture(TextureFormat::Depth32Float).create_view(&Default::default());
        let contacts = texture(TextureFormat::Rg8Unorm).create_view(&Default::default());
        let cam = self.upload(
            &job.view
                .into_iter()
                .flat_map(f32::to_le_bytes)
                .collect::<Vec<_>>(),
            BufferUsages::UNIFORM,
        );
        // Mark only meshes straddling a static section. A visible backface
        // alone can also mean an open mesh. Use a spare pose bit in the GPU
        // copy, leaving both the catalogue ID and the opacity table intact.
        let plane = job.view[8] as i32;
        if plane != 0 && job.view[16] == 0.0 {
            let axis = plane.unsigned_abs() as usize - 1;
            let cut = job.view[7];
            for (paint, part) in job.colors[1..].iter_mut().zip(&catalog().parts) {
                if *paint != 0 && part.bounds[0][axis] < cut && cut < part.bounds[1][axis] {
                    *paint |= 0x4000_0000;
                }
            }
        }
        let colors = self.upload(
            &job.colors
                .iter()
                .copied()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>(),
            BufferUsages::STORAGE,
        );
        let bindings = [
            BindGroupEntry {
                binding: 0,
                resource: cam.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: colors.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 2,
                resource: BindingResource::TextureView(&normal),
            },
            BindGroupEntry {
                binding: 3,
                resource: BindingResource::TextureView(&id),
            },
            BindGroupEntry {
                binding: 4,
                resource: BindingResource::TextureView(&depth),
            },
            BindGroupEntry {
                binding: 6,
                resource: BindingResource::TextureView(&contacts),
            },
        ];
        let mut encoder = self.dev.create_command_encoder(&Default::default());
        let mesh_bindings = [
            bindings[0].clone(),
            bindings[1].clone(),
            BindGroupEntry {
                binding: 5,
                resource: self.fibres.as_entire_binding(),
            },
        ];
        let contact_bindings = [
            bindings[0].clone(),
            bindings[2].clone(),
            bindings[4].clone(),
        ];
        for (pipe, entries, target, mesh) in [
            (&self.geometry, &mesh_bindings[..], &normal, true),
            (&self.contacts, &contact_bindings[..], &contacts, false),
            (&self.lighting, &bindings[..], &out, false),
        ] {
            let group = self.dev.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &pipe.get_bind_group_layout(0),
                entries,
            });
            let targets = [target, &id].map(|view| {
                Some(RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::TRANSPARENT),
                        store: StoreOp::Store,
                    },
                })
            });
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: if mesh { &targets } else { &targets[..1] },
                depth_stencil_attachment: mesh.then_some(RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &group, &[]);
            if mesh {
                for (i, layer) in self.layers.iter().enumerate() {
                    if job.mask & (1 << i) == 0 {
                        continue;
                    }
                    let layer = layer.as_ref().unwrap();
                    pass.set_vertex_buffer(0, layer.vertices.slice(..));
                    pass.set_index_buffer(layer.indices.slice(..), IndexFormat::Uint32);
                    // Skip hidden meshes, coalescing adjacent visible ranges.
                    let mut visible = 0..0;
                    for (id, span) in &layer.ranges {
                        if job.colors[*id] == 0 {
                            continue;
                        }
                        if visible.end != span.start {
                            if !visible.is_empty() {
                                pass.draw_indexed(visible.clone(), 0, 0..1);
                            }
                            visible.start = span.start;
                        }
                        visible.end = span.end;
                    }
                    if !visible.is_empty() {
                        pass.draw_indexed(visible, 0, 0..1);
                    }
                }
            } else {
                pass.draw(0..3, 0..1);
            }
        }
        let bytes = u64::from(width) * u64::from(height) * 4;
        let read = self.dev.create_buffer(&BufferDescriptor {
            label: None,
            size: bytes * 2,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        for (tex, offset) in [(&output, 0), (&ids, bytes)] {
            encoder.copy_texture_to_buffer(
                tex.as_image_copy(),
                TexelCopyBufferInfo {
                    buffer: &read,
                    layout: TexelCopyBufferLayout {
                        offset,
                        bytes_per_row: Some(width * 4),
                        rows_per_image: None,
                    },
                },
                size,
            );
        }
        self.queue.submit([encoder.finish()]);
        let buffer = read.clone();
        read.map_async(MapMode::Read, .., move |res| {
            if res.is_err() {
                finish(Err("WebGPU could not read this frame.".into()));
                return;
            }
            let data = buffer.slice(..).get_mapped_range().unwrap();
            let (rgba, ids) = data.split_at(bytes as usize);
            finish(Ok(Frame {
                width,
                height,
                key,
                rgba: rgba.to_vec(),
                ids: ids.to_vec(),
            }));
        });
    }
}

//! Mesh rendering is offscreen. Rune owns presentation, overlays and input; colour and
//! structure IDs are delivered together so a pointer always picks the displayed frame.
//! Frames are shaded supersampled and resolved on the GPU (policy in `body::quality`).
use crate::body::{LAYERS, PACK_COUNT, catalog, quality};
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
/// Opaque surfaces grow by this many delivered pixels (see `model.wgsl`).
const THIN_GROWTH: f32 = 0.3;
/// `View` uniform: the job's 24 floats plus the `frame` vec4.
const VIEW_FLOATS: usize = 28;
/// `Finish` uniform: two vec4.
const FINISH_FLOATS: usize = 8;
/// Target sets kept alive: the coarse moving size and the settled size, so starting and
/// ending a drag never reallocates.
const TARGET_SETS: usize = 2;

/// Who a frame is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tag {
    /// The body stage.
    Main,
    /// A rail preview (see `body::thumbs`).
    Thumb(u32),
}

/// Render targets for one frame size: the scene is shaded at the supersampled `inner` size
/// and filtered to the delivered `outer` size. wgpu's web backend only frees GPU memory when
/// JavaScript collects the objects, so sets are destroyed explicitly when evicted.
struct Targets {
    inner: (u32, u32),
    outer: (u32, u32),
    textures: Vec<Texture>,
    normal: TextureView,
    depth: TextureView,
    contacts: TextureView,
    lit: TextureView,
    ids: TextureView,
    out: TextureView,
    out_ids: TextureView,
    /// Bind groups for the four passes, built once per set.
    groups: Option<[BindGroup; 4]>,
}
impl Targets {
    fn output(&self) -> &Texture {
        &self.textures[5]
    }
    fn output_ids(&self) -> &Texture {
        &self.textures[6]
    }
}
impl Drop for Targets {
    fn drop(&mut self) {
        for t in &self.textures {
            t.destroy();
        }
    }
}
/// Staging buffer for frame readback, reused while the frame size holds.
struct Readback(Buffer);
impl Drop for Readback {
    fn drop(&mut self) {
        self.0.destroy();
    }
}
struct Studio {
    dev: Device,
    queue: Queue,
    geometry: RenderPipeline,
    contacts: RenderPipeline,
    lighting: RenderPipeline,
    present: RenderPipeline,
    fibres: Buffer,
    camera: Buffer,
    finishing: Buffer,
    colors: Option<Buffer>,
    /// Most recently used first.
    targets: Vec<Targets>,
    readback: Option<Readback>,
    layers: [Option<Layer>; PACK_COUNT],
}
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub ids: Vec<u8>,
    pub key: u64,
    pub tag: Tag,
    /// Logical stage size (points) the frame covers.
    pub stage: [f32; 2],
}
#[derive(Clone)]
pub struct Job {
    pub key: u64,
    pub tag: Tag,
    /// Delivered frame size in pixels.
    pub width: u32,
    pub height: u32,
    /// Supersampling per axis: shade at `width*scale x height*scale`, then box-filter each
    /// delivered pixel's footprint in linear light. `1.0` shades at the delivered size.
    pub scale: f32,
    /// Logical stage size (points) the frame covers.
    pub stage: [f32; 2],
    /// Cinematic finish: vignette strength (0 for print and diagram styles).
    pub vignette: f32,
    /// Sub-LSB dither against banding in the studio gradient (off for films and flat styles).
    pub dither: bool,
    /// Transparent background with coverage alpha (rail previews).
    pub cutout: bool,
    /// Part of a continuous animation: its cost steers the supersampling budget.
    pub adaptive: bool,
    pub view: [f32; 24],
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
    static DRAWN: Cell<(f64, bool)> = const { Cell::new((0., false)) };
    static LOADING: Cell<bool> = const { Cell::new(false) };
    /// The device was lost: the next job recreates the studio and reloads meshes.
    static LOST: Cell<bool> = const { Cell::new(false) };
    /// Megapixels shaded per animated frame, steered by measured frame time.
    static BUDGET: Cell<f32> = const { Cell::new(quality::INITIAL_BUDGET_MP) };
}
/// Supersampled megapixels a continuous animation may currently shade per frame.
pub(super) fn budget() -> f32 {
    BUDGET.get()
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
    if LOST.replace(false) {
        GPU.set(None);
    }
    STARTED.set(crate::perf::now());
    spawn_local(async move {
        let result = prepare(&job).await;
        if let Err(message) = result {
            finish(Err(message));
        } else {
            DRAWN.set((crate::perf::now(), job.adaptive));
            GPU.with_borrow_mut(|gpu| gpu.as_mut().unwrap().draw(job));
        }
    });
}
fn finish(frame: Result<Frame, String>) {
    BUSY.set(false);
    let now = crate::perf::now();
    crate::perf::mark("body-frame", now - STARTED.get());
    // Animated frames steer the supersampling budget; mesh downloads are excluded.
    let (drawn, adaptive) = DRAWN.replace((0., false));
    if adaptive && drawn > 0. && frame.is_ok() {
        let ceiling = quality::budget_ceiling(crate::web::handheld());
        BUDGET.set(quality::steer(BUDGET.get(), now - drawn, ceiling));
    }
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
        // A lost device (driver reset, memory pressure) is rebuilt on the next frame.
        dev.set_device_lost_callback(|_, _| LOST.set(true));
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
        // `ids`: the pass also writes the structure-ID attachment.
        let make = |entry: &str, format: TextureFormat, ids: bool| {
            let mesh = entry == "geometry";
            let attrs = vertex_attr_array![0=>Float32x3,1=>Snorm16x4,2=>Uint32];
            let buffers = [Some(VertexBufferLayout {
                array_stride: 24,
                step_mode: VertexStepMode::Vertex,
                attributes: &attrs,
            })];
            let targets = [Some(format.into()), Some(TextureFormat::R32Uint.into())];
            dev.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(entry),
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
                    targets: if ids { &targets } else { &targets[..1] },
                }),
            })
        };
        let geometry = make("geometry", TextureFormat::Rgba8Unorm, true);
        let contacts = make("contacts", TextureFormat::Rg8Unorm, false);
        let lighting = make("studio", TextureFormat::Rgba8Unorm, false);
        let present = make("present", TextureFormat::Rgba8Unorm, true);
        let fibres = dev.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Muscle rest frames"),
            contents: include_bytes!("../../../../apps/web/anatomy/detail/fibres.bin"),
            usage: BufferUsages::STORAGE,
        });
        let uniform = |floats: usize| {
            dev.create_buffer(&BufferDescriptor {
                label: None,
                size: (floats * 4) as u64,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let camera = uniform(VIEW_FLOATS);
        let finishing = uniform(FINISH_FLOATS);
        Self {
            fibres,
            dev,
            queue,
            geometry,
            contacts,
            lighting,
            present,
            camera,
            finishing,
            colors: None,
            targets: Vec::new(),
            readback: None,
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
    /// Moves the target set for this size to the front, creating it (and evicting the
    /// least recently used set) when needed.
    fn select_targets(&mut self, inner: (u32, u32), outer: (u32, u32)) {
        if let Some(i) = self.targets.iter().position(|t| t.inner == inner && t.outer == outer) {
            let set = self.targets.remove(i);
            self.targets.insert(0, set);
            return;
        }
        while self.targets.len() >= TARGET_SETS {
            self.targets.pop();
        }
        let texture = |format, (width, height): (u32, u32), usage| {
            self.dev.create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                format,
                dimension: TextureDimension::D2,
                mip_level_count: 1,
                sample_count: 1,
                usage,
                view_formats: &[],
            })
        };
        let pass = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let delivered = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
        let textures = vec![
            texture(TextureFormat::Rgba8Unorm, inner, pass),
            texture(TextureFormat::Depth32Float, inner, pass),
            texture(TextureFormat::Rg8Unorm, inner, pass),
            texture(TextureFormat::Rgba8Unorm, inner, pass),
            texture(TextureFormat::R32Uint, inner, pass),
            texture(TextureFormat::Rgba8Unorm, outer, delivered),
            texture(TextureFormat::R32Uint, outer, delivered),
        ];
        let view = |i: usize| textures[i].create_view(&Default::default());
        let set = Targets {
            inner,
            outer,
            normal: view(0),
            depth: view(1),
            contacts: view(2),
            lit: view(3),
            ids: view(4),
            out: view(5),
            out_ids: view(6),
            textures,
            groups: None,
        };
        self.targets.insert(0, set);
    }
    /// Bind groups for the front target set, built once and reused across frames.
    fn bind_groups(&mut self) {
        let colors = self.colors.as_ref().unwrap();
        let t = &self.targets[0];
        if t.groups.is_some() {
            return;
        }
        let entry = |binding, resource| BindGroupEntry { binding, resource };
        let view = |v| BindingResource::TextureView(v);
        let group = |pipe: &RenderPipeline, entries: &[BindGroupEntry]| {
            self.dev.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &pipe.get_bind_group_layout(0),
                entries,
            })
        };
        let cam = || entry(0, self.camera.as_entire_binding());
        let table = || entry(1, colors.as_entire_binding());
        let groups = [
            group(
                &self.geometry,
                &[cam(), table(), entry(5, self.fibres.as_entire_binding())],
            ),
            group(
                &self.contacts,
                &[cam(), entry(2, view(&t.normal)), entry(4, view(&t.depth))],
            ),
            group(
                &self.lighting,
                &[
                    cam(),
                    table(),
                    entry(2, view(&t.normal)),
                    entry(3, view(&t.ids)),
                    entry(4, view(&t.depth)),
                    entry(6, view(&t.contacts)),
                ],
            ),
            group(
                &self.present,
                &[
                    entry(3, view(&t.ids)),
                    entry(7, view(&t.lit)),
                    entry(9, self.finishing.as_entire_binding()),
                ],
            ),
        ];
        self.targets[0].groups = Some(groups);
    }
    /// The staging buffer for `size` bytes; `BUSY` guarantees the previous use is unmapped.
    fn readback(&mut self, size: u64) -> Buffer {
        if self.readback.as_ref().is_none_or(|r| r.0.size() != size) {
            self.readback = None;
            self.readback = Some(Readback(self.dev.create_buffer(&BufferDescriptor {
                label: Some("Frame readback"),
                size,
                usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })));
        }
        self.readback.as_ref().unwrap().0.clone()
    }
    fn draw(&mut self, mut job: Job) {
        let Job {
            width,
            height,
            key,
            stage,
            tag,
            ..
        } = job;
        let max = self.dev.limits().max_texture_dimension_2d.min(quality::MAX_SIDE);
        let width = width.clamp(1, max);
        let height = height.clamp(1, max);
        let scale = quality::clamp_supersample(job.scale);
        let inner = quality::shaded(width, height, scale, max);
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
        let table: Vec<u8> = job.colors.iter().copied().flat_map(u32::to_le_bytes).collect();
        if self.colors.as_ref().is_none_or(|b| b.size() != table.len() as u64) {
            if let Some(old) = self.colors.take() {
                old.destroy();
            }
            self.colors = Some(self.dev.create_buffer(&BufferDescriptor {
                label: Some("Part colours and opacity"),
                size: table.len() as u64,
                usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            // Cached bind groups reference the old table.
            for t in &mut self.targets {
                t.groups = None;
            }
        }
        let frame = [inner.0 as f32, inner.1 as f32, height as f32, THIN_GROWTH];
        let camera: Vec<u8> = job.view.into_iter().chain(frame).flat_map(f32::to_le_bytes).collect();
        debug_assert_eq!(camera.len(), VIEW_FLOATS * 4);
        let finishing: Vec<u8> = [
            width as f32,
            height as f32,
            if job.dither { 1.0 } else { 0.0 },
            job.vignette.max(0.0),
            if job.cutout { 1.0 } else { 0.0 },
            0.0,
            0.0,
            0.0,
        ]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
        self.queue.write_buffer(&self.camera, 0, &camera);
        self.queue.write_buffer(self.colors.as_ref().unwrap(), 0, &table);
        self.queue.write_buffer(&self.finishing, 0, &finishing);
        if tag == Tag::Main {
            crate::perf::mark("body-supersample", f64::from(scale));
            crate::perf::mark("body-shaded-mp", f64::from(inner.0 * inner.1) / 1e6);
        }
        self.select_targets(inner, (width, height));
        self.bind_groups();
        // Rows are padded to WebGPU's 256-byte copy alignment, so any width maps one texel
        // to one device pixel; the padding is stripped on the CPU.
        let tight = width * 4;
        let row = tight.next_multiple_of(256);
        let bytes = u64::from(row) * u64::from(height);
        let read = self.readback(bytes * 2);
        let t = &self.targets[0];
        let groups = t.groups.as_ref().unwrap();
        let mut encoder = self.dev.create_command_encoder(&Default::default());
        for (pipe, group, target, ids, mesh) in [
            (&self.geometry, &groups[0], &t.normal, Some(&t.ids), true),
            (&self.contacts, &groups[1], &t.contacts, None, false),
            (&self.lighting, &groups[2], &t.lit, None, false),
            (&self.present, &groups[3], &t.out, Some(&t.out_ids), false),
        ] {
            let attach = |view| {
                Some(RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::TRANSPARENT),
                        store: StoreOp::Store,
                    },
                })
            };
            let targets = [attach(target), ids.and_then(attach)];
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: if ids.is_some() { &targets } else { &targets[..1] },
                depth_stencil_attachment: mesh.then_some(RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, group, &[]);
            if mesh {
                for (i, layer) in self.layers.iter().enumerate() {
                    if job.mask & (1 << i) == 0 {
                        continue;
                    }
                    let Some(layer) = layer.as_ref() else { continue };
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
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        for (tex, offset) in [(t.output(), 0), (t.output_ids(), bytes)] {
            encoder.copy_texture_to_buffer(
                tex.as_image_copy(),
                TexelCopyBufferInfo {
                    buffer: &read,
                    layout: TexelCopyBufferLayout {
                        offset,
                        bytes_per_row: Some(row),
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
                // Treat a failed readback as a lost device: rebuild on the next frame.
                LOST.set(true);
                finish(Err("WebGPU could not read this frame.".into()));
                return;
            }
            let data = buffer.slice(..).get_mapped_range().unwrap();
            let (rgba, ids) = data.split_at(bytes as usize);
            let frame = Frame {
                width,
                height,
                key,
                tag,
                stage,
                rgba: unpad(rgba, row as usize, tight as usize),
                ids: unpad(ids, row as usize, tight as usize),
            };
            drop(data);
            buffer.unmap();
            finish(Ok(frame));
        });
    }
}

/// Copies the tight rows out of a readback plane whose rows are padded to `row` bytes.
fn unpad(plane: &[u8], row: usize, tight: usize) -> Vec<u8> {
    if row == tight {
        return plane.to_vec();
    }
    let mut out = Vec::with_capacity(plane.len() / row.max(1) * tight);
    for line in plane.chunks_exact(row) {
        out.extend_from_slice(&line[..tight]);
    }
    out
}

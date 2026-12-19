//! Browser calls that wgpu and the enabled web-sys features do not expose.
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

fn get(target: &JsValue, key: &str) -> Option<JsValue> {
    Reflect::get(target, &key.into())
        .ok()
        .filter(|v| !v.is_undefined() && !v.is_null())
}

/// A service worker controls this page, so worker-only routes (offline saving) are served.
pub fn service_worker_active() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    get(&window.navigator(), "serviceWorker")
        .and_then(|container| get(&container, "controller"))
        .is_some()
}

fn call(target: &JsValue, name: &str, args: &[&JsValue]) -> Option<JsValue> {
    let f = get(target, name)?.dyn_into::<Function>().ok()?;
    Reflect::apply(&f, target, &args.iter().copied().collect::<Array>()).ok()
}

fn object(entries: &[(&str, &JsValue)]) -> JsValue {
    let o = Object::new();
    for (key, value) in entries {
        let _ = Reflect::set(&o, &(*key).into(), value);
    }
    o.into()
}

async fn settle(value: JsValue) -> Option<JsValue> {
    JsFuture::from(value.dyn_into::<Promise>().ok()?).await.ok()
}

/// Compiles a compute shader with `createComputePipelineAsync`, which Chromium
/// runs off its GPU thread. The synchronous wgpu call that follows reuses the
/// cached pipeline, so a cold compile in a worker no longer stalls every other
/// WebGPU device of the page, the atlas skeleton included.
pub async fn precompile(device: &wgpu::Device, code: &str, entry: &str) {
    let Some(device) = device.as_webgpu() else { return };
    let device: &JsValue = device.as_ref();
    // Keep a failed speculative compile out of wgpu's own error scope; the
    // synchronous pipeline that follows reports real errors to the caller.
    call(device, "pushErrorScope", &[&"validation".into()]);
    if let Some(module) = call(device, "createShaderModule", &[&object(&[("code", &code.into())])]) {
        let compute = object(&[("module", &module), ("entryPoint", &entry.into())]);
        let desc = object(&[("layout", &"auto".into()), ("compute", &compute)]);
        if let Some(promise) = call(device, "createComputePipelineAsync", &[&desc]) {
            let _ = settle(promise).await;
        }
    }
    if let Some(scope) = call(device, "popErrorScope", &[]) {
        let _ = settle(scope).await;
    }
}

/// Inflates a gzip response with the browser's native `DecompressionStream`,
/// which works in small chunks instead of one long task on the wasm thread.
/// `None` when the stream API is missing, so callers can fall back.
pub async fn gunzip(response: &web_sys::Response) -> Option<Result<Uint8Array, ()>> {
    let global = js_sys::global();
    let stream = get(&global, "DecompressionStream")?.dyn_into::<Function>().ok()?;
    let body = get(response.as_ref(), "body")?;
    let Ok(inflate) = Reflect::construct(&stream, &Array::of1(&"gzip".into())) else {
        return None;
    };
    let piped = call(&body, "pipeThrough", &[&inflate])?;
    let response = get(&global, "Response")?.dyn_into::<Function>().ok()?;
    let inflated = Reflect::construct(&response, &Array::of1(&piped)).ok()?;
    let buffer = match call(&inflated, "arrayBuffer", &[]) {
        Some(promise) => settle(promise).await,
        None => None,
    };
    Some(buffer.map(|b| Uint8Array::new(&b)).ok_or(()))
}

/// Writes `data[offset..offset + size]` into a GPU buffer without copying it
/// into wasm memory first.
pub fn write(queue: &wgpu::Queue, buffer: &wgpu::Buffer, data: &Uint8Array, offset: u32, size: u32) -> bool {
    let (Some(queue), Some(buffer)) = (queue.as_webgpu(), buffer.as_webgpu()) else {
        return false;
    };
    call(
        queue.as_ref(),
        "writeBuffer",
        &[buffer.as_ref(), &0.into(), &data.buffer(), &(data.byte_offset() + offset).into(), &size.into()],
    )
    .is_some()
}

/// A phone or tablet whose primary pointer is touch. Such devices often use
/// cellular data that `navigator.connection` does not expose (Safari), so the
/// full offline archive is never preloaded automatically there.
pub fn handheld() -> bool {
    let coarse = |query: &str| {
        get(&js_sys::global(), "matchMedia")
            .and_then(|f| f.dyn_into::<Function>().ok())
            .and_then(|f| {
                Reflect::apply(&f, &js_sys::global(), &Array::of1(&query.into())).ok()
            })
            .and_then(|m| get(&m, "matches"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    };
    coarse("(pointer: coarse)")
        || coarse("(any-pointer: coarse)")
        || get(&js_sys::global(), "navigator")
            .and_then(|n| get(&n, "maxTouchPoints"))
            .and_then(|v| v.as_f64())
            .is_some_and(|n| n > 0.)
}

/// The browser reports a metered or deliberately slow connection.
pub fn metered() -> bool {
    let Some(connection) = get(&js_sys::global(), "navigator").and_then(|n| get(&n, "connection"))
    else {
        return false;
    };
    get(&connection, "saveData").and_then(|v| v.as_bool()) == Some(true)
        || get(&connection, "type").and_then(|v| v.as_string()).as_deref() == Some("cellular")
        || matches!(
            get(&connection, "effectiveType").and_then(|v| v.as_string()).as_deref(),
            Some("slow-2g" | "2g" | "3g")
        )
}

/// Resolves after `ms` milliseconds.
pub async fn sleep(ms: i32) {
    let promise = Promise::new(&mut |resolve, _| {
        let global = js_sys::global();
        if call(&global, "setTimeout", &[resolve.as_ref(), &ms.into()]).is_none() {
            let _ = resolve.call0(&JsValue::NULL);
        }
    });
    let _ = JsFuture::from(promise).await;
}

/// Toggle browser fullscreen from a Rust UI handler. Uses standard DOM calls through the
/// reflective bridge so no extra web-sys feature is required.
pub fn toggle_fullscreen() {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(doc) = get(&js_sys::global(), "document") else { return };
        // `fullscreenElement` is null (not missing) outside fullscreen: `get` would hide that.
        let active = ["fullscreenElement", "webkitFullscreenElement"].iter().any(|key| {
            Reflect::get(&doc, &(*key).into()).is_ok_and(|v| !v.is_null() && !v.is_undefined())
        });
        let (target, names) = if active {
            (doc.clone(), ["exitFullscreen", "webkitExitFullscreen"])
        } else {
            let Some(root) = get(&doc, "documentElement") else { return };
            (root, ["requestFullscreen", "webkitRequestFullscreen"])
        };
        // Called synchronously from the press handler, inside the user activation window.
        let Some(value) = names.iter().find_map(|name| call(&target, name, &[])) else { return };
        if let Ok(promise) = value.dyn_into::<Promise>() {
            wasm_bindgen_futures::spawn_local(async move {
                let _ = JsFuture::from(promise).await;
            });
        }
    }
}

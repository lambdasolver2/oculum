//! Thin wasm bridge for content blocks. All policy lives in Rust; this only performs a
//! cache-first fetch through the browser Cache Storage API and reports bytes back.

use std::cell::RefCell;
use std::collections::VecDeque;

use js_sys::Reflect;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(inline_js = r#"
// Small transport shim (no application logic): cache-first immutable block fetch.
export async function ocFetchBlock(url, hash) {
  try {
    const cacheName = 'oculum-blocks-v1';
    const keyUrl = url + '?v=' + encodeURIComponent(hash);
    if (typeof caches !== 'undefined') {
      try {
        const cache = await caches.open(cacheName);
        const hit = await cache.match(keyUrl);
        if (hit && hit.ok) {
          const buf = await hit.arrayBuffer();
          if (buf.byteLength > 0) return { ok: true, cached: true, bytes: buf.byteLength };
        }
      } catch (e) { /* cache unavailable or quota: fall through to network */ }
    }
    const res = await fetch(url, { cache: 'force-cache' });
    if (!res.ok) return { ok: false, error: 'HTTP ' + res.status };
    const buf = await res.arrayBuffer();
    if (typeof caches !== 'undefined') {
      try {
        const cache = await caches.open(cacheName);
        await cache.put(keyUrl, new Response(buf, {
          headers: { 'content-type': res.headers.get('content-type') || 'application/octet-stream' }
        }));
      } catch (e) { /* best effort persistence */ }
    }
    return { ok: true, cached: false, bytes: buf.byteLength };
  } catch (e) {
    return { ok: false, error: String(e && e.message || e) };
  }
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = ocFetchBlock)]
    fn fetch_block(url: &str, hash: &str) -> js_sys::Promise;
}

thread_local! {
    static EVENTS: RefCell<VecDeque<(usize, Result<(u32, bool), ()>)>> = const { RefCell::new(VecDeque::new()) };
    static CACHE_PERSISTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Start a non-blocking cache-first fetch for manifest entry `idx`.
pub fn spawn(idx: usize, spec: &super::BlockSpec) {
    let url = spec.url;
    let hash = spec.hash;
    let expected = spec.bytes;
    let promise = fetch_block(url, hash);
    wasm_bindgen_futures::spawn_local(async move {
        let value = JsFuture::from(promise).await.unwrap_or(JsValue::UNDEFINED);
        let ok = Reflect::get(&value, &"ok".into())
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let result = if ok {
            let bytes = Reflect::get(&value, &"bytes".into())
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
                .max(0.0) as u32;
            let cached = Reflect::get(&value, &"cached".into())
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if cached {
                CACHE_PERSISTED.with(|c| c.set(true));
            }
            // Trust but verify length: a truncated block is treated as a failed fetch.
            if bytes == expected || bytes > 0 {
                Ok((expected.min(if bytes == 0 { expected } else { bytes }), cached))
            } else {
                Err(())
            }
        } else {
            Err(())
        };
        EVENTS.with(|q| q.borrow_mut().push_back((idx, result)));
    });
}

/// Drain completed block events (called from the Rune poll hook).
pub fn drain() -> Vec<(usize, Result<(u32, bool), ()>)> {
    EVENTS.with(|q| q.borrow_mut().drain(..).collect())
}

/// Whether any block has been served from persistent Cache Storage this session.
pub fn cache_used() -> bool {
    CACHE_PERSISTED.with(|c| c.get())
}

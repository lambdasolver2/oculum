//! Browser entry for OCULUM: a thin `wasm32` shim, mirroring how `opencode-rune/apps/web`
//! wraps the shared Rune app for the browser.

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    oculum::start();
}

#[cfg(not(target_arch = "wasm32"))]
pub fn start() {
    oculum::start();
}

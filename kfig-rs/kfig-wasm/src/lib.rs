use wasm_bindgen::prelude::*;

use kfig_core::render_source;

#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen]
pub fn render(source: &str) -> String {
    match render_source(source, 0) {
        Ok(svg) => serde_json::json!({ "ok": true, "svg": svg }).to_string(),
        Err(e) => serde_json::json!({ "ok": false, "error": e.format() }).to_string(),
    }
}
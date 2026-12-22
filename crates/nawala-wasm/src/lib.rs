use wasm_bindgen::prelude::wasm_bindgen;

/// Core version, so the playground can show which engine it runs.
#[wasm_bindgen]
#[must_use]
pub fn version() -> String {
    nawala_core::VERSION.to_owned()
}

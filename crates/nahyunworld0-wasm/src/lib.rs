use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn videos_json(category: &str, query: &str) -> String {
    nahyunworld0_core::videos_json(category, query)
}

#[wasm_bindgen]
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    nahyunworld0_core::watchlist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn irl_prompt(seed: u32) -> String {
    nahyunworld0_core::irl_prompt(seed).to_string()
}

#[wasm_bindgen]
pub fn channel_meta_json() -> String {
    nahyunworld0_core::channel_meta_json()
}

#[wasm_bindgen]
pub fn channel_url() -> String {
    nahyunworld0_core::CHANNEL_URL.to_string()
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    nahyunworld0_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    nahyunworld0_core::viewport_tier(width).to_string()
}

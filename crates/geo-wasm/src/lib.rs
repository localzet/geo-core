//! Thin WebAssembly transport over the native matching kernel.
#![forbid(unsafe_code)]
use localzet_geo_core::{GroupRequest, Request, compare, group_cartographic};
use wasm_bindgen::prelude::*;

const MAX_INPUT_BYTES: usize = 32 * 1024 * 1024;

fn checked(input: &str) -> Result<(), String> {
    if input.len() > MAX_INPUT_BYTES {
        return Err("input exceeds 32 MiB".into());
    }
    Ok(())
}

fn compare_json_impl(input: &str) -> Result<String, String> {
    checked(input)?;
    let q: Request = serde_json::from_str(input).map_err(|e| e.to_string())?;
    serde_json::to_string(&compare(&q)?).map_err(|e| e.to_string())
}

fn group_json_impl(input: &str) -> Result<String, String> {
    checked(input)?;
    let q: GroupRequest = serde_json::from_str(input).map_err(|e| e.to_string())?;
    serde_json::to_string(&group_cartographic(&q)?).map_err(|e| e.to_string())
}

#[wasm_bindgen]
pub fn compare_json(input: &str) -> Result<String, JsError> {
    compare_json_impl(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn group_json(input: &str) -> Result<String, JsError> {
    group_json_impl(input).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn kernel_version() -> String {
    env!("CARGO_PKG_VERSION").into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_transport_uses_same_reports() {
        let q = include_str!("../../../fixtures/exact.json");
        let g = include_str!("../../../fixtures/group-exact.json");
        let r: serde_json::Value = serde_json::from_str(&compare_json_impl(q).unwrap()).unwrap();
        assert_eq!(r["legal_confirmation"], false);
        assert_eq!(r["matches"][0]["status"], "strong_candidate");
        let r: serde_json::Value = serde_json::from_str(&group_json_impl(g).unwrap()).unwrap();
        assert_eq!(r["pairs"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn invalid_transport_input_is_rejected() {
        assert!(compare_json_impl("{}").is_err());
        assert!(group_json_impl("not json").is_err());
        assert!(checked(&" ".repeat(MAX_INPUT_BYTES + 1)).is_err());
    }
}

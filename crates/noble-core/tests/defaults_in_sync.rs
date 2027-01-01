//! The browser demo ships a copy of the defaults. It has to match the Rust side.
#[test]
fn ui_defaults_match() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/lib/defaults.json");
    let ui: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let rust: serde_json::Value = serde_json::from_str(&serde_json::to_string(&noble_core::model::Settings::default()).unwrap()).unwrap();
    assert_eq!(
        ui, rust,
        "run: cargo run -p noble-core --example defaults > ui/src/lib/defaults.json"
    );
}

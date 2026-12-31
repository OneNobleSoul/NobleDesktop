//! Prints the default settings. Regenerate the UI copy with
//! `cargo run -p noble-core --example defaults > ui/src/lib/defaults.json`.
fn main() {
    println!("{}", serde_json::to_string_pretty(&noble_core::model::Settings::default()).unwrap());
}

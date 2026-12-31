//! Gives the tests the manifest of the app. Without it Windows refuses layered child windows,
//! which the wallpaper needs.

use std::env::var;

fn main() {
    let manifest = format!(
        "{}/../../src-tauri/windows/app.manifest",
        var("CARGO_MANIFEST_DIR").unwrap_or_default()
    );
    println!("cargo::rerun-if-changed={manifest}");
    if var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc") {
        for argument in ["/MANIFEST:EMBED", "/MANIFESTUAC:NO", &format!("/MANIFESTINPUT:{manifest}")] {
            println!("cargo::rustc-link-arg={argument}");
        }
    }
}

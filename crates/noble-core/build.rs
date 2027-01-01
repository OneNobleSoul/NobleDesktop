//! Embeds every look in `/looks`, so a new JSON file is all it takes to add one.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let looks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../looks");
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={}", looks.display());

    let mut files: Vec<PathBuf> = fs::read_dir(&looks)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    files.retain(|path| path.extension().is_some_and(|e| e == "json"));
    files.sort();

    let includes: String = files
        .iter()
        .map(|path| format!("    include_bytes!({:?}),\n", path.display().to_string()))
        .collect();
    let code = format!("/// Contents of `/looks/*.json`, sorted by file name.\npub(super) const FILES: &[&[u8]] = &[\n{includes}];\n");
    let target = PathBuf::from(env::var_os("OUT_DIR").ok_or(io::ErrorKind::NotFound)?).join("builtin_looks.rs");
    fs::write(target, code)
}

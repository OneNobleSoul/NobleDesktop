//! Checks the signature of a finished setup the way the app does before it installs an update. Runs in the
//! CI with a key for that run, and before a release with the key of the app.

use noble_core::update::{verify, Version};
use std::env::var;
use std::fs::File;

/// `NOBLE_SETUP` is the full path of the setup, its signature lies beside it. `NOBLE_KEY` names another file
/// with a key than the one of the app, `NOBLE_VERSION` another version than that of this source code.
#[test]
#[ignore = "needs a signed setup"]
fn release_signature_is_valid() {
    let setup = var("NOBLE_SETUP").expect("NOBLE_SETUP is missing");
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let signature = read(&format!("{setup}.sig"));
    let key = var("NOBLE_KEY").map_or(include_str!("../../../src-tauri/update-key.pub").to_owned(), |path| read(&path));
    let version = var("NOBLE_VERSION").unwrap_or(env!("CARGO_PKG_VERSION").into());
    let version = Version::parse(&version).expect("not a version");

    verify(File::open(&setup).unwrap(), &signature, &key, version).expect("the signature is not valid");

    // The same check has to notice a single changed byte and another version.
    let mut changed = std::fs::read(&setup).unwrap();
    changed[0] ^= 1;
    assert!(verify(changed.as_slice(), &signature, &key, version).is_err());
    let other = Version(version.0, version.1, version.2 + 1);
    assert!(verify(File::open(&setup).unwrap(), &signature, &key, other).is_err());
}

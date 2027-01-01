//! What people start from when they write a widget: our example and the page of the wiki.

use noble_core::guests::Package;
use std::path::Path;

#[test]
fn the_example_can_be_installed_and_shared() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/widgets/sanduhr");
    let package = Package::from_folder(&folder).unwrap();
    assert_eq!(package.manifest.id, "sanduhr");
    assert!(package.preview().is_some(), "the gallery shows its picture");
    let shared = Package::from_zip(&package.to_zip().unwrap()).unwrap();
    assert_eq!(shared.files, package.files);
}

#[test]
fn the_widget_of_the_guide_works_as_it_is_written_there() {
    let guide = include_str!("../../../docs/wiki/Eigene-Widgets.md").replace("\r\n", "\n");
    let block = |language: &str| {
        let (_, rest) = guide.split_once(&format!("\n```{language}\n")).unwrap();
        rest.split_once("\n```\n").unwrap().0.to_owned()
    };
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("widget.json"), block("json")).unwrap();
    std::fs::write(folder.path().join("index.html"), block("html")).unwrap();
    let package = Package::from_folder(folder.path()).unwrap();
    assert_eq!((package.manifest.id.as_str(), package.manifest.options.len()), ("hallo", 1));
}

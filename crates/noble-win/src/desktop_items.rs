//! What lies on the desktop, for the panel that stands in for hidden icons.

use crate::apps::is_program;
use crate::folders::{self, Folder};
use crate::Result;
use noble_core::files::is_hidden;
use serde::Serialize;
use std::path::Path;

/// More than anybody scrolls through.
const MAX_ITEMS: usize = 500;

/// In the order of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    Folder,
    /// What [`crate::apps::launch`] starts.
    Program,
    File,
}

/// Mirrors `DesktopItem` in `ui/src/lib/types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopItem {
    pub path: String,
    /// As Explorer shows it.
    pub name: String,
    pub kind: ItemKind,
}

/// The desktop of the user together with the one all users share: folders, programs, files, each
/// sorted by name. Asks Explorer extensions for the names, so do not call it from the UI thread.
pub fn list() -> Result<Vec<DesktopItem>> {
    let mut items = read_both(&folders::path(Folder::Desktop)?, &folders::path(Folder::PublicDesktop)?)?;
    imp::use_shown_names(&mut items);
    Ok(sorted(items))
}

/// Some PCs have no shared desktop, and a folder that was moved can be both at once.
fn read_both(own: &Path, shared: &Path) -> Result<Vec<DesktopItem>> {
    let mut items = read(own)?;
    if shared != own && shared.try_exists()? {
        items.extend(read(shared)?);
    }
    Ok(items)
}

fn read(folder: &Path) -> Result<Vec<DesktopItem>> {
    let mut items = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        // Fails for a file that was removed just now.
        let (Ok(info), Ok(name)) = (entry.metadata(), entry.file_name().into_string()) else {
            continue;
        };
        if is_hidden(&name, &info) || name.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        let path = entry.path();
        let kind = if info.is_dir() || (info.is_symlink() && path.is_dir()) {
            ItemKind::Folder
        } else if is_program(&name) {
            ItemKind::Program
        } else {
            ItemKind::File
        };
        items.push(DesktopItem {
            path: path.to_string_lossy().into_owned(),
            name: if kind == ItemKind::Folder {
                name
            } else {
                without_link_ending(name)
            },
            kind,
        });
    }
    Ok(items)
}

/// Explorer never shows these two, whatever the user has chosen for other endings.
fn without_link_ending(mut name: String) -> String {
    let ending = name.rfind('.').unwrap_or_default();
    if ending > 0 && [".lnk", ".url"].iter().any(|e| name[ending..].eq_ignore_ascii_case(e)) {
        name.truncate(ending);
    }
    name
}

fn sorted(mut items: Vec<DesktopItem>) -> Vec<DesktopItem> {
    items.sort_by_cached_key(|item| (item.kind, imp::sort_key(&item.name)));
    items.truncate(MAX_ITEMS);
    items
}

#[cfg(not(windows))]
mod imp {
    use super::DesktopItem;

    pub fn use_shown_names(_: &mut [DesktopItem]) {}

    pub fn sort_key(name: &str) -> Vec<u8> {
        name.to_lowercase().into_bytes()
    }
}

#[cfg(windows)]
mod imp {
    use super::DesktopItem;
    use crate::apps::{shown_name, Com};
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::Globalization::{LCMapStringEx, LCMAP_SORTKEY, LINGUISTIC_IGNORECASE, SORT_DIGITSASNUMBERS};

    /// Folders can have a translated name, and the user decides about the endings of files.
    pub fn use_shown_names(items: &mut [DesktopItem]) {
        let _com = Com::init();
        for item in items {
            if let Some(name) = shown_name(&item.path).filter(|name| !name.trim().is_empty()) {
                item.name = name;
            }
        }
    }

    /// Bytes that sort like the names in Explorer: in the language of the user, and 2 before 10.
    pub fn sort_key(name: &str) -> Vec<u8> {
        let text = HSTRING::from(name);
        let flags = LCMAP_SORTKEY | (LINGUISTIC_IGNORECASE | SORT_DIGITSASNUMBERS).0;
        // SAFETY: null is the language of the user. Windows writes no more than the buffer holds.
        let map = |key: Option<&mut [u16]>| unsafe { LCMapStringEx(PCWSTR::null(), flags, &text, key, None, None, LPARAM(0)) };
        // Sort keys are counted in bytes, so this is twice the room.
        let mut key = vec![0u16; map(None).max(0) as usize];
        let length = map(Some(&mut key)).max(0) as usize;
        if length == 0 {
            return name.to_lowercase().into_bytes();
        }
        key.into_iter().flat_map(u16::to_le_bytes).take(length).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, kind: ItemKind) -> DesktopItem {
        DesktopItem {
            path: String::new(),
            name: name.into(),
            kind,
        }
    }

    fn names(items: &[DesktopItem]) -> Vec<&str> {
        items.iter().map(|item| item.name.as_str()).collect()
    }

    /// A new empty folder for one test.
    fn folder(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("noble-desktop-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn the_shared_desktop_may_be_missing_or_the_same() {
        let own = folder("own");
        std::fs::write(own.join("a.txt"), "").unwrap();
        let count = |shared: &Path| read_both(&own, shared).map(|items| items.len());
        let counts = [&own, &own.join("missing"), &own.join("a.txt")].map(|shared| count(shared).ok());
        let gone = read_both(&own.join("missing"), &own).is_err();
        std::fs::remove_dir_all(&own).unwrap();
        assert_eq!(counts, [Some(1), Some(1), None], "once, once, and an error that is told");
        assert!(gone, "without the own desktop there is nothing to show");
    }

    #[test]
    fn a_folder_is_read_without_what_explorer_hides() {
        let folder = folder("read");
        std::fs::create_dir_all(folder.join("Alte.lnk")).unwrap();
        for file in ["desktop.ini", "Editor.LNK", "setup.exe", "Seite.url", "Notiz 1.2.txt"] {
            std::fs::write(folder.join(file), "").unwrap();
        }
        let items = sorted(read(&folder).unwrap());
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(names(&items), ["Alte.lnk", "Editor", "setup.exe", "Notiz 1.2.txt", "Seite"]);
        assert_eq!(
            items.iter().map(|item| item.kind).collect::<Vec<_>>(),
            [
                ItemKind::Folder,
                ItemKind::Program,
                ItemKind::Program,
                ItemKind::File,
                ItemKind::File
            ]
        );
        assert_eq!(items[1].path, folder.join("Editor.LNK").to_string_lossy());
        assert!(read(&folder).is_err(), "a missing folder is no empty desktop");
    }

    #[test]
    fn only_the_endings_of_links_go() {
        let plain = |name: &str| without_link_ending(name.into());
        assert_eq!(plain("Spiel.Url"), "Spiel");
        assert_eq!(plain("a.lnk.txt"), "a.lnk.txt");
        assert_eq!(plain("Größe"), "Größe");
        assert_eq!(plain(".url"), ".url");
    }

    #[test]
    fn folders_come_first_and_long_lists_end() {
        let mut items = vec![
            item("b", ItemKind::File),
            item("Z", ItemKind::Program),
            item("a", ItemKind::Program),
        ];
        items.extend((0..600).map(|i| item(&format!("{i:03}"), ItemKind::Folder)));
        let few = sorted(items[..3].to_vec());
        assert_eq!(names(&few), ["a", "Z", "b"]);
        let many = sorted(items);
        assert_eq!((many.len(), many[0].name.as_str()), (500, "000"));
    }

    #[test]
    fn json_matches_the_ui_type() {
        assert_eq!(
            serde_json::to_value(item("Brief", ItemKind::File)).unwrap(),
            serde_json::json!({ "path": "", "name": "Brief", "kind": "file" })
        );
    }

    #[cfg(windows)]
    #[test]
    fn names_sort_like_in_explorer() {
        let order = |names: &[&str]| {
            let items = names.iter().map(|name| item(name, ItemKind::File)).collect();
            sorted(items).into_iter().map(|item| item.name).collect::<Vec<_>>()
        };
        assert_eq!(
            order(&["Zoo", "Übung", "udo", "Bild 10", "bild 2"]),
            ["bild 2", "Bild 10", "Übung", "udo", "Zoo"]
        );
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "depends on the files of this PC"]
    fn reads_the_real_desktop_folder() {
        let folder = folders::path(Folder::Desktop).unwrap();
        let (link, hidden) = (folder.join("Noble Probe.url"), folder.join("Noble Versteckt.txt"));
        std::fs::write(&link, "[InternetShortcut]\r\nURL=https://example.com/\r\n").unwrap();
        std::fs::write(&hidden, "").unwrap();
        std::process::Command::new("attrib").arg("+h").arg(&hidden).status().unwrap();
        let items = list();
        std::fs::remove_file(link).unwrap();
        std::fs::remove_file(hidden).unwrap();
        let items = items.unwrap();
        let names = names(&items);
        println!("{} items", items.len());
        assert!(names.contains(&"Noble Probe"));
        assert!(!names
            .iter()
            .any(|name| name.starts_with("Noble Versteckt") || name.starts_with("desktop.ini") || name.ends_with(".lnk")));
    }
}

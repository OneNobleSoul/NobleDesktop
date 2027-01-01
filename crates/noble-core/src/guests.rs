//! Widgets made by other people: the format of their packages, its checks and the folder they live in.
//!
//! A package is a zip file with `widget.json`, `index.html` and what the page needs. It comes from
//! strangers, so sizes are counted while unpacking and every name has to match a small grammar:
//! segments of `[A-Za-z0-9._-]` without a leading dot, separated by `/`.

use crate::model::LocalText;
use crate::{CoreError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Extension of a package.
pub const EXTENSION: &str = "noblewidget";
/// `WidgetInstance::kind` of an installed widget is this plus its id.
pub const KIND_PREFIX: &str = "guest-";
/// Widgets that fit in at the same time. Each one has an address of its own.
pub const SLOTS: u32 = 32;
pub const MAX_PACKAGE_BYTES: usize = 2 * 1024 * 1024;
/// All files of a package together.
pub const MAX_UNPACKED: usize = 4 * 1024 * 1024;
pub const MAX_FILE: usize = 2 * 1024 * 1024;
pub const MAX_FILES: usize = 64;
/// Bytes of a name inside of a package, and the folders it may be deep.
pub const MAX_PATH: usize = 120;
pub const MAX_DEPTH: usize = 4;
/// What a widget may store, as JSON.
pub const MAX_DATA: usize = 16 * 1024;
pub const MAX_PREVIEW: usize = 256 * 1024;

/// CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Size {
    pub w: u32,
    pub h: u32,
}

/// An option the user can change. Mirrors `GuestOption` in `ui/src/lib/types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuestOption {
    /// `[a-zA-Z][a-zA-Z0-9_]{0,31}`, never `surface`.
    pub key: String,
    pub label: LocalText,
    /// Only shown while another option before this one has that value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<GuestWhen>,
    #[serde(flatten)]
    pub value: GuestValue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestWhen {
    pub key: String,
    pub value: String,
}

/// Kind of an option with the value it starts with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum GuestValue {
    Text { default: String },
    Date { default: String },
    Timezone { default: String },
    Toggle { default: bool },
    Number { default: f64, min: f64, max: f64 },
    Choice { default: String, options: Vec<GuestChoice> },
    Lines { default: String, hint: LocalText },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuestChoice {
    pub value: String,
    pub label: LocalText,
}

/// Content of `widget.json`. Unknown fields are ignored.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Manifest {
    /// Always 1.
    pub format: u32,
    /// `[a-z0-9-]{1,48}`, see `looks::check_id`.
    pub id: String,
    /// 1 to 60 characters.
    pub name: LocalText,
    /// Up to 300 characters.
    #[serde(default)]
    pub description: LocalText,
    /// Up to 60 characters. Nobody checks who wrote the file.
    #[serde(default)]
    pub author: String,
    /// 1 to 20 characters from `[0-9A-Za-z.+-]`.
    pub version: String,
    /// 80..=1200 by 80..=960.
    pub size: Size,
    /// Half the size without it, at least 80.
    #[serde(default)]
    pub min: Option<Size>,
    /// Twice the size without it, at most 1200 by 960.
    #[serde(default)]
    pub max: Option<Size>,
    /// Drawn on the surface of the look.
    #[serde(default = "yes")]
    pub surface: bool,
    /// At most 12.
    #[serde(default)]
    pub options: Vec<GuestOption>,
}

fn yes() -> bool {
    true
}

/// An installed widget, or one that was opened and not installed yet.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GuestWidget {
    pub id: String,
    /// [`KIND_PREFIX`] and the id.
    pub kind: String,
    pub name: LocalText,
    pub description: LocalText,
    pub author: String,
    pub version: String,
    pub size: Size,
    pub min: Size,
    pub max: Size,
    pub surface: bool,
    pub options: Vec<GuestOption>,
    /// 0..[`SLOTS`], its page is `http://widget.w<slot>.localhost/<id>/index.html`.
    pub slot: u32,
    /// Grows with every install, so open pages load again.
    pub revision: u32,
    /// Installed from a folder in this run. Only these can be reloaded.
    pub linked: bool,
    /// Why the file cannot be used. Then it can only be removed.
    pub broken: Option<String>,
}

/// Mirrors `GuestList` in `ui/src/lib/types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
pub struct GuestList {
    /// False when the WebView2 of this PC cannot keep a widget away from the network.
    pub supported: bool,
    /// Its version, or empty.
    pub webview: String,
    pub widgets: Vec<GuestWidget>,
}

/// An opened package, with everything worth knowing before it is installed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GuestOffer {
    /// Names exactly this package for the installation. Works once.
    pub token: String,
    pub widget: GuestWidget,
    /// Data URL of [`Package::preview`].
    pub preview: Option<String>,
    pub files: usize,
    pub bytes: usize,
    /// The installed widget with the same id.
    pub replaces: Option<GuestReplaced>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GuestReplaced {
    pub version: String,
    pub author: String,
}

/// Why the page of a widget was taken away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GuestStop {
    /// It no longer answers.
    Silent,
    /// Too many requests.
    Flood,
    /// It went to another page.
    Left,
    /// It never said that it is ready.
    NoStart,
}

/// A package that passed all checks.
#[derive(Debug, Clone, PartialEq)]
pub struct Package {
    pub manifest: Manifest,
    /// Name inside of the package to content.
    pub files: BTreeMap<String, Vec<u8>>,
}

impl Package {
    /// Unpacks and checks a package from strangers. Counts real bytes and ignores the sizes in the
    /// header. Refuses encrypted entries, links, names that differ only in case, files of other kinds
    /// than html css js json svg png jpg jpeg webp gif woff2 txt md, and compression other than
    /// stored and deflate. One folder around everything is removed.
    ///
    /// Errors: `this is not a widget file`, `the widget is too large`, `widget.json is missing`,
    /// `widget.json: <field>: <reason>`, `index.html is missing`, `index.html does not load /noble-1.js`,
    /// `<path>: files of this kind are not allowed`, `<path>: this name is not allowed`,
    /// `this widget needs a newer version of NobleDesktop`.
    pub fn from_zip(bytes: &[u8]) -> Result<Self> {
        let _ = bytes;
        Err(CoreError::not_available())
    }

    /// Reads a folder an author works in. Same rules and errors as [`Package::from_zip`]. Names with a
    /// leading dot are skipped, links are refused.
    pub fn from_folder(folder: &Path) -> Result<Self> {
        let _ = folder;
        Err(CoreError::not_available())
    }

    /// Packs the files again. Nothing of the original container is kept.
    pub fn to_zip(&self) -> Result<Vec<u8>> {
        Err(CoreError::not_available())
    }

    /// Kind and content of `preview.png`, `.webp` or `.jpg` in the root, up to [`MAX_PREVIEW`].
    pub fn preview(&self) -> Option<(&'static str, &[u8])> {
        None
    }

    /// Size of all files together.
    pub fn bytes(&self) -> usize {
        self.files.values().map(Vec::len).sum()
    }

    /// The widget as the UI shows it, with the sizes the manifest leaves out.
    pub fn widget(&self, slot: u32, revision: u32, linked: bool) -> GuestWidget {
        let manifest = self.manifest.clone();
        let size = manifest.size;
        let half = Size {
            w: (size.w / 2).max(80),
            h: (size.h / 2).max(80),
        };
        let double = Size {
            w: size.w.saturating_mul(2).min(1200),
            h: size.h.saturating_mul(2).min(960),
        };
        GuestWidget {
            kind: format!("{KIND_PREFIX}{}", manifest.id),
            id: manifest.id,
            name: manifest.name,
            description: manifest.description,
            author: manifest.author,
            version: manifest.version,
            size,
            min: manifest.min.unwrap_or(half),
            max: manifest.max.unwrap_or(double),
            surface: manifest.surface,
            options: manifest.options,
            slot,
            revision,
            linked,
            broken: None,
        }
    }
}

/// Type of a file for the browser, with `charset=utf-8` for texts. `None` for files that are kept
/// but never served, such as `txt` and `md`.
pub fn mime(path: &str) -> Option<&'static str> {
    let _ = path;
    None
}

/// The installed widgets: `<id>.noblewidget` and what each one has stored in `<id>.json`.
#[derive(Debug)]
pub struct GuestStore {
    dir: PathBuf,
}

impl GuestStore {
    /// Reads all packages in the folder `widgets` below `data` and gives each a slot. A file that is
    /// damaged or has another name than its id is listed as broken. Never fails.
    pub fn open(data: &Path) -> Self {
        Self { dir: data.join("widgets") }
    }

    /// Folder of the packages.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Sorted by id, the broken ones too.
    pub fn list(&self) -> Vec<GuestWidget> {
        Vec::new()
    }

    /// Writes a package and replaces one with the same id, which keeps its slot and what it has
    /// stored. Error `refused: 32 widgets are installed already`.
    pub fn install(&mut self, package: &Package, linked: bool) -> Result<GuestWidget> {
        let _ = (package, linked);
        Err(CoreError::not_available())
    }

    /// Deletes a package, what it has stored and both backups. `NotFound` for an unknown id.
    pub fn remove(&mut self, id: &str) -> Result<()> {
        Err(CoreError::NotFound(id.to_owned()))
    }

    /// An installed package, for sharing it, its preview and the backup.
    pub fn package(&self, id: &str) -> Option<&Package> {
        let _ = id;
        None
    }

    /// A file for the page in `slot`. Only exact names of the widget that has this slot.
    pub fn read(&self, slot: u32, id: &str, path: &str) -> Option<&[u8]> {
        let _ = (slot, id, path);
        None
    }

    /// What a widget has stored, `Null` when nothing.
    pub fn data(&self, id: &str) -> Value {
        let _ = id;
        Value::Null
    }

    /// Stores up to [`MAX_DATA`] bytes of JSON with `store::write_json`. Errors: `NotFound` for an
    /// unknown id, `refused: the data of a widget may have 16 KB`.
    pub fn save_data(&mut self, id: &str, value: &Value) -> Result<()> {
        let _ = value;
        Err(CoreError::NotFound(id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn options_look_the_same_in_the_ui() {
        let options = json!([
            { "key": "title", "label": { "de": "Titel", "en": "Title" }, "type": "text", "default": "" },
            { "key": "big", "label": "Big", "type": "toggle", "default": true },
            { "key": "minutes", "label": "Minutes", "type": "number", "default": 3.0, "min": 1.0, "max": 60.0,
              "when": { "key": "big", "value": "true" } },
            { "key": "style", "label": "Style", "type": "choice", "default": "a",
              "options": [{ "value": "a", "label": "A" }, { "value": "b", "label": "B" }] },
            { "key": "list", "label": "List", "type": "lines", "default": "", "hint": "One per line" }
        ]);
        let manifest: Manifest = serde_json::from_value(json!({
            "format": 1, "id": "hourglass", "name": "Hourglass", "version": "1.0",
            "size": { "w": 220, "h": 260 }, "options": options, "future": 1
        }))
        .unwrap();
        assert!(manifest.surface);
        assert_eq!(serde_json::to_value(&manifest.options).unwrap(), options);
    }
}

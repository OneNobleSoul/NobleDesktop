//! Widgets made by other people: the format of their packages, its checks and the folder they live in.
//!
//! A package is a zip file with `widget.json`, `index.html` and what the page needs. It comes from
//! strangers, so sizes are counted while unpacking and every name has to match a small grammar:
//! segments of `[A-Za-z0-9._-]` without a leading dot, separated by `/`.

mod manifest;
mod package;
mod store;

pub use store::GuestStore;

use crate::model::LocalText;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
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

impl GuestStop {
    /// As in `ui/src/lib/types.ts`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Silent => "silent",
            Self::Flood => "flood",
            Self::Left => "left",
            Self::NoStart => "noStart",
        }
    }
}

/// A package that passed all checks.
#[derive(Debug, Clone, PartialEq)]
pub struct Package {
    pub manifest: Manifest,
    /// Name inside of the package to content.
    pub files: BTreeMap<String, Vec<u8>>,
}

impl Package {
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
    Some(match extension(path)?.as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "woff2" => "font/woff2",
        _ => return None,
    })
}

fn extension(path: &str) -> Option<String> {
    path.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase())
}

/// Part of a file from a stranger for a message: one short line without invisible characters.
fn printable(text: &str) -> String {
    const MOST: usize = 200;
    let is_visible = |c: char| c.is_alphanumeric() || c.is_ascii_graphic() || c == ' ';
    let shown: String = text.chars().take(MOST).map(|c| if is_visible(c) { c } else { '?' }).collect();
    if text.chars().nth(MOST).is_some() {
        shown + "..."
    } else {
        shown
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

    #[test]
    fn reasons_have_the_names_of_the_ui() {
        for name in ["silent", "flood", "left", "noStart"] {
            let reason: GuestStop = serde_json::from_value(json!(name)).unwrap();
            assert_eq!(reason.name(), name);
        }
    }

    #[test]
    fn serves_only_known_kinds() {
        assert_eq!(mime("a/b/index.html"), Some("text/html; charset=utf-8"));
        assert_eq!(mime("Bild.PNG"), Some("image/png"));
        for name in ["a.txt", "a.md", "a.exe", "a.html.exe", "html", "", "a.", "png/a"] {
            assert_eq!(mime(name), None, "{name}");
        }
    }
}

//! Widgets from other people: installing them, and serving their pages to the desk.

mod flood;
#[cfg(all(test, windows))]
mod probe;
mod scheme;

pub use scheme::{serve, SCHEME};

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use noble_core::guests::{GuestList, GuestOffer, GuestReplaced, GuestStop, GuestWidget, Package, EXTENSION, MAX_PACKAGE_BYTES};
use noble_core::store::new_id;
use noble_core::CoreError;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::commands::{data_url, read_limited};
use crate::error::{AppError, Result};
use crate::log::log;
use crate::state::{lock, AppState};

/// First version of WebView2 that knows the header which cuts a page off from the network.
const MIN_WEBVIEW: u32 = 152;
/// Longest side of the picture in a package. A small file can unpack to a picture that fills the memory.
const MAX_PREVIEW_SIDE: u32 = 2048;

/// A package the user is asked about. Only what was shown can be installed.
pub struct Offer {
    pub token: String,
    pub package: Package,
    /// Where it was read from, when that is a folder somebody works in.
    pub folder: Option<PathBuf>,
}

/// Version of the WebView2 that shows our windows, empty when it is not known. Asked only once: Windows
/// updates it while the app runs, and the windows stay on the one they were opened with.
fn webview() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION.get_or_init(|| tauri::webview_version().unwrap_or_default())
}

/// Whether the WebView2 with this version number can keep a widget away from the network. Other systems
/// would treat its page like one of ours.
fn is_supported(webview: &str, is_windows: bool) -> bool {
    let major = webview.split('.').next().and_then(|number| number.parse::<u32>().ok());
    is_windows && major.is_some_and(|major| major >= MIN_WEBVIEW)
}

pub fn list(app: &AppHandle) -> GuestList {
    GuestList {
        supported: is_supported(webview(), cfg!(windows)),
        webview: webview().to_owned(),
        widgets: lock(&app.state::<AppState>().guests).list(),
    }
}

/// Reads and checks a file or a folder and keeps it as [`Offer`] until it is installed or another one is opened.
/// Without a path it asks for one, `None` when the user closes the dialog. Errors are those of
/// `Package::from_zip` and `the file is in a network`.
pub fn open(app: &AppHandle, path: Option<PathBuf>, folder: bool) -> Result<Option<GuestOffer>> {
    let path = match path {
        Some(path) if is_network(&path) => return Err(AppError::msg("the file is in a network")),
        Some(path) => path,
        None => match ask(app, folder) {
            Some(path) => path,
            None => return Ok(None),
        },
    };
    let is_folder = path.is_dir();
    let package = if is_folder {
        Package::from_folder(&path)?
    } else {
        Package::from_zip(&read_limited(&path, MAX_PACKAGE_BYTES)?)?
    };
    let state = app.state::<AppState>();
    let installed = lock(&state.guests)
        .list()
        .into_iter()
        .find(|widget| widget.id == package.manifest.id);
    let (slot, revision) = installed.as_ref().map_or((0, 0), |widget| (widget.slot, widget.revision));
    let offer = GuestOffer {
        token: new_id(),
        widget: package.widget(slot, revision, is_folder),
        preview: picture(&package),
        files: package.files.len(),
        bytes: package.bytes(),
        replaces: installed.filter(|widget| widget.broken.is_none()).map(|widget| GuestReplaced {
            version: widget.version,
            author: widget.author,
        }),
    };
    *lock(&state.guest_offer) = Some(Offer {
        token: offer.token.clone(),
        package,
        folder: is_folder.then_some(path),
    });
    Ok(Some(offer))
}

fn ask(app: &AppHandle, folder: bool) -> Option<PathBuf> {
    let dialog = app.dialog().file();
    let chosen = if folder {
        dialog.blocking_pick_folder()
    } else {
        dialog.add_filter("NobleDesktop Widget", &[EXTENSION]).blocking_pick_file()
    };
    chosen.and_then(|path| path.into_path().ok())
}

/// Opening such a path makes Windows sign in at whatever computer it names. In the dialog of Windows the
/// user has done that already, but a dropped file only looks like one.
fn is_network(path: &Path) -> bool {
    path.to_string_lossy().chars().take(2).filter(|c| matches!(c, '\\' | '/')).count() == 2
}

/// Installs the package that was shown and sends `guests`. Errors: `not found: the widget is no longer open`,
/// `refused: 32 widgets are installed already`.
pub fn install(app: &AppHandle, token: &str) -> Result<GuestWidget> {
    let state = app.state::<AppState>();
    let widget = {
        let mut open = lock(&state.guest_offer);
        let offer = open.as_ref().filter(|offer| offer.token == token);
        let offer = offer.ok_or_else(|| CoreError::NotFound("the widget is no longer open".into()))?;
        let widget = lock(&state.guests).install(&offer.package, offer.folder.is_some())?;
        let mut folders = lock(&state.guest_folders);
        // Only now, so that the user can try again when there was no room.
        match open.take().and_then(|offer| offer.folder) {
            Some(folder) => folders.insert(widget.id.clone(), folder),
            None => folders.remove(&widget.id),
        };
        widget
    };
    changed(app)?;
    Ok(widget)
}

/// Reads the folder of a linked widget again. Errors: `NotFound` when it is not linked,
/// `refused: the id has changed`, and those of `Package::from_folder`.
pub fn reload(app: &AppHandle, id: &str) -> Result<GuestWidget> {
    let state = app.state::<AppState>();
    let folder = lock(&state.guest_folders).get(id).cloned();
    let package = Package::from_folder(&folder.ok_or_else(|| CoreError::NotFound(id.to_owned()))?)?;
    if package.manifest.id != id {
        return Err(CoreError::Refused("the id has changed".into()).into());
    }
    let widget = lock(&state.guests).install(&package, true)?;
    changed(app)?;
    Ok(widget)
}

/// Deletes the widget with everything it has stored and sends `guests`.
pub fn remove(app: &AppHandle, id: &str) -> Result<()> {
    let state = app.state::<AppState>();
    lock(&state.guests).remove(id)?;
    lock(&state.guest_folders).remove(id);
    changed(app)
}

/// Asks for a place and writes the package there. Returns the path, or `None` when cancelled.
pub fn export(app: &AppHandle, id: &str) -> Result<Option<String>> {
    let packed = lock(&app.state::<AppState>().guests).package(id).map(Package::to_zip);
    let packed = packed.ok_or_else(|| CoreError::NotFound(id.to_owned()))??;
    let dialog = app
        .dialog()
        .file()
        .add_filter("NobleDesktop Widget", &[EXTENSION])
        .set_file_name(format!("{id}.{EXTENSION}"));
    let Some(path) = dialog.blocking_save_file().and_then(|path| path.into_path().ok()) else {
        return Ok(None);
    };
    // Not `write_atomic`: that would put its backup next to files of the user.
    std::fs::write(&path, packed)?;
    Ok(Some(path.display().to_string()))
}

/// Data URL of the picture in the package.
pub fn preview(app: &AppHandle, id: &str) -> Option<String> {
    picture(lock(&app.state::<AppState>().guests).package(id)?)
}

fn picture(package: &Package) -> Option<String> {
    let (kind, bytes) = package.preview()?;
    let size = noble_image::probe(bytes).ok()?;
    (size.width.max(size.height) <= MAX_PREVIEW_SIDE).then(|| data_url(kind, bytes))
}

/// What the widget has stored, `Null` when nothing.
pub fn data(app: &AppHandle, id: &str) -> Result<Value> {
    Ok(lock(&app.state::<AppState>().guests).data(id)?)
}

/// Stores at most 16 KB and sends `guest:data` to the desks. Errors: `NotFound`,
/// `refused: the data of a widget may have 16 KB`.
pub fn save_data(app: &AppHandle, id: &str, instance: &str, value: &Value) -> Result<()> {
    lock(&app.state::<AppState>().guests).save_data(id, value)?;
    let data = json!({ "id": id, "instance": instance, "value": value });
    for label in app.webview_windows().into_keys().filter(|label| scheme::is_desk(label)) {
        app.emit_to(label, "guest:data", &data)?;
    }
    Ok(())
}

/// Writes `widget <id> stopped: <reason>` into the log, when there is such a widget. The reason is written
/// like in `ipc.ts`, the smoke test reads it.
pub fn stopped(app: &AppHandle, id: &str, reason: GuestStop) {
    let is_installed = lock(&app.state::<AppState>().guests).package(id).is_some();
    if is_installed {
        log!("widget {id} stopped: {}", reason.name());
    }
}

fn changed(app: &AppHandle) -> Result<()> {
    Ok(app.emit("guests", list(app))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_a_new_webview() {
        assert!(is_supported("152.0.3500.10", true));
        assert!(is_supported("160.0.1.1 beta", true));
        assert!(
            !is_supported("152.0.3500.10", false),
            "other systems would let its page call commands"
        );
        for old in ["", "x", "151.9.9.9", "99", "-152.1", "+152x"] {
            assert!(!is_supported(old, true), "{old}");
        }
    }

    #[test]
    fn knows_paths_to_other_computers() {
        for path in [
            r"\\server\share\a.noblewidget",
            "//server/share",
            r"\/server\share",
            r"\\?\UNC\server\share",
        ] {
            assert!(is_network(Path::new(path)), "{path}");
        }
        for path in [r"C:\Widgets\a.noblewidget", "/home/a.noblewidget", "a"] {
            assert!(!is_network(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn shows_only_pictures_of_a_sane_size() {
        let package = |width: u32| {
            // Only the header counts here: size, 8 bits, colour, and the checksum over it.
            let mut header = [
                b"IHDR".to_vec(),
                width.to_be_bytes().to_vec(),
                40u32.to_be_bytes().to_vec(),
                vec![8, 6, 0, 0, 0],
            ]
            .concat();
            let checksum = crc(&header);
            header.extend(checksum.to_be_bytes());
            let png = [
                b"\x89PNG\r\n\x1a\n\0\0\0\x0d".to_vec(),
                header,
                b"\0\0\0\0IDAT\x35\xaf\x06\x1e".to_vec(),
            ]
            .concat();
            let manifest = json!({ "format": 1, "id": "a", "name": "A", "version": "1", "size": { "w": 100, "h": 100 } });
            Package {
                manifest: serde_json::from_value(manifest).unwrap(),
                files: [("preview.png".to_owned(), png)].into(),
            }
        };
        assert!(picture(&package(MAX_PREVIEW_SIDE)).is_some_and(|url| url.starts_with("data:image/png;base64,iVBOR")));
        assert_eq!(picture(&package(MAX_PREVIEW_SIDE + 1)), None);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "needs the library of our windows"]
    fn installs_only_what_was_shown_on_real_windows() {
        let data = std::env::temp_dir().join(format!("nobledesktop-guests-{}", new_id()));
        let (folder, file) = (data.join("work"), data.join("ball.noblewidget"));
        std::fs::create_dir_all(&folder).unwrap();
        let write = |id: &str, version: &str| {
            let manifest = json!({ "format": 1, "id": id, "name": "Ball", "version": version, "size": { "w": 200, "h": 100 } });
            std::fs::write(folder.join("widget.json"), manifest.to_string()).unwrap();
        };
        write("ball", "1");
        std::fs::write(folder.join("index.html"), "<script src=\"/noble-1.js\"></script>").unwrap();
        std::fs::write(&file, Package::from_folder(&folder).unwrap().to_zip().unwrap()).unwrap();
        let app = tauri::Builder::default()
            .any_thread()
            .manage(AppState::open(&data).unwrap())
            .build(tauri::generate_context!(test = true))
            .unwrap();
        let app = app.handle();
        let error = |result: Result<GuestWidget>| result.unwrap_err().to_string();

        let first = open(app, Some(file.clone()), false).unwrap().unwrap();
        let second = open(app, Some(file), false).unwrap().unwrap();
        assert_eq!((second.files, second.replaces.is_some(), second.widget.linked), (2, false, false));
        assert_eq!(error(install(app, &first.token)), "not found: the widget is no longer open");
        assert_eq!(install(app, &second.token).unwrap().version, "1");
        // A second click finds nothing to install.
        assert_eq!(error(install(app, &second.token)), "not found: the widget is no longer open");
        assert_eq!(error(reload(app, "ball")), "not found: ball", "it does not come from a folder");

        write("ball", "2");
        let linked = open(app, Some(folder.clone()), true).unwrap().unwrap();
        assert_eq!(linked.replaces.map(|old| old.version).as_deref(), Some("1"));
        assert!(install(app, &linked.token).unwrap().linked);
        write("ball", "3");
        assert_eq!(reload(app, "ball").unwrap().version, "3");
        write("cube", "4");
        assert_eq!(error(reload(app, "ball")), "refused: the id has changed");

        save_data(app, "ball", "a", &json!({ "n": 1 })).unwrap();
        assert_eq!(super::data(app, "ball").unwrap(), json!({ "n": 1 }));
        remove(app, "ball").unwrap();
        assert_eq!(super::data(app, "ball").unwrap(), Value::Null);
        assert_eq!(list(app).widgets, []);
        let _ = std::fs::remove_dir_all(data);
    }

    /// Checksum of a PNG chunk.
    fn crc(bytes: &[u8]) -> u32 {
        !bytes.iter().fold(!0u32, |crc, byte| {
            (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
                (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg())
            })
        })
    }
}

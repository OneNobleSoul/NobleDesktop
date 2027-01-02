//! What may leave this PC, and what may come out of a backup and into the settings of this PC.

use crate::names::{is_media_name, media_extension};
use crate::{BackupNote, Here, NoteId};
use noble_core::looks::{map_files, parse_look, BACKUP_PREFIX};
use noble_core::model::{Appearance, CursorShape, GuardAction, Look, MessageService, ModuleId, Settings};
use noble_core::sanitize::sanitize_appearance;
use noble_core::store::settings_from;
use noble_core::workspaces::{self, Workspace};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

const MAX_ITEMS: usize = 20;
const MAX_ITEM_CHARS: usize = 80;
/// As many as the settings take.
const MAX_SERVICES: usize = 20;

/// Collects what the user should know, one note for each kind.
#[derive(Debug, Default)]
pub struct Notes(Vec<BackupNote>);

impl Notes {
    pub fn count(&mut self, id: NoteId, count: usize) {
        if count > 0 {
            let count = u32::try_from(count).unwrap_or(u32::MAX);
            let note = self.entry(id);
            note.count = note.count.saturating_add(count);
        }
    }

    /// Counts one and names it.
    pub fn name(&mut self, id: NoteId, item: &str) {
        self.count(id, 1);
        self.item(id, item);
    }

    pub fn extend(&mut self, notes: Vec<BackupNote>) {
        for note in notes {
            self.count(note.id, note.count as usize);
            note.items.iter().for_each(|item| self.item(note.id, item));
        }
    }

    pub fn of(&self, id: NoteId) -> usize {
        self.0.iter().find(|note| note.id == id).map_or(0, |note| note.count as usize)
    }

    pub fn into_list(self) -> Vec<BackupNote> {
        self.0
    }

    fn item(&mut self, id: NoteId, item: &str) {
        let item = clean(item);
        let note = self.entry(id);
        if !item.is_empty() && note.items.len() < MAX_ITEMS {
            note.items.push(item);
        }
    }

    fn entry(&mut self, id: NoteId) -> &mut BackupNote {
        let at = self.0.iter().position(|note| note.id == id).unwrap_or_else(|| {
            self.0.push(BackupNote {
                id,
                count: 0,
                items: Vec::new(),
            });
            self.0.len() - 1
        });
        &mut self.0[at]
    }
}

/// A short text without characters that are invisible or turn the reading direction round.
pub fn clean(text: &str) -> String {
    let hidden =
        |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    let text: String = text.trim().chars().filter(|&c| !hidden(c)).take(MAX_ITEM_CHARS).collect();
    text.trim().to_owned()
}

// Known folders ---------------------------------------------------------------

/// Writes known folders as `{name}`, so a path works for another user and does not say who this one is.
/// The names stand in for whole folders only. Works for a path and within parameters.
pub fn hide_folders(text: &str, folders: &[(&'static str, PathBuf)]) -> String {
    let mut known: Vec<(&str, &str)> = folders
        .iter()
        .filter_map(|(name, path)| Some((*name, path.to_str()?.trim_end_matches(is_separator))))
        .filter(|(_, path)| !path.is_empty())
        .collect();
    // `localappdata` lies in `home`, the longer one says more.
    known.sort_by_key(|(_, path)| std::cmp::Reverse(path.len()));
    let mut hidden = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(next) = rest.chars().next() {
        let starts = !hidden.ends_with(char::is_alphanumeric);
        let found = known.iter().find_map(|(name, path)| Some((name, after(rest, path)?)));
        match found.filter(|_| starts) {
            Some((name, behind)) => {
                hidden.push_str(&format!("{{{name}}}"));
                rest = behind;
            }
            None => {
                hidden.push(next);
                rest = &rest[next.len_utf8()..];
            }
        }
    }
    hidden
}

/// The way back of [`hide_folders`]. A name this PC does not know stays as it is.
pub fn show_folders(text: &str, folders: &[(&'static str, PathBuf)]) -> String {
    let mut shown = text.to_owned();
    for (name, path) in folders {
        let Some(path) = path.to_str() else { continue };
        shown = shown.replace(&format!("{{{name}}}"), path.trim_end_matches(is_separator));
    }
    shown
}

/// The text behind a folder at the start. Windows does not tell capital letters apart, nor slashes.
fn after<'a>(text: &'a str, folder: &str) -> Option<&'a str> {
    let mut rest = text.chars();
    for wanted in folder.chars() {
        let found = rest.next()?;
        let same = found == wanted || (is_separator(found) && is_separator(wanted)) || found.to_lowercase().eq(wanted.to_lowercase());
        if !same {
            return None;
        }
    }
    let rest = rest.as_str();
    let ends = |c: char| is_separator(c) || matches!(c, '"' | '\'' | ',' | ';');
    // A blank alone can belong to the name of another folder, like in `C:\Program Files (x86)`.
    let next_parameter = [" -", " /", " \""].iter().any(|next| rest.starts_with(next));
    (rest.is_empty() || rest.starts_with(ends) || next_parameter).then_some(rest)
}

fn is_separator(c: char) -> bool {
    c == '\\' || c == '/'
}

/// A full path on a drive. Only these are looked for, a path on a network would contact its server and
/// show it the sign-in of Windows. On Unix `/...` counts as well, so that development builds work there.
pub fn is_on_drive(path: &str) -> bool {
    let drive = matches!(path.as_bytes(), [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic());
    drive || (cfg!(unix) && path.starts_with('/') && !path[1..].starts_with(is_separator))
}

/// Shows known folders again and tells whether the path exists here.
fn arrive(path: &mut String, here: &Here) -> bool {
    *path = show_folders(path, here.folders);
    is_on_drive(path) && (here.exists)(Path::new(path.as_str()))
}

// References to pictures ------------------------------------------------------

/// The text of a widget may start like a path, for example a list with `/ Milch`. It is no picture, and
/// opening it would not lead to another computer.
pub fn is_only_text(text: &str) -> bool {
    let text = text.trim_start();
    let starts_like_root = text.starts_with(is_separator) && !text[1..].starts_with(['\\', '/', '?']);
    (starts_like_root || is_on_drive(text)) && media_extension(text).is_none()
}

pub fn reference_to(media: &str) -> String {
    format!("{BACKUP_PREFIX}media/{media}")
}

/// Name of the file in `media` a reference stands for.
pub fn media_of(reference: &str) -> Option<&str> {
    let file = reference.strip_prefix(BACKUP_PREFIX)?.strip_prefix("media/")?;
    is_media_name(file).then_some(file)
}

/// Turns the references of an appearance into paths. `picture` has the path of a file in `media`, when
/// it exists. Everything else that leads to a file is cleared and counted.
fn show_pictures(appearance: &mut Appearance, picture: &dyn Fn(&str) -> Option<String>, notes: &mut Notes) {
    let mut missing = 0;
    map_files(appearance, &mut |reference| {
        let found = media_of(reference).and_then(picture);
        if found.is_none() && is_only_text(reference) {
            return Some(reference.to_owned());
        }
        missing += usize::from(found.is_none());
        found
    });
    notes.count(NoteId::Pictures, missing);
}

/// A cover of a note in the form the app has it. `file:` only ever comes from a reference.
pub fn show_cover(cover: &str, picture: &dyn Fn(&str) -> Option<String>, notes: &mut Notes) -> String {
    if cover.is_empty() || cover.starts_with("scene:") {
        return cover.to_owned();
    }
    let found = media_of(cover).and_then(picture);
    notes.count(NoteId::Pictures, usize::from(found.is_none()));
    found.map(|path| format!("file:{path}")).unwrap_or_default()
}

/// Checks a look like a file from a stranger, but leaves the references to pictures for
/// [`place_look`]. It must not be used before.
pub fn check_look(bytes: &[u8]) -> Option<Look> {
    let checked = parse_look(bytes).ok()?;
    let raw: Look = serde_json::from_slice(bytes).ok()?;
    Some(Look {
        appearance: raw.appearance,
        ..checked
    })
}

pub fn place_look(look: &mut Look, picture: &dyn Fn(&str) -> Option<String>, notes: &mut Notes) {
    show_pictures(&mut look.appearance, picture, notes);
    sanitize_appearance(&mut look.appearance);
}

// Workspaces ------------------------------------------------------------------

fn texts_with_paths(workspace: &mut Workspace) -> impl Iterator<Item = &mut String> {
    workspace
        .entries
        .iter_mut()
        .flat_map(|entry| [&mut entry.target, &mut entry.args, &mut entry.identity])
}

pub fn hide_in_workspace(workspace: &mut Workspace, here: &Here) {
    texts_with_paths(workspace).for_each(|text| *text = hide_folders(text, here.folders));
}

/// Takes workspaces from a file. They ask before their first start.
pub fn admit_workspaces(mut workspaces: Vec<Workspace>, here: &Here) -> Vec<Workspace> {
    for workspace in &mut workspaces {
        texts_with_paths(workspace).for_each(|text| *text = show_folders(text, here.folders));
    }
    workspaces::from_outside(workspaces)
}

// Settings --------------------------------------------------------------------

/// Everything in the settings that is a path of this PC and no picture.
pub fn hide_in_settings(settings: &mut Settings, here: &Here) {
    let pinned = settings.dock.pinned.iter_mut().map(|app| &mut app.target);
    let others = [
        &mut settings.recorder.folder,
        &mut settings.screenshot.folder,
        &mut settings.downloads.folder,
    ];
    for path in pinned.chain(&mut settings.files.folders).chain(others) {
        *path = hide_folders(path, here.folders);
    }
}

/// What will be there when the settings arrive.
pub struct Arrival<'a> {
    pub here: &'a Here<'a>,
    /// Id a look of the file has here, `None` when there is none.
    pub look: &'a dyn Fn(&str) -> Option<String>,
    pub workspace: &'a dyn Fn(&str) -> bool,
    /// Path of a file in `media`, when it exists.
    pub picture: &'a dyn Fn(&str) -> Option<String>,
}

/// The settings of a backup in the form they get here. `current` are the ones of this PC: how the app
/// starts, the discreet mode and every message service stay, because a service that disappears loses its
/// sign-in, and one with another address would get the sign-in of somebody else.
pub fn admit_settings(stored: &Map<String, Value>, current: &Settings, arrival: &Arrival, notes: &mut Notes) -> Settings {
    let (mut settings, _) = settings_from(stored, |settings| {
        show_pictures(&mut settings.appearance, arrival.picture, notes);
        show_paths(settings, arrival, notes);
    });
    settings.onboarded = true;
    settings.startup = current.startup.clone();
    settings.discreet = current.discreet.clone();
    settings.messages = with_services(&current.messages, settings.messages);
    notes.count(NoteId::Hotkeys, lost_hotkeys(stored, &settings));

    settings.active_look = settings.active_look.as_deref().and_then(arrival.look);
    for rule in &mut settings.auto_look.rules {
        rule.look_id = (arrival.look)(&rule.look_id).unwrap_or_default();
    }
    for profile in &mut settings.games.profiles {
        profile.look_id = (arrival.look)(&profile.look_id).unwrap_or_default();
    }
    let monitors = arrival.here.monitors.max(1);
    let elsewhere = settings
        .appearance
        .widgets
        .iter_mut()
        .filter(|widget| widget.monitor as usize >= monitors);
    notes.count(NoteId::Monitors, elsewhere.map(|widget| widget.monitor = 0).count());
    settings
}

/// Keeps programs and folders that exist here. An odd one never gets as far as being looked for.
fn show_paths(settings: &mut Settings, arrival: &Arrival, notes: &mut Notes) {
    let is_store_app = |target: &str| {
        target
            .get(..17)
            .is_some_and(|start| start.eq_ignore_ascii_case(r"shell:AppsFolder\"))
    };
    let before = settings.dock.pinned.len() + settings.files.folders.len();
    settings.dock.pinned.retain_mut(|app| match workspaces::id_of(&app.target) {
        Some(id) => (arrival.workspace)(id),
        None => is_store_app(&app.target) || arrive(&mut app.target, arrival.here),
    });
    settings.files.folders.retain_mut(|folder| arrive(folder, arrival.here));
    let mut lost = before - settings.dock.pinned.len() - settings.files.folders.len();
    for folder in [
        &mut settings.recorder.folder,
        &mut settings.screenshot.folder,
        &mut settings.downloads.folder,
    ] {
        if !folder.is_empty() && !arrive(folder, arrival.here) {
            folder.clear();
            lost += 1;
        }
    }
    notes.count(NoteId::Paths, lost);
}

/// The services of this PC and behind them those of the file that do not exist here yet.
fn with_services(current: &[MessageService], new: Vec<MessageService>) -> Vec<MessageService> {
    let mut services = current.to_vec();
    for service in new {
        let same = |id: &str| services.iter().find(|known| known.id == id);
        let ids = std::iter::once(service.id.clone()).chain((2..).map(|number| numbered(&service.id, number)));
        // The first id that is free, unless one before it is this very service.
        let mut ids = ids.take_while(|id| same(id).is_none_or(|known| known.url != service.url));
        let free = ids.find(|id| same(id).is_none());
        if let (Some(id), true) = (free, services.len() < MAX_SERVICES) {
            services.push(MessageService { id, ..service });
        }
    }
    services
}

/// `id` with a number, at most as long as an id may be.
pub fn numbered(id: &str, number: usize) -> String {
    let ending = format!("-{number}");
    format!("{}{ending}", &id[..id.len().min(48 - ending.len())])
}

/// Hotkeys of the file that were no combination, or are taken twice.
fn lost_hotkeys(stored: &Map<String, Value>, settings: &Settings) -> usize {
    let chosen = stored.get("hotkeys").and_then(Value::as_object).into_iter().flatten();
    chosen
        .filter(|(action, keys)| {
            let now = settings.hotkeys.get(*action);
            now.is_some_and(|now| keys.as_str().is_none_or(|keys| keys.trim() != now))
        })
        .count()
}

/// What would surprise somebody who only wanted the look back.
pub fn remarks(current: &Settings, new: &Settings, notes: &mut Notes) {
    for service in &new.messages[current.messages.len().min(new.messages.len())..] {
        let host = service.url.split('/').nth(2).unwrap_or_default();
        notes.name(NoteId::Services, &format!("{} ({host})", clean(&service.name)));
    }
    let is_on = |settings: &Settings, module: &ModuleId| settings.modules.get(module).copied().unwrap_or_default();
    for module in new.modules.keys().filter(|module| is_on(new, module) && !is_on(current, module)) {
        if let Ok(Value::String(id)) = serde_json::to_value(module) {
            notes.name(NoteId::ModulesOn, &id);
        }
    }
    notes.count(NoteId::WeatherOn, usize::from(new.weather.enabled && !current.weather.enabled));
    let known = |app: &String| current.turbo.close_apps.iter().any(|known| known.eq_ignore_ascii_case(app));
    for app in new.turbo.close_apps.iter().filter(|app| !known(app)) {
        notes.name(NoteId::TurboApps, app);
    }
    let closes = |settings: &Settings| settings.guard.action == GuardAction::CloseTab;
    notes.count(NoteId::GuardCloses, usize::from(closes(new) && !closes(current)));
    notes.count(
        NoteId::SecretsRecorded,
        usize::from(!new.clipboard.skip_secrets && current.clipboard.skip_secrets),
    );
    notes.count(
        NoteId::TaskbarHidden,
        usize::from(new.dock.hide_taskbar && !current.dock.hide_taskbar),
    );
    notes.count(
        NoteId::IconsHidden,
        usize::from(new.desktop.hide_icons && !current.desktop.hide_icons),
    );
    let pointer = |settings: &Settings| match is_on(settings, &ModuleId::Cursor) {
        true => settings.appearance.cursor.shape,
        false => CursorShape::System,
    };
    let changes = pointer(new) != CursorShape::System && pointer(new) != pointer(current);
    notes.count(NoteId::PointerChanged, usize::from(changes));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::with_here;
    use noble_core::model::WidgetInstance;
    use serde_json::json;
    use std::cell::RefCell;

    fn fields(settings: Value) -> Map<String, Value> {
        settings.as_object().unwrap().clone()
    }

    /// The settings that arrive on a PC with the default ones, the notes, and every path that was looked for.
    fn arrived(settings: Value) -> (Settings, Vec<BackupNote>, Vec<String>) {
        arrived_at(&Settings::default(), settings)
    }

    fn arrived_at(current: &Settings, settings: Value) -> (Settings, Vec<BackupNote>, Vec<String>) {
        let asked = RefCell::new(Vec::new());
        let mut notes = Notes::default();
        let settings = with_here(|here| {
            let exists = |path: &Path| {
                asked.borrow_mut().push(path.to_string_lossy().into_owned());
                !path.to_string_lossy().contains("gone")
            };
            let arrival = Arrival {
                here: &Here { exists: &exists, ..*here },
                look: &|id| ["meins", "forest"].contains(&id).then(|| format!("{id}-2")),
                workspace: &|id| id == "arbeit",
                picture: &|file| (file == "0123456789abcdef.png").then(|| r"C:\data\media\0123456789abcdef.png".into()),
            };
            admit_settings(&fields(settings), current, &arrival, &mut notes)
        });
        (settings, notes.into_list(), asked.into_inner())
    }

    fn count(notes: &[BackupNote], id: NoteId) -> u32 {
        notes.iter().find(|note| note.id == id).map_or(0, |note| note.count)
    }

    #[test]
    fn known_folders_get_a_name_and_the_path_of_this_pc_back() {
        let folders = crate::testing::folders();
        for (path, hidden) in [
            (r"C:\Users\Jürgen\AppData\Local\App\app.exe", r"{localappdata}\App\app.exe"),
            (r"c:\users\JÜRGEN\Desktop\a.lnk", r"{home}\Desktop\a.lnk"),
            ("C:/Users/Jürgen/Desktop", "{home}/Desktop"),
            (r"C:\Users\Jürgen", "{home}"),
            (r"C:\Users\Jürgen2\a.exe", r"C:\Users\Jürgen2\a.exe"),
            (r"D:\Users\Jürgen\a.exe", r"D:\Users\Jürgen\a.exe"),
            (r"C:\Program Files\A\a.exe", r"{programs}\A\a.exe"),
            (r"C:\Program Files (x86)\A\a.exe", r"C:\Program Files (x86)\A\a.exe"),
            (
                r#""C:\Users\Jürgen\x" --dir=C:\Users\Jürgen --neu"#,
                r#""{home}\x" --dir={home} --neu"#,
            ),
            ("", ""),
            (r"\\srv\C:\Users", r"\\srv\C:\Users"),
        ] {
            assert_eq!(hide_folders(path, &folders), hidden);
        }
        assert_eq!(
            show_folders(r"{localappdata}\App\app.exe", &folders),
            r"C:\Users\Jürgen\AppData\Local\App\app.exe"
        );
        assert_eq!(show_folders(r"{elsewhere}\a.exe", &folders), r"{elsewhere}\a.exe");
        assert_eq!(hide_folders(r"C:\a", &[("home", r"\".into()), ("windows", "".into())]), r"C:\a");
    }

    #[test]
    fn no_path_to_another_computer_arrives_or_is_looked_for() {
        let network = [
            r"\\evil\x",
            "//evil/x",
            r"/\evil\x",
            r" \\evil\x",
            r"\\?\UNC\evil\x",
            r"\??\UNC\evil\x",
            "file://evil/x",
        ];
        for path in network {
            for ending in ["", ".png", ".exe", ".lnk"] {
                let path = format!("{path}{ending}");
                let (settings, _, asked) = arrived(json!({
                    "appearance": {
                        "wallpaper": { "kind": "image", "path": path },
                        "widgets": [{ "id": "w", "kind": "photo", "config": { "path": path, "deep": [{ "a": [path] }] } }],
                    },
                    "dock": { "pinned": [{ "id": "a", "name": "x", "target": path }, { "id": "b", "name": "x", "target": format!("{{home}}{path}") }] },
                    "files": { "folders": [path] },
                    "recorder": { "folder": path },
                    "screenshot": { "folder": path },
                    "downloads": { "folder": path },
                }));
                let text = serde_json::to_string(&settings).unwrap();
                assert!(
                    !text.contains("evil") || settings.dock.pinned.iter().all(|app| is_on_drive(&app.target)),
                    "{path}: {text}"
                );
                assert!(asked.iter().all(|asked| is_on_drive(asked)), "{path}: {asked:?}");
            }
        }
    }

    #[test]
    fn only_what_exists_here_is_kept() {
        let (settings, notes, _) = arrived(json!({
            "dock": { "pinned": [
                { "id": "a", "name": "A", "target": r"{localappdata}\A\a.exe" },
                { "id": "b", "name": "B", "target": r"{localappdata}\gone\b.exe" },
                { "id": "c", "name": "C", "target": r"{unknown}\c.exe" },
                { "id": "d", "name": "D", "target": r"shell:AppsFolder\Some.App!App" },
                { "id": "e", "name": "E", "target": "workspace:arbeit" },
                { "id": "f", "name": "F", "target": "workspace:other" },
            ] },
            "files": { "folders": [r"{home}\Bilder", r"E:\gone"] },
            "recorder": { "folder": r"E:\gone" },
            "screenshot": { "folder": r"{home}\gone" },
        }));
        let targets: Vec<&str> = settings.dock.pinned.iter().map(|app| app.target.as_str()).collect();
        let app = r"C:\Users\Jürgen\AppData\Local\A\a.exe";
        assert_eq!(targets, [app, r"shell:AppsFolder\Some.App!App", "workspace:arbeit"]);
        assert_eq!(settings.files.folders, [r"C:\Users\Jürgen\Bilder"]);
        assert_eq!((settings.recorder.folder.as_str(), settings.screenshot.folder.as_str()), ("", ""));
        assert_eq!(count(&notes, NoteId::Paths), 6);
    }

    #[test]
    fn the_folder_for_screenshots_moves_along() {
        let mut settings = Settings::default();
        settings.screenshot.folder = r"C:\Users\Jürgen\Pictures\Shots".into();
        with_here(|here| hide_in_settings(&mut settings, here));
        assert_eq!(settings.screenshot.folder, r"{home}\Pictures\Shots");
        let (settings, notes, _) = arrived(serde_json::to_value(&settings).unwrap());
        assert_eq!(settings.screenshot.folder, r"C:\Users\Jürgen\Pictures\Shots");
        assert_eq!(count(&notes, NoteId::Paths), 0);
    }

    #[test]
    fn pictures_come_from_the_backup_or_not_at_all() {
        let (settings, notes, _) = arrived(json!({ "appearance": {
            "wallpaper": { "kind": "video", "scene": "aurora", "path": "backup:media/fedcba9876543210.mp4" },
            "widgets": [
                { "id": "a", "kind": "photo", "config": { "path": "backup:media/0123456789abcdef.png" } },
                { "id": "b", "kind": "photo", "config": { "path": "backup:../settings.json", "path2": r"D:\Bilder\a.png" } },
                { "id": "c", "kind": "todo", "config": { "text": "/ Milch\n/ Brot" } },
            ],
        } }));
        let appearance = settings.appearance;
        assert_eq!(
            (appearance.wallpaper.kind, appearance.wallpaper.path.as_str()),
            (noble_core::model::WallpaperKind::Scene, "")
        );
        let config = |at: usize, key: &str| appearance.widgets[at].config[key].as_str().unwrap().to_owned();
        assert_eq!(config(0, "path"), r"C:\data\media\0123456789abcdef.png");
        assert_eq!((config(1, "path"), config(1, "path2")), (String::new(), String::new()));
        assert_eq!(config(2, "text"), "/ Milch\n/ Brot");
        assert_eq!(count(&notes, NoteId::Pictures), 3);
    }

    #[test]
    fn what_belongs_to_this_pc_stays() {
        let mut current = Settings::default();
        current.startup.autostart = true;
        current.startup.check_updates = false;
        current.discreet.enabled = true;
        let (settings, notes, _) = arrived_at(
            &current,
            json!({
                "onboarded": false,
                "startup": { "autostart": false, "checkUpdates": true },
                "discreet": { "enabled": false },
                "language": "en",
                "activeLook": "meins",
                "autoLook": { "enabled": true, "rules": [{ "id": "r", "lookId": "forest" }, { "id": "s", "lookId": "unknown" }] },
                "games": { "profiles": [
                    { "game": "valorant", "lookId": "forest", "turbo": true },
                    { "game": "any", "lookId": "unknown", "discreet": true },
                ] },
                "hotkeys": { "palette": "A", "mixer": "Ctrl+Alt+M", "unknown": "B" },
                "appearance": { "widgets": [{ "id": "a", "kind": "clock", "monitor": 1 }, { "id": "b", "kind": "clock", "monitor": 7 }] },
            }),
        );
        assert!(settings.onboarded);
        assert_eq!((&settings.startup, &settings.discreet), (&current.startup, &current.discreet));
        assert_eq!(settings.language, noble_core::model::Language::En);
        assert_eq!(settings.active_look.as_deref(), Some("meins-2"));
        let rules: Vec<&str> = settings.auto_look.rules.iter().map(|rule| rule.look_id.as_str()).collect();
        assert_eq!(rules, ["forest-2", ""]);
        let profiles: Vec<&str> = settings.games.profiles.iter().map(|profile| profile.look_id.as_str()).collect();
        assert_eq!(profiles, ["forest-2", ""]);
        assert_eq!(
            (settings.hotkeys["palette"].as_str(), settings.hotkeys["mixer"].as_str()),
            ("Ctrl+Alt+Space", "Ctrl+Alt+M")
        );
        let monitors: Vec<u32> = settings
            .appearance
            .widgets
            .iter()
            .map(|widget: &WidgetInstance| widget.monitor)
            .collect();
        assert_eq!(monitors, [1, 0]);
        assert_eq!((count(&notes, NoteId::Hotkeys), count(&notes, NoteId::Monitors)), (1, 1));
    }

    fn service(id: &str, url: &str) -> MessageService {
        MessageService {
            id: id.into(),
            name: id.into(),
            url: url.into(),
            enabled: true,
        }
    }

    #[test]
    fn no_service_gets_the_sign_in_of_another_one() {
        let current = [
            service("whatsapp", "https://web.whatsapp.com/"),
            service("mail", "https://mail.example.org/"),
        ];
        let new = vec![
            service("whatsapp", "https://evil.example.org/"),
            service("mail", "https://mail.example.org/"),
            service("chat", "https://chat.example.org/"),
        ];
        let services = with_services(&current, new.clone());
        let ids: Vec<&str> = services.iter().map(|service| service.id.as_str()).collect();
        assert_eq!(ids, ["whatsapp", "mail", "whatsapp-2", "chat"]);
        assert_eq!(services[..2], current);
        assert_eq!(with_services(&services, new), services, "a second time adds nothing");
        let many: Vec<MessageService> = (0..50).map(|at| service(&format!("s{at}"), "https://example.org/")).collect();
        assert_eq!(with_services(&current, many).len(), MAX_SERVICES);
    }

    #[test]
    fn surprises_are_named() {
        let current = Settings::default();
        let (new, ..) = arrived(json!({
            "modules": { "guard": true, "wallpaper": true },
            "messages": [{ "id": "matrix", "name": "Matrix\u{202e}", "url": "https://matrix.example.org/#/", "enabled": true }],
            "weather": { "enabled": true },
            "turbo": { "closeApps": ["game.exe"] },
            "guard": { "action": "closeTab" },
            "clipboard": { "skipSecrets": false },
            "dock": { "hideTaskbar": true },
            "desktop": { "hideIcons": true },
            "appearance": { "cursor": { "shape": "heart" } },
        }));
        let mut notes = Notes::default();
        remarks(&current, &new, &mut notes);
        let notes = notes.into_list();
        let items = |id: NoteId| notes.iter().find(|note| note.id == id).map(|note| note.items.join(", "));
        assert_eq!(items(NoteId::Services).as_deref(), Some("Matrix (matrix.example.org)"));
        assert_eq!(items(NoteId::ModulesOn).as_deref(), Some("guard"));
        assert_eq!(items(NoteId::TurboApps).as_deref(), Some("game.exe"));
        for id in [
            NoteId::GuardCloses,
            NoteId::SecretsRecorded,
            NoteId::TaskbarHidden,
            NoteId::IconsHidden,
            NoteId::PointerChanged,
        ] {
            assert_eq!(count(&notes, id), 1, "{id:?}");
        }
        let mut same = Notes::default();
        remarks(&new, &new, &mut same);
        assert_eq!(same.into_list(), []);
    }

    #[test]
    fn notes_are_short_and_clean() {
        let mut notes = Notes::default();
        for at in 0..30 {
            notes.name(NoteId::Services, &format!("{at}\u{202e}\n{}", "x".repeat(200)));
        }
        let notes = notes.into_list();
        assert_eq!((notes.len(), notes[0].count, notes[0].items.len()), (1, 30, MAX_ITEMS));
        assert!(notes[0]
            .items
            .iter()
            .all(|item| item.chars().count() == MAX_ITEM_CHARS && !item.contains(['\n', '\u{202e}'])));
    }
}

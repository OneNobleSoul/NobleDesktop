//! A small data folder to try backups on.

use crate::{write, BackupPart, BackupResult, Here, ImportMode, Job, Opened, Source};
use noble_core::boards::{BoardDoc, BoardInfo, BoardStore};
use noble_core::guests::{GuestStore, Package};
use noble_core::looks::LookStore;
use noble_core::model::{Look, Settings};
use noble_core::store::{read_json, write_json, Collection, SettingsStore};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use tempfile::TempDir;
use time::macros::datetime;

pub const ALL: [BackupPart; 9] = [
    BackupPart::Settings,
    BackupPart::Looks,
    BackupPart::Notes,
    BackupPart::Lists,
    BackupPart::Snippets,
    BackupPart::Boards,
    BackupPart::Media,
    BackupPart::Widgets,
    BackupPart::Workspaces,
];
/// 1 January 2027, 12:00.
pub const NOW: i64 = 1_798_804_800_000;
pub const PNG: &[u8] = b"\x89PNG and so on";
pub const BOARD: &str = "00000000000000b1";

pub fn folders() -> [(&'static str, PathBuf); 3] {
    [
        ("home", r"C:\Users\Jürgen".into()),
        ("localappdata", r"C:\Users\Jürgen\AppData\Local".into()),
        ("programs", r"C:\Program Files".into()),
    ]
}

pub fn with_here<T>(work: impl FnOnce(&Here) -> T) -> T {
    let folders = folders();
    work(&Here {
        folders: &folders,
        monitors: 2,
        exists: &|path| !path.to_string_lossy().contains("gone"),
        now_ms: NOW,
        now_local: datetime!(2027-01-01 12:00),
    })
}

pub fn job<T>(work: impl FnOnce(&Job) -> T) -> T {
    work(&Job {
        cancel: &AtomicBool::new(false),
        progress: &|_| {},
    })
}

pub fn probe(content: &[u8]) -> Option<&'static str> {
    content.starts_with(&PNG[..4]).then_some("png")
}

/// What the app holds in memory after opening this folder.
pub fn source(data: &Path) -> Source {
    Source {
        version: "1.2.3",
        settings: SettingsStore::open(data).unwrap().get().clone(),
        looks: own_looks(data),
        notes: Collection::open(data, "notes").unwrap().list().to_vec(),
        tasks: Collection::open(data, "tasks").unwrap().list().to_vec(),
        habits: Collection::open(data, "habits").unwrap().list().to_vec(),
        reminders: Collection::open(data, "reminders").unwrap().list().to_vec(),
        reading: Collection::open(data, "reading").unwrap().list().to_vec(),
        rewards: read_json(&data.join("rewards.json")).unwrap().unwrap_or_default(),
        snippets: Collection::open(data, "snippets").unwrap().list().to_vec(),
        workspaces: Collection::open(data, "workspaces").unwrap().list().to_vec(),
        calendars: 2,
        data: data.into(),
    }
}

pub fn own_looks(data: &Path) -> Vec<Look> {
    let store = LookStore::open(&data.join("looks")).unwrap();
    store.list().into_iter().filter(|look| !look.builtin).collect()
}

pub fn widget(id: &str, version: &str) -> Package {
    let manifest = json!({
        "format": 1, "id": id, "name": { "de": "Sanduhr", "en": "Hourglass" }, "author": "Somebody", "version": version,
        "size": { "w": 200, "h": 200 }
    });
    let files = [
        ("widget.json", manifest.to_string().into_bytes()),
        ("index.html", b"<script src=\"/noble-1.js\"></script>".to_vec()),
    ];
    let folder = tempfile::tempdir().unwrap();
    for (name, content) in files {
        fs::write(folder.path().join(name), content).unwrap();
    }
    Package::from_folder(folder.path()).unwrap()
}

/// A folder with something of everything.
pub fn full() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path();
    fs::create_dir_all(data.join("outside")).unwrap();
    let picture = |name: &str, content: &[u8]| {
        let path = data.join("outside").join(name);
        fs::write(&path, content).unwrap();
        path.to_string_lossy().into_owned()
    };
    let (see, cover) = (picture("See.PNG", b"lake"), picture("cover.jpg", b"cover"));
    let mut settings = Settings::default();
    settings.appearance.wallpaper.kind = noble_core::model::WallpaperKind::Image;
    settings.appearance.wallpaper.path = see.clone();
    settings.active_look = Some("meins".into());
    settings.dock.pinned = serde_json::from_value(json!([
        { "id": "a", "name": "Editor", "target": r"C:\Users\Jürgen\AppData\Local\Editor\editor.exe" },
        { "id": "b", "name": "Arbeit", "target": "workspace:arbeit" },
    ]))
    .unwrap();
    settings.dock.screens = noble_core::model::DockScreens::Chosen;
    (settings.dock.monitors, settings.dock.own_windows) = (vec![0, 1], true);
    settings.games = serde_json::from_value(json!({
        "turbo": true,
        "extra": ["kartfever.exe"],
        "profiles": [
            { "game": "any", "turbo": false, "volumes": [{ "program": "discord.exe", "volume": 40 }] },
            { "game": "kartfever.exe", "lookId": "meins", "turbo": true, "trueColors": true, "discreet": true },
        ],
        "beside": { "auto": true, "monitor": 1, "tiles": ["clock", "mixer"] },
    }))
    .unwrap();
    settings.companion = serde_json::from_value(json!({
        "monitor": 1, "behind": true, "awake": true, "rewards": false, "toy": "tennis",
        "second": { "enabled": true, "apart": true, "look": { "name": "Tom", "skin": "fox" } },
    }))
    .unwrap();
    settings.screenshot.folder = r"C:\Users\Jürgen\Pictures\Shots".into();
    settings.screenshot.keep_own = true;
    write_json(&data.join("settings.json"), &settings).unwrap();
    write_json(&data.join("settings.json"), &settings).unwrap();

    let mut look = json!({ "format": 1, "id": "meins", "name": "Meins" });
    look["appearance"] = serde_json::to_value(&settings.appearance).unwrap();
    write_json(&data.join("looks/meins.json"), &look).unwrap();
    let list = |name: &str, entries: Value| write_json(&data.join(name), &entries).unwrap();
    list(
        "notes.json",
        json!([
            { "id": "n1", "title": "Einkauf", "body": "Milch", "createdAt": 1000, "updatedAt": 5000, "cover": format!("file:{cover}") },
            { "id": "n2", "title": "Idee", "createdAt": 1000, "updatedAt": 6000, "cover": "scene:aurora:7" },
        ]),
    );
    list("tasks.json", json!([{ "id": "t1", "title": "Anrufen", "createdAt": 1000 }]));
    list(
        "habits.json",
        json!([{ "id": "h1", "title": "Lesen", "goal": 2, "log": { "2026-12-30": 1, "2026-12-31": 2 } }]),
    );
    list(
        "reminders.json",
        json!([
            { "id": "r1", "text": "Arzt", "at": "2026-12-01T09:00", "repeat": "none", "enabled": true },
            { "id": "r2", "text": "Gießen", "at": "2026-12-01T09:00", "repeat": "daily", "enabled": true },
        ]),
    );
    list(
        "reading.json",
        json!([{ "id": "l1", "title": "Artikel", "url": "https://example.org/a" }]),
    );
    list(
        "rewards.json",
        json!({ "total": 7, "days": { "2026-12-31": { "focusMin": 50, "habits": ["h1", "water"] } } }),
    );
    list(
        "snippets.json",
        json!([
            { "id": "s1", "title": "Gruß", "text64": "SGFsbG8ge25hbWV9", "keywords": "mail", "fields": ["name"], "createdAt": 1000, "updatedAt": 5000 },
            { "id": "s2", "title": "Ende", "text64": "VHNjaMO8w58=", "createdAt": 1000, "updatedAt": 6000 },
        ]),
    );
    list(
        "workspaces.json",
        json!([{ "id": "arbeit", "name": "Arbeit", "confirmed": true, "hotkey": "Ctrl+Alt+1", "look": "meins", "entries": [
            { "id": "e1", "kind": "app", "name": "Editor", "target": r"C:\Program Files\Editor\editor.exe", "args": r#""C:\Users\Jürgen\Projekt" --neu"# },
        ] }]),
    );
    let boards = BoardStore::new(data);
    let shown = boards.add_picture(PNG, "png", (4, 3), "https://example.org/a").unwrap();
    boards.receive(b"\x89PNG waits", "png", (4, 3), "").unwrap();
    let board = BoardDoc {
        info: BoardInfo {
            id: BOARD.into(),
            name: "Garten".into(),
            ..BoardInfo::default()
        },
        items: vec![json!({ "id": "i", "type": "image", "file": shown.file, "x": 0, "y": 0, "w": 4, "h": 3 })],
        ..BoardDoc::default()
    };
    boards.save(board, 2000).unwrap();
    let mut widgets = GuestStore::open(data);
    widgets.install(&widget("sanduhr", "1.0"), false).unwrap();
    widgets.save_data("sanduhr", &json!({ "turns": 3 })).unwrap();
    dir
}

pub fn backup(data: &Path, parts: &[BackupPart]) -> File {
    let mut file = tempfile::tempfile().unwrap();
    let copy = file.try_clone().unwrap();
    with_here(|here| job(|job| write(copy, &source(data), here, parts, job))).unwrap();
    file.seek(SeekFrom::Start(0)).unwrap();
    file
}

/// Everything up to the restart.
pub fn stage(data: &Path, file: File, parts: &[BackupPart], mode: ImportMode) {
    let mut opened = Opened::open(file).unwrap();
    job(|job| opened.stage(data, parts, mode, &probe, job)).unwrap();
}

/// The next start.
pub fn start(data: &Path) -> Option<BackupResult> {
    let finished = with_here(|here| crate::finish(data, here)).unwrap();
    finished.map(|finished| {
        assert!(finished.problem.is_none(), "{:?}", finished.problem);
        finished.result
    })
}

pub fn import(data: &Path, file: File, parts: &[BackupPart], mode: ImportMode) -> BackupResult {
    stage(data, file, parts, mode);
    start(data).unwrap()
}

/// Every file with its content, without the folders of an import. Paths of temporary folders are left
/// out, so that two of them can be compared.
pub fn state(data: &Path) -> BTreeMap<String, String> {
    fn walk(folder: &Path, prefix: &str, found: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(folder).unwrap().flatten() {
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            if name == "import" || name == "undo" {
                continue;
            }
            if entry.path().is_dir() {
                walk(&entry.path(), &format!("{name}/"), found);
            } else {
                let content = fs::read(entry.path()).unwrap();
                let mut parts = String::from_utf8_lossy(&content)
                    .split(".tmp")
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                // The name of such a folder is `.tmp` and six letters.
                parts.iter_mut().skip(1).for_each(|part| *part = part.chars().skip(6).collect());
                found.insert(name, parts.concat());
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(data, "", &mut found);
    found
}

pub fn read<T: serde::de::DeserializeOwned>(path: PathBuf) -> T {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

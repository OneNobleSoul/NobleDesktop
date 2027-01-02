//! Tasks, notes, reminders, reading list, file shelf, habits and text snippets.

use std::path::{Path, PathBuf};

use noble_core::store::{Collection, Item};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::rewards;
use crate::state::{lock, now_ms, AppState};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Tasks,
    Notes,
    Reminders,
    Reading,
    Shelf,
    Habits,
    Snippets,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Tasks => "tasks",
            Kind::Notes => "notes",
            Kind::Reminders => "reminders",
            Kind::Reading => "reading",
            Kind::Shelf => "shelf",
            Kind::Habits => "habits",
            Kind::Snippets => "snippets",
        }
    }
}

/// Payload of the `items` event.
#[derive(Serialize, Clone)]
pub struct Changed {
    pub kind: &'static str,
}

fn to_json<T: Serialize>(value: T) -> Result<Value> {
    serde_json::to_value(value).map_err(|e| AppError::msg(e.to_string()))
}

fn save<T: Item + Serialize>(collection: &std::sync::Mutex<Collection<T>>, item: Value) -> Result<Value> {
    let saved = lock(collection).save(item, now_ms())?;
    to_json(saved)
}

#[tauri::command]
pub async fn items_list(state: State<'_, AppState>, kind: Kind) -> Result<Value> {
    let items = &state.items;
    match kind {
        Kind::Tasks => to_json(lock(&items.tasks).list()),
        Kind::Notes => to_json(lock(&items.notes).list()),
        Kind::Reminders => to_json(lock(&items.reminders).list()),
        Kind::Reading => to_json(lock(&items.reading).list()),
        Kind::Habits => to_json(lock(&items.habits).list()),
        Kind::Snippets => to_json(lock(&items.snippets).list()),
        Kind::Shelf => {
            let mut list = lock(&items.shelf).list().to_vec();
            for item in &mut list {
                item.exists = Path::new(&item.path).exists();
            }
            to_json(list)
        }
    }
}

#[tauri::command]
pub async fn items_save(app: AppHandle, state: State<'_, AppState>, kind: Kind, item: Value) -> Result<Value> {
    let items = &state.items;
    let saved = match kind {
        Kind::Tasks => save(&items.tasks, item),
        Kind::Notes => save(&items.notes, item),
        Kind::Reminders => save(&items.reminders, item),
        Kind::Reading => save(&items.reading, item),
        Kind::Shelf => save(&items.shelf, item),
        Kind::Habits => save(&items.habits, item),
        Kind::Snippets => save(&items.snippets, item),
    }?;
    app.emit("items", Changed { kind: kind.name() })?;
    if matches!(kind, Kind::Habits) {
        rewards::habits_changed(&app);
    }
    Ok(saved)
}

#[tauri::command]
pub async fn items_delete(app: AppHandle, state: State<'_, AppState>, kind: Kind, id: String) -> Result<()> {
    let items = &state.items;
    match kind {
        Kind::Tasks => lock(&items.tasks).delete(&id)?,
        Kind::Notes => lock(&items.notes).delete(&id)?,
        Kind::Reminders => lock(&items.reminders).delete(&id)?,
        Kind::Reading => lock(&items.reading).delete(&id)?,
        Kind::Shelf => lock(&items.shelf).delete(&id)?,
        Kind::Habits => lock(&items.habits).delete(&id)?,
        Kind::Snippets => lock(&items.snippets).delete(&id)?,
    };
    app.emit("items", Changed { kind: kind.name() })?;
    Ok(())
}

#[tauri::command]
pub async fn shelf_add(app: AppHandle, state: State<'_, AppState>, paths: Vec<PathBuf>) -> Result<()> {
    for path in paths {
        let Ok(info) = std::fs::metadata(&path) else { continue };
        let text = path.display().to_string();
        let mut shelf = lock(&state.items.shelf);
        if shelf.list().iter().any(|i| i.path == text) {
            continue;
        }
        let name = path.file_name().map_or_else(|| text.clone(), |n| n.to_string_lossy().into_owned());
        let size = if info.is_dir() { 0 } else { info.len() };
        shelf.save(
            json!({ "name": name, "path": text, "isDir": info.is_dir(), "size": size, "addedAt": now_ms(), "exists": true }),
            now_ms(),
        )?;
    }
    app.emit("items", Changed { kind: "shelf" })?;
    Ok(())
}

/// The UI only sends ids, the paths come from the stored shelf.
fn shelf_paths(state: &AppState, ids: &[String]) -> Result<Vec<String>> {
    let paths: Vec<String> = lock(&state.items.shelf)
        .list()
        .iter()
        .filter(|i| ids.contains(&i.id) && Path::new(&i.path).exists())
        .map(|i| i.path.clone())
        .collect();
    if paths.is_empty() {
        return Err(AppError::msg("the file is no longer there"));
    }
    Ok(paths)
}

#[tauri::command]
pub async fn shelf_open(state: State<'_, AppState>, id: String) -> Result<()> {
    Ok(noble_win::apps::open_path(&shelf_paths(&state, &[id])?[0])?)
}

#[tauri::command]
pub async fn shelf_reveal(state: State<'_, AppState>, id: String) -> Result<()> {
    Ok(noble_win::apps::reveal(&shelf_paths(&state, &[id])?[0])?)
}

/// Hands the files to Windows as a native drag, so they can be dropped anywhere.
#[tauri::command]
pub async fn shelf_drag(window: WebviewWindow, state: State<'_, AppState>, ids: Vec<String>) -> Result<()> {
    let paths = shelf_paths(&state, &ids)?.into_iter().map(PathBuf::from).collect();
    let image = drag::Image::Raw(include_bytes!("../../icons/64x64.png").to_vec());
    let target = window.clone();
    // Windows runs the drag loop on the thread that owns the window.
    window.app_handle().run_on_main_thread(move || {
        #[cfg(target_os = "linux")]
        let Ok(target) = target.gtk_window() else {
            return;
        };
        let done = drag::start_drag(&target, drag::DragItem::Files(paths), image, |_, _| {}, drag::Options::default());
        if let Err(error) = done {
            log!("drag: {error}");
        }
    })?;
    Ok(())
}

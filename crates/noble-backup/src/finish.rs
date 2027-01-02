//! Puts an unpacked backup in place, and takes it back.

use crate::merge::merge;
use crate::swap::{discard, exchange, list_from_old, settle, take_back, Disk, Exchange, Origin, Places, RealDisk};
use crate::write::files;
use crate::{BackupError, BackupNote, BackupPart, BackupResult, BackupUndo, Here, ImportMode, Result, UNDO_DAYS};
use noble_core::store::retry;
use noble_core::CoreError;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::{Duration, SystemTime};

/// What the next start has to do.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Plan {
    Import {
        parts: Vec<BackupPart>,
        mode: ImportMode,
        /// What was found while unpacking.
        notes: Vec<BackupNote>,
    },
    Undo,
}

#[derive(Serialize, Deserialize)]
struct Swap {
    at: i64,
    files: Vec<Exchange>,
    result: BackupResult,
}

/// How an import or an undo has ended.
#[derive(Debug)]
pub struct Finished {
    pub result: BackupResult,
    /// For the log, when something went wrong.
    pub problem: Option<BackupError>,
}

/// Finishes an import or an undo that the run before has prepared. Call it before anything opens a file
/// in `data`. Files are exchanged by renaming along a list on the disk, so a crash at any point is
/// continued by the next start. `None` when there is nothing to do.
///
/// When Windows refuses a step for good, everything is taken back and the next start tries again. An error
/// means that even this did not work. The app must not start then, it would see a mix of both states.
pub fn finish(data: &Path, here: &Here) -> Result<Option<Finished>> {
    finish_on(&RealDisk, data, here)
}

fn finish_on(disk: &dyn Disk, data: &Path, here: &Here) -> Result<Option<Finished>> {
    let places = Places::new(data);
    if !places.import.try_exists()? {
        return Ok(None);
    }
    let swap = match read_json::<Swap>(&places.list()) {
        Ok(Some(swap)) => swap,
        Ok(None) => match prepare(disk, &places, here) {
            Ok(Some(Swap { files, result, .. })) if files.is_empty() => {
                // Everything was here already. The state before the last import stays as well.
                discard(disk, &places)?;
                return Ok(Some(Finished { result, problem: None }));
            }
            Ok(Some(swap)) => swap,
            Ok(None) => {
                discard(disk, &places)?;
                return Ok(None);
            }
            Err(problem) => {
                // Nothing has moved so far. What cannot be deleted now is deleted by the next start.
                let _ = discard(disk, &places);
                return Ok(Some(failed(false, problem)));
            }
        },
        Err(BackupError::Damaged) => {
            take_back(disk, &places, &list_from_old(&places))?;
            disk.remove(&places.list())?;
            discard(disk, &places)?;
            return Ok(Some(failed(false, BackupError::Damaged)));
        }
        Err(error) => return Err(error),
    };
    if let Err(problem) = exchange(disk, &places, &swap.files) {
        take_back(disk, &places, &swap.files)?;
        disk.remove(&places.list())?;
        let mut finished = failed(true, problem.into());
        finished.result.undone = swap.result.undone;
        return Ok(Some(finished));
    }
    // The exchange is complete. What is left to do is repeated by the next start if it has to be.
    let problem = settle(disk, &places).err().map(Into::into);
    Ok(Some(Finished {
        result: swap.result,
        problem,
    }))
}

fn failed(pending: bool, problem: BackupError) -> Finished {
    Finished {
        result: BackupResult {
            ok: false,
            undone: false,
            pending,
            parts: Vec::new(),
            notes: Vec::new(),
        },
        problem: Some(problem),
    }
}

/// Works out what has to be exchanged and writes the list. `None` when nothing was planned to the end.
fn prepare(disk: &dyn Disk, places: &Places, here: &Here) -> Result<Option<Swap>> {
    let Some(plan) = read_json::<Plan>(&places.plan())? else {
        return Ok(None);
    };
    // Of a start that did not get as far as the list.
    disk.remove(&places.origin(Origin::New))?;
    let (files, result) = match plan {
        Plan::Import { parts, mode, notes } => merge(disk, places, here, &parts, mode, notes)?,
        Plan::Undo => way_back(places)?,
    };
    let swap = Swap {
        at: here.now_ms,
        files,
        result,
    };
    if !swap.files.is_empty() {
        write_json(disk, &places.list(), &swap)?;
    }
    Ok(Some(swap))
}

/// Every file the import has touched goes back to what it was. What it has not touched stays, and so does
/// everything new since then, apart from what is in these files. Going back twice means that the import
/// counts again.
fn way_back(places: &Places) -> Result<(Vec<Exchange>, BackupResult)> {
    let swap: Swap = read_json(&places.undo.join("swap.json"))?.ok_or(BackupError::Damaged)?;
    let mut list = Vec::new();
    for file in swap.files {
        let was_there = places.origin(Origin::Undo).join(&file.path).try_exists()?;
        if was_there || places.data.join(&file.path).try_exists()? {
            list.push(Exchange {
                new: was_there.then_some(Origin::Undo),
                ..file
            });
        }
    }
    let result = BackupResult {
        undone: !swap.result.undone,
        notes: Vec::new(),
        ..swap.result
    };
    Ok((list, result))
}

/// Prepares that the next start puts back the state before the last import. `NotFound` without one.
pub fn plan_undo(data: &Path) -> Result<()> {
    if undo_info(data).is_none() {
        return Err(CoreError::NotFound("state before the import".into()).into());
    }
    let places = Places::new(data);
    discard(&RealDisk, &places)?;
    write_plan(&places, &Plan::Undo)
}

/// The file whose presence means that everything else is there.
pub fn write_plan(places: &Places, plan: &Plan) -> Result<()> {
    write_json(&RealDisk, &places.plan(), plan)
}

/// Forgets an import that was prepared or could not be finished.
pub fn forget(data: &Path) -> Result<()> {
    Ok(discard(&RealDisk, &Places::new(data))?)
}

/// The state before the last import, if it is still there.
pub fn undo_info(data: &Path) -> Option<BackupUndo> {
    let places = Places::new(data);
    // `undo` belongs to an older import until this one is settled.
    if places.list().try_exists().unwrap_or(true) {
        return None;
    }
    let swap: Swap = read_json(&places.undo.join("swap.json")).ok()??;
    let old = places.origin(Origin::Undo);
    let folders = ["", "looks", "boards", "boards/images", "media", "widgets"];
    Some(BackupUndo {
        imported_at: swap.at,
        undone: swap.result.undone,
        bytes: folders
            .iter()
            .flat_map(|folder| files(&old.join(folder)))
            .map(|(_, size)| size)
            .sum(),
    })
}

/// Deletes the state before the last import.
pub fn drop_undo(data: &Path) -> Result<()> {
    let undo = data.join("undo");
    // Without the list nobody takes the rest for complete.
    RealDisk.remove(&undo.join("swap.json"))?;
    Ok(RealDisk.remove(&undo)?)
}

/// Deletes the state before an import after [`UNDO_DAYS`], and files in `media` that nobody
/// mentions and that are as old. Errors are ignored, the next start tries again.
pub fn tidy(data: &Path, now: SystemTime) {
    let places = Places::new(data);
    let patience = Duration::from_secs(UNDO_DAYS * 24 * 60 * 60);
    let imported = undo_info(data).and_then(|undo| u64::try_from(undo.imported_at).ok());
    let age = imported.and_then(|at| now.duration_since(SystemTime::UNIX_EPOCH + Duration::from_millis(at)).ok());
    let has_no_list = matches!(places.undo.join("swap.json").try_exists(), Ok(false));
    if has_no_list || age.is_some_and(|age| age > patience) {
        let _ = drop_undo(data);
    }
    // Both hold files that may mention a picture.
    if !matches!((places.undo.try_exists(), places.import.try_exists()), (Ok(false), Ok(false))) {
        return;
    }
    let media = data.join("media");
    let is_old = |name: &str| {
        let changed = fs::metadata(media.join(name)).and_then(|file| file.modified());
        changed.is_ok_and(|at| now.duration_since(at).is_ok_and(|age| age > patience))
    };
    let mut unused: Vec<String> = files(&media).into_iter().map(|(name, _)| name).collect();
    unused.retain(|name| crate::names::is_media_name(name) && is_old(name));
    for folder in [data.to_owned(), data.join("looks")] {
        for (name, _) in files(&folder) {
            if unused.is_empty() {
                return;
            }
            // Also the version before, which counts when a file is damaged.
            if name.contains(".json") {
                let Ok(content) = fs::read(folder.join(name)) else { return };
                let content = String::from_utf8_lossy(&content);
                unused.retain(|name| !content.contains(name.as_str()));
            }
        }
    }
    for name in unused {
        let _ = fs::remove_file(media.join(name));
    }
}

// Files of the import ---------------------------------------------------------

/// `None` when there is no such file, `Damaged` when it cannot be understood.
fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match retry(|| fs::read(path)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|_| BackupError::Damaged),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Complete or not there at all.
fn write_json<T: Serialize>(disk: &dyn Disk, path: &Path, value: &T) -> Result<()> {
    let content = serde_json::to_vec(value).map_err(io::Error::from)?;
    let temp = path.with_extension("tmp");
    disk.write(&temp, &content)?;
    Ok(disk.rename(&temp, path)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use crate::NoteId;
    use noble_core::model::{Habit, Note, Reminder, Settings, WallpaperKind};
    use noble_core::workspaces::Workspace;
    use serde_json::{json, Value};
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn note_of(result: &BackupResult, id: NoteId) -> u32 {
        result.notes.iter().find(|note| note.id == id).map_or(0, |note| note.count)
    }

    fn items(result: &BackupResult) -> Vec<(BackupPart, u32)> {
        result.parts.iter().map(|part| (part.id, part.items)).collect()
    }

    fn notes(data: &Path) -> Vec<Note> {
        read(data.join("notes.json"))
    }

    fn write_notes(data: &Path, notes: Value) {
        fs::write(data.join("notes.json"), notes.to_string()).unwrap();
    }

    #[test]
    fn a_new_pc_gets_everything() {
        let (old, new) = (full(), tempfile::tempdir().unwrap());
        let file = backup(old.path(), &ALL);
        let result = import(new.path(), file, &ALL, ImportMode::Add);
        let counts: BTreeMap<BackupPart, u32> = items(&result).into_iter().collect();
        let expected = [1, 1, 2, 6, 2, 1, 2, 1, 1];
        assert_eq!(
            counts.into_iter().collect::<Vec<_>>(),
            ALL.into_iter().zip(expected).collect::<Vec<_>>()
        );
        assert_eq!(result.notes, [], "nothing is missing");

        let (before, after) = (source(old.path()), source(new.path()));
        let media = |name: &str| new.path().join("media").join(name).to_string_lossy().into_owned();
        let lake = media(&hashed(b"lake", "png"));
        assert_eq!(after.settings.appearance.wallpaper.path, lake);
        assert_eq!(after.settings.appearance.wallpaper.kind, WallpaperKind::Image);
        assert_eq!(after.looks[0].appearance.wallpaper.path, lake);
        assert_eq!(after.settings.active_look.as_deref(), Some("meins"));
        assert_eq!(after.settings.dock, before.settings.dock);
        assert_eq!(after.settings.games, before.settings.games);
        assert_eq!(after.settings.games.profiles[1].look_id, "meins");
        assert_eq!(after.settings.companion, before.settings.companion);
        assert_eq!(after.settings.companion.second.look.name, "Tom");
        assert_eq!(after.settings.screenshot, before.settings.screenshot);
        assert_eq!(after.notes[0].cover, format!("file:{}", media(&hashed(b"cover", "jpg"))));
        assert_eq!((after.notes[0].updated_at, &after.notes[0].body), (5000, &before.notes[0].body));
        assert_eq!(after.notes[1], before.notes[1]);
        assert_eq!(
            (after.tasks, after.habits, after.reading),
            (before.tasks, before.habits, before.reading)
        );
        assert_eq!((after.rewards, after.snippets), (before.rewards, before.snippets));
        let workspace = &after.workspaces[0];
        assert_eq!((workspace.confirmed, workspace.hotkey.as_str()), (false, ""));
        assert_eq!(workspace.entries[0].args, before.workspaces[0].entries[0].args);
        let (here, there) = (state(new.path()), state(old.path()));
        for (name, content) in &there {
            if name.starts_with("boards/images/") || name.ends_with(".noblewidget") || name == "widgets/sanduhr.json" {
                assert_eq!(here.get(name), Some(content), "{name}");
            }
        }
        let boards = noble_core::boards::BoardStore::new(new.path());
        assert_eq!(
            (boards.load(BOARD).unwrap().items.len(), boards.take_inbox().unwrap().len()),
            (1, 1)
        );
        assert!(!new.path().join("import").exists());
    }

    fn hashed(content: &[u8], extension: &str) -> String {
        use sha2::Digest;
        crate::names::media_name(&sha2::Sha256::digest(content), extension)
    }

    #[test]
    fn nothing_is_doubled_on_the_same_pc() {
        let pc = full();
        let before = state(pc.path());
        let file = backup(pc.path(), &ALL);
        let parts: Vec<BackupPart> = ALL.into_iter().filter(|part| *part != BackupPart::Settings).collect();
        let result = import(pc.path(), file, &parts, ImportMode::Add);
        assert_eq!(items(&result), [(BackupPart::Media, 2)]);
        // A look, two notes, five in the lists, two snippets, a board, a widget and a workspace.
        assert_eq!(note_of(&result, NoteId::Kept), 13);
        let mut after = state(pc.path());
        after.retain(|name, _| !name.starts_with("media/"));
        assert_eq!(after, before);
        // The second time even the pictures are there, so there is nothing to undo and the last state stays.
        let undo = undo_info(pc.path()).unwrap();
        let result = import(pc.path(), backup(pc.path(), &parts), &parts, ImportMode::Add);
        assert_eq!((result.ok, items(&result)), (true, vec![]));
        assert_eq!(undo_info(pc.path()), Some(undo));
    }

    #[test]
    fn what_is_here_stays_and_the_newer_note_wins() {
        let pc = full();
        let file = backup(pc.path(), &[BackupPart::Notes, BackupPart::Lists, BackupPart::Boards]);
        write_notes(
            pc.path(),
            json!([
                { "id": "n1", "title": "Einkauf neu", "createdAt": 1000, "updatedAt": 9000 },
                { "id": "n2", "title": "Idee alt", "createdAt": 1000, "updatedAt": 2000 },
                { "id": "n3", "title": "Nur hier", "createdAt": 1000, "updatedAt": 2000 },
            ]),
        );
        fs::write(
            pc.path().join("habits.json"),
            json!([{ "id": "h1", "title": "Viel lesen", "goal": 3, "log": { "2026-12-30": 4, "2027-01-01": 1 } }]).to_string(),
        )
        .unwrap();
        fs::remove_file(pc.path().join("reminders.json")).unwrap();
        let result = import(
            pc.path(),
            file,
            &[BackupPart::Notes, BackupPart::Lists, BackupPart::Boards],
            ImportMode::Add,
        );
        assert_eq!(items(&result), [(BackupPart::Notes, 1), (BackupPart::Lists, 3)]);
        let titles: Vec<String> = notes(pc.path()).into_iter().map(|note| note.title).collect();
        assert_eq!(titles, ["Einkauf neu", "Idee", "Nur hier"]);
        let habits: Vec<Habit> = read(pc.path().join("habits.json"));
        assert_eq!(habits[0].title, "Viel lesen");
        assert_eq!(habits[0].log.values().copied().collect::<Vec<_>>(), [4, 2, 1]);
        // What was due in December does not ring in January.
        let reminders: Vec<Reminder> = read(pc.path().join("reminders.json"));
        assert!(!reminders[0].enabled);
        assert_eq!((reminders[1].enabled, reminders[1].at.as_str()), (true, "2027-01-02T09:00"));
    }

    /// A folder with only this file.
    fn with_file(name: &str, content: &Value) -> TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(name), content.to_string()).unwrap();
        dir
    }

    #[test]
    fn treats_only_ever_become_more() {
        let lists = [BackupPart::Lists];
        let rewards = |data: &Path| source(data).rewards;
        let other = |total: u32, habit: &str| {
            let days = json!({ "2026-12-31": { "focusMin": 20, "habits": [habit] }, "2027-01-01": { "focusMin": 10 } });
            with_file("rewards.json", &json!({ "total": total, "days": days }))
        };
        for mode in [ImportMode::Add, ImportMode::Replace] {
            let pc = full();
            import(pc.path(), backup(other(3, "sport").path(), &lists), &lists, mode);
            let after = rewards(pc.path());
            assert_eq!((after.total, after.days.len()), (7, 2), "{mode:?}");
            let day = &after.days["2026-12-31"];
            assert_eq!((day.focus_min, day.habits.len()), (50, 3), "{mode:?}");

            // The second time changes nothing.
            let result = import(pc.path(), backup(other(3, "sport").path(), &lists), &lists, mode);
            assert_eq!((rewards(pc.path()), items(&result)), (after, vec![]), "{mode:?}");
            import(pc.path(), backup(other(20, "sport").path(), &lists), &lists, mode);
            assert_eq!(rewards(pc.path()).total, 20, "{mode:?}");
        }
    }

    #[test]
    fn the_newer_snippet_wins_unless_the_list_is_replaced() {
        let snippets = [BackupPart::Snippets];
        let other = with_file(
            "snippets.json",
            &json!([
                { "id": "s1", "title": "Gruß alt", "text64": "QWx0", "createdAt": 1000, "updatedAt": 4000 },
                { "id": "s2", "title": "Ende neu", "text64": "TmV1", "createdAt": i64::MAX, "updatedAt": i64::MAX },
                { "id": "s3", "title": "Dritter", "text64": "RHJlaQ==", "createdAt": 1000, "updatedAt": 1000 },
            ]),
        );
        for (mode, taken, titles) in [
            (ImportMode::Add, 2, ["Gruß", "Ende neu", "Dritter"]),
            (ImportMode::Replace, 3, ["Gruß alt", "Ende neu", "Dritter"]),
        ] {
            let pc = full();
            let result = import(pc.path(), backup(other.path(), &snippets), &snippets, mode);
            assert_eq!(items(&result), [(BackupPart::Snippets, taken)]);
            let after = source(pc.path()).snippets;
            assert_eq!(after.iter().map(|snippet| snippet.title.as_str()).collect::<Vec<_>>(), titles);
            assert_eq!(
                (after[1].text.as_str(), after[1].created_at, after[1].updated_at),
                ("Neu", NOW, NOW)
            );
        }
    }

    #[test]
    fn a_backup_from_before_these_files_leaves_them_alone() {
        let pc = full();
        let before = state(pc.path());
        for mode in [ImportMode::Add, ImportMode::Replace] {
            import(pc.path(), backup(pc.path(), &[BackupPart::Notes]), &ALL, mode);
            let after = state(pc.path());
            for name in ["rewards.json", "snippets.json"] {
                assert_eq!(after[name], before[name], "{mode:?}");
            }
        }
    }

    #[test]
    fn replacing_leaves_nothing_of_the_old_parts() {
        let (here, other) = (full(), tempfile::tempdir().unwrap());
        let data = here.path();
        write_notes(other.path(), json!([{ "id": "x", "title": "Anders", "updatedAt": 1 }]));
        fs::write(
            other.path().join("workspaces.json"),
            json!([{ "id": "neu", "name": "Neu", "entries": [] }]).to_string(),
        )
        .unwrap();
        fs::create_dir(other.path().join("looks")).unwrap();
        fs::write(
            other.path().join("looks/fremd.json"),
            json!({ "format": 1, "id": "fremd", "name": "Fremd" , "appearance": {} }).to_string(),
        )
        .unwrap();
        let parts = [BackupPart::Notes, BackupPart::Workspaces, BackupPart::Looks, BackupPart::Boards];
        let before = state(data);
        import(data, backup(other.path(), &parts), &parts, ImportMode::Replace);
        assert_eq!(notes(data).len(), 1);
        assert_eq!(own_looks(data).into_iter().map(|look| look.id).collect::<Vec<_>>(), ["fremd"]);
        assert!(!data.join("boards").join(format!("{BOARD}.json")).exists());
        let workspaces: Vec<Workspace> = read(data.join("workspaces.json"));
        assert_eq!(workspaces.len(), 1);
        // The workspace that is gone leaves the dock, everything else in the settings stays.
        let settings: Settings = read(data.join("settings.json"));
        assert_eq!(settings.dock.pinned.len(), 1);
        assert_eq!(settings.active_look.as_deref(), Some("meins"));
        assert!(data.join("tasks.json").exists() && data.join("widgets/sanduhr.noblewidget").exists());
        plan_undo(data).unwrap();
        assert!(start(data).unwrap().undone);
        assert_eq!(state(data), before);
    }

    #[test]
    fn a_look_that_differs_gets_its_own_name() {
        let pc = full();
        let file = backup(pc.path(), &[BackupPart::Looks, BackupPart::Settings, BackupPart::Workspaces]);
        let path = pc.path().join("looks/meins.json");
        let mut look: Value = read(path.clone());
        look["name"] = "Meins, geändert".into();
        fs::write(&path, look.to_string()).unwrap();
        import(pc.path(), file, &[BackupPart::Looks, BackupPart::Settings], ImportMode::Add);
        let names: Vec<(String, String)> = own_looks(pc.path())
            .into_iter()
            .map(|look| (look.id, format!("{:?}", look.name)))
            .collect();
        assert_eq!(names.len(), 2);
        assert_eq!(names[1], ("meins-2".into(), r#"Plain("Meins")"#.into()));
        // The settings of the backup mean the look of the backup.
        let settings: Settings = read(pc.path().join("settings.json"));
        assert_eq!(settings.active_look.as_deref(), Some("meins-2"));
    }

    #[test]
    fn without_pictures_the_look_of_this_pc_is_the_same_one() {
        let pc = full();
        let file = backup(pc.path(), &[BackupPart::Looks, BackupPart::Settings]);
        let result = import(pc.path(), file, &[BackupPart::Looks], ImportMode::Add);
        assert_eq!((items(&result), note_of(&result, NoteId::Kept)), (vec![], 1));
        assert_eq!(own_looks(pc.path()).len(), 1);
    }

    #[test]
    fn a_time_in_the_future_does_not_win_forever() {
        let (other, pc) = (tempfile::tempdir().unwrap(), full());
        write_notes(
            other.path(),
            json!([{ "id": "n1", "title": "Ewig", "createdAt": i64::MAX, "updatedAt": i64::MAX }]),
        );
        import(
            pc.path(),
            backup(other.path(), &[BackupPart::Notes]),
            &[BackupPart::Notes],
            ImportMode::Add,
        );
        let note = &notes(pc.path())[0];
        assert_eq!((note.title.as_str(), note.updated_at), ("Ewig", NOW));
    }

    #[test]
    fn a_damaged_file_here_is_no_reason_to_stop() {
        let pc = full();
        let file = backup(pc.path(), &[BackupPart::Notes]);
        fs::write(pc.path().join("notes.json"), "{ half").unwrap();
        let result = import(pc.path(), file, &[BackupPart::Notes], ImportMode::Add);
        assert_eq!(items(&result), [(BackupPart::Notes, 2)]);
        assert_eq!(notes(pc.path()).len(), 2);
        assert_eq!(fs::read(pc.path().join("undo/old/notes.json")).unwrap(), b"{ half");
    }

    #[test]
    fn an_error_before_the_exchange_changes_nothing() {
        let pc = full();
        let before = state(pc.path());
        stage(pc.path(), backup(pc.path(), &ALL), &ALL, ImportMode::Replace);
        fs::write(pc.path().join("import/files/notes.json"), "{ half").unwrap();
        let finished = with_here(|here| finish(pc.path(), here)).unwrap().unwrap();
        assert!(!finished.result.ok && !finished.result.pending && finished.problem.is_some());
        assert_eq!(state(pc.path()), before);
        assert!(!pc.path().join("import").exists() && undo_info(pc.path()).is_none());
        assert!(start(pc.path()).is_none());
    }

    #[test]
    fn an_import_that_was_not_unpacked_to_the_end_is_forgotten() {
        let pc = full();
        let before = state(pc.path());
        stage(pc.path(), backup(pc.path(), &ALL), &ALL, ImportMode::Replace);
        fs::remove_file(pc.path().join("import/plan.json")).unwrap();
        assert!(start(pc.path()).is_none());
        assert_eq!(state(pc.path()), before);
        assert!(!pc.path().join("import").exists());
    }

    // Crashes ---------------------------------------------------------------------

    struct Crash;

    /// Ends the app after a number of steps, or refuses to move one file.
    #[derive(Default)]
    struct Shaky {
        left: Cell<Option<u32>>,
        locked: RefCell<Option<PathBuf>>,
    }

    impl Shaky {
        fn after(steps: u32) -> Self {
            Self {
                left: Cell::new(Some(steps)),
                ..Self::default()
            }
        }

        fn step(&self) {
            match self.left.get() {
                Some(0) => resume_unwind(Box::new(Crash)),
                left => self.left.set(left.map(|left| left - 1)),
            }
        }
    }

    impl Disk for Shaky {
        fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
            self.step();
            if self.locked.borrow().as_deref() == Some(from) {
                return Err(ErrorKind::PermissionDenied.into());
            }
            fs::create_dir_all(to.parent().unwrap())?;
            fs::rename(from, to)
        }

        /// Also ends in the middle of a file.
        fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
            self.step();
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, &bytes[..bytes.len() / 2])?;
            self.step();
            fs::write(path, bytes)
        }

        /// File by file, like Windows.
        fn remove(&self, path: &Path) -> io::Result<()> {
            if path.is_dir() {
                for entry in fs::read_dir(path)? {
                    self.remove(&entry?.path())?;
                }
                self.step();
                fs::remove_dir(path)
            } else if path.exists() {
                self.step();
                fs::remove_file(path)
            } else {
                Ok(())
            }
        }
    }

    /// Starts the app. `None` when it did not get to the end.
    fn start_on(disk: &Shaky, data: &Path) -> Option<Option<Finished>> {
        let run = || with_here(|here| finish_on(disk, data, here)).unwrap();
        match catch_unwind(AssertUnwindSafe(run)) {
            Ok(finished) => Some(finished),
            Err(reason) if reason.is::<Crash>() => None,
            Err(reason) => resume_unwind(reason),
        }
    }

    fn copy_of(folder: &Path) -> TempDir {
        fn copy(from: &Path, to: &Path) {
            for entry in fs::read_dir(from).unwrap().flatten() {
                let target = to.join(entry.file_name());
                if entry.path().is_dir() {
                    fs::create_dir(&target).unwrap();
                    copy(&entry.path(), &target);
                } else {
                    fs::write(target, fs::read(entry.path()).unwrap()).unwrap();
                }
            }
        }
        let dir = tempfile::tempdir().unwrap();
        copy(folder, dir.path());
        dir
    }

    /// A PC on which an import waits for the next start, and which has one to undo already.
    fn waiting(mode: ImportMode) -> TempDir {
        let (other, pc) = (full(), full());
        write_notes(pc.path(), json!([{ "id": "n1", "title": "Erste", "updatedAt": 1 }]));
        import(
            pc.path(),
            backup(other.path(), &[BackupPart::Notes]),
            &[BackupPart::Notes],
            ImportMode::Add,
        );
        write_notes(
            other.path(),
            json!([{ "id": "n1", "title": "Zweite", "updatedAt": 9000 }, { "id": "n9", "title": "Neu", "updatedAt": 9000 }]),
        );
        fs::write(
            other.path().join("looks/fremd.json"),
            json!({ "format": 1, "id": "fremd", "name": "Fremd", "appearance": {} }).to_string(),
        )
        .unwrap();
        let parts = [
            BackupPart::Settings,
            BackupPart::Looks,
            BackupPart::Notes,
            BackupPart::Boards,
            BackupPart::Media,
        ];
        stage(pc.path(), backup(other.path(), &parts), &parts, mode);
        pc
    }

    /// Ends the start at every single step, and the one after it at many, and expects `wanted` in the end.
    fn survives(template: &Path, wanted: &BTreeMap<String, String>) {
        let mut steps = 0;
        loop {
            let pc = copy_of(template);
            if start_on(&Shaky::after(steps), pc.path()).is_some() {
                break;
            }
            // All pairs take minutes, creating files is slow on Windows. Over the rounds every step comes up.
            let apart = if cfg!(windows) { 7 } else { 3 };
            for second in (steps % apart..).step_by(apart as usize) {
                let again = copy_of(pc.path());
                let done = start_on(&Shaky::after(second), again.path());
                let was_last = done.is_some();
                let last = done.is_none().then(|| start_on(&Shaky::default(), again.path()).unwrap());
                assert_eq!(&state(again.path()), wanted, "ended after {steps} and {second} steps");
                assert!(!again.path().join("import").exists(), "{steps} {second}");
                assert!(undo_info(again.path()).is_some(), "{steps} {second}");
                for finished in done.into_iter().chain(last).flatten() {
                    assert!(finished.result.ok && finished.problem.is_none());
                }
                if was_last {
                    break;
                }
            }
            steps += 1;
        }
        assert!(steps > 20, "{steps}");
    }

    #[test]
    fn a_crash_at_any_step_of_an_import_does_no_harm() {
        for mode in [ImportMode::Add, ImportMode::Replace] {
            let template = waiting(mode);
            let done = copy_of(template.path());
            start_on(&Shaky::default(), done.path()).unwrap();
            let titles: Vec<String> = notes(done.path()).into_iter().map(|note| note.title).collect();
            assert!(titles.contains(&"Neu".into()) && titles.contains(&"Zweite".into()), "{titles:?}");
            survives(template.path(), &state(done.path()));
        }
    }

    #[test]
    fn undo_brings_back_every_byte_and_survives_crashes() {
        let pc = waiting(ImportMode::Replace);
        let before = state(pc.path());
        start(pc.path()).unwrap();
        let after = state(pc.path());
        assert_ne!(before, after);
        plan_undo(pc.path()).unwrap();
        survives(pc.path(), &before);
        assert!(start(pc.path()).unwrap().undone);
        assert_eq!(state(pc.path()), before);
        assert!(undo_info(pc.path()).unwrap().undone);
        // And forward again.
        plan_undo(pc.path()).unwrap();
        let again = start(pc.path()).unwrap();
        assert!(!again.undone && !again.parts.is_empty());
        assert_eq!(state(pc.path()), after);
        assert!(!undo_info(pc.path()).unwrap().undone);
    }

    #[test]
    fn a_file_in_use_takes_everything_back_and_the_next_start_tries_again() {
        let template = waiting(ImportMode::Replace);
        let before = state(template.path());
        let done = copy_of(template.path());
        start_on(&Shaky::default(), done.path()).unwrap();
        let wanted = state(done.path());
        for name in ["notes.json", "settings.json", "looks/meins.json"] {
            let pc = copy_of(template.path());
            let disk = Shaky::default();
            *disk.locked.borrow_mut() = Some(pc.path().join(name));
            for _ in 0..2 {
                let finished = start_on(&disk, pc.path()).unwrap().unwrap();
                assert!(finished.result.pending && !finished.result.ok && finished.problem.is_some());
                assert_eq!(state(pc.path()), before, "{name}");
            }
            // The way back of the older import still works meanwhile.
            assert!(undo_info(pc.path()).is_some());
            let other = copy_of(pc.path());
            assert!(start(pc.path()).unwrap().ok);
            assert_eq!(state(pc.path()), wanted, "{name}");
            // Or the user gives up.
            forget(other.path()).unwrap();
            assert!(start(other.path()).is_none());
            assert_eq!(state(other.path()), before);
        }
    }

    #[test]
    fn a_folder_in_use_at_the_end_is_settled_later() {
        let pc = waiting(ImportMode::Add);
        let done = copy_of(pc.path());
        start(done.path()).unwrap();
        let disk = Shaky::default();
        *disk.locked.borrow_mut() = Some(pc.path().join("import"));
        let finished = start_on(&disk, pc.path()).unwrap().unwrap();
        assert!(finished.result.ok && finished.problem.is_some());
        assert_eq!(state(pc.path()), state(done.path()));
        assert!(undo_info(pc.path()).is_none(), "the one in the folder belongs to an older import");
        // The app goes on and changes things. They are not touched any more.
        write_notes(pc.path(), json!([{ "id": "n5", "title": "Danach", "updatedAt": 1 }]));
        fs::write(pc.path().join("notes.json.bak"), "[]").unwrap();
        let other = copy_of(pc.path());
        start(pc.path()).unwrap();
        // The same happens when the next import comes first.
        let file = backup(other.path(), &[BackupPart::Lists]);
        stage(other.path(), file, &[BackupPart::Lists], ImportMode::Add);
        for pc in [&pc, &other] {
            assert_eq!(notes(pc.path())[0].title, "Danach");
            assert!(undo_info(pc.path()).is_some());
            assert!(pc.path().join("undo/old/notes.json").exists());
        }
    }

    #[test]
    fn a_damaged_list_brings_the_old_files_back() {
        let pc = waiting(ImportMode::Replace);
        let before = state(pc.path());
        // Ends in the middle of the exchange.
        let mut steps = 0;
        while !pc.path().join("import/old/settings.json").exists() {
            start_on(&Shaky::after(steps), pc.path());
            steps += 1;
        }
        fs::write(pc.path().join("import/swap.json"), "{ half").unwrap();
        let finished = with_here(|here| finish(pc.path(), here)).unwrap().unwrap();
        assert!(!finished.result.ok);
        let after = state(pc.path());
        assert!(before.iter().all(|(name, content)| after.get(name) == Some(content)));
    }

    // The state before an import --------------------------------------------------

    #[test]
    fn undo_needs_an_import() {
        let pc = full();
        assert!(undo_info(pc.path()).is_none());
        assert!(matches!(plan_undo(pc.path()), Err(BackupError::Core(CoreError::NotFound(_)))));
        drop_undo(pc.path()).unwrap();
        import(
            pc.path(),
            backup(pc.path(), &[BackupPart::Settings]),
            &[BackupPart::Settings],
            ImportMode::Add,
        );
        let undo = undo_info(pc.path()).unwrap();
        let size = |name: &str| fs::metadata(pc.path().join("undo/old").join(name)).unwrap().len();
        assert_eq!((undo.imported_at, undo.undone), (NOW, false));
        assert_eq!(undo.bytes, size("settings.json") + size("settings.json.bak"));
        drop_undo(pc.path()).unwrap();
        assert!(undo_info(pc.path()).is_none() && !pc.path().join("undo").exists());
    }

    #[test]
    fn what_was_made_since_the_import_stays() {
        let (pc, other) = (full(), full());
        let file = backup(other.path(), &[BackupPart::Notes]);
        write_notes(pc.path(), json!([{ "id": "a", "title": "Vorher", "updatedAt": 1 }]));
        import(pc.path(), file, &[BackupPart::Notes], ImportMode::Replace);
        fs::write(
            pc.path().join("tasks.json"),
            json!([{ "id": "neu", "title": "Danach" }]).to_string(),
        )
        .unwrap();
        plan_undo(pc.path()).unwrap();
        start(pc.path()).unwrap();
        assert_eq!(notes(pc.path())[0].title, "Vorher");
        assert_eq!(source(pc.path()).tasks[0].id, "neu");
    }

    #[test]
    fn old_things_are_deleted_after_a_month() {
        let pc = full();
        import(pc.path(), backup(pc.path(), &ALL), &ALL, ImportMode::Add);
        let day = Duration::from_secs(24 * 60 * 60);
        let now = SystemTime::UNIX_EPOCH + Duration::from_millis(NOW as u64);
        let media = || files(&pc.path().join("media")).len();
        fs::write(pc.path().join("media/holiday.png"), "mine").unwrap();
        for (name, _) in files(&pc.path().join("media")) {
            let file = fs::File::options().write(true).open(pc.path().join("media").join(name)).unwrap();
            file.set_modified(now).unwrap();
        }
        tidy(pc.path(), now + 29 * day);
        assert!(undo_info(pc.path()).is_some());
        // Nobody knows what the state before needs, so as long as it is there everything stays.
        assert_eq!(media(), 3);
        tidy(pc.path(), now + 31 * day);
        assert!(!pc.path().join("undo").exists());
        // The wallpaper. The cover belongs to a note that has stayed as it was.
        assert_eq!(media(), 2);
        assert!(pc.path().join("media/holiday.png").exists());
    }
}

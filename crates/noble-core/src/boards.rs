//! Mood boards: one JSON file per board and a shared folder for the pictures.
//!
//! ```text
//! boards/<id>.json      one board
//! boards/inbox.json     pictures that no board has taken yet
//! boards/images/<name>  pictures under generated names
//! ```

use std::collections::{BTreeSet, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::sanitize::is_web_url;
use crate::store::{new_id, read_json, renew_backup, write_atomic, write_json};
use crate::{CoreError, Result};

/// Enough for a photo of a good camera.
pub const MAX_PICTURE_BYTES: usize = 40 * 1024 * 1024;
pub const MAX_PICTURES: usize = 10_000;
pub const MAX_BOARDS: usize = 200;
const MAX_ITEMS: usize = 5_000;
pub const MAX_BOARD_BYTES: usize = 24 * 1024 * 1024;
const MAX_NAME: usize = 80;
const MAX_PREVIEW: usize = 200 * 1024;
pub const MAX_INBOX: usize = 200;
/// Room for everything that waits. Pages can fill the inbox without a click.
const MAX_INBOX_BYTES: u64 = 1024 * 1024 * 1024;
const ZOOM: std::ops::RangeInclusive<f64> = 0.05..=8.0;
const EXTENSIONS: [&str; 5] = ["png", "jpg", "webp", "gif", "bmp"];
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum BoardPaper {
    #[default]
    Glass,
    Dark,
    White,
    Blueprint,
    Dots,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardInfo {
    pub id: String,
    pub name: String,
    pub paper: BoardPaper,
    pub created_at: i64,
    pub updated_at: i64,
    /// Small picture as data URL, or empty.
    pub preview: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoardView {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for BoardView {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, zoom: 1.0 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardDoc {
    #[serde(flatten)]
    pub info: BoardInfo,
    pub view: BoardView,
    /// Back to front. The UI owns their meaning, see `BoardItem` in `types.ts`.
    pub items: Vec<Value>,
}

impl BoardDoc {
    /// What [`BoardStore::save`] accepts, with name, preview and view in order. Also for boards from
    /// other people.
    pub fn checked(mut self) -> Result<Self> {
        check_items(&self.items)?;
        self.info.name = clean_name(&self.info.name);
        if !is_preview(&self.info.preview) {
            self.info.preview.clear();
        }
        tidy_view(&mut self.view);
        Ok(self)
    }

    /// Files of the pictures on the board.
    pub fn pictures(&self) -> impl Iterator<Item = &str> {
        self.items.iter().filter_map(picture_of)
    }
}

/// A picture in the folder of the boards. `file` is only a name, never a path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardImage {
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub source: String,
}

/// The files of all boards. Calls that write must not overlap, so the app keeps it behind a lock.
#[derive(Debug, Clone)]
pub struct BoardStore {
    dir: PathBuf,
}

impl BoardStore {
    /// `data` is the folder of the app. Nothing is read or created yet.
    pub fn new(data: &Path) -> Self {
        Self { dir: data.join("boards") }
    }

    /// Newest first. A board that cannot be read appears without a name, and [`Self::load`] tells why.
    pub fn list(&self) -> Result<Vec<BoardInfo>> {
        let mut list: Vec<BoardInfo> = self
            .ids()?
            .into_iter()
            .map(|id| {
                let info = read_json::<BoardInfo>(&self.board_file(&id)).ok().flatten().unwrap_or_default();
                BoardInfo { id, ..info }
            })
            .collect();
        list.sort_by_key(|info| std::cmp::Reverse(info.updated_at));
        Ok(list)
    }

    pub fn load(&self, id: &str) -> Result<BoardDoc> {
        let path = self.checked_board_file(id)?;
        let mut doc: BoardDoc = match read_json(&path)? {
            Some(doc) => doc,
            None if self.ids()?.contains(id) => return Err(CoreError::Invalid("the file of this board is damaged".into())),
            None => return Err(CoreError::NotFound(id.into())),
        };
        doc.info.id = id.into();
        tidy_view(&mut doc.view);
        Ok(doc)
    }

    /// An empty id creates a board. An unknown one brings back a board that was just deleted.
    pub fn save(&self, mut doc: BoardDoc, now_ms: i64) -> Result<BoardInfo> {
        if doc.info.id.is_empty() {
            doc.info.id = new_id();
        }
        let path = self.checked_board_file(&doc.info.id)?;
        let mut doc = doc.checked()?;
        let previous = match self.load(&doc.info.id) {
            Ok(previous) => Some(previous),
            Err(CoreError::NotFound(_)) => None,
            Err(error) => return Err(error),
        };
        match &previous {
            Some(old) => {
                doc.info.created_at = old.info.created_at;
                // Looking around is no change, so it must not move the board up in the list.
                let same = old.info.name == doc.info.name && old.info.paper == doc.info.paper && old.items == doc.items;
                doc.info.updated_at = if same { old.info.updated_at } else { now_ms };
            }
            None => {
                if self.ids()?.len() >= MAX_BOARDS {
                    return Err(CoreError::Refused(format!("at most {MAX_BOARDS} boards")));
                }
                if !(1..=now_ms).contains(&doc.info.created_at) {
                    doc.info.created_at = now_ms;
                }
                doc.info.updated_at = now_ms;
            }
        }
        let json = serde_json::to_vec(&doc).map_err(|error| CoreError::Invalid(format!("board: {error}")))?;
        if json.len() > MAX_BOARD_BYTES {
            return Err(CoreError::Refused("the board is too large".into()));
        }
        write_atomic(&path, &json)?;
        Ok(doc.info)
    }

    /// The pictures stay for now, so that the deletion can be taken back.
    pub fn delete(&self, id: &str) -> Result<()> {
        let path = self.checked_board_file(id)?;
        // The copies go first. If one of them stays, nothing is lost yet.
        for suffix in [".corrupt", ".bak", ""] {
            remove(&with_ending(&path, suffix))?;
        }
        Ok(())
    }

    /// `extension` and `size` describe the content, not a name from outside.
    pub fn add_picture(&self, bytes: &[u8], extension: &str, (width, height): (u32, u32), source: &str) -> Result<BoardImage> {
        if bytes.len() > MAX_PICTURE_BYTES {
            return Err(CoreError::Refused("the picture is too large".into()));
        }
        if !EXTENSIONS.contains(&extension) {
            return Err(CoreError::Invalid(format!("unknown kind of picture: {extension}")));
        }
        if names(&self.images())?.len() >= MAX_PICTURES {
            return Err(CoreError::Refused(format!("at most {MAX_PICTURES} pictures")));
        }
        let file = format!("{}.{extension}", new_id());
        write_atomic(&self.images().join(&file), bytes)?;
        Ok(BoardImage {
            file,
            width,
            height,
            source: if is_web_url(source) { source.into() } else { String::new() },
        })
    }

    /// Path of a picture that exists. Names the app did not generate are refused.
    pub fn picture(&self, file: &str) -> Result<PathBuf> {
        if !is_picture_name(file) {
            return Err(CoreError::Refused("this is no picture of a board".into()));
        }
        let path = self.images().join(file);
        if !path.is_file() {
            return Err(CoreError::NotFound(file.into()));
        }
        Ok(path)
    }

    /// Like [`Self::add_picture`], and the picture waits in the inbox until a board is open. When
    /// this fails, nothing of the picture is left behind.
    pub fn receive(&self, bytes: &[u8], extension: &str, size: (u32, u32), source: &str) -> Result<BoardImage> {
        let mut inbox = self.inbox()?;
        let bytes_of = |image: &BoardImage| fs::metadata(self.picture(&image.file).ok()?).ok().map(|file| file.len());
        let waiting: u64 = inbox.iter().filter_map(bytes_of).sum();
        if inbox.len() >= MAX_INBOX || waiting + bytes.len() as u64 > MAX_INBOX_BYTES {
            return Err(CoreError::Refused("too many pictures are waiting, open a board first".into()));
        }
        let image = self.add_picture(bytes, extension, size, source)?;
        inbox.push(image.clone());
        write_json(&self.inbox_file(), &inbox).inspect_err(|_| {
            let _ = fs::remove_file(self.images().join(&image.file));
        })?;
        Ok(image)
    }

    /// Returns every picture only once, and only those whose file is still there.
    pub fn take_inbox(&self) -> Result<Vec<BoardImage>> {
        let mut inbox = self.inbox()?;
        if !inbox.is_empty() {
            write_json(&self.inbox_file(), &[] as &[BoardImage])?;
            renew_backup(&self.inbox_file());
        }
        inbox.retain(|image| image.width > 0 && image.height > 0 && self.picture(&image.file).is_ok());
        Ok(inbox)
    }

    /// Deletes pictures that no board uses and returns how many. A day of patience, because a new
    /// picture is stored before the board that shows it. Does nothing while a board cannot be read,
    /// its pictures would look unused.
    pub fn remove_unused(&self, now: SystemTime) -> Result<usize> {
        let age = |path: &Path| {
            let changed = fs::metadata(path).and_then(|m| m.modified()).ok()?;
            now.duration_since(changed).ok()
        };
        let files = names(&self.dir)?;
        // Kept for a month in case somebody repairs the file by hand.
        let damaged = |name: &String| name.ends_with(".corrupt") && age(&self.dir.join(name)).is_none_or(|age| age < 30 * DAY);
        if files.iter().any(damaged) {
            return Ok(0);
        }
        let mut used: HashSet<String> = self.inbox()?.into_iter().map(|image| image.file).collect();
        for id in self.ids()? {
            let path = self.board_file(&id);
            let current = parse::<BoardDoc>(&path)?;
            // The copy is what loads when the file breaks later, so its pictures count as well.
            let copy = parse::<BoardDoc>(&with_ending(&path, ".bak"));
            let copy = if current.is_some() { copy.unwrap_or_default() } else { copy? };
            for doc in current.iter().chain(&copy) {
                used.extend(doc.pictures().map(str::to_owned));
            }
        }
        let mut removed = 0;
        for name in names(&self.images())? {
            // Files somebody else put there are none of our business.
            let ours = is_picture_name(name.strip_suffix(".tmp").unwrap_or(&name));
            let path = self.images().join(&name);
            if ours && !used.contains(&name) && age(&path).is_some_and(|age| age > DAY) {
                remove(&path)?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    fn images(&self) -> PathBuf {
        self.dir.join("images")
    }

    fn inbox_file(&self) -> PathBuf {
        self.dir.join("inbox.json")
    }

    /// Pictures that wait for a board, without taking them.
    pub fn inbox(&self) -> Result<Vec<BoardImage>> {
        Ok(read_json(&self.inbox_file())?.unwrap_or_default())
    }

    fn board_file(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    fn checked_board_file(&self, id: &str) -> Result<PathBuf> {
        if !is_generated(id) {
            return Err(CoreError::Invalid("board: unknown id".into()));
        }
        Ok(self.board_file(id))
    }

    /// Also finds a board of which only the copy is left, see [`write_atomic`].
    pub fn ids(&self) -> Result<BTreeSet<String>> {
        let id = |name: String| {
            let id = name.strip_suffix(".bak").unwrap_or(&name).strip_suffix(".json")?;
            is_generated(id).then(|| id.to_owned())
        };
        Ok(names(&self.dir)?.into_iter().filter_map(id).collect())
    }
}

/// What [`new_id`] returns. Ids and names of pictures become part of a path.
pub fn is_generated(text: &str) -> bool {
    text.len() == 16 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn is_picture_name(file: &str) -> bool {
    file.split_once('.')
        .is_some_and(|(id, extension)| is_generated(id) && EXTENSIONS.contains(&extension))
}

fn is_preview(preview: &str) -> bool {
    let known = ["png", "webp", "jpeg"].iter().find_map(|kind| {
        let data = preview.strip_prefix("data:image/")?.strip_prefix(kind)?;
        data.strip_prefix(";base64,")
    });
    preview.len() <= MAX_PREVIEW
        && known.is_some_and(|data| data.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=')))
}

fn picture_of(item: &Value) -> Option<&str> {
    (item.get("type")?.as_str()? == "image").then(|| item.get("file")?.as_str())?
}

fn check_items(items: &[Value]) -> Result<()> {
    if items.len() > MAX_ITEMS {
        return Err(CoreError::Refused(format!("at most {MAX_ITEMS} items on one board")));
    }
    let valid = |item: &Value| match item.get("type").and_then(Value::as_str) {
        Some("image") => picture_of(item).is_some_and(is_picture_name),
        kind => kind.is_some(),
    };
    if !items.iter().all(valid) {
        return Err(CoreError::Invalid("board: unknown item".into()));
    }
    Ok(())
}

fn clean_name(name: &str) -> String {
    let printable: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    printable.trim().chars().take(MAX_NAME).collect::<String>().trim_end().to_owned()
}

fn tidy_view(view: &mut BoardView) {
    if ![view.x, view.y, view.zoom].iter().all(|n| n.is_finite()) {
        *view = BoardView::default();
    }
    view.zoom = view.zoom.clamp(*ZOOM.start(), *ZOOM.end());
}

/// Reads a file without repairing anything. `None` when it does not exist.
fn parse<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|source| CoreError::Json { path: path.into(), source }),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(CoreError::io(path, error)),
    }
}

/// Names of the files in a folder. A missing folder is an empty one.
fn names(dir: &Path) -> Result<Vec<String>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(CoreError::io(dir, error)),
    };
    Ok(entries.flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect())
}

fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(CoreError::io(path, error)),
        _ => Ok(()),
    }
}

fn with_ending(path: &Path, ending: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(ending);
    name.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::TempDir;

    fn store() -> (TempDir, BoardStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = BoardStore::new(dir.path());
        (dir, store)
    }

    fn board(name: &str, items: Vec<Value>) -> BoardDoc {
        BoardDoc {
            info: BoardInfo {
                name: name.into(),
                ..BoardInfo::default()
            },
            items,
            ..BoardDoc::default()
        }
    }

    fn picture(store: &BoardStore) -> BoardImage {
        store.add_picture(b"pixels", "png", (4, 3), "https://example.org/a").unwrap()
    }

    fn received(store: &BoardStore) -> Result<BoardImage> {
        store.receive(b"pixels", "png", (4, 3), "https://example.org/a")
    }

    fn shown(image: &BoardImage) -> Value {
        json!({ "id": "a", "type": "image", "file": image.file, "x": 0, "y": 0, "w": 4, "h": 3 })
    }

    fn in_two_days() -> SystemTime {
        SystemTime::now() + 2 * DAY
    }

    #[test]
    fn a_board_survives_saving_and_loading() {
        let (_dir, store) = store();
        assert_eq!(store.list().unwrap(), []);
        let mut doc = board(
            "  Garten\n2027 ",
            vec![json!({ "id": "a", "type": "text", "text": "Rosen", "extra": [1.5, null] })],
        );
        doc.view = BoardView {
            x: -20.0,
            y: 7.5,
            zoom: 400.0,
        };
        let info = store.save(doc.clone(), 1000).unwrap();
        assert_eq!((info.name.as_str(), info.created_at, info.updated_at), ("Garten 2027", 1000, 1000));
        let loaded = store.load(&info.id).unwrap();
        assert_eq!(loaded.items, doc.items);
        assert_eq!((loaded.view.x, loaded.view.zoom), (-20.0, 8.0));
        assert_eq!(store.list().unwrap(), [info]);
    }

    #[test]
    fn only_real_changes_move_a_board_up() {
        let (_dir, store) = store();
        let first = store.save(board("A", vec![]), 1000).unwrap();
        store.save(board("B", vec![]), 2000).unwrap();
        let mut doc = store.load(&first.id).unwrap();
        doc.view.x = 50.0;
        doc.info.created_at = 1;
        doc.info.preview = "data:image/webp;base64,AAAA".into();
        let looked_around = store.save(doc.clone(), 3000).unwrap();
        assert_eq!((looked_around.created_at, looked_around.updated_at), (1000, 1000));
        assert_eq!(store.load(&first.id).unwrap().view.x, 50.0);
        doc.items.push(json!({ "type": "text" }));
        store.save(doc, 4000).unwrap();
        let names: Vec<String> = store.list().unwrap().into_iter().map(|info| info.name).collect();
        assert_eq!(names, ["A", "B"]);
    }

    #[test]
    fn a_deleted_board_can_come_back() {
        let (dir, store) = store();
        let info = store.save(board("A", vec![]), 1000).unwrap();
        let mut doc = store.load(&info.id).unwrap();
        doc.items.push(json!({ "type": "text" }));
        store.save(doc.clone(), 2000).unwrap();
        store.delete(&info.id).unwrap();
        assert_eq!(store.list().unwrap(), []);
        assert_eq!(fs::read_dir(dir.path().join("boards")).unwrap().count(), 0);
        assert!(matches!(store.load(&info.id), Err(CoreError::NotFound(_))));
        let back = store.save(doc, 3000).unwrap();
        assert_eq!((back.id, back.created_at), (info.id, 1000));
    }

    #[test]
    fn nothing_outside_of_the_folder_is_reachable() {
        let (dir, store) = store();
        fs::write(dir.path().join("settings.json"), "{}").unwrap();
        fs::create_dir_all(dir.path().join("boards/images")).unwrap();
        for id in ["../settings", "inbox", "0123456789ABCDEF", "0123456789abcde/", ""] {
            assert!(store.load(id).is_err() && store.delete(id).is_err(), "{id}");
        }
        for file in [
            "../../settings.json",
            "0123456789abcdef.exe",
            "0123456789abcdef.png:x",
            "0123456789abcdef",
            "inbox.json",
            "",
        ] {
            assert!(matches!(store.picture(file), Err(CoreError::Refused(_))), "{file}");
            let item = json!({ "type": "image", "file": file });
            assert!(store.save(board("A", vec![item]), 1).is_err(), "{file}");
        }
        assert!(matches!(store.picture("0123456789abcdef.png"), Err(CoreError::NotFound(_))));
        assert!(store.add_picture(b"MZ", "exe", (1, 1), "").is_err());
        assert!(dir.path().join("settings.json").exists());
    }

    #[test]
    fn refuses_what_is_not_an_item_or_too_much() {
        let (_dir, store) = store();
        for item in [json!(null), json!(1), json!({}), json!({ "type": 1 }), json!({ "type": "image" })] {
            assert!(store.save(board("A", vec![item]), 1).is_err());
        }
        assert!(store.save(board("A", vec![json!({ "type": "text" }); MAX_ITEMS + 1]), 1).is_err());
        assert_eq!(store.list().unwrap(), []);
    }

    #[test]
    fn a_board_from_outside_is_checked_like_a_saved_one() {
        let mut doc = board(" A\u{7} ", vec![json!({ "type": "image", "file": "0123456789abcdef.png" })]);
        doc.info.preview = "https://example.org/a.png".into();
        doc.view.zoom = f64::NAN;
        let checked = doc.checked().unwrap();
        assert_eq!(
            (checked.info.name.as_str(), checked.info.preview.as_str(), checked.view.zoom),
            ("A", "", 1.0)
        );
        assert_eq!(checked.pictures().collect::<Vec<_>>(), ["0123456789abcdef.png"]);
        for file in ["../settings.json", "\\\\host\\share\\a.png", "0123456789abcdef.svg"] {
            assert!(
                board("A", vec![json!({ "type": "image", "file": file })]).checked().is_err(),
                "{file}"
            );
        }
    }

    #[test]
    fn a_strange_preview_is_dropped() {
        let (_dir, store) = store();
        for (preview, kept) in [
            ("data:image/webp;base64,UklG+/=", true),
            ("data:image/svg+xml;base64,AAAA", false),
            ("data:image/png;base64,\" onload=", false),
            ("https://example.org/a.png", false),
        ] {
            let mut doc = board("A", vec![]);
            doc.info.preview = preview.into();
            assert_eq!(store.save(doc, 1).unwrap().preview == preview, kept, "{preview}");
        }
    }

    #[test]
    fn pictures_keep_a_web_address_as_source_only() {
        let (_dir, store) = store();
        assert_eq!(picture(&store).source, "https://example.org/a");
        let other = store.add_picture(b"x", "jpg", (1, 1), "javascript:alert(1)").unwrap();
        assert_eq!(other.source, "");
        assert_eq!(fs::read(store.picture(&other.file).unwrap()).unwrap(), b"x");
    }

    #[test]
    fn the_inbox_waits_across_a_restart_and_gives_every_picture_once() {
        let (dir, store) = store();
        let (kept, lost) = (received(&store).unwrap(), received(&store).unwrap());
        fs::remove_file(store.picture(&lost.file).unwrap()).unwrap();
        let after_restart = BoardStore::new(dir.path());
        assert_eq!(after_restart.take_inbox().unwrap(), [kept]);
        assert_eq!(after_restart.take_inbox().unwrap(), []);
        // Not even the copy brings them back.
        fs::write(dir.path().join("boards/inbox.json"), "{").unwrap();
        assert_eq!(after_restart.take_inbox().unwrap(), []);
    }

    #[test]
    fn a_refused_picture_leaves_no_file() {
        let (dir, store) = store();
        let files = || names(&dir.path().join("boards/images")).unwrap().len();
        for _ in 0..MAX_INBOX {
            received(&store).unwrap();
        }
        assert!(matches!(received(&store), Err(CoreError::Refused(_))));
        assert_eq!(files(), MAX_INBOX);
        store.take_inbox().unwrap();

        // One large picture is enough as well. The file has no content, only a length.
        let large = received(&store).unwrap();
        let file = fs::File::options().write(true).open(store.picture(&large.file).unwrap());
        file.unwrap().set_len(MAX_INBOX_BYTES).unwrap();
        assert!(matches!(received(&store), Err(CoreError::Refused(_))));
        assert_eq!(files(), MAX_INBOX + 1);
        store.take_inbox().unwrap();

        // A folder in the way of the temporary file makes writing the inbox fail.
        fs::create_dir(dir.path().join("boards/inbox.json.tmp")).unwrap();
        assert!(received(&store).is_err());
        assert_eq!(files(), MAX_INBOX + 1);
    }

    #[test]
    fn only_old_and_unused_pictures_are_removed() {
        let (dir, store) = store();
        let (on_board, waiting, unused) = (picture(&store), received(&store).unwrap(), picture(&store));
        store.save(board("A", vec![shown(&on_board)]), 1).unwrap();
        fs::write(dir.path().join("boards/images/holiday.png"), "mine").unwrap();
        assert_eq!(store.remove_unused(SystemTime::now()).unwrap(), 0);
        assert_eq!(store.remove_unused(in_two_days()).unwrap(), 1);
        assert!(store.picture(&on_board.file).is_ok() && store.picture(&waiting.file).is_ok());
        assert!(store.picture(&unused.file).is_err());
        assert!(dir.path().join("boards/images/holiday.png").exists());
    }

    #[test]
    fn no_picture_is_removed_while_a_board_is_damaged() {
        let (dir, store) = store();
        let image = picture(&store);
        let info = store.save(board("A", vec![shown(&image)]), 1).unwrap();
        let path = dir.path().join(format!("boards/{}.json", info.id));
        fs::write(&path, "{ half").unwrap();
        assert!(store.remove_unused(in_two_days()).is_err());
        // Opening the board moves the damaged file away. It still counts.
        assert!(store.load(&info.id).is_err());
        assert_eq!(store.remove_unused(in_two_days()).unwrap(), 0);
        assert!(store.picture(&image.file).is_ok());
    }

    #[test]
    fn the_month_of_a_damaged_board_starts_when_the_damage_is_found() {
        let (dir, store) = store();
        let info = store.save(board("A", vec![]), 1).unwrap();
        // Only the newest version knows the picture.
        let image = picture(&store);
        let mut doc = store.load(&info.id).unwrap();
        doc.items.push(shown(&image));
        store.save(doc, 2).unwrap();
        let path = dir.path().join(format!("boards/{}.json", info.id));
        fs::write(&path, "{ half").unwrap();
        for file in [&path, &store.picture(&image.file).unwrap()] {
            let file = fs::File::options().write(true).open(file).unwrap();
            file.set_modified(SystemTime::now() - 40 * DAY).unwrap();
        }
        assert_eq!(store.load(&info.id).unwrap().items.len(), 0, "the copy");
        assert_eq!(store.remove_unused(SystemTime::now()).unwrap(), 0);
        assert_eq!(store.remove_unused(SystemTime::now() + 31 * DAY).unwrap(), 1);
    }

    #[test]
    fn a_damaged_board_falls_back_to_its_copy() {
        let (dir, store) = store();
        let image = picture(&store);
        let info = store.save(board("A", vec![shown(&image)]), 1).unwrap();
        let mut doc = store.load(&info.id).unwrap();
        doc.items.clear();
        store.save(doc, 2).unwrap();
        // The picture is only on the copy now, and has to stay for it.
        assert_eq!(store.remove_unused(in_two_days()).unwrap(), 0);
        let path = dir.path().join(format!("boards/{}.json", info.id));
        fs::write(&path, "").unwrap();
        assert_eq!(store.load(&info.id).unwrap().items.len(), 1);
        // Without a usable copy the board stays in the list, so it does not vanish without a word.
        fs::write(dir.path().join(format!("boards/{}.json.bak", info.id)), "").unwrap();
        assert_eq!(store.list().unwrap().len(), 1);
        assert!(matches!(store.load(&info.id), Err(CoreError::Invalid(_))));
    }
}

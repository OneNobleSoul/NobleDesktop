//! Files of the app: settings and the small lists of tasks, notes, reminders and so on.
//!
//! Every file has a `.bak` neighbour with the previous version. A file that cannot be read is moved
//! to `.corrupt` instead of being overwritten, so nothing the user wrote is lost for good.

use crate::merge::merge_patch;
use crate::model::{Habit, Note, ReadingItem, Reminder, Settings, ShelfItem, Task, TextSnippet};
use crate::reminders::{is_date, parse_local};
use crate::sanitize::{is_absolute_path, is_hex_color, is_id, is_web_url, sanitize_settings};
use crate::{snippets, CoreError, Result};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Replaces a file so that a crash or power cut leaves the old or the new version, never half of
/// one. The version before becomes `<file>.bak`. Creates the folder when it is missing.
///
/// The temporary file has a fixed name, so calls for the same path must not overlap.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = with_suffix(path, "tmp");
    let write = || {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut file = File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        swap_in(&temp, path)
    };
    write().map_err(|error| {
        // Best effort: the error of the write matters more than a leftover file.
        let _ = fs::remove_file(&temp);
        CoreError::io(path, error)
    })
}

/// Between the two renames only the backup exists. [`read_json`] knows that case.
fn swap_in(temp: &Path, path: &Path) -> io::Result<()> {
    let backup = with_suffix(path, "bak");
    let had_previous = match retry(|| fs::rename(path, &backup)) {
        Ok(()) => true,
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        Err(error) => return Err(error),
    };
    retry(|| fs::rename(temp, path)).inspect_err(|_| {
        if had_previous {
            let _ = fs::rename(&backup, path);
        }
    })
}

/// Repeats a step that was refused. On Windows virus scanners and the search index keep fresh files
/// open for a moment, which makes renaming them fail.
pub fn retry<T>(mut step: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    const SHARING_VIOLATION: i32 = 32;
    for _ in 0..5 {
        match step() {
            Err(error)
                if error.kind() == ErrorKind::PermissionDenied || (cfg!(windows) && error.raw_os_error() == Some(SHARING_VIOLATION)) =>
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            result => return result,
        }
    }
    step()
}

pub fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<()> {
    let json = serde_json::to_vec_pretty(value).map_err(|source| json_error(path, source))?;
    write_atomic(path, &json)
}

/// Reads a JSON file. A corrupt file is renamed to `<file>.corrupt` and the backup is used instead,
/// as it is when only the backup exists. `None` means that neither holds anything usable.
///
/// A file that exists but cannot be opened is an error. Treating it as missing would replace it with
/// defaults on the next save.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match parse_file(path) {
        Err(CoreError::Json { .. }) => {
            let damaged = with_suffix(path, "corrupt");
            fs::rename(path, &damaged).map_err(|error| CoreError::io(path, error))?;
            // Whoever waits before cleaning up counts from the moment the damage was found.
            let _ = File::options()
                .write(true)
                .open(&damaged)
                .and_then(|file| file.set_modified(SystemTime::now()));
        }
        Ok(None) => {}
        found_or_failed => return found_or_failed,
    }
    match parse_file(&with_suffix(path, "bak")) {
        Err(CoreError::Json { .. }) => Ok(None),
        found_or_failed => found_or_failed,
    }
}

/// Content of a file that is not plain JSON, see [`read_with`].
#[derive(Debug, PartialEq)]
pub struct Loaded<T> {
    pub value: Option<T>,
    /// False when there was something that could not be read. Files it may have mentioned must not
    /// be taken for unused then.
    pub complete: bool,
}

/// Like [`read_json`] for files in another format. `decode` returns `None` for damaged content.
/// Never fails, because it is meant for data the app can start without.
pub fn read_with<T>(path: &Path, decode: impl Fn(&[u8]) -> Option<T>) -> Loaded<T> {
    let mut complete = true;
    for candidate in [path.to_owned(), with_suffix(path, "bak")] {
        let bytes = match retry(|| fs::read(&candidate)) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(_) => {
                complete = false;
                continue;
            }
        };
        if let Some(value) = decode(&bytes) {
            return Loaded {
                value: Some(value),
                complete,
            };
        }
        complete = false;
        if candidate == path {
            let _ = fs::rename(path, with_suffix(path, "corrupt"));
        }
    }
    Loaded { value: None, complete }
}

/// Brings the backup up to date after the user deleted something, because the previous version still
/// contains it.
pub fn renew_backup(path: &Path) {
    let backup = with_suffix(path, "bak");
    if fs::copy(path, &backup).is_err() {
        let _ = fs::remove_file(backup);
    }
}

fn parse_file<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(CoreError::io(path, error)),
    };
    // Some editors add a byte order mark, JSON does not allow it.
    let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    serde_json::from_slice(json).map(Some).map_err(|source| json_error(path, source))
}

fn json_error(path: &Path, source: serde_json::Error) -> CoreError {
    CoreError::Json {
        path: path.to_owned(),
        source,
    }
}

/// `settings.json` and `bak` become `settings.json.bak`.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    name.into()
}

/// Copies a file that was only read in part, so the rest can still be recovered by hand.
fn keep_original(path: &Path) -> Result<()> {
    match fs::copy(path, with_suffix(path, "corrupt")) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(CoreError::io(path, error)),
        _ => Ok(()),
    }
}

fn invalid(message: impl Into<String>) -> CoreError {
    CoreError::Invalid(message.into())
}

/// A random id. The standard library seeds its hasher from the system, which is random enough to
/// keep a few thousand items apart. It is not a secret.
pub fn new_id() -> String {
    format!("{:016x}", RandomState::new().hash_one(0u8))
}

/// The settings and their file. What [`SettingsStore::get`] returns is always sanitized.
#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
    settings: Settings,
}

impl SettingsStore {
    /// Reads `settings.json` in `dir`. Without a usable file the defaults apply.
    pub fn open(dir: impl AsRef<Path>) -> Result<Self> {
        Self::open_beside(dir, &[])
    }

    /// The same. `taken` are the combinations the user has given to workspaces. An action that came with an
    /// update leaves them alone.
    pub fn open_beside(dir: impl AsRef<Path>, taken: &[&str]) -> Result<Self> {
        let path = dir.as_ref().join("settings.json");
        let settings = match read_json::<Map<String, Value>>(&path)? {
            None => Settings::default(),
            Some(stored) => {
                let (mut settings, complete) = settings_from(&stored, |_| {});
                if !complete {
                    keep_original(&path)?;
                }
                free_chosen_hotkeys(&mut settings.hotkeys, &stored, taken);
                settings
            }
        };
        Ok(Self { path, settings })
    }

    pub fn get(&self) -> &Settings {
        &self.settings
    }

    /// Applies a merge patch and saves. When anything fails the old settings stay.
    ///
    /// Changing the appearance by hand means it is no longer the look it came from, so `activeLook`
    /// is cleared unless the patch sets it.
    pub fn patch(&mut self, patch: Value) -> Result<&Settings> {
        let Value::Object(changes) = &patch else {
            return Err(invalid("settings: the patch has to be an object"));
        };
        let left_look = changes.contains_key("appearance") && !changes.contains_key("activeLook");
        let mut value = settings_value(&self.settings)?;
        merge_patch(&mut value, &patch);
        let mut next: Settings = serde_json::from_value(value).map_err(|error| invalid(format!("settings: {error}")))?;
        if left_look {
            next.active_look = None;
        }
        self.replace(next)
    }

    /// Sanitizes and saves complete settings.
    pub fn replace(&mut self, mut settings: Settings) -> Result<&Settings> {
        sanitize_settings(&mut settings);
        write_json(&self.path, &settings)?;
        self.settings = settings;
        Ok(&self.settings)
    }

    /// Back to the defaults. The introduction is not shown again.
    pub fn reset(&mut self) -> Result<&Settings> {
        self.replace(Settings {
            onboarded: self.settings.onboarded,
            ..Settings::default()
        })
    }
}

/// Settings from the fields of a file, and whether all of them could be used. `adjust` comes before the
/// ranges are checked, which removes every path that is not a full one.
pub fn settings_from(stored: &Map<String, Value>, adjust: impl FnOnce(&mut Settings)) -> (Settings, bool) {
    let whole = serde_json::from_value(Value::Object(stored.clone())).ok();
    let complete = whole.is_some();
    let mut settings = whole.unwrap_or_else(|| salvage(stored));
    adjust(&mut settings);
    sanitize_settings(&mut settings);
    free_chosen_hotkeys(&mut settings.hotkeys, stored, &[]);
    (settings, complete)
}

fn settings_value(settings: &Settings) -> Result<Value> {
    serde_json::to_value(settings).map_err(|error| invalid(format!("settings: {error}")))
}

/// An update can bring an action whose default combination the user has given to another one, or to a
/// workspace. The choice of the user stays, and the new action starts without a hotkey.
fn free_chosen_hotkeys(hotkeys: &mut BTreeMap<String, String>, stored: &Map<String, Value>, taken: &[&str]) {
    let Some(Value::Object(chosen)) = stored.get("hotkeys") else {
        return;
    };
    let (old, new): (Vec<_>, Vec<_>) = hotkeys.iter_mut().partition(|(action, _)| chosen.contains_key(*action));
    for (_, keys) in new {
        if old.iter().any(|(_, other)| *other == keys) || taken.contains(&keys.as_str()) {
            keys.clear();
        }
    }
}

/// Takes over every value that fits from settings that do not fit as a whole. One unknown material
/// from a newer version must not cost the user all other settings.
fn salvage(stored: &Map<String, Value>) -> Settings {
    let mut settings = Settings::default();
    if let Ok(mut value) = settings_value(&settings) {
        adopt(&mut value, "", stored, &mut settings);
    }
    settings
}

/// Tries every key of `stored` below `pointer` on its own and goes deeper where one does not fit.
/// `value` and `settings` always hold the same state. Unknown keys are skipped, so the number of
/// tries is limited by our own format and not by the file.
fn adopt(value: &mut Value, pointer: &str, stored: &Map<String, Value>, settings: &mut Settings) {
    for (key, new) in stored {
        let mut attempt = value.clone();
        let Some(slot) = attempt.pointer_mut(pointer).and_then(|parent| parent.get_mut(key)) else {
            continue;
        };
        let was_object = slot.is_object();
        *slot = new.clone();
        if let Ok(fits) = serde_json::from_value(attempt.clone()) {
            *settings = fits;
            *value = attempt;
        } else if let (true, Value::Object(fields)) = (was_object, new) {
            adopt(value, &format!("{pointer}/{key}"), fields, settings);
        }
    }
}

/// An entry of a [`Collection`].
pub trait Item: Clone + Default + Serialize + DeserializeOwned {
    /// What a new entry starts with before the given fields are applied.
    fn blank(_now_ms: i64) -> Self {
        Self::default()
    }
    fn id(&self) -> &str;
    fn set_id(&mut self, id: String);
    /// Sets the times the app keeps itself. `previous` is the stored version, if there is one.
    fn stamp(&mut self, previous: Option<&Self>, now_ms: i64);
    fn validate(&self) -> Result<()>;
}

const MAX_TITLE: usize = 500;
const MAX_HABIT_GOAL: u32 = 100;
const MAX_NOTE: usize = 200_000;
const MAX_COLOR_NAME: usize = 32;
const MAX_FILE_NAME: usize = 260;

fn check_length(field: &str, text: &str, max_chars: usize) -> Result<()> {
    if text.chars().count() > max_chars {
        return Err(invalid(format!("{field}: at most {max_chars} characters")));
    }
    Ok(())
}

fn check_title(field: &str, text: &str) -> Result<()> {
    if text.trim().is_empty() {
        return Err(invalid(format!("{field}: must not be empty")));
    }
    check_length(field, text, MAX_TITLE)
}

/// The creation time never changes later. A new entry may bring one along, for example when a
/// deleted entry is restored, but not one in the future.
fn created_at(given: i64, previous: Option<i64>, now_ms: i64) -> i64 {
    match previous {
        Some(created) => created,
        None if (1..=now_ms).contains(&given) => given,
        None => now_ms,
    }
}

impl Item for Task {
    /// New tasks go to the end of the list.
    fn blank(now_ms: i64) -> Self {
        Self {
            order: now_ms as f64,
            ..Self::default()
        }
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    fn stamp(&mut self, previous: Option<&Self>, now_ms: i64) {
        self.created_at = created_at(self.created_at, previous.map(|p| p.created_at), now_ms);
        self.done_at = match previous {
            _ if !self.done => 0,
            Some(previous) if previous.done => previous.done_at,
            _ => now_ms,
        };
    }
    fn validate(&self) -> Result<()> {
        check_title("title", &self.title)?;
        if !self.due.is_empty() && !is_date(&self.due) {
            return Err(invalid("due: a date like 2026-12-31 is expected"));
        }
        Ok(())
    }
}

impl Item for Note {
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    fn stamp(&mut self, previous: Option<&Self>, now_ms: i64) {
        self.created_at = created_at(self.created_at, previous.map(|p| p.created_at), now_ms);
        self.updated_at = now_ms;
    }
    /// A note may be empty, it is saved as soon as it is opened.
    fn validate(&self) -> Result<()> {
        check_length("title", &self.title, MAX_TITLE)?;
        check_length("body", &self.body, MAX_NOTE)?;
        let is_name = self.color.len() <= MAX_COLOR_NAME && is_id(&self.color);
        if !self.color.is_empty() && !is_name && !is_hex_color(&self.color) {
            return Err(invalid("color: a name or #rrggbb is expected"));
        }
        if !self.day.is_empty() && !is_date(&self.day) {
            return Err(invalid("day: a date like 2026-12-31 is expected"));
        }
        if !is_cover(&self.cover) {
            return Err(invalid("cover: scene:<id>:<seed> or file:<path> is expected"));
        }
        Ok(())
    }
}

fn is_cover(cover: &str) -> bool {
    match cover.split_once(':') {
        None => cover.is_empty(),
        Some(("scene", scene)) => scene
            .split_once(':')
            .is_some_and(|(id, seed)| is_id(id) && !seed.is_empty() && seed.len() <= 12 && seed.bytes().all(|b| b.is_ascii_digit())),
        Some(("file", path)) => is_absolute_path(path),
        Some(_) => false,
    }
}

impl Item for Habit {
    /// New habits go to the end of the list.
    fn blank(now_ms: i64) -> Self {
        Self {
            goal: 1,
            order: now_ms as f64,
            ..Self::default()
        }
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    fn stamp(&mut self, previous: Option<&Self>, now_ms: i64) {
        self.created_at = created_at(self.created_at, previous.map(|p| p.created_at), now_ms);
    }
    fn validate(&self) -> Result<()> {
        check_title("title", &self.title)?;
        if !self.icon.is_empty() && !is_id(&self.icon) {
            return Err(invalid("icon: a name is expected"));
        }
        if !self.color.is_empty() && !is_hex_color(&self.color) {
            return Err(invalid("color: #rrggbb is expected"));
        }
        if !(1..=MAX_HABIT_GOAL).contains(&self.goal) {
            return Err(invalid("goal: 1 to 100 is expected"));
        }
        if let Some(day) = self.log.keys().find(|day| !is_date(day)) {
            return Err(invalid(format!("log: {day} is not a date")));
        }
        Ok(())
    }
}

impl Item for TextSnippet {
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    fn stamp(&mut self, previous: Option<&Self>, now_ms: i64) {
        self.created_at = created_at(self.created_at, previous.map(|p| p.created_at), now_ms);
        self.updated_at = now_ms;
    }
    fn validate(&self) -> Result<()> {
        check_title("title", &self.title)?;
        check_length("title", &self.title, snippets::MAX_TITLE)?;
        check_length("text", &self.text, snippets::MAX_TEXT)?;
        if self.text.is_empty() || self.text.contains('\0') {
            return Err(invalid("text: must not be empty or contain the character 0"));
        }
        check_length("keywords", &self.keywords, snippets::MAX_KEYWORDS)?;
        if self.fields.len() > snippets::MAX_FIELDS || !self.fields.iter().all(|name| snippets::is_field(name)) {
            return Err(invalid(format!(
                "fields: at most {} names in lower case are allowed",
                snippets::MAX_FIELDS
            )));
        }
        Ok(())
    }
}

impl Item for Reminder {
    fn blank(_now_ms: i64) -> Self {
        Self {
            enabled: true,
            ..Self::default()
        }
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    /// A changed schedule has not fired yet. The time of the last firing also tells which day a
    /// monthly reminder is meant for, so it must not survive a change of the date.
    fn stamp(&mut self, previous: Option<&Self>, _now_ms: i64) {
        self.last_fired = match previous {
            Some(previous) if previous.at == self.at && previous.repeat == self.repeat => previous.last_fired,
            _ => 0,
        };
    }
    fn validate(&self) -> Result<()> {
        check_title("text", &self.text)?;
        if parse_local(&self.at).is_none() {
            return Err(invalid("at: a time like 2026-12-31T09:00 is expected"));
        }
        Ok(())
    }
}

impl Item for ReadingItem {
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    fn stamp(&mut self, previous: Option<&Self>, now_ms: i64) {
        self.created_at = created_at(self.created_at, previous.map(|p| p.created_at), now_ms);
    }
    fn validate(&self) -> Result<()> {
        check_length("title", &self.title, MAX_TITLE)?;
        if !is_web_url(&self.url) {
            return Err(invalid("url: an address with http:// or https:// is expected"));
        }
        Ok(())
    }
}

impl Item for ShelfItem {
    fn blank(_now_ms: i64) -> Self {
        Self {
            exists: true,
            ..Self::default()
        }
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn set_id(&mut self, id: String) {
        self.id = id;
    }
    fn stamp(&mut self, previous: Option<&Self>, now_ms: i64) {
        self.added_at = created_at(self.added_at, previous.map(|p| p.added_at), now_ms);
    }
    fn validate(&self) -> Result<()> {
        check_length("name", &self.name, MAX_FILE_NAME)?;
        if !is_absolute_path(&self.path) {
            return Err(invalid("path: a full path is expected"));
        }
        Ok(())
    }
}

/// A list of entries in one JSON file. Every change is saved at once. When saving fails the list
/// stays as it was.
#[derive(Debug)]
pub struct Collection<T: Item> {
    path: PathBuf,
    items: Vec<T>,
}

impl<T: Item> Collection<T> {
    /// Reads `<name>.json` in `dir`. Entries that cannot be used are left out, and the original
    /// file is kept as `.corrupt`.
    pub fn open(dir: impl AsRef<Path>, name: &str) -> Result<Self> {
        if !is_id(name) {
            return Err(invalid(format!("not a collection name: {name}")));
        }
        let path = dir.as_ref().join(format!("{name}.json"));
        let stored: Vec<Value> = read_json(&path)?.unwrap_or_default();
        let count = stored.len();
        let mut items: Vec<T> = stored
            .into_iter()
            .filter_map(|value| serde_json::from_value(value).ok())
            .filter(|item: &T| item.validate().is_ok())
            .collect();
        if items.len() < count {
            keep_original(&path)?;
        }
        ensure_ids(&mut items);
        Ok(Self { path, items })
    }

    pub fn list(&self) -> &[T] {
        &self.items
    }

    /// Creates an entry or changes the one with the same id. Only the given fields change.
    pub fn save(&mut self, item: Value, now_ms: i64) -> Result<T> {
        let Value::Object(fields) = &item else {
            return Err(invalid("an object is expected"));
        };
        let id = given_id(fields)?;
        let index = id.and_then(|id| self.items.iter().position(|item| item.id() == id));
        let previous = index.map(|index| &self.items[index]);

        let base = previous.cloned().unwrap_or_else(|| T::blank(now_ms));
        let mut value = serde_json::to_value(base).map_err(|error| invalid(error.to_string()))?;
        merge_patch(&mut value, &item);
        let mut next: T = serde_json::from_value(value).map_err(|error| invalid(error.to_string()))?;
        next.set_id(id.map_or_else(new_id, str::to_owned));
        next.stamp(previous, now_ms);
        next.validate()?;

        let mut items = self.items.clone();
        match index {
            Some(index) => items[index] = next.clone(),
            None => items.push(next.clone()),
        }
        self.commit(items)?;
        Ok(next)
    }

    /// Returns whether there was such an entry. Deleting twice is not an error. The entry
    /// disappears from the backup too.
    pub fn delete(&mut self, id: &str) -> Result<bool> {
        let mut items = self.items.clone();
        items.retain(|item| item.id() != id);
        let found = items.len() < self.items.len();
        if found {
            self.commit(items)?;
            renew_backup(&self.path);
        }
        Ok(found)
    }

    /// Replaces the whole list, for example after reordering it. One invalid entry refuses it all.
    pub fn replace_all(&mut self, mut items: Vec<T>) -> Result<()> {
        items.iter().try_for_each(Item::validate)?;
        ensure_ids(&mut items);
        self.commit(items)
    }

    fn commit(&mut self, items: Vec<T>) -> Result<()> {
        write_json(&self.path, &items)?;
        self.items = items;
        Ok(())
    }
}

/// The id in the fields of an entry. Missing, `null` and empty all ask for a new one.
fn given_id(fields: &Map<String, Value>) -> Result<Option<&str>> {
    match fields.get("id") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(id)) if id.is_empty() => Ok(None),
        Some(Value::String(id)) if is_id(id) => Ok(Some(id)),
        Some(_) => Err(invalid("id: letters, digits, - and _ are allowed")),
    }
}

/// Entries are addressed by id, so a missing, broken or repeated one gets replaced.
fn ensure_ids<T: Item>(items: &mut [T]) {
    let mut used = HashSet::new();
    for item in items {
        if !is_id(item.id()) || used.contains(item.id()) {
            item.set_id(new_id());
        }
        used.insert(item.id().to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        BesideSettings, CompanionToy, DockScreens, HeadWear, Material, ModuleId, NeckWear, NoteStage, Repeat, Scheme, SecondCompanion,
    };
    use serde_json::json;
    use tempfile::{tempdir, TempDir};

    const NOW: i64 = 1_767_225_600_000;

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    fn settings_file(content: &[u8]) -> (TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, content).unwrap();
        (dir, path)
    }

    // write_atomic and read_json

    #[test]
    fn writing_keeps_the_previous_version() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("new/folder/a.json");
        write_atomic(&path, b"1").unwrap();
        assert!(!with_suffix(&path, "bak").exists());
        write_atomic(&path, b"2").unwrap();
        write_atomic(&path, b"3").unwrap();
        assert_eq!((read(&path).as_str(), read(&with_suffix(&path, "bak")).as_str()), ("3", "2"));
        assert!(!with_suffix(&path, "tmp").exists());
    }

    #[test]
    fn other_formats_fall_back_to_the_previous_version() {
        let decode = |bytes: &[u8]| std::str::from_utf8(bytes).ok()?.strip_prefix("v:").map(str::to_owned);
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.bin");
        let nothing = Loaded {
            value: None,
            complete: true,
        };
        assert_eq!(read_with(&path, decode), nothing);
        write_atomic(&path, b"v:1").unwrap();
        write_atomic(&path, b"broken").unwrap();
        let old = Loaded {
            value: Some("1".to_owned()),
            complete: false,
        };
        assert_eq!(read_with(&path, decode), old);
        assert_eq!(read(&with_suffix(&path, "corrupt")), "broken");
        write_atomic(&path, b"v:2").unwrap();
        let new = Loaded {
            value: Some("2".to_owned()),
            complete: true,
        };
        assert_eq!(read_with(&path, decode), new);
    }

    #[test]
    fn deleted_entries_leave_the_backup_too() {
        let dir = tempdir().unwrap();
        let mut notes = Collection::<Note>::open(dir.path(), "notes").unwrap();
        let note = notes.save(json!({ "title": "geheim" }), NOW).unwrap();
        notes.save(json!({ "title": "bleibt" }), NOW).unwrap();
        notes.delete(&note.id).unwrap();
        for file in fs::read_dir(dir.path()).unwrap() {
            assert!(!read(&file.unwrap().path()).contains("geheim"));
        }
    }

    #[test]
    fn a_leftover_temporary_file_does_no_harm() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.json");
        fs::write(with_suffix(&path, "tmp"), "half a fi").unwrap();
        assert_eq!(read_json::<i32>(&path).unwrap(), None);
        write_atomic(&path, b"1").unwrap();
        assert_eq!(read(&path), "1");
    }

    #[test]
    fn a_failed_write_brings_the_old_file_back() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.json");
        fs::write(&path, "1").unwrap();
        assert!(swap_in(&dir.path().join("missing"), &path).is_err());
        assert_eq!(read(&path), "1");
    }

    #[test]
    fn a_file_in_place_of_the_folder_is_an_error() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("file"), "").unwrap();
        let error = write_atomic(&dir.path().join("file/a.json"), b"1").unwrap_err();
        assert!(matches!(error, CoreError::Io { .. }));
    }

    #[test]
    fn refused_steps_are_repeated() {
        let mut calls = 0;
        let result = retry(|| {
            calls += 1;
            if calls < 3 {
                Err(ErrorKind::PermissionDenied.into())
            } else {
                Ok(calls)
            }
        });
        assert_eq!(result.unwrap(), 3);

        let mut calls = 0;
        let result: io::Result<()> = retry(|| {
            calls += 1;
            Err(ErrorKind::PermissionDenied.into())
        });
        assert_eq!((result.unwrap_err().kind(), calls), (ErrorKind::PermissionDenied, 6));

        let mut calls = 0;
        let result: io::Result<()> = retry(|| {
            calls += 1;
            Err(ErrorKind::NotFound.into())
        });
        assert_eq!((result.unwrap_err().kind(), calls), (ErrorKind::NotFound, 1));
    }

    #[test]
    fn a_corrupt_file_falls_back_to_the_backup() {
        // Cut off, filled with zeros after a power cut, empty, wrong type.
        for corrupt in [&b"[1, 2"[..], &[0; 64], b"", b"{\"a\": 1}", b"\xff\xfe"] {
            let dir = tempdir().unwrap();
            let path = dir.path().join("a.json");
            write_atomic(&path, b"[1]").unwrap();
            write_atomic(&path, b"[1, 2]").unwrap();
            fs::write(&path, corrupt).unwrap();
            assert_eq!(read_json::<Vec<i32>>(&path).unwrap(), Some(vec![1]));
            assert_eq!(fs::read(with_suffix(&path, "corrupt")).unwrap(), corrupt);
            assert_eq!(
                read_json::<Vec<i32>>(&path).unwrap(),
                Some(vec![1]),
                "still there on the next start"
            );

            write_atomic(&path, b"[3]").unwrap();
            assert_eq!(read(&with_suffix(&path, "bak")), "[1]", "the corrupt file never becomes the backup");
        }
    }

    #[test]
    fn a_crash_between_the_renames_is_recovered() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.json");
        write_atomic(&path, b"[1]").unwrap();
        fs::rename(&path, with_suffix(&path, "bak")).unwrap();
        assert_eq!(read_json::<Vec<i32>>(&path).unwrap(), Some(vec![1]));
    }

    #[test]
    fn nothing_usable_is_none() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.json");
        assert_eq!(read_json::<Vec<i32>>(&path).unwrap(), None);
        fs::write(&path, "x").unwrap();
        fs::write(with_suffix(&path, "bak"), "y").unwrap();
        assert_eq!(read_json::<Vec<i32>>(&path).unwrap(), None);
        assert_eq!(read(&with_suffix(&path, "corrupt")), "x");
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_not_missing() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.json");
        fs::create_dir(&path).unwrap();
        assert!(matches!(read_json::<Vec<i32>>(&path), Err(CoreError::Io { .. })));
    }

    #[test]
    fn a_byte_order_mark_is_accepted() {
        let (_dir, path) = settings_file(b"\xEF\xBB\xBF[1]");
        assert_eq!(read_json::<Vec<i32>>(&path).unwrap(), Some(vec![1]));
    }

    #[test]
    fn ids_are_valid_and_differ() {
        let ids: HashSet<String> = (0..10_000).map(|_| new_id()).collect();
        assert_eq!(ids.len(), 10_000);
        assert!(ids.iter().all(|id| is_id(id)));
    }

    // SettingsStore

    #[test]
    fn a_new_folder_starts_with_defaults() {
        let dir = tempdir().unwrap();
        let store = SettingsStore::open(dir.path().join("NobleDesktop")).unwrap();
        assert_eq!(store.get(), &Settings::default());
    }

    #[test]
    fn a_patch_is_merged_sanitized_and_saved() {
        let dir = tempdir().unwrap();
        let mut store = SettingsStore::open(dir.path()).unwrap();
        let settings = store
            .patch(json!({"dock": {"autohide": true}, "guard": {"graceSec": 1}, "modules": {"guard": true}}))
            .unwrap();
        assert!(settings.dock.autohide && settings.dock.show_running);
        assert_eq!(settings.guard.grace_sec, 3);
        assert!(settings.modules[&ModuleId::Guard] && settings.modules[&ModuleId::Dock]);
        assert_eq!(SettingsStore::open(dir.path()).unwrap().get(), store.get());
    }

    #[test]
    fn older_settings_get_a_floating_dock_and_keep_their_icons() {
        let (dir, _path) = settings_file(br#"{"dock": {"autohide": false, "hideTaskbar": true}}"#);
        let store = SettingsStore::open(dir.path()).unwrap();
        let settings = store.get();
        assert!(settings.dock.hide_taskbar && !settings.dock.reserve && !settings.desktop.hide_icons);
        assert_eq!(
            (settings.dock.screens, settings.dock.monitors.as_slice()),
            (DockScreens::Main, &[0][..])
        );
    }

    #[test]
    fn settings_of_an_older_version_get_the_new_fields() {
        let (dir, _path) = settings_file(
            br#"{"dock": {"autohide": true}, "companion": {"monitor": 1, "climb": false}, "games": {"turbo": true, "extra": ["a.exe"]}, "recorder": {"fps": 30}}"#,
        );
        let settings = SettingsStore::open(dir.path()).unwrap().get().clone();
        let defaults = Settings::default();
        assert!(settings.dock.autohide && settings.games.turbo && !settings.companion.climb);
        assert_eq!((settings.companion.monitor, settings.recorder.fps), (1, 30));
        assert_eq!(settings.screenshot, defaults.screenshot);
        assert!(!settings.screenshot.keep_own && settings.screenshot.folder.is_empty());
        assert_eq!((settings.games.profiles, settings.games.beside), (vec![], defaults.games.beside));
        assert!(settings.companion.rewards && !settings.companion.second.enabled);
        assert_eq!(
            (settings.companion.toy, settings.companion.second),
            (CompanionToy::Yarn, SecondCompanion::default())
        );
        assert_eq!(settings.dock.screens, DockScreens::Main);
    }

    #[test]
    fn something_new_costs_only_itself() {
        let (dir, _path) = settings_file(
            br#"{"games": {"turbo": true, "beside": {"auto": true, "monitor": 2, "tiles": ["clock", "future"]}},
                "companion": {"toy": "boomerang", "second": {"enabled": true, "look": {"name": "Tom", "wear": {"head": "future", "neck": "medal"}}}},
                "dock": {"screens": "left", "ownWindows": true}}"#,
        );
        let settings = SettingsStore::open(dir.path()).unwrap().get().clone();
        let (games, companion) = (settings.games, settings.companion);
        assert!(games.turbo && games.beside.auto && games.beside.monitor == 2);
        assert_eq!(games.beside.tiles, BesideSettings::default().tiles);
        assert_eq!((companion.toy, companion.second.enabled), (CompanionToy::Yarn, true));
        let look = companion.second.look;
        assert_eq!((look.name.as_str(), look.skin.as_str()), ("Tom", "ginger"));
        assert_eq!((look.wear.head, look.wear.neck), (HeadWear::None, NeckWear::Medal));
        assert_eq!((settings.dock.screens, settings.dock.own_windows), (DockScreens::Main, true));
    }

    #[test]
    fn null_resets_a_value() {
        let dir = tempdir().unwrap();
        let mut store = SettingsStore::open(dir.path()).unwrap();
        store
            .patch(json!({"focus": {"workMin": 50}, "modules": {"dock": false}, "hotkeys": {"focus": ""}}))
            .unwrap();
        store
            .patch(json!({"focus": null, "modules": {"dock": null}, "hotkeys": {"focus": null}}))
            .unwrap();
        assert_eq!(store.get(), &Settings::default());
    }

    #[test]
    fn a_refused_patch_changes_nothing() {
        let dir = tempdir().unwrap();
        let mut store = SettingsStore::open(dir.path()).unwrap();
        store.patch(json!({"language": "de"})).unwrap();
        let before = store.get().clone();
        for patch in [
            json!(null),
            json!([]),
            json!("x"),
            json!({"language": "klingon"}),
            json!({"focus": {"workMin": -5}, "dock": {"autohide": true}}),
            json!({"appearance": {"widgets": [{"x": "left"}]}}),
            json!({"modules": {"timeMachine": true}}),
        ] {
            assert!(matches!(store.patch(patch.clone()), Err(CoreError::Invalid(_))), "{patch}");
            assert_eq!(store.get(), &before);
        }
        assert_eq!(SettingsStore::open(dir.path()).unwrap().get(), &before);
    }

    #[test]
    fn settings_stay_when_saving_fails() {
        let dir = tempdir().unwrap();
        let folder = dir.path().join("data");
        let mut store = SettingsStore::open(&folder).unwrap();
        fs::write(&folder, "a file where the folder should be").unwrap();
        assert!(matches!(store.patch(json!({"language": "de"})), Err(CoreError::Io { .. })));
        assert!(store.reset().is_err());
        assert_eq!(store.get(), &Settings::default());
    }

    #[test]
    fn a_changed_appearance_leaves_the_look() {
        let dir = tempdir().unwrap();
        let mut store = SettingsStore::open(dir.path()).unwrap();
        let look = |store: &SettingsStore| store.get().active_look.clone();

        store
            .patch(json!({"activeLook": "nordlicht", "appearance": {"palette": {"scheme": "light"}}}))
            .unwrap();
        assert_eq!(look(&store).as_deref(), Some("nordlicht"));
        store.patch(json!({"language": "en"})).unwrap();
        assert_eq!(look(&store).as_deref(), Some("nordlicht"));
        store.patch(json!({"appearance": {"cursor": {"size": 48}}})).unwrap();
        assert_eq!(look(&store), None);
        assert_eq!(store.get().appearance.palette.scheme, Scheme::Light);

        store.patch(json!({"activeLook": "nordlicht"})).unwrap();
        store.patch(json!({"activeLook": null})).unwrap();
        assert_eq!(look(&store), None);
    }

    #[test]
    fn reset_does_not_repeat_the_introduction() {
        let dir = tempdir().unwrap();
        let mut store = SettingsStore::open(dir.path()).unwrap();
        store.patch(json!({"onboarded": true, "language": "de"})).unwrap();
        let expected = Settings {
            onboarded: true,
            ..Settings::default()
        };
        assert_eq!(store.reset().unwrap(), &expected);
        assert_eq!(SettingsStore::open(dir.path()).unwrap().get(), &expected);
    }

    #[test]
    fn corrupt_settings_fall_back_to_the_backup() {
        let dir = tempdir().unwrap();
        let mut store = SettingsStore::open(dir.path()).unwrap();
        store.patch(json!({"language": "de"})).unwrap();
        store.patch(json!({"language": "en"})).unwrap();
        for corrupt in ["{\"language\": \"en\",", "null", "[]", "\"x\""] {
            fs::write(dir.path().join("settings.json"), corrupt).unwrap();
            let store = SettingsStore::open(dir.path()).unwrap();
            assert_eq!(serde_json::to_value(store.get().language).unwrap(), "de", "{corrupt}");
        }
    }

    #[test]
    fn values_of_a_newer_version_do_not_cost_the_rest() {
        let content = json!({
            "version": 9,
            "language": "de",
            "unknown": {"a": 1},
            "focus/breakMin": 7,
            "modules": {"dock": false, "holodeck": true},
            "appearance": {
                "surface": {"material": "hologram", "radius": 33.0},
                "palette": "neon",
                "widgets": [{"id": "c", "kind": "clock", "w": 300.0, "h": 150.0}]
            },
            "focus": {"workMin": 50, "rounds": "many"},
        });
        let (dir, path) = settings_file(content.to_string().as_bytes());
        let store = SettingsStore::open(dir.path()).unwrap();
        let s = store.get();
        assert_eq!(s.version, crate::model::SETTINGS_VERSION);
        assert_eq!(serde_json::to_value(s.language).unwrap(), "de");
        assert!(!s.modules[&ModuleId::Dock]);
        assert_eq!(
            (s.appearance.surface.material, s.appearance.surface.radius),
            (Material::FrostedGlass, 33.0)
        );
        assert_eq!(s.appearance.widgets.len(), 1);
        assert_eq!((s.focus.work_min, s.focus.break_min, s.focus.rounds), (50, 5, 4));
        assert_eq!(read(&with_suffix(&path, "corrupt")), content.to_string(), "the original is kept");
    }

    #[test]
    fn settings_can_be_adjusted_before_they_are_checked() {
        let stored = json!({
            "appearance": { "wallpaper": { "kind": "image", "path": "backup:media/a.png" } },
            "hotkeys": { "mixer": "Ctrl+Alt+Space" },
            "language": "xx",
        });
        let adjust = |settings: &mut Settings| {
            assert_eq!(settings.appearance.wallpaper.path, "backup:media/a.png");
            settings.appearance.wallpaper.path = r"C:\media\a.png".into();
        };
        let (settings, complete) = settings_from(stored.as_object().unwrap(), adjust);
        assert!(!complete);
        assert_eq!(settings.appearance.wallpaper.path, r"C:\media\a.png");
        // The palette has the same combination by default, and the chosen one counts.
        assert_eq!(
            (settings.hotkeys["mixer"].as_str(), settings.hotkeys["palette"].as_str()),
            ("Ctrl+Alt+Space", "")
        );
        let (settings, _) = settings_from(stored.as_object().unwrap(), |_| {});
        assert_eq!(settings.appearance.wallpaper.path, "");
    }

    #[test]
    fn hostile_numbers_in_a_file_are_clamped() {
        let (dir, _path) = settings_file(br#"{"appearance": {"wallpaper": {"speed": 1e300, "blur": -1e300}}, "weather": {"lat": -1e308}}"#);
        let store = SettingsStore::open(dir.path()).unwrap();
        let wallpaper = &store.get().appearance.wallpaper;
        assert_eq!((wallpaper.speed, wallpaper.blur, store.get().weather.lat), (3.0, 0.0, -90.0));
    }

    #[test]
    fn a_new_action_leaves_a_chosen_hotkey_alone() {
        let hotkeys = |content: &[u8]| {
            let (dir, _path) = settings_file(content);
            SettingsStore::open(dir.path()).unwrap().get().hotkeys.clone()
        };
        let old = hotkeys(br#"{"hotkeys": {"focus": "Ctrl+Alt+B", "hideAll": "Ctrl+Alt+H"}}"#);
        assert_eq!((old["focus"].as_str(), old["board"].as_str()), ("Ctrl+Alt+B", ""));
        assert_eq!(old["quick"], "Ctrl+Alt+C", "nobody else uses it");
        let taken = hotkeys(br#"{"hotkeys": {"mixer": "Ctrl+Alt+G", "board": "Ctrl+Alt+X"}}"#);
        assert_eq!((taken["discreet"].as_str(), taken["screenText"].as_str()), ("", ""));
        assert_eq!(taken["screenshot"], "Ctrl+Alt+P");
        assert_eq!(hotkeys(br#"{"hotkeys": {"mixer": "Ctrl+Alt+P"}}"#)["screenshot"], "");
        assert_eq!(hotkeys(b"{}"), Settings::default().hotkeys);

        let beside_a_workspace = |content: &[u8]| {
            let (dir, _path) = settings_file(content);
            let store = SettingsStore::open_beside(dir.path(), &["", "Ctrl+Alt+P"]).unwrap();
            store.get().hotkeys["screenshot"].clone()
        };
        assert_eq!(beside_a_workspace(br#"{"hotkeys": {"focus": "Ctrl+Alt+F"}}"#), "");
        let known = br#"{"hotkeys": {"screenshot": "Ctrl+Alt+P"}}"#;
        assert_eq!(beside_a_workspace(known), "Ctrl+Alt+P", "the action had it first");
    }

    #[test]
    fn deeply_nested_input_is_corrupt_and_not_a_crash() {
        let (dir, _path) = settings_file(format!("{}{}", "{\"a\":".repeat(100_000), "}").as_bytes());
        assert_eq!(SettingsStore::open(dir.path()).unwrap().get(), &Settings::default());
    }

    // Collection

    fn open<T: Item>(dir: &TempDir) -> Collection<T> {
        Collection::open(dir.path(), "items").unwrap()
    }

    #[test]
    fn save_creates_then_changes_only_given_fields() {
        let dir = tempdir().unwrap();
        let mut tasks = open::<Task>(&dir);
        let task = tasks.save(json!({"title": "Backup", "due": "2026-12-31"}), NOW).unwrap();
        assert!(is_id(&task.id));
        assert_eq!((task.created_at, task.done_at, task.order), (NOW, 0, NOW as f64));

        let changed = tasks
            .save(json!({"id": task.id, "title": "Backup prüfen", "createdAt": 5}), NOW + 1)
            .unwrap();
        assert_eq!((changed.title.as_str(), changed.due.as_str()), ("Backup prüfen", "2026-12-31"));
        assert_eq!(changed.created_at, NOW, "the creation time is fixed");
        assert_eq!(tasks.list(), std::slice::from_ref(&changed));
        assert_eq!(open::<Task>(&dir).list(), [changed]);
    }

    #[test]
    fn done_at_follows_done() {
        let dir = tempdir().unwrap();
        let mut tasks = open::<Task>(&dir);
        let id = tasks.save(json!({"title": "a"}), NOW).unwrap().id;
        let mut save = |fields: Value, now| {
            let mut item = json!({"id": id});
            merge_patch(&mut item, &fields);
            tasks.save(item, now).unwrap().done_at
        };
        assert_eq!(save(json!({"done": true}), NOW + 1), NOW + 1);
        assert_eq!(save(json!({"title": "b"}), NOW + 2), NOW + 1);
        assert_eq!(save(json!({"done": false}), NOW + 3), 0);
    }

    #[test]
    fn notes_track_changes() {
        let dir = tempdir().unwrap();
        let mut notes = open::<Note>(&dir);
        let note = notes.save(json!({}), NOW).unwrap();
        let note = notes
            .save(json!({"id": note.id, "body": "# Hallo", "color": "amber"}), NOW + 5)
            .unwrap();
        assert_eq!((note.created_at, note.updated_at), (NOW, NOW + 5));
        assert!(notes.save(json!({"color": "#AABBCC"}), NOW).is_ok());
        assert!(notes.save(json!({"color": "red;background:url(x)"}), NOW).is_err());
    }

    #[test]
    fn notes_carry_a_day_a_stage_and_a_cover() {
        let dir = tempdir().unwrap();
        let mut notes = open::<Note>(&dir);
        let plan = notes
            .save(json!({"day": "2028-02-29", "stage": "doing", "cover": "scene:silk:12"}), NOW)
            .unwrap();
        assert_eq!(
            (plan.day.as_str(), plan.stage, plan.cover.as_str()),
            ("2028-02-29", NoteStage::Doing, "scene:silk:12")
        );
        let id = &plan.id;
        let moved = notes.save(json!({"id": id, "day": ""}), NOW).unwrap();
        assert_eq!((moved.day.as_str(), moved.stage), ("", NoteStage::Doing));
        for cover in [
            "",
            r"file:C:\Bilder\See.jpg",
            r"file:\\nas\fotos\a.png",
            "scene:gradientMesh:999999999999",
        ] {
            assert!(notes.save(json!({"id": id, "cover": cover}), NOW).is_ok(), "{cover}");
        }
        for bad in [
            json!({"day": "2026-02-29"}),
            json!({"day": "31.12.2026"}),
            json!({"day": "2026-12-31T09:00"}),
            json!({"stage": "later"}),
            json!({"cover": "silk"}),
            json!({"cover": "scene:silk"}),
            json!({"cover": "scene::1"}),
            json!({"cover": "scene:silk:-1"}),
            json!({"cover": "scene:silk:1234567890123"}),
            json!({"cover": "scene:url(x):1"}),
            json!({"cover": "file:"}),
            json!({"cover": r"file:..\geheim.png"}),
            json!({"cover": "https://example.org/a.png"}),
        ] {
            let before = notes.list().to_vec();
            let mut item = json!({"id": id});
            merge_patch(&mut item, &bad);
            assert!(notes.save(item, NOW).is_err(), "{bad}");
            assert_eq!(notes.list(), before);
        }
    }

    #[test]
    fn a_snippet_keeps_what_was_not_changed() {
        let dir = tempdir().unwrap();
        let mut list = open::<TextSnippet>(&dir);
        // `nmap {ziel}`
        let first = list
            .save(json!({"title": "Portscan", "text64": "bm1hcCB7emllbH0=", "fields": ["ziel"]}), NOW)
            .unwrap();
        assert_eq!((first.text.as_str(), first.created_at, first.updated_at), ("nmap {ziel}", NOW, NOW));
        let changed = list.save(json!({"id": first.id, "title": "Ports"}), NOW + 5).unwrap();
        assert_eq!((changed.title.as_str(), changed.text.as_str()), ("Ports", "nmap {ziel}"));
        assert_eq!((changed.created_at, changed.updated_at), (NOW, NOW + 5));
        assert!(!read(&dir.path().join("items.json")).contains("nmap"));

        assert!(list.delete(&first.id).unwrap());
        let restored = list.save(serde_json::to_value(&changed).unwrap(), NOW + 9).unwrap();
        assert_eq!((restored.id, restored.created_at), (first.id, NOW));
        assert_eq!(open::<TextSnippet>(&dir).list().len(), 1);
    }

    #[test]
    fn a_damaged_snippet_costs_only_itself() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("items.json");
        let entries = json!([
            {"id": "a", "title": "gut", "text64": "eA=="},
            {"id": "b", "title": "kaputt", "text64": "%%%"},
            {"id": "c", "title": "leer"},
        ]);
        fs::write(&path, entries.to_string()).unwrap();
        let titles: Vec<String> = open::<TextSnippet>(&dir).list().iter().map(|item| item.title.clone()).collect();
        assert_eq!(titles, ["gut"]);
        assert!(with_suffix(&path, "corrupt").exists());
    }

    #[test]
    fn notes_of_an_older_version_are_no_plans() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("items.json");
        fs::write(&path, r#"[{"id":"a","title":"Alt","body":"Text","createdAt":1,"updatedAt":2}]"#).unwrap();
        let notes = open::<Note>(&dir);
        let [note] = notes.list() else { panic!("{:?}", notes.list()) };
        assert_eq!((note.title.as_str(), note.updated_at), ("Alt", 2));
        assert_eq!((note.day.as_str(), note.stage, note.cover.as_str()), ("", NoteStage::None, ""));
        assert!(!with_suffix(&path, "corrupt").exists());
    }

    #[test]
    fn a_restored_entry_keeps_its_id_and_age() {
        let dir = tempdir().unwrap();
        let mut tasks = open::<Task>(&dir);
        let task = tasks.save(json!({"title": "a"}), NOW).unwrap();
        assert!(tasks.delete(&task.id).unwrap());
        assert!(!tasks.delete(&task.id).unwrap());
        assert_eq!(open::<Task>(&dir).list(), []);
        let restored = tasks.save(serde_json::to_value(&task).unwrap(), NOW + 9).unwrap();
        assert_eq!(restored, task);
        let future = tasks.save(json!({"title": "b", "createdAt": i64::MAX}), NOW).unwrap();
        assert_eq!(future.created_at, NOW);
    }

    #[test]
    fn missing_and_empty_ids_create_a_new_entry() {
        let dir = tempdir().unwrap();
        let mut tasks = open::<Task>(&dir);
        for id in [json!(null), json!("")] {
            tasks.save(json!({"id": id, "title": "a"}), NOW).unwrap();
        }
        assert_eq!(tasks.list().len(), 2);
        for id in [json!(5), json!("../a"), json!("x".repeat(65)), json!({"a": 1})] {
            assert!(tasks.save(json!({"id": id, "title": "a"}), NOW).is_err(), "{id}");
        }
        assert_eq!(tasks.list().len(), 2);
    }

    #[test]
    fn reminders_start_enabled_and_forget_the_last_firing_when_rescheduled() {
        let dir = tempdir().unwrap();
        let mut reminders = open::<Reminder>(&dir);
        let reminder = reminders
            .save(
                json!({"text": "Tee", "at": "2026-01-31T09:00", "repeat": "monthly", "lastFired": 7}),
                NOW,
            )
            .unwrap();
        assert_eq!((reminder.enabled, reminder.last_fired, reminder.repeat), (true, 0, Repeat::Monthly));

        let mut fired = reminders.list().to_vec();
        fired[0].last_fired = NOW;
        reminders.replace_all(fired).unwrap();
        let renamed = reminders.save(json!({"id": reminder.id, "text": "Kaffee"}), NOW).unwrap();
        assert_eq!(renamed.last_fired, NOW);
        let moved = reminders.save(json!({"id": reminder.id, "at": "2026-02-28T09:00"}), NOW).unwrap();
        assert_eq!(moved.last_fired, 0);
    }

    #[test]
    fn shelf_entries_exist_until_checked() {
        let dir = tempdir().unwrap();
        let mut shelf = open::<ShelfItem>(&dir);
        let item = shelf
            .save(json!({"name": "a.pdf", "path": r"C:\Users\Demo\a.pdf", "size": 5}), NOW)
            .unwrap();
        assert_eq!((item.exists, item.added_at, item.size), (true, NOW, 5));
        assert!(shelf.save(json!({"name": "a", "path": r"..\a"}), NOW).is_err());
        assert!(shelf.save(json!({"name": "a", "path": ""}), NOW).is_err());
    }

    #[test]
    fn invalid_entries_are_refused_and_nothing_changes() {
        let dir = tempdir().unwrap();
        let mut tasks = open::<Task>(&dir);
        for item in [
            json!(null),
            json!([{"title": "a"}]),
            json!({}),
            json!({"title": "   "}),
            json!({"title": "a".repeat(501)}),
            json!({"title": "a", "due": "31.12.2026"}),
            json!({"title": "a", "due": "2026-02-30"}),
            json!({"title": 5}),
            json!({"title": "a", "order": "first"}),
        ] {
            assert!(matches!(tasks.save(item.clone(), NOW), Err(CoreError::Invalid(_))), "{item}");
        }
        assert!(
            tasks.save(json!({"title": "ü".repeat(500)}), NOW).is_ok(),
            "characters count, not bytes"
        );

        let mut reading = Collection::<ReadingItem>::open(dir.path(), "reading").unwrap();
        for url in ["", "example.com", "javascript:alert(1)", "file:///C:/x", "data:text/html,x"] {
            assert!(reading.save(json!({"title": "a", "url": url}), NOW).is_err(), "{url}");
        }
        assert!(reading.save(json!({"url": "https://example.com/"}), NOW).is_ok());

        let mut reminders = Collection::<Reminder>::open(dir.path(), "reminders").unwrap();
        for at in ["", "2026-01-01", "2026-01-01T25:00", "tomorrow"] {
            assert!(reminders.save(json!({"text": "a", "at": at}), NOW).is_err(), "{at}");
        }
    }

    #[test]
    fn unusable_entries_are_left_out_and_the_file_is_kept() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("items.json");
        let content = json!([
            {"id": "a", "title": "ok"},
            {"id": "b", "title": ""},
            {"id": "a", "title": "same id"},
            {"title": "no id"},
            {"id": "c", "title": ["wrong type"]},
            7,
        ])
        .to_string();
        fs::write(&path, &content).unwrap();
        let tasks = open::<Task>(&dir);
        let titles: Vec<_> = tasks.list().iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["ok", "same id", "no id"]);
        let ids: HashSet<_> = tasks.list().iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids.len(), 3);
        assert!(ids.contains("a") && ids.iter().all(|id| is_id(id)));
        assert_eq!(read(&with_suffix(&path, "corrupt")), content);
    }

    #[test]
    fn a_clean_file_leaves_no_copy() {
        let dir = tempdir().unwrap();
        open::<Task>(&dir).save(json!({"title": "a"}), NOW).unwrap();
        open::<Task>(&dir);
        assert!(!dir.path().join("items.json.corrupt").exists());
    }

    #[test]
    fn replace_all_takes_everything_or_nothing() {
        let dir = tempdir().unwrap();
        let mut tasks = open::<Task>(&dir);
        tasks.save(json!({"title": "a"}), NOW).unwrap();
        let task = |title: &str| Task {
            title: title.into(),
            ..Default::default()
        };
        assert!(tasks.replace_all(vec![task("b"), task("")]).is_err());
        assert_eq!(tasks.list()[0].title, "a");
        tasks.replace_all(vec![task("b"), task("c")]).unwrap();
        assert_eq!(tasks.list().len(), 2);
        assert_ne!(tasks.list()[0].id, tasks.list()[1].id);
        assert_eq!(open::<Task>(&dir).list(), tasks.list());
    }

    #[test]
    fn the_list_stays_when_saving_fails() {
        let dir = tempdir().unwrap();
        let folder = dir.path().join("data");
        let mut tasks = Collection::<Task>::open(&folder, "tasks").unwrap();
        let task = tasks.save(json!({"title": "a"}), NOW).unwrap();
        fs::remove_dir_all(&folder).unwrap();
        fs::write(&folder, "").unwrap();
        assert!(tasks.save(json!({"title": "b"}), NOW).is_err());
        assert!(tasks.save(json!({"id": task.id, "title": "b"}), NOW).is_err());
        assert!(tasks.delete(&task.id).is_err());
        assert!(tasks.replace_all(vec![]).is_err());
        assert_eq!(tasks.list(), [task]);
    }

    #[test]
    fn a_collection_name_cannot_leave_the_folder() {
        let dir = tempdir().unwrap();
        for name in ["", "../tasks", r"a\b", "a.b", "C:"] {
            assert!(Collection::<Task>::open(dir.path(), name).is_err(), "{name}");
        }
    }
}

//! Opens, checks and unpacks a backup.

use crate::filter::{admit_settings, admit_workspaces, check_look, media_of, remarks, Arrival, Notes};
use crate::finish::{write_plan, Plan};
use crate::names::{media_extension, parse, Entry, Parsed};
use crate::swap::{discard, Disk, Origin, Places, RealDisk};
use crate::write::{Hashing, Manifest, Steps, APP};
use crate::{
    BackupError, BackupNote, BackupPart, BackupPartInfo, BackupPreview, BackupStage, Here, ImportMode, Job, NoteId, Result, FORMAT,
    MAX_BYTES, MAX_ENTRIES, MAX_LIST, MAX_TEXT_BYTES,
};
use noble_core::boards::{is_picture_name, BoardDoc, BoardImage, MAX_INBOX};
use noble_core::guests::Package;
use noble_core::model::{Habit, Language, LocalText, Note, ReadingItem, Reminder, Settings, Task, TextSnippet};
use noble_core::rewards::Rewards;
use noble_core::sanitize::{is_id, is_web_url};
use noble_core::store::Item;
use noble_core::workspaces::Workspace;
use serde::de::{DeserializeOwned, Error, SeqAccess, Visitor};
use serde::{Deserializer, Serialize};
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use zip::read::ZipFile;
use zip::result::ZipError;
use zip::{CompressionMethod, ZipArchive};

/// Most bytes of the index that are read. 20 000 files need about 2 MB.
const MAX_INDEX: u64 = 16 * 1024 * 1024;

/// A backup whose index was read and accepted.
#[derive(Debug)]
pub struct Opened {
    archive: ZipArchive<Metered>,
    created_at: i64,
    version: String,
    left_out: Vec<BackupNote>,
    /// In an order in which a widget comes before its data.
    entries: Vec<(Entry, usize)>,
    wrong_names: usize,
    unknown: BTreeSet<String>,
}

impl Opened {
    /// Reads the index with a limit for its size and refuses the whole file for links, encrypted,
    /// repeated or overlapping entries. Errors: [`crate::BackupError::NotABackup`] also for other zip
    /// files, `Newer`, `Damaged`, `TooLarge`.
    pub fn open(mut file: File) -> Result<Self> {
        if file.metadata()?.len() > MAX_BYTES {
            return Err(BackupError::TooLarge);
        }
        // Cut off or changed, or something else from the start.
        let unreadable = if begins_like_a_backup(&mut file)? {
            BackupError::Damaged
        } else {
            BackupError::NotABackup
        };
        let left = Arc::new(AtomicU64::new(MAX_INDEX));
        let metered = Metered {
            file: BufReader::new(file),
            left: left.clone(),
        };
        let mut archive = match ZipArchive::new(metered) {
            // The index of a widget is the last one in a backup that was cut off.
            Ok(archive) if archive.offset() == 0 => archive,
            Err(_) if left.load(Ordering::Relaxed) == 0 => return Err(BackupError::TooLarge),
            Err(ZipError::Io(error)) if is_from_the_system(&error) => return Err(error.into()),
            _ => return Err(unreadable),
        };
        left.store(u64::MAX, Ordering::Relaxed);
        let manifest = read_manifest(&mut archive)?;
        if archive.len() > MAX_ENTRIES {
            return Err(BackupError::TooLarge);
        }
        if archive.has_duplicate_names() || archive.has_overlapping_entries().map_err(damaged)? {
            return Err(BackupError::Damaged);
        }
        let mut entries = Vec::with_capacity(archive.len());
        let (mut wrong_names, mut unknown) = (0, BTreeSet::new());
        for index in 0..archive.len() {
            let entry = archive.by_index_raw(index).map_err(damaged)?;
            let method = entry.compression();
            if entry.encrypted() || entry.is_symlink() || !matches!(method, CompressionMethod::Stored | CompressionMethod::Deflated) {
                return Err(BackupError::Damaged);
            }
            match std::str::from_utf8(entry.name_raw()).map(parse) {
                Ok(Parsed::Entry(Entry::Manifest) | Parsed::Folder) => {}
                Ok(Parsed::Entry(entry)) => entries.push((entry, index)),
                Ok(Parsed::Unknown(part)) => {
                    unknown.insert(part);
                }
                Ok(Parsed::Wrong) | Err(_) => wrong_names += 1,
            }
        }
        entries.sort_unstable();
        Ok(Self {
            archive,
            created_at: manifest.created_at.clamp(0, MAX_TIME),
            version: crate::filter::clean(&manifest.version),
            left_out: known_notes(manifest.left_out),
            entries,
            wrong_names,
            unknown,
        })
    }

    /// Reads and checks all content, counts it and says what would change here. `current` are the
    /// settings of this PC, in whose language widgets are named. `probe` returns the extension that fits a
    /// picture.
    pub fn preview(&mut self, here: &Here, current: &Settings, probe: Probe, job: &Job) -> Result<BackupPreview> {
        let found = self.check(None, None, probe, BackupStage::Check, job)?;
        let mut notes = Notes::default();
        if let Some(settings) = &found.settings {
            let arrival = Arrival {
                here,
                look: &|id| Some(id.into()),
                workspace: &|_| true,
                picture: &|_| None,
            };
            // How many paths do not exist here is only known for sure when it is done.
            let new = admit_settings(settings, current, &arrival, &mut Notes::default());
            remarks(current, &new, &mut notes);
        }
        for widget in &found.widgets {
            notes.name(NoteId::Widgets, &described(widget, current.language == Language::De));
        }
        for workspace in admit_workspaces(found.workspaces, here) {
            notes.name(NoteId::Workspaces, &workspace.name);
        }
        for part in &self.unknown {
            notes.name(NoteId::UnknownParts, part);
        }
        notes.count(NoteId::Damaged, found.damaged);
        Ok(BackupPreview {
            created_at: self.created_at,
            version: self.version.clone(),
            parts: found.parts,
            left_out: self.left_out.clone(),
            remarks: notes.into_list(),
        })
    }

    /// Unpacks the chosen parts to `import/files` below `data` and writes `import/plan.json` last, so a
    /// plan means that everything is there. After an error nothing is left of it.
    pub fn stage(&mut self, data: &Path, parts: &[BackupPart], mode: ImportMode, probe: Probe, job: &Job) -> Result<()> {
        if !self
            .entries
            .iter()
            .any(|(entry, _)| entry.part().is_some_and(|part| parts.contains(&part)))
        {
            return Err(BackupError::NoParts);
        }
        let places = Places::new(data);
        discard(&RealDisk, &places)?;
        let unpacked = self
            .check(Some(parts), Some(&places.origin(Origin::Files)), probe, BackupStage::Unpack, job)
            .and_then(|found| {
                let mut notes = Notes::default();
                notes.count(NoteId::Damaged, found.damaged);
                let plan = Plan::Import {
                    parts: parts.to_vec(),
                    mode,
                    notes: notes.into_list(),
                };
                write_plan(&places, &plan)
            });
        if unpacked.is_err() {
            // The error says more than a folder that cannot be deleted. Without a plan nobody uses it.
            let _ = discard(&RealDisk, &places);
        }
        unpacked
    }

    /// Reads everything of these parts, and writes what passes the checks when there is a folder for it.
    fn check(&mut self, parts: Option<&[BackupPart]>, folder: Option<&Path>, probe: Probe, stage: BackupStage, job: &Job) -> Result<Found> {
        let wanted = |entry: &Entry| entry.part().is_some_and(|part| parts.is_none_or(|parts| parts.contains(&part)));
        let entries: Vec<(Entry, usize)> = self.entries.iter().filter(|(entry, _)| wanted(entry)).cloned().collect();
        let mut total = 0;
        for (_, index) in &entries {
            total += self.archive.by_index_raw(*index).map_err(damaged)?.size().min(MAX_BYTES);
        }
        let mut check = Check {
            folder,
            probe,
            steps: Steps::new(job, stage, total),
            text: 0,
            found: Found {
                damaged: if parts.is_none() { self.wrong_names } else { 0 },
                ..Found::default()
            },
            parts: BTreeMap::new(),
            widgets: HashSet::new(),
        };
        for (entry, index) in &entries {
            let file = self.archive.by_index(*index).map_err(damaged)?;
            check.entry(entry, file)?;
        }
        let Check { found, parts, .. } = check;
        let info = |(id, (items, bytes)): (BackupPart, (usize, u64))| BackupPartInfo {
            id,
            items: u32::try_from(items).unwrap_or(u32::MAX),
            bytes,
        };
        Ok(Found {
            parts: parts.into_iter().filter(|(_, (items, _))| *items > 0).map(info).collect(),
            ..found
        })
    }
}

/// Returns the extension that fits the content of a picture.
pub type Probe<'a> = &'a dyn Fn(&[u8]) -> Option<&'static str>;

/// The last moment of the year 9999. The UI cannot write later ones.
const MAX_TIME: i64 = 253_402_300_799_999;

// The index -------------------------------------------------------------------

/// Counts what is read, because an index can claim to be as long as the file.
#[derive(Debug)]
struct Metered {
    file: BufReader<File>,
    left: Arc<AtomicU64>,
}

impl Read for Metered {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.file.read(buffer)?;
        let left = self.left.load(Ordering::Relaxed).saturating_sub(read as u64);
        self.left.store(left, Ordering::Relaxed);
        if left == 0 {
            return Err(io::Error::other("the index is too large"));
        }
        Ok(read)
    }
}

impl Seek for Metered {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.file.seek(to)
    }
}

/// Tells a backup that was cut off from a file that never was one.
fn begins_like_a_backup(file: &mut File) -> Result<bool> {
    const NAME: &[u8] = b"manifest.json";
    const NAME_AT: usize = 30;
    let mut start = Vec::new();
    file.seek(SeekFrom::Start(0))?;
    file.take((NAME_AT + NAME.len()) as u64).read_to_end(&mut start)?;
    Ok(start.starts_with(b"PK\x03\x04") && start.get(NAME_AT..) == Some(NAME))
}

fn read_manifest(archive: &mut ZipArchive<Metered>) -> Result<Manifest> {
    let limit = Entry::Manifest.limit();
    let name = Entry::Manifest.name();
    let Some(index) = archive.file_names_raw().position(|found| found == name.as_bytes()) else {
        return Err(BackupError::NotABackup);
    };
    let file = archive.by_index(index).map_err(damaged)?;
    let content = read_all(file, limit)?.ok_or(BackupError::Damaged)?;
    // Later versions may have other fields, so these two come first.
    let fields: Map<String, Value> = serde_json::from_slice(&content).map_err(|_| BackupError::NotABackup)?;
    if fields.get("app").and_then(Value::as_str) != Some(APP) {
        return Err(BackupError::NotABackup);
    }
    match fields.get("format").and_then(Value::as_u64) {
        Some(format) if format > u64::from(FORMAT) => Err(BackupError::Newer),
        Some(1..) => serde_json::from_value(Value::Object(fields)).map_err(|_| BackupError::Damaged),
        _ => Err(BackupError::Damaged),
    }
}

/// What the file says is missing in it. Texts from a file are shown, so they are cleaned.
fn known_notes(left_out: Vec<Value>) -> Vec<BackupNote> {
    let mut notes = Notes::default();
    let known = left_out
        .into_iter()
        .filter_map(|note| serde_json::from_value::<BackupNote>(note).ok());
    notes.extend(
        known
            .filter(|note| matches!(note.id, NoteId::MediaMissing | NoteId::Calendars | NoteId::Damaged))
            .take(3)
            .collect(),
    );
    notes.into_list()
}

// The content -----------------------------------------------------------------

#[derive(Default)]
struct Found {
    /// Filled at the end.
    parts: Vec<BackupPartInfo>,
    damaged: usize,
    settings: Option<Map<String, Value>>,
    workspaces: Vec<Workspace>,
    /// For their names.
    widgets: Vec<Package>,
}

struct Check<'a> {
    folder: Option<&'a Path>,
    probe: Probe<'a>,
    steps: Steps<'a>,
    /// Bytes of everything that is packed.
    text: u64,
    found: Found,
    /// Number of things and bytes.
    parts: BTreeMap<BackupPart, (usize, u64)>,
    /// Ids of the widgets that are fine.
    widgets: HashSet<String>,
}

impl Check<'_> {
    /// Settings and lists have to be fine, of everything else a damaged file is left out.
    fn entry(&mut self, entry: &Entry, file: ZipFile<Metered>) -> Result<()> {
        if let Entry::Media(name) = entry {
            return self.media(entry, name, file);
        }
        let Some(content) = read_all(file, entry.limit())? else {
            return match entry {
                Entry::Look(_) | Entry::Board(_) | Entry::Picture(_) | Entry::Widget(_) | Entry::WidgetData(_) | Entry::Rewards => {
                    self.found.damaged += 1;
                    Ok(())
                }
                _ => Err(BackupError::Damaged),
            };
        };
        self.steps.done(content.len() as u64)?;
        if entry.is_packed() {
            self.text += content.len() as u64;
            if self.text > MAX_TEXT_BYTES {
                return Err(BackupError::TooLarge);
            }
        }
        let size = content.len() as u64;
        match entry {
            Entry::Manifest | Entry::Media(_) => {}
            Entry::Settings => {
                let settings: Map<String, Value> = serde_json::from_slice(&content).map_err(|_| BackupError::Damaged)?;
                self.keep(entry, 1, size, &content)?;
                self.found.settings = Some(settings);
            }
            Entry::Notes => self.list(entry, &content, is_usable_note)?,
            Entry::Tasks => self.list(entry, &content, |item: &mut Task| item.validate().is_ok())?,
            Entry::Habits => self.list(entry, &content, |item: &mut Habit| item.validate().is_ok())?,
            Entry::Reminders => self.list(entry, &content, |item: &mut Reminder| item.validate().is_ok())?,
            Entry::Reading => self.list(entry, &content, |item: &mut ReadingItem| item.validate().is_ok())?,
            Entry::Snippets => self.list(entry, &content, |item: &mut TextSnippet| item.validate().is_ok())?,
            Entry::Rewards => match serde_json::from_slice::<Rewards>(&content) {
                Ok(rewards) => {
                    let rewards = rewards.repaired();
                    self.keep(entry, usize::from(rewards.total > 0), size, &to_json(&rewards)?)?;
                }
                Err(_) => self.found.damaged += 1,
            },
            Entry::Workspaces => {
                let (workspaces, damaged) = entries(&content, |_: &mut Workspace| true)?;
                self.found.damaged += damaged;
                self.keep(entry, workspaces.len(), size, &to_json(&workspaces)?)?;
                self.found.workspaces = workspaces;
            }
            Entry::Inbox => {
                let (mut waiting, damaged) = entries(&content, is_usable_picture)?;
                self.found.damaged += damaged + waiting.len().saturating_sub(MAX_INBOX);
                waiting.truncate(MAX_INBOX);
                // They only count when there is no board.
                let has_boards = self.parts.get(&BackupPart::Boards).is_some_and(|(boards, _)| *boards > 0);
                self.keep(entry, if has_boards { 0 } else { waiting.len() }, size, &to_json(&waiting)?)?;
            }
            Entry::Look(id) => match check_look(&content).filter(|look| look.id == *id) {
                Some(look) => self.keep(entry, 1, size, &to_json(&look)?)?,
                None => self.found.damaged += 1,
            },
            Entry::Board(id) => match serde_json::from_slice::<BoardDoc>(&content).ok().and_then(|doc| doc.checked().ok()) {
                Some(mut doc) => {
                    doc.info.id = id.clone();
                    self.keep(entry, 1, size, &to_json(&doc)?)?;
                }
                None => self.found.damaged += 1,
            },
            Entry::Picture(name) => match (self.probe)(&content).filter(|extension| name.ends_with(extension)) {
                Some(_) => self.keep(entry, 0, size, &content)?,
                None => self.found.damaged += 1,
            },
            Entry::Widget(id) => match Package::from_zip(&content).ok().filter(|package| package.manifest.id == *id) {
                Some(package) => {
                    let packed = package.to_zip()?;
                    self.keep(entry, 1, size, &packed)?;
                    self.found.widgets.push(package);
                    self.widgets.insert(id.clone());
                }
                None => self.found.damaged += 1,
            },
            Entry::WidgetData(id) => match serde_json::from_slice::<Value>(&content) {
                Ok(data) if self.widgets.contains(id) => self.keep(entry, 0, size, &to_json(&data)?)?,
                _ => self.found.damaged += 1,
            },
        }
        Ok(())
    }

    fn list<T: Item>(&mut self, entry: &Entry, content: &[u8], usable: impl Fn(&mut T) -> bool) -> Result<()> {
        let mut ids = HashSet::new();
        let (items, damaged) = entries(content, |item: &mut T| {
            is_id(item.id()) && usable(item) && ids.insert(item.id().to_owned())
        })?;
        self.found.damaged += damaged;
        self.keep(entry, items.len(), content.len() as u64, &to_json(&items)?)
    }

    /// Counts it, and writes it when there is a folder for it.
    fn keep(&mut self, entry: &Entry, items: usize, size: u64, content: &[u8]) -> Result<()> {
        if let Some(part) = entry.part() {
            let info = self.parts.entry(part).or_default();
            *info = (info.0 + items, info.1 + size);
        }
        if let Some(folder) = self.folder {
            RealDisk.write(&folder.join(entry.name()), content)?;
        }
        Ok(())
    }

    /// Can be large, so it is never in memory as a whole. Its name has to fit its content.
    fn media(&mut self, entry: &Entry, name: &str, file: ZipFile<Metered>) -> Result<()> {
        let path = self.folder.map(|folder| folder.join(entry.name()));
        let size = match &path {
            Some(path) => {
                if let Some(folder) = path.parent() {
                    fs::create_dir_all(folder)?;
                }
                let mut target = File::create_new(path)?;
                let size = self.media_to(entry, name, file, &mut target)?;
                target.sync_all()?;
                size
            }
            None => self.media_to(entry, name, file, &mut io::sink())?,
        };
        if let Some(size) = size {
            let info = self.parts.entry(BackupPart::Media).or_default();
            *info = (info.0 + 1, info.1 + size);
            return Ok(());
        }
        self.found.damaged += 1;
        path.map_or(Ok(()), |path| Ok(fs::remove_file(path)?))
    }

    /// The size, or `None` when the content is not the one the name was made from.
    fn media_to(&mut self, entry: &Entry, name: &str, file: ZipFile<Metered>, to: &mut dyn Write) -> Result<Option<u64>> {
        let mut target = Hashing::new(to);
        match self.steps.copy(file.take(entry.limit() + 1), &mut target) {
            Ok(size) if size <= entry.limit() => {
                let found = media_extension(name).map(|extension| target.name(extension));
                Ok((found.as_deref() == Some(name)).then_some(size))
            }
            Ok(_) => Ok(None),
            Err(BackupError::Io(error)) if !is_from_the_system(&error) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// Reads a small file. `None` when it is damaged or larger than it may be.
fn read_all(file: impl Read, limit: u64) -> Result<Option<Vec<u8>>> {
    let mut content = Vec::new();
    match file.take(limit + 1).read_to_end(&mut content) {
        Ok(size) if size as u64 <= limit => Ok(Some(content)),
        Err(error) if is_from_the_system(&error) => Err(error.into()),
        _ => Ok(None),
    }
}

/// The entries of a list that can be used, and the number of the others. They are looked at one by one, a
/// list of millions of numbers would take a lot of memory otherwise.
fn entries<T: DeserializeOwned>(content: &[u8], usable: impl FnMut(&mut T) -> bool) -> Result<(Vec<T>, usize)> {
    struct Entries<'a, T, F> {
        usable: F,
        found: &'a mut Vec<T>,
        damaged: &'a mut usize,
    }
    impl<'de, T: DeserializeOwned, F: FnMut(&mut T) -> bool> Visitor<'de> for Entries<'_, T, F> {
        type Value = ();

        fn expecting(&self, out: &mut fmt::Formatter) -> fmt::Result {
            out.write_str("a list")
        }

        fn visit_seq<A: SeqAccess<'de>>(mut self, mut list: A) -> std::result::Result<(), A::Error> {
            while let Some(entry) = list.next_element::<&RawValue>()? {
                let entry = serde_json::from_str::<T>(entry.get()).ok();
                match entry.and_then(|mut entry| (self.usable)(&mut entry).then_some(entry)) {
                    Some(entry) => self.found.push(entry),
                    None => *self.damaged += 1,
                }
                if self.found.len() + *self.damaged > MAX_LIST {
                    return Err(A::Error::custom("too many entries"));
                }
            }
            Ok(())
        }
    }
    let (mut found, mut damaged) = (Vec::new(), 0);
    let list = Entries {
        usable,
        found: &mut found,
        damaged: &mut damaged,
    };
    let read = serde_json::Deserializer::from_slice(content).deserialize_seq(list);
    if found.len() + damaged > MAX_LIST {
        return Err(BackupError::TooLarge);
    }
    read.map_err(|_| BackupError::Damaged)?;
    Ok((found, damaged))
}

/// A cover that cannot be used costs only the cover.
fn is_usable_note(note: &mut Note) -> bool {
    let cover = std::mem::take(&mut note.cover);
    if note.validate().is_err() {
        return false;
    }
    let is_picture = media_of(&cover).is_some();
    note.cover = cover;
    if !is_picture && (!note.cover.starts_with("scene:") || note.validate().is_err()) {
        note.cover.clear();
    }
    true
}

fn is_usable_picture(image: &mut BoardImage) -> bool {
    if !is_web_url(&image.source) {
        image.source.clear();
    }
    is_picture_name(&image.file) && image.width > 0 && image.height > 0
}

/// Name, version and author of a widget.
fn described(package: &Package, is_german: bool) -> String {
    let widget = &package.manifest;
    let name = match &widget.name {
        LocalText::Plain(name) => name,
        LocalText::Localized { de, .. } if is_german => de,
        LocalText::Localized { en, .. } => en,
    };
    let author = if widget.author.is_empty() {
        String::new()
    } else {
        format!(" ({})", widget.author)
    };
    format!("{name} {}{author}", widget.version)
}

fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|error| io::Error::from(error).into())
}

/// The zip library reports damaged content as an error of its own, without a number of the system.
fn is_from_the_system(error: &io::Error) -> bool {
    error.raw_os_error().is_some()
}

fn damaged(error: ZipError) -> BackupError {
    match error {
        ZipError::Io(error) if is_from_the_system(&error) => error.into(),
        _ => BackupError::Damaged,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use serde_json::json;
    use std::cell::RefCell;
    use std::sync::atomic::AtomicBool;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    const ID: &str = "0123456789abcdef";

    fn manifest() -> Value {
        json!({ "app": "NobleDesktop", "format": 1, "version": "1.0.0", "createdAt": 1000 })
    }

    fn zip(files: &[(&str, &[u8])]) -> File {
        let mut zip = ZipWriter::new(tempfile::tempfile().unwrap());
        for (name, content) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(content).unwrap();
        }
        zip.finish().unwrap()
    }

    /// A backup with these files.
    fn backup_with(files: &[(&str, &[u8])]) -> File {
        let manifest = manifest().to_string();
        let mut all = vec![("manifest.json", manifest.as_bytes())];
        all.extend_from_slice(files);
        zip(&all)
    }

    fn preview_of(file: File) -> Result<BackupPreview> {
        let mut opened = Opened::open(file)?;
        with_here(|here| job(|job| opened.preview(here, &Settings::default(), &probe, job)))
    }

    fn bytes(mut file: &File) -> Vec<u8> {
        let mut content = Vec::new();
        file.seek(SeekFrom::Start(0)).unwrap();
        file.read_to_end(&mut content).unwrap();
        content
    }

    fn file(content: &[u8]) -> File {
        let mut file = tempfile::tempfile().unwrap();
        file.write_all(content).unwrap();
        file
    }

    fn remark(preview: &BackupPreview, id: NoteId) -> (u32, String) {
        let note = preview.remarks.iter().find(|note| note.id == id);
        note.map_or((0, String::new()), |note| (note.count, note.items.join(", ")))
    }

    #[test]
    fn a_preview_counts_what_is_really_there() {
        let pc = full();
        let preview = preview_of(backup(pc.path(), &ALL)).unwrap();
        let counts: Vec<(BackupPart, u32)> = preview.parts.iter().map(|part| (part.id, part.items)).collect();
        assert_eq!(counts, ALL.into_iter().zip([1, 1, 2, 6, 2, 1, 2, 1, 1]).collect::<Vec<_>>());
        assert_eq!((preview.created_at, preview.version.as_str()), (NOW, "1.2.3"));
        assert_eq!(
            preview.left_out.iter().map(|note| (note.id, note.count)).collect::<Vec<_>>(),
            [(NoteId::Calendars, 2)]
        );
        assert_eq!(remark(&preview, NoteId::Widgets), (1, "Hourglass 1.0 (Somebody)".into()));
        assert_eq!(remark(&preview, NoteId::Workspaces), (1, "Arbeit".into()));
        assert_eq!(remark(&preview, NoteId::Damaged), (0, String::new()));
    }

    #[test]
    fn other_files_are_told_apart_from_damaged_ones() {
        assert!(matches!(preview_of(file(b"")), Err(BackupError::NotABackup)));
        assert!(matches!(preview_of(file(&[0; 100_000])), Err(BackupError::NotABackup)));
        assert!(matches!(preview_of(zip(&[("a.txt", b"x")])), Err(BackupError::NotABackup)));
        assert!(matches!(preview_of(zip(&[("manifest.json", b"{}")])), Err(BackupError::NotABackup)));
        assert!(matches!(
            preview_of(zip(&[("manifest.json", b"no json")])),
            Err(BackupError::NotABackup)
        ));
        for (format, newer) in [
            (json!(2), true),
            (json!(4_000_000_000_u64), true),
            (json!(0), false),
            (json!("1"), false),
        ] {
            let mut manifest = manifest();
            manifest["format"] = format;
            // Whatever else has changed in a newer version.
            manifest["createdAt"] = json!({ "at": 1 });
            let error = preview_of(zip(&[("manifest.json", manifest.to_string().as_bytes())])).unwrap_err();
            assert_eq!(matches!(error, BackupError::Newer), newer);
            assert_eq!(matches!(error, BackupError::Damaged), !newer);
        }
        // Half a download.
        let whole = bytes(&backup(full().path(), &ALL));
        for length in [60, whole.len() / 2, whole.len() - 1] {
            let error = preview_of(file(&whole[..length])).unwrap_err();
            assert!(matches!(error, BackupError::Damaged), "{length}: {error}");
        }
        let huge = tempfile::tempfile().unwrap();
        huge.set_len(MAX_BYTES + 1).unwrap();
        assert!(matches!(preview_of(huge), Err(BackupError::TooLarge)));
    }

    #[test]
    fn tricks_with_the_index_are_refused() {
        // Two entries with one name. The writer refuses that, so the name is changed afterwards.
        let note = br#"[{ "id": "n", "title": "x" }]"#;
        let twins = bytes(&backup_with(&[("notes.json", note), ("nores.json", note)]));
        let twins = replace(&twins, b"nores.json", b"notes.json");
        assert!(matches!(preview_of(file(&twins)), Err(BackupError::Damaged)));

        let mut link = ZipWriter::new(tempfile::tempfile().unwrap());
        link.start_file("manifest.json", SimpleFileOptions::default()).unwrap();
        link.write_all(manifest().to_string().as_bytes()).unwrap();
        link.add_symlink("notes.json", "/etc/passwd", SimpleFileOptions::default()).unwrap();
        assert!(matches!(preview_of(link.finish().unwrap()), Err(BackupError::Damaged)));

        // Entries that share their content, which makes a small file unpack to a large one.
        let mut shared = ZipWriter::new(tempfile::tempfile().unwrap());
        shared.start_file("manifest.json", SimpleFileOptions::default()).unwrap();
        shared.write_all(manifest().to_string().as_bytes()).unwrap();
        shared.start_file("notes.json", SimpleFileOptions::default()).unwrap();
        shared.write_all(note).unwrap();
        shared.shallow_copy_file("notes.json", "tasks.json").unwrap();
        assert!(matches!(preview_of(shared.finish().unwrap()), Err(BackupError::Damaged)));

        // Encrypted, by the flag in both headers of the entry.
        let mut locked = bytes(&backup_with(&[("notes.json", note)]));
        for (magic, flags) in [(&b"PK\x03\x04"[..], 6), (&b"PK\x01\x02"[..], 8)] {
            let at = (0..locked.len()).rev().find(|at| locked[*at..].starts_with(magic)).unwrap();
            locked[at + flags] |= 1;
        }
        assert!(matches!(preview_of(file(&locked)), Err(BackupError::Damaged)));
    }

    /// The same length, so all offsets stay right.
    fn replace(content: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
        let mut content = content.to_vec();
        for at in 0..content.len() - from.len() {
            if content[at..].starts_with(from) {
                content[at..at + to.len()].copy_from_slice(to);
            }
        }
        content
    }

    #[test]
    fn a_huge_index_is_not_read_to_the_end() {
        let mut zip = ZipWriter::new(tempfile::tempfile().unwrap());
        let manifest = manifest().to_string();
        zip.start_file("manifest.json", SimpleFileOptions::default()).unwrap();
        zip.write_all(manifest.as_bytes()).unwrap();
        for at in 0..MAX_ENTRIES {
            zip.start_file(format!("looks/l{at}.json"), SimpleFileOptions::default()).unwrap();
        }
        assert!(matches!(preview_of(zip.finish().unwrap()), Err(BackupError::TooLarge)));
        // The comment of each entry belongs to the index as well.
        let mut zip = ZipWriter::new(tempfile::tempfile().unwrap());
        for at in 0..300 {
            let options = zip::write::FullFileOptions::default().with_file_comment("x".repeat(60_000));
            zip.start_file(format!("looks/l{at}.json"), options).unwrap();
        }
        let index = zip.finish().unwrap();
        assert!(index.metadata().unwrap().len() > MAX_INDEX);
        assert!(matches!(preview_of(index), Err(BackupError::TooLarge)));
    }

    #[test]
    fn a_small_file_cannot_unpack_to_a_huge_one() {
        let blank = vec![b' '; 50 * 1024 * 1024];
        assert!(matches!(
            preview_of(backup_with(&[("settings.json", &blank)])),
            Err(BackupError::Damaged)
        ));
        let numbers = format!("[{}0]", "0,".repeat(3_000_000));
        assert!(matches!(
            preview_of(backup_with(&[("notes.json", numbers.as_bytes())])),
            Err(BackupError::TooLarge)
        ));
        let deep = "[".repeat(1_000_000);
        assert!(matches!(
            preview_of(backup_with(&[("notes.json", deep.as_bytes())])),
            Err(BackupError::Damaged)
        ));
        // Of a board or a look only the file itself is lost.
        let preview = preview_of(backup_with(&[
            ("looks/groß.json", b""),
            ("looks/a.json", &blank),
            (&format!("boards/{ID}.json"), &blank),
        ]))
        .unwrap();
        assert_eq!((remark(&preview, NoteId::Damaged).0, preview.parts.len()), (3, 0));
    }

    #[test]
    fn broken_entries_are_dropped_one_by_one() {
        let notes = json!([
            { "id": "a", "title": "Gut", "cover": "backup:media/../../x.png" },
            { "id": "a", "title": "Noch einmal" },
            { "id": "../b", "title": "Falsche Id" },
            { "id": "c", "title": "x".repeat(501) },
            { "id": "d", "day": "2026-02-30" },
            { "id": "e", "title": 7 },
            null,
            { "id": "f", "title": "Auch gut", "cover": format!("backup:media/{ID}.png"), "later": true },
            { "id": "g", "cover": r"file:\\evil\x.png" },
        ])
        .to_string();
        let picture = format!("boards/images/{ID}.png");
        let foreign = json!({ "items": [{ "type": "image", "file": "../../settings.json" }] }).to_string();
        let good = json!({ "id": "other", "name": "Brett", "items": [{ "type": "image", "file": format!("{ID}.png") }] }).to_string();
        let files: &[(&str, &[u8])] = &[
            ("notes.json", notes.as_bytes()),
            ("tasks.json", br#"[{ "id": "t", "title": "Anrufen" }, { "id": "u", "title": " " }]"#),
            ("rewards.json", b"{ half"),
            (
                "snippets.json",
                br#"[{ "id": "s", "title": "Gut", "text64": "R3V0" }, { "id": "v", "title": "Kaputt", "text64": "?" }]"#,
            ),
            ("../evil.json", b"{}"),
            ("settings.json:ads", b"{}"),
            ("recipes/a.json", b"{}"),
            ("looks/a.json", br#"{ "format": 1, "id": "b", "name": "B", "appearance": {} }"#),
            ("looks/c.json", br#"{ "format": 1, "id": "c", "name": "C", "appearance": {} }"#),
            (&format!("boards/{ID}.json"), good.as_bytes()),
            ("boards/00000000000000aa.json", foreign.as_bytes()),
            (&picture, b"<script>"),
            (&format!("media/{ID}.png"), b"another content"),
            ("widgets/sanduhr.noblewidget", b"no zip"),
            ("widgets/sanduhr.json", b"{}"),
        ];
        let preview = preview_of(backup_with(files)).unwrap();
        let counts: Vec<(BackupPart, u32)> = preview.parts.iter().map(|part| (part.id, part.items)).collect();
        // Three notes: what is wrong with a cover costs only the cover.
        assert_eq!(
            counts,
            [
                (BackupPart::Looks, 1),
                (BackupPart::Notes, 3),
                (BackupPart::Lists, 1),
                (BackupPart::Snippets, 1),
                (BackupPart::Boards, 1)
            ]
        );
        assert_eq!(remark(&preview, NoteId::UnknownParts), (1, "recipes".into()));
        // Two names, six notes, a task, the treats, a snippet, a look, a board, a picture, a file in media, a
        // widget and its data.
        assert_eq!(remark(&preview, NoteId::Damaged).0, 17);

        // And nothing of it gets onto the disk.
        let pc = tempfile::tempdir().unwrap();
        stage(pc.path(), backup_with(files), &ALL, ImportMode::Add);
        let unpacked = pc.path().join("import/files");
        assert!(!pc.path().join("import/evil.json").exists() && !unpacked.join("media").join(format!("{ID}.png")).exists());
        let covers: Vec<String> = crate::testing::read::<Vec<Note>>(unpacked.join("notes.json"))
            .into_iter()
            .map(|note| note.cover)
            .collect();
        assert_eq!(covers, [String::new(), format!("backup:media/{ID}.png"), String::new()]);
        let result = start(pc.path()).unwrap();
        let noted = |id: NoteId| result.notes.iter().find(|note| note.id == id).map(|note| note.count);
        // The cover and the picture of the board are not there. The two names were no part of anything.
        assert_eq!((noted(NoteId::Pictures), noted(NoteId::Damaged)), (Some(2), Some(15)));
        let board: BoardDoc = crate::testing::read(pc.path().join(format!("boards/{ID}.json")));
        assert_eq!(board.info.id, ID);
    }

    #[test]
    fn broken_settings_are_taken_field_by_field() {
        let settings = json!({ "language": "en", "modules": 7, "appearance": { "surface": { "material": "future" }, "widgets": [] } });
        let file = backup_with(&[("settings.json", settings.to_string().as_bytes())]);
        let pc = tempfile::tempdir().unwrap();
        import(pc.path(), file, &ALL, ImportMode::Add);
        assert_eq!(source(pc.path()).settings.language, Language::En);
        for broken in [&b"[]"[..], b"{", b""] {
            assert!(matches!(
                preview_of(backup_with(&[("settings.json", broken)])),
                Err(BackupError::Damaged)
            ));
        }
    }

    #[test]
    fn a_changed_byte_is_noticed() {
        let pc = full();
        let whole = bytes(&backup(pc.path(), &ALL));
        let flip = |near: &[u8]| {
            let mut changed = whole.clone();
            let at = (0..changed.len()).find(|at| changed[*at..].starts_with(near)).unwrap();
            changed[at + near.len()] ^= 1;
            preview_of(file(&changed))
        };
        assert!(flip(b"notes.json").is_err());
        // The content of a picture that is stored as it is.
        assert_eq!(remark(&flip(b"\x89PNG wai").unwrap(), NoteId::Damaged).0, 1);
        assert_eq!(remark(&flip(b"cove").unwrap(), NoteId::Damaged).0, 1);
    }

    #[test]
    fn only_the_chosen_parts_are_unpacked() {
        let (pc, new) = (full(), tempfile::tempdir().unwrap());
        let mut opened = Opened::open(backup(pc.path(), &ALL)).unwrap();
        let mut staged = |parts: &[BackupPart]| job(|job| opened.stage(new.path(), parts, ImportMode::Add, &probe, job));
        assert!(matches!(staged(&[]), Err(BackupError::NoParts)));
        staged(&ALL).unwrap();
        staged(&[BackupPart::Lists]).unwrap();
        let mut names: Vec<String> = crate::write::files(&new.path().join("import/files"))
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        names.sort_unstable();
        assert_eq!(
            names,
            ["habits.json", "reading.json", "reminders.json", "rewards.json", "tasks.json"]
        );
        assert!(!new.path().join("import/files/media").exists());
        let mut opened = Opened::open(backup_with(&[("notes.json", b"[]")])).unwrap();
        assert!(matches!(
            job(|job| opened.stage(new.path(), &[BackupPart::Media], ImportMode::Add, &probe, job)),
            Err(BackupError::NoParts)
        ));
    }

    #[test]
    fn stopping_leaves_nothing_behind() {
        let (pc, new) = (full(), tempfile::tempdir().unwrap());
        let mut opened = Opened::open(backup(pc.path(), &ALL)).unwrap();
        let (cancel, steps) = (AtomicBool::new(false), RefCell::new(0));
        let progress = |_: crate::BackupProgress| {
            *steps.borrow_mut() += 1;
            cancel.store(*steps.borrow() == 9, Ordering::Relaxed);
        };
        let job = Job {
            cancel: &cancel,
            progress: &progress,
        };
        let staged = opened.stage(new.path(), &ALL, ImportMode::Add, &probe, &job);
        assert!(matches!(staged, Err(BackupError::Cancelled)));
        assert!(!new.path().join("import").exists());
        // The file is still open and can be used again.
        opened.stage(new.path(), &ALL, ImportMode::Add, &probe, &job).unwrap();
        assert!(start(new.path()).unwrap().ok);
    }
}

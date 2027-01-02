//! Writes a backup.

use crate::filter::{hide_in_settings, hide_in_workspace, is_only_text, reference_to, Notes};
use crate::names::{media_extension, media_name, parse, Entry, Parsed};
use crate::{
    BackupError, BackupNote, BackupPart, BackupPartInfo, BackupProgress, BackupStage, Here, Job, NoteId, Result, Source, FORMAT, MAX_BYTES,
    MAX_ENTRIES, MAX_LIST, MAX_TEXT_BYTES,
};
use noble_core::boards::BoardStore;
use noble_core::guests::GuestStore;
use noble_core::looks::map_files;
use noble_core::model::Appearance;
use noble_core::CoreError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

pub const APP: &str = "NobleDesktop";
/// Index and headers of one file in the zip, rounded up.
const PER_ENTRY: u64 = 400;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub app: String,
    pub format: u32,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub parts: Value,
    #[serde(default)]
    pub left_out: Vec<Value>,
}

/// All parts that hold something, with number and size. Reads sizes of files, no content.
pub fn parts(source: &Source) -> Vec<BackupPartInfo> {
    let boards = files(&source.data.join("boards"));
    let pictures = files(&source.data.join("boards/images"));
    let widgets = files(&source.data.join("widgets"));
    let named = |prefix: &str, list: &[(String, u64)], fits: fn(&Entry) -> bool| {
        let fitting = list
            .iter()
            .filter(|(name, _)| matches!(parse(&format!("{prefix}{name}")), Parsed::Entry(entry) if fits(&entry)));
        fitting.fold((0, 0), |(count, bytes), (_, size)| (count + 1, bytes + size))
    };
    let (board_count, board_bytes) = named("boards/", &boards, |entry| matches!(entry, Entry::Board(_)));
    let (picture_count, picture_bytes) = named("boards/images/", &pictures, |_| true);
    let (widget_count, widget_bytes) = named("widgets/", &widgets, |entry| matches!(entry, Entry::Widget(_)));
    let (_, data_bytes) = named("widgets/", &widgets, |entry| matches!(entry, Entry::WidgetData(_)));
    let media: Vec<u64> = references(source).iter().filter_map(|path| size_of_media(path)).collect();
    let mut lists = source.tasks.len() + source.habits.len() + source.reminders.len() + source.reading.len();
    let mut list_bytes = json_size(&source.tasks) + json_size(&source.habits) + json_size(&source.reminders) + json_size(&source.reading);
    // Without a list of their own these would be lost.
    if source.rewards.total > 0 {
        lists += 1;
        list_bytes += json_size(&source.rewards);
    }
    let all = [
        (BackupPart::Settings, 1, json_size(&source.settings)),
        (BackupPart::Looks, source.looks.len(), json_size(&source.looks)),
        (BackupPart::Notes, source.notes.len(), json_size(&source.notes)),
        (BackupPart::Lists, lists, list_bytes),
        (BackupPart::Snippets, source.snippets.len(), json_size(&source.snippets)),
        // Pictures can wait for the first board.
        (
            BackupPart::Boards,
            if board_count > 0 { board_count } else { picture_count },
            board_bytes + picture_bytes,
        ),
        (BackupPart::Media, media.len(), media.iter().sum()),
        (BackupPart::Widgets, widget_count, widget_bytes + data_bytes),
        (BackupPart::Workspaces, source.workspaces.len(), json_size(&source.workspaces)),
    ];
    all.into_iter()
        .filter(|(_, items, _)| *items > 0)
        .map(|(id, items, bytes)| BackupPartInfo {
            id,
            items: u32::try_from(items).unwrap_or(u32::MAX),
            bytes,
        })
        .collect()
}

/// Writes the chosen parts as a zip file. `manifest.json` comes first. Paths in wallpapers, covers and
/// widgets become `backup:media/<name>`, known folders become their name in braces. Returns what was
/// left out. Errors: [`BackupError::NoParts`], [`BackupError::TooLarge`], [`BackupError::Cancelled`].
pub fn write(file: File, source: &Source, here: &Here, parts: &[BackupPart], job: &Job) -> Result<Vec<BackupNote>> {
    if parts.is_empty() {
        return Err(BackupError::NoParts);
    }
    let chosen = |part| parts.contains(&part);
    let mut notes = Notes::default();
    notes.count(NoteId::Calendars, source.calendars as usize);

    let media = if chosen(BackupPart::Media) {
        collect_media(source, job, &mut notes)?
    } else {
        Media::default()
    };
    let boards = chosen(BackupPart::Boards)
        .then(|| Boards::find(&source.data, &mut notes))
        .transpose()?;
    let widgets = if chosen(BackupPart::Widgets) {
        collect_widgets(&source.data, &mut notes)?
    } else {
        Vec::new()
    };
    let left_out = notes.into_list();

    let mut files = vec![(
        Entry::Manifest,
        json(&Manifest {
            app: APP.into(),
            format: FORMAT,
            version: source.version.into(),
            created_at: here.now_ms,
            parts: serde_json::to_value(parts).unwrap_or_default(),
            left_out: left_out.iter().filter_map(|note| serde_json::to_value(note).ok()).collect(),
        })?,
    )];
    if chosen(BackupPart::Settings) {
        let mut settings = source.settings.clone();
        media.refer(&mut settings.appearance);
        hide_in_settings(&mut settings, here);
        files.push((Entry::Settings, json(&settings)?));
    }
    if chosen(BackupPart::Looks) {
        for look in &source.looks {
            let mut look = look.clone();
            media.refer(&mut look.appearance);
            files.push((Entry::Look(look.id.clone()), json(&look)?));
        }
    }
    if chosen(BackupPart::Notes) {
        let mut all = source.notes.clone();
        for note in &mut all {
            if let Some(path) = note.cover.strip_prefix("file:") {
                note.cover = media.reference(path).unwrap_or_default();
            }
        }
        files.push((Entry::Notes, list(&all)?));
    }
    if chosen(BackupPart::Lists) {
        files.push((Entry::Tasks, list(&source.tasks)?));
        files.push((Entry::Habits, list(&source.habits)?));
        files.push((Entry::Reminders, list(&source.reminders)?));
        files.push((Entry::Reading, list(&source.reading)?));
        files.push((Entry::Rewards, json(&source.rewards)?));
    }
    if chosen(BackupPart::Snippets) {
        files.push((Entry::Snippets, list(&source.snippets)?));
    }
    if chosen(BackupPart::Workspaces) {
        let mut all = source.workspaces.clone();
        all.iter_mut().for_each(|workspace| hide_in_workspace(workspace, here));
        files.push((Entry::Workspaces, list(&all)?));
    }
    files.extend(widgets);

    let sizes = files.iter().map(|(_, content)| content.len() as u64);
    let total = sizes.sum::<u64>() + media.bytes() + boards.as_ref().map_or(0, |boards| boards.bytes);
    let count = files.len() + media.found.len() + boards.as_ref().map_or(0, |boards| boards.ids.len() + boards.pictures.len() + 1);
    if total + count as u64 * PER_ENTRY > MAX_BYTES || count > MAX_ENTRIES {
        return Err(BackupError::TooLarge);
    }

    let mut writer = Writer::new(file, here, job, total);
    for (entry, content) in &files {
        writer.add(entry, content)?;
    }
    if let Some(boards) = boards {
        boards.write(&mut writer)?;
    }
    for (name, path) in media.unique() {
        writer.copy(&Entry::Media(name.into()), path, Some(name))?;
    }
    let file = writer.zip.finish().map_err(failed)?;
    file.sync_all()?;
    Ok(left_out)
}

// Pictures and videos ---------------------------------------------------------

/// Every reference to a picture or video in the settings, the own looks and the notes, each only once.
fn references(source: &Source) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut appearances: Vec<Appearance> = source.looks.iter().map(|look| look.appearance.clone()).collect();
    appearances.push(source.settings.appearance.clone());
    for appearance in &mut appearances {
        map_files(appearance, &mut |path| {
            if !is_only_text(path) {
                found.insert(path.to_owned());
            }
            None
        });
    }
    found.extend(
        source
            .notes
            .iter()
            .filter_map(|note| note.cover.strip_prefix("file:"))
            .map(str::to_owned),
    );
    found
}

fn size_of_media(path: &str) -> Option<u64> {
    let extension = media_extension(path)?;
    let size = fs::metadata(path).ok().filter(fs::Metadata::is_file)?.len();
    (size <= Entry::Media(format!("x.{extension}")).limit()).then_some(size)
}

/// The pictures and videos that come along, by the text that refers to them.
#[derive(Default)]
struct Media {
    found: BTreeMap<String, (String, u64)>,
}

impl Media {
    /// The text that stands for a path in the backup.
    fn reference(&self, path: &str) -> Option<String> {
        self.found.get(path).map(|(name, _)| reference_to(name))
    }

    fn refer(&self, appearance: &mut Appearance) {
        map_files(appearance, &mut |path| {
            self.reference(path).or_else(|| is_only_text(path).then(|| path.to_owned()))
        });
    }

    /// Two paths can lead to the same content.
    fn unique(&self) -> BTreeMap<&str, &Path> {
        self.found
            .iter()
            .map(|(path, (name, _))| (name.as_str(), Path::new(path)))
            .collect()
    }

    fn bytes(&self) -> u64 {
        let sizes: BTreeMap<&str, u64> = self.found.values().map(|(name, size)| (name.as_str(), *size)).collect();
        sizes.values().sum()
    }
}

/// Reads every picture and video once, because its name in the backup comes from its content.
fn collect_media(source: &Source, job: &Job, notes: &mut Notes) -> Result<Media> {
    let wanted: Vec<(String, Option<u64>)> = references(source)
        .into_iter()
        .map(|path| {
            let size = size_of_media(&path);
            (path, size)
        })
        .collect();
    let total: u64 = wanted.iter().filter_map(|(_, size)| *size).sum();
    if total > MAX_BYTES {
        return Err(BackupError::TooLarge);
    }
    let mut media = Media::default();
    let mut steps = Steps::new(job, BackupStage::Collect, total);
    for (path, size) in wanted {
        let Some(extension) = size.and(media_extension(&path)) else {
            notes.count(NoteId::MediaMissing, 1);
            continue;
        };
        let mut content = Hashing::new(io::sink());
        let read = File::open(&path)
            .map_err(Into::into)
            .and_then(|file| steps.copy(file, &mut content));
        match read {
            Ok(size) => {
                media.found.insert(path, (content.name(extension), size));
            }
            Err(BackupError::Cancelled) => return Err(BackupError::Cancelled),
            // Gone, or in use. The rest is worth more than this one.
            Err(_) => notes.count(NoteId::MediaMissing, 1),
        }
    }
    Ok(media)
}

// Boards and widgets ----------------------------------------------------------

/// The boards as they were found. Their content is read when it is written, all of them at once would be a
/// lot of memory.
struct Boards {
    store: BoardStore,
    images: PathBuf,
    ids: Vec<String>,
    pictures: BTreeSet<String>,
    bytes: u64,
}

impl Boards {
    fn find(data: &Path, notes: &mut Notes) -> Result<Self> {
        let store = BoardStore::new(data);
        let mut boards = Self {
            images: data.join("boards/images"),
            ids: Vec::new(),
            pictures: BTreeSet::new(),
            bytes: 0,
            store,
        };
        for id in boards.store.ids()? {
            match boards.store.load(&id) {
                Ok(doc) => {
                    boards.bytes += json_size(&doc);
                    boards.pictures.extend(doc.pictures().map(str::to_owned));
                    boards.ids.push(id);
                }
                Err(CoreError::Invalid(_)) => notes.count(NoteId::Damaged, 1),
                // Moved away, because it was damaged, or deleted just now.
                Err(CoreError::NotFound(_)) => {
                    let was_damaged = data.join(format!("boards/{id}.json.corrupt")).exists();
                    notes.count(NoteId::Damaged, usize::from(was_damaged));
                }
                Err(error) => return Err(error.into()),
            }
        }
        boards.pictures.extend(boards.store.inbox()?.into_iter().map(|image| image.file));
        let limit = Entry::Picture(String::new()).limit();
        let wanted = std::mem::take(&mut boards.pictures);
        for file in wanted {
            match fs::metadata(boards.images.join(&file)) {
                Ok(found) if found.len() <= limit => {
                    boards.bytes += found.len();
                    boards.pictures.insert(file);
                }
                _ => notes.count(NoteId::MediaMissing, 1),
            }
        }
        Ok(boards)
    }

    fn write(self, writer: &mut Writer) -> Result<()> {
        let mut waiting = self.store.inbox()?;
        waiting.retain(|image| self.pictures.contains(&image.file));
        for id in &self.ids {
            match self.store.load(id) {
                Ok(doc) => writer.add(&Entry::Board(id.clone()), &json(&doc)?)?,
                Err(CoreError::NotFound(_)) => {}
                Err(error) => return Err(error.into()),
            }
        }
        writer.add(&Entry::Inbox, &json(&waiting)?)?;
        // A picture added since then is missing here, and its board shows an empty place for it.
        for file in &self.pictures {
            writer.copy(&Entry::Picture(file.clone()), &self.images.join(file), None)?;
        }
        Ok(())
    }
}

/// The installed widgets, packed again, with what they have stored.
fn collect_widgets(data: &Path, notes: &mut Notes) -> Result<Vec<(Entry, Vec<u8>)>> {
    let store = GuestStore::open(data);
    let mut files = Vec::new();
    for widget in store.list() {
        let Some(packed) = store.package(&widget.id).and_then(|package| package.to_zip().ok()) else {
            notes.name(NoteId::Damaged, &widget.id);
            continue;
        };
        files.push((Entry::Widget(widget.id.clone()), packed));
        let stored = store.data(&widget.id)?;
        if !stored.is_null() {
            let entry = Entry::WidgetData(widget.id);
            let content = json(&stored)?;
            if content.len() as u64 > entry.limit() {
                notes.count(NoteId::Damaged, 1);
            } else {
                files.push((entry, content));
            }
        }
    }
    Ok(files)
}

// The file --------------------------------------------------------------------

/// Copies in steps, so that it can be watched and stopped.
pub struct Steps<'a> {
    job: &'a Job<'a>,
    progress: BackupProgress,
    buffer: Vec<u8>,
}

impl<'a> Steps<'a> {
    pub fn new(job: &'a Job<'a>, stage: BackupStage, total: u64) -> Self {
        let progress = BackupProgress { stage, done: 0, total };
        (job.progress)(progress);
        Self {
            job,
            progress,
            buffer: vec![0; 256 * 1024],
        }
    }

    pub fn done(&mut self, bytes: u64) -> Result<()> {
        if self.job.cancel.load(Ordering::Relaxed) {
            return Err(BackupError::Cancelled);
        }
        // A file may have grown since it was measured.
        self.progress.done = (self.progress.done + bytes).min(self.progress.total);
        (self.job.progress)(self.progress);
        Ok(())
    }

    pub fn copy(&mut self, mut from: impl Read, to: &mut impl Write) -> Result<u64> {
        let mut copied = 0;
        loop {
            let read = match from.read(&mut self.buffer) {
                Ok(0) => return Ok(copied),
                Ok(read) => read,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            };
            to.write_all(&self.buffer[..read])?;
            copied += read as u64;
            self.done(read as u64)?;
        }
    }
}

struct Writer<'a> {
    zip: ZipWriter<File>,
    written_at: DateTime,
    steps: Steps<'a>,
    /// Of everything that is packed. The reader has the same limit.
    text: u64,
}

impl<'a> Writer<'a> {
    fn new(file: File, here: &Here, job: &'a Job<'a>, total: u64) -> Self {
        let (date, time) = (here.now_local.date(), here.now_local.time());
        let written_at = u16::try_from(date.year())
            .ok()
            .and_then(|year| DateTime::from_date_and_time(year, date.month().into(), date.day(), time.hour(), time.minute(), 0).ok());
        Self {
            zip: ZipWriter::new(file),
            written_at: written_at.unwrap_or_default(),
            steps: Steps::new(job, BackupStage::Write, total),
            text: 0,
        }
    }

    fn start(&mut self, entry: &Entry) -> Result<()> {
        let method = if entry.is_packed() {
            CompressionMethod::Deflated
        } else {
            CompressionMethod::Stored
        };
        let options = SimpleFileOptions::default()
            .compression_method(method)
            .last_modified_time(self.written_at);
        self.zip.start_file(entry.name(), options).map_err(failed)
    }

    fn add(&mut self, entry: &Entry, content: &[u8]) -> Result<()> {
        if entry.is_packed() {
            self.text += content.len() as u64;
        }
        if content.len() as u64 > entry.limit() || self.text > MAX_TEXT_BYTES {
            return Err(BackupError::TooLarge);
        }
        self.start(entry)?;
        self.zip.write_all(content)?;
        self.steps.done(content.len() as u64)
    }

    /// `name` is set when it comes from the content, which must not have changed since.
    fn copy(&mut self, entry: &Entry, path: &Path, name: Option<&str>) -> Result<()> {
        let file = File::open(path)?;
        self.start(entry)?;
        let mut target = Hashing::new(&mut self.zip);
        // One byte more than allowed is enough to notice.
        let copied = self.steps.copy(file.take(entry.limit() + 1), &mut target)?;
        let same = name.is_none_or(|name| media_extension(name).is_some_and(|extension| target.name(extension) == name));
        if !same || copied > entry.limit() {
            return Err(CoreError::Refused("the file is in use".into()).into());
        }
        Ok(())
    }
}

/// Passes everything on and adds it to a checksum.
pub struct Hashing<W> {
    to: W,
    hash: Sha256,
}

impl<W> Hashing<W> {
    pub fn new(to: W) -> Self {
        Self { to, hash: Sha256::new() }
    }

    /// Name of what was written, see [`media_name`].
    pub fn name(self, extension: &str) -> String {
        media_name(&self.hash.finalize(), extension)
    }
}

impl<W: Write> Write for Hashing<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let written = self.to.write(bytes)?;
        self.hash.update(&bytes[..written]);
        Ok(written)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.to.flush()
    }
}

fn failed(error: ZipError) -> BackupError {
    match error {
        ZipError::Io(error) => error.into(),
        error => io::Error::other(error).into(),
    }
}

fn json<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|error| io::Error::from(error).into())
}

fn list<T: Serialize>(items: &[T]) -> Result<Vec<u8>> {
    if items.len() > MAX_LIST {
        return Err(BackupError::TooLarge);
    }
    json(items)
}

fn json_size<T: Serialize + ?Sized>(value: &T) -> u64 {
    struct Counter(u64);
    impl Write for Counter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0 += bytes.len() as u64;
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut counter = Counter(0);
    // Only an estimate for the list of parts, so a value that cannot be written counts as far as it got.
    let _ = serde_json::to_writer(&mut counter, value);
    counter.0
}

/// Names and sizes of the files in a folder. A missing folder is an empty one.
pub fn files(folder: &Path) -> Vec<(String, u64)> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .filter_map(|entry| {
            let found = entry.metadata().ok().filter(fs::Metadata::is_file)?;
            Some((entry.file_name().into_string().ok()?, found.len()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use noble_core::model::Note;
    use std::cell::RefCell;
    use std::sync::atomic::AtomicBool;
    use zip::ZipArchive;

    fn names(file: &File) -> Vec<String> {
        let archive = ZipArchive::new(file).unwrap();
        let names = archive.file_names().map(|name| name.unwrap().into_owned());
        names.collect()
    }

    fn content(file: &File, name: &str) -> String {
        let mut archive = ZipArchive::new(file).unwrap();
        io::read_to_string(archive.by_name(name).unwrap()).unwrap()
    }

    fn write_to(file: &File, source: &Source, parts: &[BackupPart]) -> Result<Vec<BackupNote>> {
        with_here(|here| job(|job| write(file.try_clone().unwrap(), source, here, parts, job)))
    }

    fn count(notes: &[BackupNote], id: NoteId) -> u32 {
        notes.iter().find(|note| note.id == id).map_or(0, |note| note.count)
    }

    #[test]
    fn the_file_holds_the_chosen_parts_and_nothing_else() {
        let pc = full();
        // None of these may ever get into a backup.
        for name in [
            "clipboard.bin",
            "calendars.bin",
            "downloads.json",
            "shelf.json",
            "restore.json",
            "focus.json",
            "playtime.json",
            "notes.json.bak",
        ] {
            fs::write(pc.path().join(name), "private").unwrap();
        }
        let file = backup(pc.path(), &[BackupPart::Notes]);
        assert_eq!(names(&file), ["manifest.json", "notes.json"]);
        let all = names(&backup(pc.path(), &ALL));
        assert_eq!(all[0], "manifest.json");
        let mut folders: Vec<&str> = all.iter().map(|name| name.split(['/', '.']).next().unwrap()).collect();
        folders.sort_unstable();
        folders.dedup();
        assert_eq!(
            folders,
            [
                "boards",
                "habits",
                "looks",
                "manifest",
                "media",
                "notes",
                "reading",
                "reminders",
                "rewards",
                "settings",
                "snippets",
                "tasks",
                "widgets",
                "workspaces"
            ]
        );
        let count = |folder: &str| all.iter().filter(|name| name.starts_with(folder)).count();
        assert_eq!((count("boards/images/"), count("media/"), count("widgets/")), (2, 2, 2));
        assert!(all.iter().all(|name| matches!(parse(name), Parsed::Entry(_))));
    }

    #[test]
    fn nobody_is_named_in_the_file() {
        let pc = full();
        let file = backup(pc.path(), &ALL);
        for name in names(&file).iter().filter(|name| name.ends_with(".json")) {
            let text = content(&file, name);
            assert!(!text.contains("Jürgen") && !text.contains("outside"), "{name}: {text}");
        }
        assert!(content(&file, "settings.json").contains(r"{localappdata}\\Editor\\editor.exe"));
        assert!(content(&file, "workspaces.json").contains(r"{home}\\Projekt"));
        assert!(content(&file, "settings.json").contains("backup:media/"));
    }

    #[test]
    fn the_manifest_says_what_is_missing() {
        let pc = full();
        fs::remove_file(pc.path().join("outside/cover.jpg")).unwrap();
        fs::write(pc.path().join("boards/00000000000000ff.json"), "{ half").unwrap();
        fs::write(pc.path().join("widgets/kaputt.noblewidget"), "no zip").unwrap();
        let file = tempfile::tempfile().unwrap();
        let left_out = write_to(&file, &source(pc.path()), &ALL).unwrap();
        assert_eq!(count(&left_out, NoteId::Calendars), 2);
        assert_eq!(count(&left_out, NoteId::MediaMissing), 1);
        assert_eq!(count(&left_out, NoteId::Damaged), 2);
        let manifest: Value = serde_json::from_str(&content(&file, "manifest.json")).unwrap();
        assert_eq!((manifest["app"].as_str(), manifest["format"].as_u64()), (Some(APP), Some(1)));
        assert_eq!(
            (manifest["version"].as_str(), manifest["createdAt"].as_i64()),
            (Some("1.2.3"), Some(NOW))
        );
        assert_eq!(manifest["leftOut"], serde_json::to_value(&left_out).unwrap());
        // Its cover is empty and not a path nobody can use.
        let notes: Vec<Note> = serde_json::from_str(&content(&file, "notes.json")).unwrap();
        assert_eq!(notes[0].cover, "");
    }

    #[test]
    fn the_list_of_parts_fits_the_file() {
        let pc = full();
        let found = parts(&source(pc.path()));
        let counts: Vec<(BackupPart, u32)> = found.iter().map(|part| (part.id, part.items)).collect();
        assert_eq!(counts, ALL.into_iter().zip([1, 1, 2, 6, 2, 1, 2, 1, 1]).collect::<Vec<_>>());
        assert!(found.iter().all(|part| part.bytes > 0));
        let media = found.iter().find(|part| part.id == BackupPart::Media).unwrap();
        assert_eq!(media.bytes, 9);
        let empty = tempfile::tempdir().unwrap();
        let ids = |data: &Path| parts(&source(data)).iter().map(|part| part.id).collect::<Vec<_>>();
        assert_eq!(ids(empty.path()), [BackupPart::Settings]);
        fs::write(empty.path().join("rewards.json"), r#"{ "total": 1 }"#).unwrap();
        assert_eq!(ids(empty.path()), [BackupPart::Settings, BackupPart::Lists]);
    }

    #[test]
    fn two_paths_to_the_same_picture_are_one_file() {
        let pc = full();
        let copy = pc.path().join("outside/copy.png");
        fs::write(&copy, b"lake").unwrap();
        let mut source = source(pc.path());
        source.notes[1].cover = format!("file:{}", copy.display());
        let file = tempfile::tempfile().unwrap();
        write_to(&file, &source, &[BackupPart::Notes, BackupPart::Media]).unwrap();
        assert_eq!(names(&file).iter().filter(|name| name.starts_with("media/")).count(), 2);
    }

    #[test]
    fn nothing_chosen_and_too_much_are_errors() {
        let pc = full();
        let file = tempfile::tempfile().unwrap();
        assert!(matches!(write_to(&file, &source(pc.path()), &[]), Err(BackupError::NoParts)));
        // Three videos of 1.5 GB without content, only with a length.
        let mut source = source(pc.path());
        for at in 0..3 {
            let path = pc.path().join(format!("outside/{at}.mp4"));
            File::create(&path).unwrap().set_len(1536 * 1024 * 1024).unwrap();
            let cover = format!("file:{}", path.display());
            source.notes.push(Note { cover, ..Note::default() });
        }
        assert!(matches!(write_to(&file, &source, &[BackupPart::Media]), Err(BackupError::TooLarge)));
        assert!(write_to(&file, &source, &[BackupPart::Notes]).is_ok());
        // One that is too large on its own is left out like one that cannot be read.
        source.notes.truncate(2);
        let huge = pc.path().join("outside/huge.mkv");
        File::create(&huge).unwrap().set_len(3 * 1024 * 1024 * 1024).unwrap();
        source.notes[1].cover = format!("file:{}", huge.display());
        let left_out = write_to(&file, &source, &[BackupPart::Media]).unwrap();
        assert_eq!(count(&left_out, NoteId::MediaMissing), 1);
    }

    #[test]
    fn it_can_be_watched_and_stopped() {
        let pc = full();
        let source = source(pc.path());
        let (seen, cancel) = (RefCell::new(Vec::new()), AtomicBool::new(false));
        let run = |stop_at: Option<BackupStage>| {
            cancel.store(false, Ordering::Relaxed);
            seen.borrow_mut().clear();
            let progress = |now: BackupProgress| {
                seen.borrow_mut().push(now);
                cancel.store(stop_at == Some(now.stage), Ordering::Relaxed);
            };
            let job = Job {
                cancel: &cancel,
                progress: &progress,
            };
            with_here(|here| write(tempfile::tempfile().unwrap(), &source, here, &ALL, &job))
        };
        run(None).unwrap();
        for stage in [BackupStage::Collect, BackupStage::Write] {
            let steps: Vec<BackupProgress> = seen.borrow().iter().filter(|now| now.stage == stage).copied().collect();
            assert!(steps.windows(2).all(|two| two[0].done <= two[1].done));
            assert_eq!(steps.first().unwrap().done, 0);
            assert_eq!(steps.last().unwrap().done, steps.last().unwrap().total, "{stage:?}");
        }
        for stage in [BackupStage::Collect, BackupStage::Write] {
            assert!(matches!(run(Some(stage)), Err(BackupError::Cancelled)));
        }
    }
}

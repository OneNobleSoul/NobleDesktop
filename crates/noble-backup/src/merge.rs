//! Works out what an import changes. Writes new files next to the data and touches nothing of it.

use crate::filter::{admit_settings, admit_workspaces, check_look, is_on_drive, numbered, place_look, show_cover, Arrival, Notes};
use crate::names::{parse, Entry, Parsed};
use crate::swap::{Disk, Exchange, Origin, Places};
use crate::write::files;
use crate::{BackupError, BackupNote, BackupPart, BackupPartInfo, BackupResult, Here, ImportMode, NoteId, Result};
use noble_core::boards::{BoardDoc, BoardImage, BoardInfo, MAX_BOARDS, MAX_INBOX, MAX_PICTURES};
use noble_core::guests::SLOTS;
use noble_core::looks::{map_files, LookStore, MAX_FILE_BYTES};
use noble_core::model::{Habit, Look, Note, ReadingItem, Reminder, Settings, Task, TextSnippet};
use noble_core::reminders::collect_due;
use noble_core::rewards::Rewards;
use noble_core::store::{retry, settings_from, Item};
use noble_core::workspaces::{id_of, Workspace, MAX_WORKSPACES};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// The list for [`crate::swap`], and what to tell the user. `notes` are from unpacking.
pub fn merge(
    disk: &dyn Disk,
    places: &Places,
    here: &Here,
    parts: &[BackupPart],
    mode: ImportMode,
    notes: Vec<BackupNote>,
) -> Result<(Vec<Exchange>, BackupResult)> {
    let mut merge = Merge {
        disk,
        places,
        here,
        replace: mode == ImportMode::Replace,
        files: BTreeMap::new(),
        pictures: Pictures::find(places),
        notes: Notes::default(),
        taken: Vec::new(),
    };
    merge.notes.extend(notes);
    let chosen = |part| parts.contains(&part);
    if chosen(BackupPart::Media) {
        merge.media()?;
    }
    let looks = merge.looks(chosen(BackupPart::Looks))?;
    let workspaces = merge.workspaces(chosen(BackupPart::Workspaces), &looks)?;
    if chosen(BackupPart::Settings) {
        merge.settings(&looks, &workspaces)?;
    } else if merge.replace && chosen(BackupPart::Workspaces) {
        merge.drop_pins(&workspaces)?;
    }
    if chosen(BackupPart::Notes) {
        merge.list(BackupPart::Notes, &[Merge::notes])?;
    }
    if chosen(BackupPart::Lists) {
        merge.list(
            BackupPart::Lists,
            &[Merge::tasks, Merge::habits, Merge::reminders, Merge::reading, Merge::rewards],
        )?;
    }
    if chosen(BackupPart::Snippets) {
        merge.list(BackupPart::Snippets, &[Merge::snippets])?;
    }
    if chosen(BackupPart::Boards) {
        merge.boards()?;
    }
    if chosen(BackupPart::Widgets) {
        merge.widgets()?;
    }
    let files = merge.files.into_iter().map(|(path, new)| Exchange { path, new }).collect();
    let result = BackupResult {
        ok: true,
        undone: false,
        pending: false,
        parts: merge.taken,
        notes: merge.notes.into_list(),
    };
    Ok((files, result))
}

/// The pictures and videos in `media` after the import.
struct Pictures {
    folder: PathBuf,
    /// Name and size.
    present: HashMap<String, u64>,
}

impl Pictures {
    fn find(places: &Places) -> Self {
        let folder = places.data.join("media");
        let present = files(&folder).into_iter().collect();
        Self { folder, present }
    }

    fn path(&self, file: &str) -> Option<String> {
        self.present
            .contains_key(file)
            .then(|| self.folder.join(file).to_string_lossy().into_owned())
    }
}

/// Which id a look of the file has here.
struct Looks {
    renamed: HashMap<String, String>,
    present: HashSet<String>,
}

impl Looks {
    fn id(&self, id: &str) -> Option<String> {
        let id = self.renamed.get(id).map_or(id, String::as_str);
        self.present.contains(id).then(|| id.to_owned())
    }
}

/// Number of things and bytes that were taken over.
type Taken = (usize, u64);

struct Merge<'a> {
    disk: &'a dyn Disk,
    places: &'a Places,
    here: &'a Here<'a>,
    replace: bool,
    /// What is exchanged, by path below the data folder.
    files: BTreeMap<String, Option<Origin>>,
    pictures: Pictures,
    notes: Notes,
    taken: Vec<BackupPartInfo>,
}

impl Merge<'_> {
    fn took(&mut self, id: BackupPart, (items, bytes): Taken) {
        if items > 0 {
            let items = u32::try_from(items).unwrap_or(u32::MAX);
            self.taken.push(BackupPartInfo { id, items, bytes });
        }
    }

    // Files -------------------------------------------------------------------

    fn unpacked(&self, entry: &Entry) -> PathBuf {
        self.places.origin(Origin::Files).join(entry.name())
    }

    /// What came out of the backup and passed all checks, in the order of the names.
    fn arrivals(&self, folder: &str) -> Vec<(Entry, u64)> {
        let mut found: Vec<(Entry, u64)> = files(&self.places.origin(Origin::Files).join(folder))
            .into_iter()
            .filter_map(|(name, size)| match parse(&format!("{folder}/{name}")) {
                Parsed::Entry(entry) => Some((entry, size)),
                _ => None,
            })
            .collect();
        found.sort_unstable();
        found
    }

    fn arrived<T: DeserializeOwned>(&self, entry: &Entry) -> Result<Option<T>> {
        let Some(content) = read(&self.unpacked(entry))? else {
            return Ok(None);
        };
        serde_json::from_slice(&content).map(Some).map_err(|_| BackupError::Damaged)
    }

    /// The file of this PC, or the version before when it is damaged, like `store::read_json`.
    fn present<T: DeserializeOwned>(&self, entry: &Entry) -> Result<Option<T>> {
        for name in [entry.name(), format!("{}.bak", entry.name())] {
            if let Some(content) = read(&self.places.data.join(name))? {
                let json = content.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&content);
                if let Ok(value) = serde_json::from_slice(json) {
                    return Ok(Some(value));
                }
            }
        }
        Ok(None)
    }

    /// The version before belongs to the old state. Left behind, it would come back when the new file
    /// breaks.
    fn take_away(&mut self, name: &str) -> Result<()> {
        for name in [name.to_owned(), format!("{name}.bak")] {
            if self.places.data.join(&name).try_exists()? {
                self.files.entry(name).or_insert(None);
            }
        }
        Ok(())
    }

    /// Moves a file as it was unpacked.
    fn take(&mut self, entry: &Entry) -> Result<()> {
        self.take_away(&entry.name())?;
        self.files.insert(entry.name(), Some(Origin::Files));
        Ok(())
    }

    fn put<T: Serialize + ?Sized>(&mut self, entry: &Entry, value: &T) -> Result<()> {
        let content = serde_json::to_vec_pretty(value).map_err(io::Error::from)?;
        self.disk.write(&self.places.origin(Origin::New).join(entry.name()), &content)?;
        self.take_away(&entry.name())?;
        self.files.insert(entry.name(), Some(Origin::New));
        Ok(())
    }

    /// Takes all files of a folder away that belong to the app. Later calls can put new ones in place.
    fn clear(&mut self, folder: &str) -> Result<()> {
        for (name, _) in files(&self.places.data.join(folder)) {
            let path = format!("{folder}/{name}");
            // Windows does not tell capital letters apart, and the app reads such a file as well.
            let plain = path.strip_suffix(".bak").unwrap_or(&path).to_ascii_lowercase();
            if matches!(parse(&plain), Parsed::Entry(entry) if entry != Entry::Inbox) {
                self.files.insert(path, None);
            }
        }
        Ok(())
    }

    // Parts -------------------------------------------------------------------

    /// The name comes from the content, so a file with another size is a damaged one.
    fn media(&mut self) -> Result<()> {
        let mut taken = (0, 0);
        for (entry, size) in self.arrivals("media") {
            let Entry::Media(file) = &entry else { continue };
            if self.pictures.present.get(file) != Some(&size) {
                self.take(&entry)?;
                self.pictures.present.insert(file.clone(), size);
                taken = (taken.0 + 1, taken.1 + size);
            }
        }
        self.took(BackupPart::Media, taken);
        Ok(())
    }

    fn looks(&mut self, chosen: bool) -> Result<Looks> {
        let store = LookStore::open(&self.places.data.join("looks"))?;
        let (builtin, mut own): (Vec<Look>, Vec<Look>) = store.list().into_iter().partition(|look| look.builtin);
        let mut renamed = HashMap::new();
        if chosen {
            if self.replace {
                self.clear("looks")?;
                own.clear();
            }
            let mut taken = (0, 0);
            for (entry, size) in self.arrivals("looks") {
                let Some(mut look) = read(&self.unpacked(&entry))?.and_then(|content| check_look(&content)) else {
                    self.notes.count(NoteId::Damaged, 1);
                    continue;
                };
                let id = look.id.clone();
                place_look(&mut look, &|file| self.pictures.path(file), &mut self.notes);
                if let Some(same) = own.iter().find(|own| self.is_same_look(own, &look)) {
                    renamed.insert(id, same.id.clone());
                    self.notes.count(NoteId::Kept, 1);
                    continue;
                }
                let is_free = |id: &str| !builtin.iter().chain(&own).any(|look| look.id == id);
                let mut ids = std::iter::once(id.clone()).chain((2..).map(|number| numbered(&id, number)));
                look.id = ids.find(|id| is_free(id)).unwrap_or_default();
                if serde_json::to_vec_pretty(&look).is_ok_and(|content| content.len() > MAX_FILE_BYTES) {
                    self.notes.count(NoteId::Damaged, 1);
                    continue;
                }
                self.put(&Entry::Look(look.id.clone()), &look)?;
                renamed.insert(id, look.id.clone());
                own.push(look);
                taken = (taken.0 + 1, taken.1 + size);
            }
            self.took(BackupPart::Looks, taken);
        }
        let present = builtin.into_iter().chain(own).map(|look| look.id).collect();
        Ok(Looks { renamed, present })
    }

    /// Whether everything that came with a look is in the one that is here. Its pictures have another place
    /// here, so their sizes have to do, and a backup without pictures has none.
    fn is_same_look(&self, own: &Look, new: &Look) -> bool {
        let without_pictures = |look: &Look| {
            let mut look = look.clone();
            let mut pictures = Vec::new();
            map_files(&mut look.appearance, &mut |path| {
                pictures.push(path.to_owned());
                None
            });
            look.id.clear();
            (look, pictures)
        };
        let ((own, own_pictures), (new, new_pictures)) = (without_pictures(own), without_pictures(new));
        let size = |path: &str| fs::metadata(path).ok().filter(|_| is_on_drive(path)).map(|file| file.len());
        let is_there = |path: &String| {
            let name = Path::new(path).file_name().and_then(|name| name.to_str());
            let wanted = name.and_then(|name| self.pictures.present.get(name)).copied();
            own_pictures
                .iter()
                .any(|own| own == path || (wanted.is_some() && is_on_drive(own) && size(own) == wanted))
        };
        own == new && new_pictures.iter().all(is_there)
    }

    /// Returns the ids of all workspaces after the import.
    fn workspaces(&mut self, chosen: bool, looks: &Looks) -> Result<HashSet<String>> {
        let mut all: Vec<Workspace> = self.present_list(&Entry::Workspaces)?;
        if chosen {
            if let Some(new) = self.arrived::<Vec<Workspace>>(&Entry::Workspaces)? {
                let (found, before) = (new.len(), self.notes_kept());
                if self.replace {
                    all.clear();
                }
                let mut taken = 0;
                for mut workspace in admit_workspaces(new, self.here) {
                    workspace.look = looks.id(&workspace.look).unwrap_or_default();
                    if all.iter().any(|known| known.id == workspace.id) {
                        self.notes.count(NoteId::Kept, 1);
                    } else if all.len() < MAX_WORKSPACES {
                        all.push(workspace);
                        taken += 1;
                    }
                }
                let kept = self.notes_kept() - before;
                self.notes.count(NoteId::Damaged, found.saturating_sub(taken + kept));
                if taken > 0 || self.replace {
                    self.put(&Entry::Workspaces, &all)?;
                }
                let size = fs::metadata(self.unpacked(&Entry::Workspaces)).map_or(0, |file| file.len());
                self.took(BackupPart::Workspaces, (taken, size));
            }
        }
        Ok(all.into_iter().map(|workspace| workspace.id).collect())
    }

    fn notes_kept(&self) -> usize {
        self.notes.of(NoteId::Kept)
    }

    fn settings(&mut self, looks: &Looks, workspaces: &HashSet<String>) -> Result<()> {
        let Some(new) = self.arrived::<Map<String, Value>>(&Entry::Settings)? else {
            return Ok(());
        };
        let current = self.current_settings()?;
        let arrival = Arrival {
            here: self.here,
            look: &|id| looks.id(id),
            workspace: &|id| workspaces.contains(id),
            picture: &|file| self.pictures.path(file),
        };
        let settings = admit_settings(&new, &current, &arrival, &mut self.notes);
        self.put(&Entry::Settings, &settings)?;
        let size = fs::metadata(self.unpacked(&Entry::Settings)).map_or(0, |file| file.len());
        self.took(BackupPart::Settings, (1, size));
        Ok(())
    }

    fn current_settings(&self) -> Result<Settings> {
        let stored: Option<Map<String, Value>> = self.present(&Entry::Settings)?;
        Ok(stored.map_or_else(Settings::default, |stored| settings_from(&stored, |_| {}).0))
    }

    /// Replaced workspaces leave the dock as well, like deleted ones.
    fn drop_pins(&mut self, workspaces: &HashSet<String>) -> Result<()> {
        let mut settings = self.current_settings()?;
        let before = settings.dock.pinned.len();
        settings
            .dock
            .pinned
            .retain(|app| id_of(&app.target).is_none_or(|id| workspaces.contains(id)));
        if settings.dock.pinned.len() < before {
            self.put(&Entry::Settings, &settings)?;
        }
        Ok(())
    }

    fn list(&mut self, part: BackupPart, lists: &[fn(&mut Self) -> Result<Taken>]) -> Result<()> {
        let mut taken = (0, 0);
        for list in lists {
            let (items, bytes) = list(self)?;
            taken = (taken.0 + items, taken.1 + bytes);
        }
        self.took(part, taken);
        Ok(())
    }

    fn notes(&mut self) -> Result<Taken> {
        let Some(mut new) = self.arrived::<Vec<Note>>(&Entry::Notes)? else {
            return Ok((0, 0));
        };
        for note in &mut new {
            note.cover = show_cover(&note.cover, &|file| self.pictures.path(file), &mut self.notes);
            // A time in the future would win against every later change.
            note.created_at = note.created_at.min(self.here.now_ms);
            note.updated_at = note.updated_at.min(self.here.now_ms);
        }
        self.merge_list(&Entry::Notes, new, |here, new| {
            (new.updated_at > here.updated_at).then(|| new.clone())
        })
    }

    fn snippets(&mut self) -> Result<Taken> {
        let Some(mut new) = self.arrived::<Vec<TextSnippet>>(&Entry::Snippets)? else {
            return Ok((0, 0));
        };
        for snippet in &mut new {
            snippet.created_at = snippet.created_at.min(self.here.now_ms);
            snippet.updated_at = snippet.updated_at.min(self.here.now_ms);
        }
        self.merge_list(&Entry::Snippets, new, |here, new| {
            (new.updated_at > here.updated_at).then(|| new.clone())
        })
    }

    /// Both together in either mode, because treats are never lost.
    fn rewards(&mut self) -> Result<Taken> {
        let Some(new) = self.arrived::<Rewards>(&Entry::Rewards)? else {
            return Ok((0, 0));
        };
        let here = self.present::<Rewards>(&Entry::Rewards)?.unwrap_or_default().repaired();
        let both = here.clone().merge(new);
        if both == here {
            return Ok((0, 0));
        }
        self.put(&Entry::Rewards, &both)?;
        let bytes = fs::metadata(self.unpacked(&Entry::Rewards)).map_or(0, |file| file.len());
        Ok((1, bytes))
    }

    fn tasks(&mut self) -> Result<Taken> {
        let new: Option<Vec<Task>> = self.arrived(&Entry::Tasks)?;
        new.map_or(Ok((0, 0)), |new| self.merge_list(&Entry::Tasks, new, |_, _| None))
    }

    fn reading(&mut self) -> Result<Taken> {
        let new: Option<Vec<ReadingItem>> = self.arrived(&Entry::Reading)?;
        new.map_or(Ok((0, 0)), |new| self.merge_list(&Entry::Reading, new, |_, _| None))
    }

    /// Of each day the higher number counts.
    fn habits(&mut self) -> Result<Taken> {
        let new: Option<Vec<Habit>> = self.arrived(&Entry::Habits)?;
        let merge = |here: &Habit, new: &Habit| {
            let mut both = here.clone();
            for (day, count) in &new.log {
                let known = both.log.entry(day.clone()).or_default();
                *known = (*known).max(*count);
            }
            (both != *here).then_some(both)
        };
        new.map_or(Ok((0, 0)), |new| self.merge_list(&Entry::Habits, new, merge))
    }

    fn reminders(&mut self) -> Result<Taken> {
        let Some(mut new) = self.arrived::<Vec<Reminder>>(&Entry::Reminders)? else {
            return Ok((0, 0));
        };
        // What was due while the backup lay around does not ring now.
        collect_due(&mut new, self.here.now_local, self.here.now_ms);
        self.merge_list(&Entry::Reminders, new, |_, _| None)
    }

    /// `merge` returns what to store when an entry is on both sides, `None` when it stays as it is.
    fn merge_list<T: Item>(&mut self, entry: &Entry, new: Vec<T>, merge: impl Fn(&T, &T) -> Option<T>) -> Result<Taken> {
        let bytes = fs::metadata(self.unpacked(entry)).map_or(0, |file| file.len());
        let count = new.len();
        if self.replace {
            self.put(entry, &new)?;
            return Ok((count, bytes));
        }
        let mut all: Vec<T> = self.present_list(entry)?;
        let known: HashMap<String, usize> = all.iter().enumerate().map(|(at, item)| (item.id().to_owned(), at)).collect();
        let mut kept = 0;
        for item in new {
            match known.get(item.id()) {
                None => all.push(item),
                Some(&at) => match merge(&all[at], &item) {
                    Some(merged) => all[at] = merged,
                    None => kept += 1,
                },
            }
        }
        self.notes.count(NoteId::Kept, kept);
        if kept == count {
            return Ok((0, 0));
        }
        self.put(entry, &all)?;
        Ok((count - kept, bytes))
    }

    /// Like `Collection::open`, which leaves out what it cannot use. The file itself goes into `old`.
    fn present_list<T: Item>(&self, entry: &Entry) -> Result<Vec<T>> {
        let stored: Vec<Value> = self.present(entry)?.unwrap_or_default();
        let items = stored.into_iter().filter_map(|value| serde_json::from_value(value).ok());
        Ok(items.filter(|item: &T| item.validate().is_ok()).collect())
    }

    fn boards(&mut self) -> Result<()> {
        let arrivals = self.arrivals("boards");
        let waiting: Option<Vec<BoardImage>> = self.arrived(&Entry::Inbox)?;
        let mut present: BTreeSet<String> = BTreeSet::new();
        for (name, _) in files(&self.places.data.join("boards")) {
            if let Parsed::Entry(Entry::Board(id)) = parse(&format!("boards/{}", name.trim_end_matches(".bak"))) {
                present.insert(id);
            }
        }
        if self.replace {
            self.clear("boards")?;
            present.clear();
        }
        let mut taken = (0, 0);
        let mut wanted = BTreeSet::new();
        for (entry, size) in arrivals {
            let Entry::Board(id) = &entry else { continue };
            let Some(mut doc) = self.arrived::<BoardDoc>(&entry)? else {
                continue;
            };
            doc.info.created_at = doc.info.created_at.min(self.here.now_ms);
            doc.info.updated_at = doc.info.updated_at.min(self.here.now_ms);
            if present.contains(id) {
                let known: Option<BoardInfo> = self.present(&entry)?;
                if known.is_some_and(|known| known.updated_at >= doc.info.updated_at) {
                    self.notes.count(NoteId::Kept, 1);
                    continue;
                }
            } else if present.len() >= MAX_BOARDS {
                self.notes.count(NoteId::Damaged, 1);
                continue;
            }
            wanted.extend(doc.pictures().map(str::to_owned));
            self.put(&entry, &doc)?;
            present.insert(id.clone());
            taken = (taken.0 + 1, taken.1 + size);
        }
        if let Some(new) = waiting {
            let mut all: Vec<BoardImage> = if self.replace {
                Vec::new()
            } else {
                self.present(&Entry::Inbox)?.unwrap_or_default()
            };
            let before = all.len();
            for image in new {
                if all.len() < MAX_INBOX && !all.iter().any(|known| known.file == image.file) {
                    wanted.insert(image.file.clone());
                    all.push(image);
                }
            }
            if all.len() > before || self.replace {
                self.put(&Entry::Inbox, &all)?;
            }
            // Without a board these are what was taken over.
            if taken.0 == 0 {
                taken.0 = all.len() - before;
            }
        }
        taken.1 += self.board_pictures(&wanted)?;
        self.took(BackupPart::Boards, taken);
        Ok(())
    }

    /// Takes the pictures the new boards show. Returns their size.
    fn board_pictures(&mut self, wanted: &BTreeSet<String>) -> Result<u64> {
        let present: HashMap<String, u64> = files(&self.places.data.join("boards/images")).into_iter().collect();
        let mut count = present.len();
        let mut bytes = 0;
        for file in wanted {
            let entry = Entry::Picture(file.clone());
            let size = fs::metadata(self.unpacked(&entry)).ok().map(|file| file.len());
            match (size, present.get(file)) {
                // The names are random, so the same name is the same picture, unless one was cut off.
                (Some(size), Some(known)) if !self.replace || size == *known => {}
                (None, Some(_)) => {}
                (Some(size), known) if known.is_some() || count < MAX_PICTURES => {
                    self.take(&entry)?;
                    count += usize::from(known.is_none());
                    bytes += size;
                }
                _ => self.notes.count(NoteId::Pictures, 1),
            }
        }
        Ok(bytes)
    }

    fn widgets(&mut self) -> Result<()> {
        let mut present: BTreeSet<String> = BTreeSet::new();
        for (name, _) in files(&self.places.data.join("widgets")) {
            if let Parsed::Entry(Entry::Widget(id)) = parse(&format!("widgets/{}", name.to_ascii_lowercase().trim_end_matches(".bak"))) {
                present.insert(id);
            }
        }
        let arrivals = self.arrivals("widgets");
        if self.replace {
            self.clear("widgets")?;
            present.clear();
        }
        let mut taken = (0, 0);
        for (entry, size) in &arrivals {
            let Entry::Widget(id) = entry else { continue };
            if present.contains(id) {
                self.notes.count(NoteId::Kept, 1);
                continue;
            }
            if present.len() >= SLOTS as usize {
                self.notes.count(NoteId::Damaged, 1);
                continue;
            }
            self.take(entry)?;
            let data = Entry::WidgetData(id.clone());
            if arrivals.iter().any(|(entry, _)| *entry == data) {
                self.take(&data)?;
            } else {
                // Left over from a widget whose package was deleted by hand.
                self.take_away(&data.name())?;
            }
            present.insert(id.clone());
            taken = (taken.0 + 1, taken.1 + size);
        }
        self.took(BackupPart::Widgets, taken);
        Ok(())
    }
}

fn read(path: &Path) -> Result<Option<Vec<u8>>> {
    match retry(|| fs::read(path)) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

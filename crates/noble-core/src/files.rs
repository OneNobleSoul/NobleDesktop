//! Index of file names for the search in the palette.
//!
//! A scan lists folders and keeps names, sizes and dates in memory. No file is ever opened, so
//! placeholders of a cloud storage are not downloaded.

use std::cmp::Reverse;
use std::collections::VecDeque;
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::UNIX_EPOCH;

use memchr::memmem::Finder;
use serde::{Deserialize, Serialize};

/// Words of a query beyond this number are ignored. Every word needs one bit of a byte.
const MAX_WORDS: usize = 8;

#[rustfmt::skip]
const IMAGES: &[&str] = &[
    "png", "jpg", "jpeg", "jfif", "gif", "webp", "avif", "heic", "heif", "bmp", "tif", "tiff", "svg", "ico", "psd", "psb", "ai",
    "xcf", "kra", "dng", "cr2", "cr3", "nef", "arw", "orf", "raf", "rw2",
];
#[rustfmt::skip]
const VIDEOS: &[&str] = &["mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "flv", "mpg", "mpeg", "mts", "m2ts", "3gp", "ogv"];
#[rustfmt::skip]
const SOUNDS: &[&str] = &["mp3", "wav", "flac", "ogg", "oga", "opus", "m4a", "m4b", "aac", "wma", "aif", "aiff", "mid", "midi"];
#[rustfmt::skip]
const DOCUMENTS: &[&str] = &[
    "pdf", "doc", "docx", "docm", "dot", "dotx", "odt", "rtf", "txt", "md", "tex", "pages", "xls", "xlsx", "xlsm", "xlsb", "ods",
    "csv", "tsv", "numbers", "ppt", "pptx", "pptm", "pps", "ppsx", "odp", "key", "epub", "mobi", "azw3", "xps", "one", "eml", "msg",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum FileKind {
    Folder,
    Image,
    Video,
    Audio,
    Document,
    #[default]
    Other,
}

impl FileKind {
    /// Kind of a file by its extension.
    pub fn of(name: &str) -> Self {
        let Some((_, extension)) = name.rsplit_once('.') else {
            return Self::Other;
        };
        let among = |list: &[&str]| list.iter().any(|known| known.eq_ignore_ascii_case(extension));
        match () {
            _ if among(IMAGES) => Self::Image,
            _ if among(VIDEOS) => Self::Video,
            _ if among(SOUNDS) => Self::Audio,
            _ if among(DOCUMENTS) => Self::Document,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileHit {
    pub name: String,
    pub path: PathBuf,
    pub kind: FileKind,
    pub size: u64,
    pub modified_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FileIndexState {
    pub ready: bool,
    pub scanning: bool,
    /// The index is full, so some files are missing.
    pub full: bool,
    pub count: usize,
    pub scanned_at: i64,
    /// Folders of the running scan, afterwards those that could be read.
    pub folders: Vec<PathBuf>,
}

// Scan --------------------------------------------------------------------------

/// Enough for the files of a person, and at most about 80 MB of memory.
struct Limits {
    entries: usize,
    /// Bytes of all names together.
    text: usize,
    depth: u16,
}

const LIMITS: Limits = Limits {
    entries: 500_000,
    text: 24 << 20,
    depth: 32,
};

/// Lists everything below the folders. Returns `None` when `cancel` was set.
///
/// Links and junctions are not followed. Outer folders come first, so a full index only misses
/// what lies deep down. Folders that cannot be read are left out of [`Index::folders`].
pub fn scan(folders: &[PathBuf], cancel: &AtomicBool) -> Option<Index> {
    scan_with(folders, cancel, &LIMITS)
}

fn scan_with(folders: &[PathBuf], cancel: &AtomicBool, limits: &Limits) -> Option<Index> {
    let mut index = Index::default();
    let mut open = VecDeque::new();
    for folder in folders {
        // Collecting the components drops a trailing separator.
        let folder: PathBuf = folder.components().collect();
        if index.is_root(&folder) || !folder.is_absolute() || fs::read_dir(&folder).is_err() {
            continue;
        }
        let Some(name) = folder.to_str() else { continue };
        let modified = fs::metadata(&folder).map_or(0, |info| seconds(&info));
        open.push_back((index.add(name, None, FileKind::Folder, 0, modified), 0));
        index.folders.push(folder);
    }
    while let Some((parent, depth)) = open.pop_front() {
        let path = index.path(parent);
        let Ok(entries) = fs::read_dir(&path) else { continue };
        let on_drive = path.file_name().is_none();
        let mut is_project = false;
        let mut subfolders = Vec::new();
        // A lost network drive reports the same error again and again.
        for entry in entries.map_while(Result::ok) {
            if cancel.load(Relaxed) {
                return None;
            }
            let (Ok(info), Ok(name)) = (entry.metadata(), entry.file_name().into_string()) else {
                continue;
            };
            is_project |= marks_project(&name);
            if info.is_symlink() || is_hidden(&name, &info) {
                continue;
            }
            if info.is_dir() {
                subfolders.push((name, info));
            } else if index.has_room(&name, limits) {
                index.add(&name, Some(parent), FileKind::of(&name), info.len(), seconds(&info));
            }
        }
        for (name, info) in subfolders {
            // A chosen folder inside of another one is listed on its own.
            if is_noise(&name, is_project, on_drive) || (index.folders.len() > 1 && index.is_root(&path.join(&name))) {
                continue;
            }
            if index.has_room(&name, limits) {
                let folder = index.add(&name, Some(parent), FileKind::Folder, 0, seconds(&info));
                if depth < limits.depth && !is_remote(&info) {
                    open.push_back((folder, depth + 1));
                }
            }
        }
        if index.full {
            break;
        }
    }
    index.entries.shrink_to_fit();
    index.names.shrink_to_fit();
    index.keys.shrink_to_fit();
    Some(index)
}

fn seconds(info: &Metadata) -> u32 {
    let since = info.modified().ok().and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    since.map_or(0, |since| since.as_secs().try_into().unwrap_or(u32::MAX))
}

/// What Explorer does not show either. A folder with its own icon can carry the system attribute.
#[cfg(windows)]
pub fn is_hidden(_name: &str, info: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN: u32 = 0x2;
    const SYSTEM: u32 = 0x4;
    let attributes = info.file_attributes();
    attributes & HIDDEN != 0 || (attributes & SYSTEM != 0 && !info.is_dir())
}

#[cfg(not(windows))]
pub fn is_hidden(name: &str, _info: &Metadata) -> bool {
    name.starts_with('.')
}

/// The contents of this folder only exist in the cloud. Listing it would fetch them.
fn is_remote(info: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x4_0000;
        info.file_attributes() & FILE_ATTRIBUTE_RECALL_ON_OPEN != 0
    }
    #[cfg(not(windows))]
    {
        let _ = info;
        false
    }
}

/// Folders full of files that programs write for themselves.
fn is_noise(name: &str, in_project: bool, on_drive: bool) -> bool {
    const ALWAYS: &[&str] = &[
        "node_modules",
        "AppData",
        "__pycache__",
        "$RECYCLE.BIN",
        "System Volume Information",
    ];
    const IN_PROJECT: &[&str] = &["target", "build", "dist", "out", "bin", "obj", "vendor", "venv", "coverage"];
    const ON_DRIVE: &[&str] = &[
        "Windows",
        "Windows.old",
        "Program Files",
        "Program Files (x86)",
        "ProgramData",
        "Recovery",
        "PerfLogs",
    ];
    let among = |list: &[&str]| list.iter().any(|known| known.eq_ignore_ascii_case(name));
    name.starts_with('.') || among(ALWAYS) || (in_project && among(IN_PROJECT)) || (on_drive && among(ON_DRIVE))
}

/// Folders called "build" are only build output next to one of these.
fn marks_project(name: &str) -> bool {
    #[rustfmt::skip]
    const FILES: &[&str] = &[
        ".git", "package.json", "Cargo.toml", "CMakeLists.txt", "Makefile", "pom.xml", "build.gradle", "build.gradle.kts",
        "pyproject.toml", "setup.py", "go.mod", "composer.json",
    ];
    const EXTENSIONS: &[&str] = &["sln", "slnx", "csproj", "vcxproj", "fsproj", "uproject"];
    FILES.contains(&name) || name.rsplit_once('.').is_some_and(|(_, extension)| EXTENSIONS.contains(&extension))
}

// Index -------------------------------------------------------------------------

/// Names of files and folders, packed tightly.
#[derive(Debug, Default)]
pub struct Index {
    entries: Vec<Entry>,
    /// All names in a row. A chosen folder has its whole path here.
    names: String,
    /// All names the way the search compares them, see [`fold`], each followed by a line break.
    keys: String,
    folders: Vec<PathBuf>,
    full: bool,
}

#[derive(Debug)]
struct Entry {
    size: u64,
    /// Seconds since 1970.
    modified: u32,
    /// Start in `names`.
    name: u32,
    /// Start in `keys`.
    key: u32,
    /// Position of the folder around it, always smaller than the own one. A chosen folder points
    /// to itself.
    parent: u32,
    kind: FileKind,
}

impl Index {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// True when files are missing because there was no more room.
    pub fn is_full(&self) -> bool {
        self.full
    }

    /// The chosen folders that could be read.
    pub fn folders(&self) -> &[PathBuf] {
        &self.folders
    }

    fn is_root(&self, folder: &Path) -> bool {
        self.folders.iter().any(|root| {
            if cfg!(windows) {
                root.as_os_str().eq_ignore_ascii_case(folder)
            } else {
                root == folder
            }
        })
    }

    fn has_room(&mut self, name: &str, limits: &Limits) -> bool {
        self.full |= self.entries.len() >= limits.entries || self.names.len() + name.len() > limits.text;
        !self.full
    }

    fn add(&mut self, name: &str, parent: Option<usize>, kind: FileKind, size: u64, modified: u32) -> usize {
        let at = self.entries.len();
        self.entries.push(Entry {
            size,
            modified,
            name: self.names.len() as u32,
            key: self.keys.len() as u32,
            parent: parent.unwrap_or(at) as u32,
            kind,
        });
        self.names.push_str(name);
        fold(last_name(name), &mut self.keys);
        self.keys.push('\n');
        at
    }

    fn name(&self, at: usize) -> &str {
        let end = self.entries.get(at + 1).map_or(self.names.len(), |next| next.name as usize);
        &self.names[self.entries[at].name as usize..end]
    }

    fn key(&self, at: usize) -> &[u8] {
        let end = self.entries.get(at + 1).map_or(self.keys.len(), |next| next.key as usize);
        &self.keys.as_bytes()[self.entries[at].key as usize..end - 1]
    }

    fn path(&self, mut at: usize) -> PathBuf {
        let mut steps = vec![self.name(at)];
        while self.entries[at].parent as usize != at {
            at = self.entries[at].parent as usize;
            steps.push(self.name(at));
        }
        steps.into_iter().rev().collect()
    }

    /// The best matches first. Every word has to appear in the name or in a folder around it, and
    /// at least one of them in the name. `now` is in milliseconds since 1970.
    pub fn search(&self, query: &str, kind: Option<FileKind>, limit: usize, now: i64) -> Vec<FileHit> {
        let mut phrase = String::new();
        fold(query, &mut phrase);
        let phrase = phrase.trim_end();
        let words: Vec<&str> = phrase.split(' ').filter(|word| !word.is_empty()).take(MAX_WORDS).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let in_name = self.matches(&words);
        let all = ((1u16 << words.len()) - 1) as u8;
        // The words of the own name and of all folders around it.
        let mut around = if words.len() > 1 { vec![0; self.len()] } else { Vec::new() };
        let mut hits = Vec::new();
        for (at, own) in in_name.iter().enumerate() {
            let mut found = *own;
            if words.len() > 1 {
                found |= around[self.entries[at].parent as usize];
                around[at] = found;
            }
            if *own != 0 && found == all && kind.is_none_or(|kind| kind == self.entries[at].kind) {
                hits.push((self.rank(at, phrase.as_bytes(), &words, *own == all, now), at));
            }
        }
        if hits.len() > limit {
            hits.select_nth_unstable(limit);
            hits.truncate(limit);
        }
        hits.sort_unstable();
        hits.into_iter().map(|(_, at)| self.hit(at)).collect()
    }

    /// One byte per entry with a bit for every word its name contains.
    fn matches(&self, words: &[&str]) -> Vec<u8> {
        let mut found = vec![0; self.len()];
        for (bit, word) in words.iter().enumerate() {
            let finder = Finder::new(word);
            let (mut entry, mut from) = (0, 0);
            while let Some(position) = finder.find(&self.keys.as_bytes()[from..]) {
                entry = self.entry_at(from + position, entry);
                found[entry] |= 1 << bit;
                let Some(next) = self.entries.get(entry + 1) else { break };
                from = next.key as usize;
                entry += 1;
            }
        }
        found
    }

    /// The entry whose key covers this position. `from` lies before it.
    fn entry_at(&self, position: usize, from: usize) -> usize {
        let later = &self.entries[from + 1..];
        let is_before = |entry: &Entry| entry.key as usize <= position;
        // Hits of a common word are close to each other.
        let near = later.iter().take(8).position(|entry| !is_before(entry));
        from + near.unwrap_or_else(|| later.partition_point(is_before))
    }

    fn rank(&self, at: usize, phrase: &[u8], words: &[&str], all_in_name: bool, now: i64) -> Rank {
        let entry = &self.entries[at];
        let key = self.key(at);
        let is_file = entry.kind != FileKind::Folder;
        let dot = key.iter().rposition(|c| *c == b'.').filter(|dot| is_file && *dot > 0);
        let stem = &key[..dot.unwrap_or(key.len())];
        let closeness = if key == phrase || stem == phrase {
            Closeness::Exact
        } else if key.starts_with(phrase) {
            Closeness::StartOfName
        } else {
            match find(key, phrase) {
                Some(Place::StartOfWord) => Closeness::StartOfWord,
                Some(Place::Inside) => Closeness::Inside,
                None if !all_in_name => Closeness::WithFolder,
                None if words.iter().all(|w| find(key, w.as_bytes()) == Some(Place::StartOfWord)) => Closeness::AllWords,
                None => Closeness::AllParts,
            }
        };
        let days = (now / 1000 - i64::from(entry.modified)) / 86_400;
        let age = [1, 7, 30, 90, 365, 1095].iter().filter(|limit| days >= **limit).count();
        let extra = (stem.len().saturating_sub(phrase.len()) / 8).min(5);
        Rank {
            closeness,
            distance: age + extra,
            is_file,
            modified: Reverse(entry.modified),
            length: key.len(),
        }
    }

    fn hit(&self, at: usize) -> FileHit {
        let entry = &self.entries[at];
        FileHit {
            name: last_name(self.name(at)).to_owned(),
            path: self.path(at),
            kind: entry.kind,
            size: entry.size,
            modified_at: i64::from(entry.modified) * 1000,
        }
    }
}

/// Order of the results, the smallest comes first.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    closeness: Closeness,
    /// Grows with the age and with the letters nobody asked for.
    distance: usize,
    is_file: bool,
    modified: Reverse<u32>,
    length: usize,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Closeness {
    Exact,
    StartOfName,
    StartOfWord,
    Inside,
    /// Not next to each other, but each at the start of a word.
    AllWords,
    AllParts,
    WithFolder,
}

#[derive(Debug, PartialEq)]
enum Place {
    StartOfWord,
    Inside,
}

/// The best place of `word`. Names are short, so a plain loop beats a prepared search.
fn find(key: &[u8], word: &[u8]) -> Option<Place> {
    let mut place = None;
    for at in 0..=key.len().checked_sub(word.len())? {
        if key[at] == word[0] && key[at..].starts_with(word) {
            if starts_word(key, at) {
                return Some(Place::StartOfWord);
            }
            place = Some(Place::Inside);
        }
    }
    place
}

fn starts_word(key: &[u8], at: usize) -> bool {
    let is_letter = |c: u8| c.is_ascii_alphanumeric() || !c.is_ascii();
    at == 0 || !is_letter(key[at - 1]) || key[at - 1].is_ascii_digit() != key[at].is_ascii_digit()
}

/// A drive like `D:\` has no last part and keeps its whole name.
fn last_name(path: &str) -> &str {
    Path::new(path).file_name().and_then(|name| name.to_str()).unwrap_or(path)
}

/// Writes a text the way the search compares it: small letters without accents, "ä" as "ae" and
/// "ß" as "ss", and one space for every group of spaces, `_` and `-`.
fn fold(text: &str, out: &mut String) {
    let start = out.len();
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'a'..='z' | '0'..='9' | '.' => out.push(c),
            _ if matches!(c, '_' | '-') || c.is_whitespace() || c.is_control() => {
                if out.len() > start && !out.ends_with(' ') {
                    out.push(' ');
                }
            }
            // macOS stores "ä" as "a" and a separate accent.
            '\u{308}' if out[start..].ends_with(['a', 'o', 'u']) => out.push('e'),
            '\u{300}'..='\u{36f}' => {}
            'ä' | 'æ' => out.push_str("ae"),
            'ö' | 'œ' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            'à' | 'á' | 'â' | 'ã' | 'å' | 'ą' => out.push('a'),
            'ç' | 'ć' | 'č' => out.push('c'),
            'è' | 'é' | 'ê' | 'ë' | 'ę' | 'ě' => out.push('e'),
            'ğ' => out.push('g'),
            'ì' | 'í' | 'î' | 'ï' | 'ı' => out.push('i'),
            'ł' => out.push('l'),
            'ñ' | 'ń' | 'ň' => out.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ø' | 'ő' => out.push('o'),
            'ř' => out.push('r'),
            'ś' | 'š' | 'ş' => out.push('s'),
            'ù' | 'ú' | 'û' | 'ů' | 'ű' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'ź' | 'ż' | 'ž' => out.push('z'),
            _ => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    const DAY: i64 = 86_400_000;
    const NOW: i64 = 20_000 * DAY;

    /// Builds an index from paths and their age in days. Folders end with a slash and come first.
    fn index(files: &[(&str, i64)]) -> Index {
        let mut index = Index::default();
        let mut folders = vec![("/home".to_owned(), index.add("/home", None, FileKind::Folder, 0, 0))];
        for (path, days) in files {
            let is_folder = path.ends_with('/');
            let path = format!("/home/{}", path.trim_end_matches('/'));
            let (parent, name) = path.rsplit_once('/').unwrap();
            let parent = folders.iter().find(|(known, _)| known == parent).expect("folders come first").1;
            let kind = if is_folder { FileKind::Folder } else { FileKind::of(name) };
            let at = index.add(name, Some(parent), kind, 7, ((NOW - days * DAY) / 1000) as u32);
            if is_folder {
                folders.push((path, at));
            }
        }
        index
    }

    fn names(index: &Index, query: &str) -> Vec<String> {
        index.search(query, None, 50, NOW).into_iter().map(|hit| hit.name).collect()
    }

    fn put(dir: &TempDir, path: &str) {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "123").unwrap();
    }

    /// Everything a scan found, as paths below the folder.
    fn found(dir: &TempDir, index: &Index) -> Vec<String> {
        let mut all: Vec<String> = (0..index.len())
            .filter_map(|at| Some(index.path(at).strip_prefix(dir.path()).ok()?.to_str()?.replace('\\', "/")))
            .filter(|path| !path.is_empty())
            .collect();
        all.sort();
        all
    }

    fn scan_all(folders: &[PathBuf]) -> Index {
        scan(folders, &AtomicBool::new(false)).unwrap()
    }

    #[test]
    fn closer_matches_come_first() {
        let index = index(&[
            ("bericht/", 400),
            ("bericht/anlage.pdf", 0),
            ("Jahresbericht.pdf", 0),
            ("Mein Bericht.pdf", 0),
            ("Berichtsheft.pdf", 0),
            ("Bericht.pdf", 900),
        ]);
        assert_eq!(
            names(&index, "bericht"),
            [
                "bericht",
                "Bericht.pdf",
                "Berichtsheft.pdf",
                "Mein Bericht.pdf",
                "Jahresbericht.pdf"
            ]
        );
        assert_eq!(names(&index, "bericht.pdf")[0], "Bericht.pdf");
    }

    #[test]
    fn newer_and_shorter_names_come_first_and_folders_before_files() {
        let index = index(&[
            ("Plan b.txt", 200),
            ("Plan c.txt", 2),
            ("Plan a/", 200),
            ("Plan d mit einem sehr langen Namen dahinter.txt", 2),
            ("Plan e.txt", 5000),
        ]);
        assert_eq!(
            names(&index, "plan"),
            [
                "Plan c.txt",
                "Plan a",
                "Plan b.txt",
                "Plan d mit einem sehr langen Namen dahinter.txt",
                "Plan e.txt"
            ]
        );
    }

    #[test]
    fn umlauts_and_accents_can_be_typed_in_several_ways() {
        let index = index(&[
            ("Münchner Straße.txt", 1),
            ("Muenchen Plan.txt", 1),
            // A separate accent, as macOS writes it.
            ("U\u{308}bersicht.txt", 1),
            ("Café.txt", 1),
        ]);
        for query in ["münch", "muench", "MÜNCH"] {
            assert_eq!(names(&index, query).len(), 2, "{query}");
        }
        for query in ["straße", "strasse", "STRASSE", "münchner strasse"] {
            assert_eq!(names(&index, query), ["Münchner Straße.txt"], "{query}");
        }
        for query in ["übersicht", "uebersicht", "u\u{308}ber"] {
            assert_eq!(names(&index, query), ["U\u{308}bersicht.txt"], "{query}");
        }
        assert_eq!(names(&index, "cafe"), ["Café.txt"]);
        assert_eq!(names(&index, "café"), ["Café.txt"]);
    }

    #[test]
    fn words_may_be_spread_over_name_and_folders() {
        let index = index(&[
            ("Kunden/", 1),
            ("Kunden/Meier/", 1),
            ("Kunden/Meier/Rechnung_2024-03.pdf", 1),
            ("Rechnung Meier 2024.pdf", 1),
            ("Rechnung 2023.pdf", 1),
        ]);
        assert_eq!(names(&index, "rechnung 2024"), ["Rechnung_2024-03.pdf", "Rechnung Meier 2024.pdf"]);
        assert_eq!(names(&index, "2024 rechnung"), ["Rechnung_2024-03.pdf", "Rechnung Meier 2024.pdf"]);
        assert_eq!(names(&index, "meier rechnung"), ["Rechnung Meier 2024.pdf", "Rechnung_2024-03.pdf"]);
        assert_eq!(names(&index, "pdf 2023"), ["Rechnung 2023.pdf"]);
        // The folder alone does not bring up everything inside.
        assert_eq!(names(&index, "kunden"), ["Kunden"]);
        assert_eq!(names(&index, "kunden meier"), ["Meier"]);
        assert!(names(&index, "rechnung müller").is_empty());
    }

    #[test]
    fn strange_queries_do_no_harm() {
        let index = index(&[("a-b_c.txt", 1), ("日本語.txt", 1), ("___", 1), (".env", 1)]);
        for query in ["", "   ", "-", "_ -", "\n", "\0"] {
            assert!(names(&index, query).is_empty(), "{query:?}");
        }
        for query in ["a b", "a_b c", "A-B", " b  c ", "a\nb"] {
            assert_eq!(names(&index, query), ["a-b_c.txt"], "{query:?}");
        }
        assert_eq!(names(&index, "日本"), ["日本語.txt"]);
        assert_eq!(names(&index, ".env"), [".env"]);
        assert!(names(&index, &"q ".repeat(5000)).is_empty());
        assert!(index.search("a", None, 0, NOW).is_empty());
        assert!(Index::default().search("a", None, 5, NOW).is_empty());
    }

    #[test]
    fn filters_by_kind_before_the_limit() {
        let index = index(&[
            ("x1.txt", 0),
            ("x2.txt", 0),
            ("x/", 9),
            ("x3.JPG", 900),
            ("x4.Mp3", 900),
            ("x5.exe", 900),
        ]);
        let first = |kind| index.search("x", Some(kind), 1, NOW).remove(0).name;
        assert_eq!(first(FileKind::Folder), "x");
        assert_eq!(first(FileKind::Image), "x3.JPG");
        assert_eq!(first(FileKind::Audio), "x4.Mp3");
        assert_eq!(first(FileKind::Other), "x5.exe");
        assert!(index.search("x", Some(FileKind::Video), 9, NOW).is_empty());
        assert_eq!(index.search("x", None, 3, NOW).len(), 3);
    }

    #[test]
    fn hits_have_all_facts() {
        let index = index(&[("Musik/", 1), ("Musik/Mein Lied.wav", 3)]);
        let hit = index.search("lied", None, 5, NOW).remove(0);
        let path = Path::new("/home").join("Musik").join("Mein Lied.wav");
        assert_eq!(
            serde_json::to_value(hit).unwrap(),
            serde_json::json!({
                "name": "Mein Lied.wav", "path": path,
                "kind": "audio", "size": 7, "modifiedAt": NOW - 3 * DAY
            })
        );
        assert_eq!(names(&index, "home"), ["home"]);
    }

    #[test]
    fn skips_what_nobody_searches_for() {
        let dir = tempfile::tempdir().unwrap();
        for path in [
            "Fotos/Urlaub.jpg",
            "build/Bauplan.pdf",
            "app/package.json",
            "app/src/main.ts",
            "app/dist/main.js",
            "app/node_modules/x/index.js",
            "tool/.git/config",
            "tool/target/debug/tool",
            "AppData/Local/cache",
            ".venv/lib/x.py",
        ] {
            put(&dir, path);
        }
        let index = scan_all(&[dir.path().to_owned()]);
        assert_eq!(
            found(&dir, &index),
            [
                "Fotos",
                "Fotos/Urlaub.jpg",
                "app",
                "app/package.json",
                "app/src",
                "app/src/main.ts",
                "build",
                "build/Bauplan.pdf",
                "tool"
            ]
        );
        assert!(!index.is_full());
        let hit = index.search("urlaub", None, 5, NOW).remove(0);
        assert_eq!((hit.path, hit.size), (dir.path().join("Fotos").join("Urlaub.jpg"), 3));
        assert!(hit.modified_at > NOW, "the date comes from the disk");
        assert!(is_noise("Windows", false, true) && !is_noise("Windows", false, false));
    }

    #[test]
    fn nested_and_missing_folders_are_listed_once_or_not_at_all() {
        let dir = tempfile::tempdir().unwrap();
        put(&dir, "a/b/c.txt");
        put(&dir, "AppData/chosen.txt");
        let at = |path: &str| dir.path().join(path);
        let folders = [
            at("a/b"),
            at(""),
            at("a/b/"),
            at("AppData"),
            at("missing"),
            at("a/b/c.txt"),
            PathBuf::from("a"),
        ];
        let index = scan_all(&folders);
        assert_eq!(index.folders(), [at("a/b"), dir.path().to_owned(), at("AppData")]);
        assert_eq!(found(&dir, &index), ["AppData", "AppData/chosen.txt", "a", "a/b", "a/b/c.txt"]);
        assert!(scan_all(&[]).is_empty());
    }

    #[test]
    fn stops_at_its_limits_and_keeps_the_outer_folders() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..20 {
            put(&dir, &format!("deep/{i}/{i}.txt"));
        }
        put(&dir, "outer.txt");
        let limits = |entries, text, depth| Limits { entries, text, depth };
        let scan = |limits| scan_with(&[dir.path().to_owned()], &AtomicBool::new(false), &limits).unwrap();

        let few = scan(limits(5, 1 << 20, 9));
        assert_eq!((few.len(), few.is_full()), (5, true));
        assert_eq!(names(&few, "outer"), ["outer.txt"]);

        let short = scan(limits(100, dir.path().as_os_str().len() + 20, 9));
        assert!(short.is_full() && short.names.len() <= dir.path().as_os_str().len() + 20);

        let flat = scan(limits(100, 1 << 20, 1));
        assert_eq!((flat.len(), flat.is_full()), (1 + 2 + 20, false));
    }

    #[test]
    fn can_be_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        put(&dir, "a.txt");
        assert!(scan(&[dir.path().to_owned()], &AtomicBool::new(true)).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn links_are_not_followed() {
        use std::os::unix::fs::symlink;
        let (dir, outside) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        put(&outside, "secret.txt");
        put(&dir, "a/x.txt");
        symlink(outside.path(), dir.path().join("link")).unwrap();
        symlink(outside.path().join("secret.txt"), dir.path().join("file")).unwrap();
        symlink(dir.path(), dir.path().join("a/loop")).unwrap();
        assert_eq!(found(&dir, &scan_all(&[dir.path().to_owned()])), ["a", "a/x.txt"]);
    }

    #[test]
    fn searches_300_000_names_in_a_few_milliseconds() {
        let words = [
            "Rechnung",
            "Urlaub",
            "Entwurf",
            "Protokoll",
            "Bild",
            "Vertrag",
            "Mitschrift",
            "Notizen",
        ];
        let endings = ["pdf", "jpg", "docx", "mp3", "txt"];
        let mut index = Index::default();
        let root = index.add("/home", None, FileKind::Folder, 0, 0);
        let folders: Vec<_> = (0..3000)
            .map(|i| index.add(&format!("{} {i}", words[i % 8]), Some(root), FileKind::Folder, 0, 0))
            .collect();
        for i in index.len()..300_000 {
            let name = format!("{} {}_{i}.{}", words[i % 8], words[i / 8 % 8], endings[i % 5]);
            index.add(&name, Some(folders[i % 3000]), FileKind::of(&name), 1, i as u32);
        }
        index.add("Größenliste für Meier.xlsx", Some(folders[7]), FileKind::Document, 1, 1);

        for (query, expected) in [
            ("größenliste", 1),
            ("liste meier notizen", 1),
            ("gibt es nicht", 0),
            ("vertrag", 20),
            ("rechnung 2999", 20),
            ("e", 20),
        ] {
            let mut best = std::time::Duration::MAX;
            for _ in 0..5 {
                let start = std::time::Instant::now();
                assert_eq!(index.search(query, None, 20, NOW).len(), expected, "{query}");
                best = best.min(start.elapsed());
            }
            println!("{query}: {best:?}");
            // Tests without optimisation only check the results.
            assert!(cfg!(debug_assertions) || best.as_millis() < 25, "{query} took {best:?}");
        }
    }
}

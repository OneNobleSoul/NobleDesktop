//! The clipboard history: what is recorded, how it is classified and when it is forgotten.
//!
//! Entries are kept in the order they were copied and not sorted by time, so a wrong clock cannot
//! mix them up. The caller stores [`ClipHistory::entries`] and deletes the image files whose names
//! are returned when entries go away.

use crate::guard::find_process;
use crate::model::{ClipEntry, ClipKind, ClipboardSettings};
use crate::sanitize::{is_id, is_web_url};
use crate::store::new_id;
use std::collections::HashSet;

/// Longer texts are not recorded.
pub const MAX_TEXT_BYTES: usize = 1024 * 1024;
const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// Programs of Windows expect `\r\n` in the clipboard.
pub fn with_windows_breaks(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// Something that was just copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewClip {
    pub content: ClipContent,
    /// Process name or path of the program that owns the clipboard, empty when unknown.
    pub source_app: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipContent {
    Text(String),
    /// Full paths of copied files and folders.
    Files(Vec<String>),
    /// A picture the caller has stored in the clipboard image folder. `file` is the plain file
    /// name. Built from a hash of the picture, it lets a second copy be recognised.
    Image {
        file: String,
        width: u32,
        height: u32,
    },
}

/// Newest entry first.
#[derive(Debug, Clone, Default)]
pub struct ClipHistory {
    entries: Vec<ClipEntry>,
}

impl ClipHistory {
    /// Takes over stored entries. Unusable ones are left out, above all those with an image name
    /// that points outside the image folder, because these files get deleted later.
    pub fn new(entries: Vec<ClipEntry>) -> Self {
        let mut history = Self::default();
        let mut ids = HashSet::new();
        let mut contents = HashSet::new();
        for mut entry in entries {
            let (is_files, text, image) = content_key(&entry);
            if !is_usable(&entry) || !contents.insert((is_files, text.to_owned(), image.to_owned())) {
                continue;
            }
            if !is_id(&entry.id) || ids.contains(&entry.id) {
                entry.id = new_id();
            }
            ids.insert(entry.id.clone());
            history.entries.push(entry);
        }
        history
    }

    pub fn entries(&self) -> &[ClipEntry] {
        &self.entries
    }

    pub fn get(&self, id: &str) -> Option<&ClipEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Whether an entry shows this image file. Files nobody uses can be deleted.
    pub fn uses_image(&self, file: &str) -> bool {
        !file.is_empty() && self.entries.iter().any(|entry| entry.image == file)
    }

    /// Records a copy and returns the id of its entry. Something that is already in the history
    /// moves to the top and keeps its id and pin.
    ///
    /// `None` means that it is not recorded. The caller then deletes the image file it stored,
    /// unless [`ClipHistory::uses_image`] says that an older entry shows the same picture.
    /// Call [`ClipHistory::prune`] afterwards to apply the limits.
    pub fn add(&mut self, clip: NewClip, settings: &ClipboardSettings, now_ms: i64) -> Option<String> {
        if is_excluded(&clip.source_app, settings) {
            return None;
        }
        let mut entry = to_entry(clip.content, settings)?;
        if !is_usable(&entry) {
            return None;
        }
        let known = self.entries.iter().position(|old| content_key(old) == content_key(&entry));
        match known.map(|index| self.entries.remove(index)) {
            Some(old) => {
                entry.id = old.id;
                entry.pinned = old.pinned;
            }
            None => entry.id = new_id(),
        }
        entry.source_app = clip.source_app;
        entry.created_at = now_ms;
        let id = entry.id.clone();
        self.entries.insert(0, entry);
        Some(id)
    }

    /// Entries that contain every word of the query in their text or source app, pinned ones first.
    pub fn list(&self, query: &str, limit: usize) -> Vec<&ClipEntry> {
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        let matches = |entry: &&ClipEntry| {
            if words.is_empty() {
                return true;
            }
            let text = entry.text.to_lowercase();
            let app = entry.source_app.to_lowercase();
            words.iter().all(|word| text.contains(word) || app.contains(word))
        };
        let pinned = self.entries.iter().filter(|entry| entry.pinned);
        let others = self.entries.iter().filter(|entry| !entry.pinned);
        pinned.chain(others).filter(matches).take(limit).collect()
    }

    /// Returns whether there is such an entry.
    pub fn pin(&mut self, id: &str, pinned: bool) -> bool {
        let entry = self.entries.iter_mut().find(|entry| entry.id == id);
        entry.map(|entry| entry.pinned = pinned).is_some()
    }

    /// Removes an entry and returns the names of image files that are no longer needed.
    #[must_use = "the image files have to be deleted"]
    pub fn delete(&mut self, id: &str) -> Vec<String> {
        self.keep(|entry| entry.id != id)
    }

    /// Removes everything, or everything that is not pinned. Returns like [`ClipHistory::delete`].
    #[must_use = "the image files have to be deleted"]
    pub fn clear(&mut self, keep_pinned: bool) -> Vec<String> {
        self.keep(|entry| keep_pinned && entry.pinned)
    }

    /// Applies the age and number limits. Pinned entries stay and do not count.
    /// Returns like [`ClipHistory::delete`].
    #[must_use = "the image files have to be deleted"]
    pub fn prune(&mut self, settings: &ClipboardSettings, now_ms: i64) -> Vec<String> {
        let max_age = i64::from(settings.retention_days) * DAY_MS;
        let mut room = settings.max_entries;
        self.keep(|entry| {
            let too_old = max_age > 0 && now_ms.saturating_sub(entry.created_at) > max_age;
            if entry.pinned {
                return true;
            }
            if too_old || room == 0 {
                return false;
            }
            room -= 1;
            true
        })
    }

    fn keep(&mut self, mut wanted: impl FnMut(&ClipEntry) -> bool) -> Vec<String> {
        let mut images = Vec::new();
        self.entries.retain_mut(|entry| {
            let keep = wanted(entry);
            if !keep && !entry.image.is_empty() {
                images.push(std::mem::take(&mut entry.image));
            }
            keep
        });
        images
    }
}

/// Turns copied content into an entry without id and time, or refuses it.
fn to_entry(content: ClipContent, settings: &ClipboardSettings) -> Option<ClipEntry> {
    match content {
        ClipContent::Text(text) => {
            // Checked first, the other checks read the whole text.
            if text.len() > MAX_TEXT_BYTES || (settings.skip_secrets && looks_secret(&text)) {
                return None;
            }
            Some(ClipEntry {
                kind: classify(&text),
                text,
                ..Default::default()
            })
        }
        ClipContent::Files(paths) => Some(ClipEntry {
            kind: ClipKind::Files,
            text: paths.join("\n"),
            ..Default::default()
        }),
        ClipContent::Image { file, width, height } => settings.capture_images.then(|| ClipEntry {
            kind: ClipKind::Image,
            image: file,
            width,
            height,
            ..Default::default()
        }),
    }
}

fn is_usable(entry: &ClipEntry) -> bool {
    match entry.kind {
        ClipKind::Image => is_plain_file_name(&entry.image),
        _ => entry.image.is_empty() && !entry.text.trim().is_empty() && entry.text.len() <= MAX_TEXT_BYTES,
    }
}

/// The names come from our own code, so a narrow pattern is enough: `[A-Za-z0-9_-]` and an extension.
fn is_plain_file_name(name: &str) -> bool {
    name.split_once('.')
        .is_some_and(|(stem, extension)| is_id(stem) && is_id(extension))
}

/// Two entries with the same key are the same thing. A path copied as text and the file itself differ.
fn content_key(entry: &ClipEntry) -> (bool, &str, &str) {
    (entry.kind == ClipKind::Files, &entry.text, &entry.image)
}

fn classify(text: &str) -> ClipKind {
    let trimmed = text.trim();
    if is_web_url(trimmed) {
        ClipKind::Link
    } else if is_color(trimmed) {
        ClipKind::Color
    } else if is_code(trimmed) {
        ClipKind::Code
    } else {
        ClipKind::Text
    }
}

/// `#rgb`, `#rrggbb`, `#rrggbbaa` and the CSS functions `rgb`, `rgba`, `hsl` and `hsla`.
fn is_color(text: &str) -> bool {
    if let Some(hex) = text.strip_prefix('#') {
        return matches!(hex.len(), 3 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit());
    }
    let lower = text.to_ascii_lowercase();
    let arguments = ["rgb(", "rgba(", "hsl(", "hsla("]
        .iter()
        .find_map(|name| lower.strip_prefix(name)?.strip_suffix(')'));
    arguments.is_some_and(|arguments| {
        let numbers: Vec<&str> = arguments
            .split([',', '/', ' '])
            .map(|part| part.trim_end_matches("deg").trim_end_matches('%'))
            .filter(|part| !part.is_empty())
            .collect();
        (3..=4).contains(&numbers.len()) && numbers.iter().all(|number| number.parse::<f32>().is_ok_and(f32::is_finite))
    })
}

/// Markup and JSON are recognised by their form. Everything else needs two different signs of a
/// programming language and one sign for every second line, so that ordinary text with a semicolon
/// stays text.
fn is_code(text: &str) -> bool {
    const KEYWORDS: [&str; 30] = [
        "#include",
        "#!/",
        "class ",
        "const ",
        "def ",
        "else {",
        "elif ",
        "enum ",
        "export ",
        "fn ",
        "for (",
        "from ",
        "func ",
        "function ",
        "if (",
        "impl ",
        "import ",
        "interface ",
        "let ",
        "package ",
        "private ",
        "pub ",
        "public ",
        "return ",
        "static ",
        "struct ",
        "SELECT ",
        "using ",
        "var ",
        "while (",
    ];
    const OPERATORS: [&str; 11] = ["=>", "->", "::", "==", "!=", "&&", "||", "+=", ":=", " = ", "()"];

    let is_markup = text.starts_with('<') && text.ends_with('>') && (text.contains("</") || text.contains("/>"));
    let is_json = text.starts_with(['{', '[']) && text.ends_with(['}', ']']) && serde_json::from_str::<serde::de::IgnoredAny>(text).is_ok();
    if is_markup || is_json {
        return true;
    }

    let (mut lines, mut marked) = (0, 0);
    let mut kinds = [false; 4];
    // The beginning is enough to tell, and keeps huge texts cheap.
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()).take(200) {
        let signs = [
            line.ends_with(';'),
            line.ends_with(['{', '}']),
            KEYWORDS.iter().any(|word| line.starts_with(word)),
            OPERATORS.iter().any(|operator| line.contains(operator)),
        ];
        lines += 1;
        marked += usize::from(signs.contains(&true));
        for (kind, sign) in kinds.iter_mut().zip(signs) {
            *kind |= sign;
        }
    }
    kinds.iter().filter(|kind| **kind).count() >= 2 && marked * 2 >= lines
}

/// Whether the user does not want anything from this program to be recorded.
pub fn is_excluded(source_app: &str, settings: &ClipboardSettings) -> bool {
    find_process(&settings.excluded_apps, source_app).is_some()
}

/// Private keys, access tokens with a known form anywhere in the text, the key of an authenticator app,
/// and texts that consist of a single random token such as a generated password. This is a guess and not a
/// guarantee.
pub fn looks_secret(text: &str) -> bool {
    let is_private_key = (text.contains("-----BEGIN ") && text.contains("PRIVATE KEY")) || text.contains("PuTTY-User-Key-File-");
    let is_login_key = text
        .trim_start()
        .get(..8)
        .is_some_and(|start| start.eq_ignore_ascii_case("otpauth:"));
    is_private_key || is_login_key || contains_known_token(text) || is_random_token(text.trim())
}

/// Prefix of a token and how many letters, digits, `-` or `_` follow at least.
const KNOWN_TOKENS: [(&str, usize); 20] = [
    ("ghp_", 36),
    ("gho_", 36),
    ("ghu_", 36),
    ("ghs_", 36),
    ("ghr_", 36),
    ("github_pat_", 40),
    ("glpat-", 20),
    ("xoxa-", 10),
    ("xoxb-", 10),
    ("xoxe-", 10),
    ("xoxp-", 10),
    ("xoxr-", 10),
    ("xoxs-", 10),
    ("xapp-", 10),
    ("sk-", 32),
    ("sk_live_", 20),
    ("rk_live_", 20),
    ("npm_", 36),
    ("hf_", 30),
    ("AIza", 35),
];

fn contains_known_token(text: &str) -> bool {
    let is_token_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
    text.split(|c: char| !is_token_char(c) && c != '.').any(|word| {
        let known = KNOWN_TOKENS.iter().any(|(prefix, length)| {
            word.strip_prefix(prefix).is_some_and(|rest| {
                let body = rest.split('.').next().unwrap_or_default();
                // Class names such as `sk-loading-indicator` have the same form but no digits.
                body.len() >= *length && body.bytes().any(|b| b.is_ascii_digit())
            })
        });
        known || is_aws_key_id(word) || is_jwt(word)
    })
}

/// `AKIA` or `ASIA` with 16 capital letters or digits.
fn is_aws_key_id(word: &str) -> bool {
    let word = word.trim_end_matches('.');
    word.len() == 20
        && (word.starts_with("AKIA") || word.starts_with("ASIA"))
        && word.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// Header and payload are base64 of `{"`, which always starts with `eyJ`.
fn is_jwt(word: &str) -> bool {
    let mut parts = word.split('.');
    let mut is_object = || parts.next().is_some_and(|part| part.len() > 10 && part.starts_with("eyJ"));
    is_object() && is_object() && parts.next().is_some_and(|signature| signature.len() > 10)
}

/// Whether the text is one token of 12 to 200 characters without a recognisable structure.
///
/// Names, dates and versions consist of runs of the same kind of character: `Screenshot`, `2026`.
/// In random text the kind changes about every second character. Short text gives less to judge by,
/// so it also needs a special character and three kinds in all, as most generated passwords have.
fn is_random_token(token: &str) -> bool {
    let length = token.chars().count();
    if !(12..=200).contains(&length) || token.contains(char::is_whitespace) || has_known_form(token) {
        return false;
    }
    let short = length < 20;
    let is_mixed = || {
        let kinds: Vec<Kind> = token.chars().map(Kind::of).collect();
        let used = [Kind::Upper, Kind::Lower, Kind::Digit];
        kinds.contains(&Kind::Symbol) && used.iter().filter(|kind| kinds.contains(kind)).count() >= 2
    };
    entropy(token) >= 3.0 && kind_changes(token) >= if short { 0.4 } else { 0.28 } && (!short || is_mixed())
}

/// Forms that look random but are no secret.
fn has_known_form(token: &str) -> bool {
    let is_url = token.contains("://");
    let drive = matches!(token.as_bytes(), [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic());
    let is_path = drive
        || ["\\\\", "/", "~/", "./", "../", ".\\", "..\\", "%"]
            .iter()
            .any(|start| token.starts_with(start));
    // `f(x)`, `list[0]` or `{a:1}` are code.
    let has_brackets = [('(', ')'), ('[', ']'), ('{', '}')]
        .iter()
        .any(|&(open, close)| token.find(open).zip(token.rfind(close)).is_some_and(|(from, to)| from < to));
    let is_address = token.parse::<std::net::IpAddr>().is_ok();
    is_url || is_path || has_brackets || is_address || is_uuid(token) || is_git_hash(token)
}

fn is_uuid(token: &str) -> bool {
    let groups: Vec<&str> = token.split('-').collect();
    groups.iter().map(|group| group.len()).eq([8, 4, 4, 4, 12]) && groups.iter().all(|group| is_hex(group))
}

/// SHA-1 or SHA-256, also with the algorithm in front as in `sha256:…`.
fn is_git_hash(token: &str) -> bool {
    let hash = token.rsplit(':').next().unwrap_or_default();
    matches!(hash.len(), 40 | 64) && is_hex(hash)
}

fn is_hex(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Shannon entropy in bits per character. Repetitions such as `a1a1a1` are low.
fn entropy(text: &str) -> f64 {
    let mut chars: Vec<char> = text.chars().collect();
    chars.sort_unstable();
    let total = chars.len() as f64;
    chars
        .chunk_by(|a, b| a == b)
        .map(|same| same.len() as f64 / total)
        .map(|share| -share * share.log2())
        .sum()
}

#[derive(PartialEq, Clone, Copy)]
enum Kind {
    Upper,
    Lower,
    Digit,
    Symbol,
    Separator,
}

impl Kind {
    fn of(c: char) -> Self {
        match c {
            '-' | '_' | '.' | '/' | '\\' | ':' | ',' | '@' | '+' | '=' | '~' => Self::Separator,
            c if c.is_uppercase() => Self::Upper,
            c if c.is_alphabetic() => Self::Lower,
            c if c.is_numeric() => Self::Digit,
            _ => Self::Symbol,
        }
    }
}

/// Share of characters whose kind differs from the one before. Separators do not count, and neither
/// does the step from a capital to a small letter that starts most words.
fn kind_changes(text: &str) -> f64 {
    let kinds: Vec<Kind> = text.chars().map(Kind::of).collect();
    let counted = kinds.iter().filter(|kind| **kind != Kind::Separator).count();
    let changes = kinds
        .windows(2)
        .filter(|pair| pair[0] != pair[1] && !pair.contains(&Kind::Separator) && **pair != [Kind::Upper, Kind::Lower])
        .count();
    changes as f64 / counted.max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_767_225_600_000;

    fn settings() -> ClipboardSettings {
        ClipboardSettings::default()
    }

    fn text(text: &str) -> NewClip {
        from_app(text, "chrome.exe")
    }

    fn from_app(text: &str, app: &str) -> NewClip {
        NewClip {
            content: ClipContent::Text(text.into()),
            source_app: app.into(),
        }
    }

    fn image(file: &str) -> NewClip {
        NewClip {
            content: ClipContent::Image {
                file: file.into(),
                width: 64,
                height: 32,
            },
            source_app: "mspaint.exe".into(),
        }
    }

    fn history(texts: &[&str]) -> ClipHistory {
        let mut history = ClipHistory::default();
        for (age, t) in texts.iter().enumerate() {
            history.add(text(t), &settings(), T0 + age as i64).unwrap();
        }
        history
    }

    fn texts(entries: &[&ClipEntry]) -> Vec<String> {
        entries.iter().map(|e| e.text.clone()).collect()
    }

    fn id_of(history: &ClipHistory, text: &str) -> String {
        history.entries().iter().find(|e| e.text == text).unwrap().id.clone()
    }

    fn is_recorded(text_: &str) -> bool {
        ClipHistory::default().add(text(text_), &settings(), T0).is_some()
    }

    // Adding

    #[test]
    fn newest_entry_comes_first() {
        let history = history(&["a", "b"]);
        assert_eq!(texts(&history.list("", 10)), ["b", "a"]);
        let newest = &history.entries()[0];
        assert_eq!((newest.source_app.as_str(), newest.created_at), ("chrome.exe", T0 + 1));
        assert_eq!(history.get(&newest.id), Some(newest));
        assert_eq!(history.get("x"), None);
    }

    #[test]
    fn a_repeated_copy_moves_to_the_top() {
        let mut history = history(&["a", "b", "c"]);
        let id = id_of(&history, "a");
        history.pin(&id, true);
        let again = history.add(from_app("a", "code.exe"), &settings(), T0 + 9).unwrap();
        assert_eq!(again, id);
        assert_eq!(history.entries().len(), 3);
        let top = &history.entries()[0];
        assert_eq!((top.text.as_str(), top.pinned, top.created_at), ("a", true, T0 + 9));
        assert_eq!(top.source_app, "code.exe");
    }

    #[test]
    fn a_path_as_text_and_the_file_are_different() {
        let mut history = history(&[r"C:\a.txt"]);
        let files = |paths: &[&str]| NewClip {
            content: ClipContent::Files(paths.iter().map(|p| p.to_string()).collect()),
            source_app: "explorer.exe".into(),
        };
        history.add(files(&[r"C:\a.txt"]), &settings(), T0).unwrap();
        history.add(files(&[r"C:\a.txt", r"C:\b.txt"]), &settings(), T0).unwrap();
        history.add(files(&[r"C:\a.txt"]), &settings(), T0).unwrap();
        assert_eq!(history.entries().len(), 3);
        assert_eq!(history.entries()[0].kind, ClipKind::Files);
        assert_eq!(history.entries()[1].text, "C:\\a.txt\nC:\\b.txt");
        assert_eq!(history.add(files(&[]), &settings(), T0), None);
    }

    #[test]
    fn excluded_apps_are_never_recorded() {
        let mut history = ClipHistory::default();
        for app in ["KeePassXC.exe", r"C:\Program Files\KeePassXC\KeePassXC.exe", "keepassxc"] {
            assert_eq!(history.add(from_app("geheim", app), &settings(), T0), None, "{app}");
        }
        assert!(
            history.add(from_app("offen", ""), &settings(), T0).is_some(),
            "an unknown app is recorded"
        );
    }

    #[test]
    fn empty_and_huge_texts_are_not_recorded() {
        for blank in ["", "  \r\n\t"] {
            assert!(!is_recorded(blank));
        }
        assert!(is_recorded(&"a ".repeat(MAX_TEXT_BYTES / 2)));
        assert!(!is_recorded(&"a ".repeat(MAX_TEXT_BYTES / 2 + 1)));
    }

    #[test]
    fn line_breaks_are_not_doubled() {
        assert_eq!(with_windows_breaks("a\nb\r\nc"), "a\r\nb\r\nc");
    }

    #[test]
    fn text_is_kept_exactly() {
        let original = "  eingerückt\r\n\tTab ü 🦊\n";
        assert_eq!(history(&[original]).entries()[0].text, original);
    }

    #[test]
    fn images() {
        let mut history = ClipHistory::default();
        let id = history.add(image("3fa9.png"), &settings(), T0).unwrap();
        assert_eq!(history.add(image("3fa9.png"), &settings(), T0 + 1), Some(id));
        assert_eq!(history.entries().len(), 1);
        let entry = &history.entries()[0];
        assert_eq!((entry.kind, entry.width, entry.height), (ClipKind::Image, 64, 32));

        history.add(text("3fa9.png"), &settings(), T0).unwrap();
        assert_eq!(history.entries().len(), 2, "a text that equals the file name is something else");

        let off = ClipboardSettings {
            capture_images: false,
            ..settings()
        };
        assert_eq!(history.add(image("b.png"), &off, T0), None);
        assert_eq!(history.add(image("3fa9.png"), &off, T0), None);
        assert!(history.uses_image("3fa9.png") && !history.uses_image("b.png") && !history.uses_image(""));
        for name in [
            "",
            "a",
            "../a.png",
            r"..\a.png",
            "C:a.png",
            "a/b.png",
            "a.png:stream",
            "a..png",
            ".png",
            "a.",
        ] {
            assert_eq!(history.add(image(name), &settings(), T0), None, "{name}");
        }
    }

    // Classification

    #[test]
    fn links() {
        for t in ["https://example.com/a?b=c", " http://example.com\n", "HTTPS://EXAMPLE.COM"] {
            assert_eq!(classify(t), ClipKind::Link, "{t}");
        }
        for t in ["example.com", "siehe https://example.com", "javascript:alert(1)", "https://"] {
            assert_eq!(classify(t), ClipKind::Text, "{t}");
        }
    }

    #[test]
    fn colours() {
        for t in [
            "#fff",
            "#6EE7C7",
            "#6ee7c780",
            "rgb(1, 2, 3)",
            "rgb(1 2 3 / 50%)",
            "RGBA(1,2,3,.5)",
            "hsl(210deg 50% 40%)",
        ] {
            assert_eq!(classify(t), ClipKind::Color, "{t}");
        }
        for t in [
            "#",
            "#12",
            "#1234",
            "#ggg",
            "#éé",
            "fff",
            "rgb()",
            "rgb(1,2)",
            "rgb(a,b,c)",
            "rgb(1,2,3,4,5)",
            "rgb(nan,inf,1)",
        ] {
            assert_ne!(classify(t), ClipKind::Color, "{t}");
        }
    }

    #[test]
    fn code() {
        for t in [
            "fn main() {\n    println!(\"noble\");\n}",
            "def add(a, b):\n    return a + b\n\nprint(add(1, 2) == 3)",
            "const x = 5;",
            ".card {\n  color: red;\n  margin: 0;\n}",
            "<div class=\"a\">Hallo</div>",
            "{\"a\": [1, 2, {\"b\": null}]}",
            "#include <stdio.h>\nint main() { return 0; }",
            "SELECT * FROM users WHERE id == 1;",
            "if (a && b) {\n  run();\n}",
        ] {
            assert_eq!(classify(t), ClipKind::Code, "{t}");
        }
    }

    #[test]
    fn prose_is_not_code() {
        for t in [
            "Treffen wir uns um 18 Uhr am Bahnhof?",
            "- Äpfel;\n- Birnen;\n- Brot;",
            "from tomorrow on we meet at nine; import duties apply",
            "Hallo Anna,\n\nlet us talk about a -> b tomorrow.\n\nViele Grüße\nTom",
            "x < y und y > z",
            "[Anmerkung der Redaktion]",
            "5 + 5 = 10",
        ] {
            assert_eq!(classify(t), ClipKind::Text, "{t}");
        }
    }

    // Secrets. The tokens are put together at run time, so that scanners do not report this file.

    #[test]
    fn known_tokens_are_skipped_anywhere_in_the_text() {
        let body = "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8s9T0";
        let tokens = [
            ["ghp", "_", body].concat(),
            ["github", "_pat_", body, "xx"].concat(),
            ["glpat", "-", &body[..20]].concat(),
            ["xoxb", "-1234567890-", body].concat(),
            ["sk", "-proj-", body].concat(),
            ["AK", "IA", "IOSFODNN7EXAMPLE"].concat(),
            ["eyJhbGciOiJIUzI1NiJ9", ".eyJzdWIiOiIxMjM0NTY3ODkwIn0.", body].concat(),
        ];
        for token in tokens {
            for context in [
                token.clone(),
                format!("TOKEN={token}\nPORT=80"),
                format!("Das ist er: \"{token}\"."),
                format!("https://{token}@example.com/a.git"),
            ] {
                assert!(!is_recorded(&context), "{context}");
            }
        }
    }

    #[test]
    fn private_keys_are_skipped() {
        for kind in ["RSA ", "OPENSSH ", "EC ", "ENCRYPTED ", ""] {
            assert!(!is_recorded(&format!(
                "Schlüssel:\n-----BEGIN {kind}{}-----\nMIIE\n",
                "PRIVATE KEY"
            )));
        }
        assert!(!is_recorded(&format!("-----BEGIN PGP {} BLOCK-----", "PRIVATE KEY")));
        assert!(!is_recorded(&format!("{}-3: ssh-ed25519", "PuTTY-User-Key-File")));
        assert!(is_recorded("-----BEGIN CERTIFICATE-----\nMIIE\n-----END CERTIFICATE-----"));
    }

    #[test]
    fn random_tokens_are_skipped() {
        for token in [
            "xK9#mP2$vL5!nQ8&wR3*",
            "q7Zt4Lw9Xb2Vn6Rk1Hs8",
            "9f8b3c1d7e2a4f6b0c5d8e1f3a7b9c2d",
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYzT3v9Q0aL1",
            "VK7JG-NPHTM-C97JM-9MPGT-3V66T",
            "aB3$kL9!mQ2x",
            "T7r!w9Kp2&xQ4z",
        ] {
            assert!(!is_recorded(token), "{token}");
            assert!(!is_recorded(&format!("{token}\r\n")), "{token} with a line break");
        }
    }

    #[test]
    fn keys_of_authenticator_apps_are_secret() {
        for text in [
            "otpauth://totp/Shop:demo?secret=ABC&issuer=Shop",
            " OTPAUTH://hotp/x",
            "otpauth:x y",
        ] {
            assert!(looks_secret(text), "{text}");
        }
        for text in ["", "otpauth", "the otpauth: address", "Prüfung ä"] {
            assert!(!looks_secret(text), "{text}");
        }
    }

    #[test]
    fn known_forms_are_no_secrets() {
        for t in [
            "https://example.com/watch?v=q7Zt4Lw9Xb2Vn6Rk1Hs8",
            "ftp://example.com/q7Zt4Lw9Xb2Vn6Rk1Hs8",
            r"C:\Users\Demo\q7Zt4Lw9Xb2Vn6Rk1Hs8.txt",
            r"\\server\q7Zt4Lw9Xb2Vn6Rk1Hs8",
            "/usr/lib/q7Zt4Lw9Xb2Vn6Rk1Hs8",
            "%APPDATA%\\q7Zt4Lw9Xb2Vn6Rk1Hs8",
            "3f2b8c1a-9d4e-4f6a-8b2c-7e1d5a9c3b0f",
            "{3F2B8C1A-9D4E-4F6A-8B2C-7E1D5A9C3B0F}",
            "8a9f291908c87b5ac3c3d3a999286e9f0ad9a53c",
            "sha256:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
            "2001:0db8:85a3:0000:0000:8a2e:0370:7334",
        ] {
            assert!(is_recorded(t), "{t}");
        }
    }

    #[test]
    fn ordinary_long_words_are_no_secrets() {
        for t in [
            "Donaudampfschifffahrtsgesellschaftskapitän",
            "NobleDesktop_0.1.0_x64",
            "q7Zt4Lw9Xb2V",
            "Windows11Pro24H2",
            "iPhone15ProMax256GB",
            "RTX4070TiSuper",
            "2x16GB-DDR5-6000",
            "A4-210x297mm",
            "01.02.2027,14:30Uhr",
            "+49 170 1234567",
            "getUser2ById(3)",
            "$1.299,00/Monat",
            "getElementsByTagNameNS",
            "MyClass2WithVeryLongName",
            "sk-loading-indicator-container-wrapper",
            "Screenshot_2024-01-05_at_10.20.30.png",
            "IMG_20240105_102030-WA0012.jpg",
            "2024-01-05T10:20:30.123Z",
            "1.2.3-beta.4+build.5678.abc",
            "max.mustermann1990@example.com",
            "DE89370400440532013000",
            "correct-horse-battery-staple",
            "getItem(arr[0]).then(x=>x+1)",
            "a1a1a1a1a1a1a1a1a1a1a1a1",
            "--------------------------------",
            "Passwort: xK9#mP2$ bitte ändern",
        ] {
            assert!(is_recorded(t), "{t}");
        }
    }

    #[test]
    fn secrets_can_be_allowed() {
        let allow = ClipboardSettings {
            skip_secrets: false,
            ..settings()
        };
        assert!(ClipHistory::default().add(text("q7Zt4Lw9Xb2Vn6Rk1Hs8"), &allow, T0).is_some());
    }

    // Searching and removing

    #[test]
    fn every_word_has_to_match() {
        let mut history = history(&["Rechnung März 2026", "Rechnung April 2026", "ÄPFEL"]);
        history.add(from_app("let x = 1;", "code.exe"), &settings(), T0);
        assert_eq!(
            texts(&history.list("2026 rechn", 10)),
            ["Rechnung April 2026", "Rechnung März 2026"]
        );
        assert_eq!(texts(&history.list("  MÄRZ ", 10)), ["Rechnung März 2026"]);
        assert_eq!(texts(&history.list("äpfel", 10)), ["ÄPFEL"]);
        assert_eq!(texts(&history.list("code let", 10)), ["let x = 1;"], "the app counts as well");
        assert!(history.list("rechnung mai", 10).is_empty());
    }

    #[test]
    fn pinned_entries_come_first_and_the_limit_holds() {
        let mut history = history(&["a", "b", "c"]);
        let id = id_of(&history, "a");
        assert!(history.pin(&id, true));
        assert_eq!(texts(&history.list("", 2)), ["a", "c"]);
        assert!(history.list("", 0).is_empty());
        assert!(history.pin(&id, false));
        assert_eq!(texts(&history.list("", 10)), ["c", "b", "a"]);
        assert!(!history.pin("missing", true));
    }

    #[test]
    fn removed_entries_hand_back_their_images() {
        let mut history = history(&["a"]);
        let first = history.add(image("1.png"), &settings(), T0).unwrap();
        let second = history.add(image("2.png"), &settings(), T0).unwrap();
        history.add(image("3.png"), &settings(), T0).unwrap();
        history.pin(&second, true);

        assert_eq!(history.delete(&first), ["1.png"]);
        assert!(history.delete(&first).is_empty());
        assert_eq!(history.clear(true), ["3.png"]);
        assert_eq!(history.entries().len(), 1);
        assert_eq!(history.clear(false), ["2.png"]);
        assert!(history.entries().is_empty());
    }

    #[test]
    fn prune_limits_the_number_without_pinned_entries() {
        let mut history = history(&["a", "b", "c", "d"]);
        let a = id_of(&history, "a");
        history.pin(&a, true);
        history.add(image("old.png"), &settings(), T0).unwrap();
        for t in ["e", "f"] {
            history.add(text(t), &settings(), T0).unwrap();
        }
        let two = ClipboardSettings {
            max_entries: 2,
            ..settings()
        };
        assert_eq!(history.prune(&two, T0), ["old.png"]);
        assert_eq!(texts(&history.list("", 10)), ["a", "f", "e"]);
    }

    #[test]
    fn prune_removes_old_entries() {
        let mut history = history(&["old", "pinned"]);
        let pinned = id_of(&history, "pinned");
        history.pin(&pinned, true);
        history.add(text("new"), &settings(), T0 + 20 * DAY_MS).unwrap();
        let forever = ClipboardSettings {
            retention_days: 0,
            ..settings()
        };
        let later = T0 + 31 * DAY_MS;
        assert!(history.prune(&forever, later).is_empty());
        assert_eq!(history.entries().len(), 3);
        assert!(history.prune(&settings(), later).is_empty(), "texts have no image to delete");
        assert_eq!(texts(&history.list("", 10)), ["pinned", "new"]);
    }

    #[test]
    fn a_clock_set_back_deletes_nothing_and_keeps_the_order() {
        let mut history = history(&["a", "b"]);
        history.add(text("c"), &settings(), T0 - 400 * DAY_MS).unwrap();
        assert!(history.prune(&settings(), T0 - 400 * DAY_MS).is_empty());
        assert_eq!(texts(&history.list("", 10)), ["c", "b", "a"]);
    }

    #[test]
    fn stored_entries_are_checked() {
        let entry = |id: &str, kind: ClipKind, text: &str, image: &str| ClipEntry {
            id: id.into(),
            kind,
            text: text.into(),
            image: image.into(),
            ..Default::default()
        };
        let mut history = ClipHistory::new(vec![
            entry("1", ClipKind::Text, "a", ""),
            entry("1", ClipKind::Text, "b", ""),
            entry("../x", ClipKind::Text, "c", ""),
            entry("4", ClipKind::Text, "a", ""),
            entry("5", ClipKind::Text, "", ""),
            entry("6", ClipKind::Text, "text with image", "x.png"),
            entry("7", ClipKind::Image, "", r"..\..\settings.json"),
            entry("8", ClipKind::Image, "", "/etc/passwd"),
            entry("9", ClipKind::Image, "", "ok.png"),
            entry("10", ClipKind::Image, "", "ok.png"),
            entry("11", ClipKind::Text, &"x".repeat(MAX_TEXT_BYTES + 1), ""),
        ]);
        assert_eq!(texts(&history.list("", 99)), ["a", "b", "c", ""]);
        let ids: HashSet<_> = history.entries().iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids.len(), 4);
        assert!(ids.iter().all(|id| is_id(id)));
        assert_eq!(history.clear(false), ["ok.png"], "only files of the image folder are ever deleted");
    }

    #[test]
    fn stored_history_survives_a_round_trip() {
        let original = history(&["a", "https://example.com/", "#fff"]);
        let json = serde_json::to_string(original.entries()).unwrap();
        let restored = ClipHistory::new(serde_json::from_str(&json).unwrap());
        assert_eq!(restored.entries(), original.entries());
    }
}

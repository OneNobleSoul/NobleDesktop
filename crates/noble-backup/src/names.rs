//! The names a backup may hold. They are the paths the files have in the data folder, so a name that
//! matches here is also safe to write to. Nothing is ever repaired: a wrong name is left out.

use crate::BackupPart;
use noble_core::boards::{is_generated, is_picture_name, MAX_BOARD_BYTES, MAX_PICTURE_BYTES};
use noble_core::{guests, looks};

const MEDIA_EXTENSIONS: [&str; 10] = ["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp", "mp4", "webm", "mkv"];
/// Folders and files of this version, for telling a wrong name from a part of a newer one.
const KNOWN: [&str; 13] = [
    "manifest.json",
    "settings.json",
    "notes.json",
    "tasks.json",
    "habits.json",
    "reminders.json",
    "reading.json",
    "rewards.json",
    "snippets.json",
    "workspaces.json",
    "looks",
    "boards",
    "media",
];
const MB: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Entry {
    Manifest,
    Settings,
    Look(String),
    Notes,
    Tasks,
    Habits,
    Reminders,
    Reading,
    Rewards,
    Snippets,
    Workspaces,
    Board(String),
    Inbox,
    /// Name of a file.
    Picture(String),
    /// Name of a file, see [`media_name`].
    Media(String),
    Widget(String),
    WidgetData(String),
}

pub enum Parsed {
    Entry(Entry),
    /// Nothing to read.
    Folder,
    /// A part this version does not know.
    Unknown(String),
    Wrong,
}

pub fn parse(name: &str) -> Parsed {
    if let Some(entry) = entry(name) {
        return Parsed::Entry(entry);
    }
    let first = name.split('/').next().unwrap_or_default();
    let is_plain = |text: &str| {
        text.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
    };
    if !(1..=40).contains(&first.len()) || !first.starts_with(|c: char| c.is_ascii_lowercase()) || !is_plain(first) {
        return Parsed::Wrong;
    }
    match name.strip_suffix('/') {
        Some("looks" | "boards" | "boards/images" | "media" | "widgets") => Parsed::Folder,
        _ if KNOWN.contains(&first) || first == "widgets" => Parsed::Wrong,
        _ => Parsed::Unknown(first.to_owned()),
    }
}

fn entry(name: &str) -> Option<Entry> {
    Some(match name {
        "manifest.json" => Entry::Manifest,
        "settings.json" => Entry::Settings,
        "notes.json" => Entry::Notes,
        "tasks.json" => Entry::Tasks,
        "habits.json" => Entry::Habits,
        "reminders.json" => Entry::Reminders,
        "reading.json" => Entry::Reading,
        "rewards.json" => Entry::Rewards,
        "snippets.json" => Entry::Snippets,
        "workspaces.json" => Entry::Workspaces,
        "boards/inbox.json" => Entry::Inbox,
        _ => {
            let (folder, file) = name.rsplit_once('/')?;
            let (stem, extension) = file.split_once('.')?;
            match (folder, extension) {
                ("looks", "json") if looks::check_id(stem).is_ok() => Entry::Look(stem.into()),
                ("widgets", guests::EXTENSION) if looks::check_id(stem).is_ok() => Entry::Widget(stem.into()),
                ("widgets", "json") if looks::check_id(stem).is_ok() => Entry::WidgetData(stem.into()),
                ("boards", "json") if is_generated(stem) => Entry::Board(stem.into()),
                ("boards/images", _) if is_picture_name(file) => Entry::Picture(file.into()),
                ("media", _) if is_media_name(file) => Entry::Media(file.into()),
                _ => return None,
            }
        }
    })
}

impl Entry {
    pub fn name(&self) -> String {
        match self {
            Self::Manifest => "manifest.json".into(),
            Self::Settings => "settings.json".into(),
            Self::Look(id) => format!("looks/{id}.json"),
            Self::Notes => "notes.json".into(),
            Self::Tasks => "tasks.json".into(),
            Self::Habits => "habits.json".into(),
            Self::Reminders => "reminders.json".into(),
            Self::Reading => "reading.json".into(),
            Self::Rewards => "rewards.json".into(),
            Self::Snippets => "snippets.json".into(),
            Self::Workspaces => "workspaces.json".into(),
            Self::Board(id) => format!("boards/{id}.json"),
            Self::Inbox => "boards/inbox.json".into(),
            Self::Picture(file) => format!("boards/images/{file}"),
            Self::Media(file) => format!("media/{file}"),
            Self::Widget(id) => format!("widgets/{id}.{}", guests::EXTENSION),
            Self::WidgetData(id) => format!("widgets/{id}.json"),
        }
    }

    /// `None` for the manifest.
    pub fn part(&self) -> Option<BackupPart> {
        Some(match self {
            Self::Manifest => return None,
            Self::Settings => BackupPart::Settings,
            Self::Look(_) => BackupPart::Looks,
            Self::Notes => BackupPart::Notes,
            Self::Tasks | Self::Habits | Self::Reminders | Self::Reading | Self::Rewards => BackupPart::Lists,
            Self::Snippets => BackupPart::Snippets,
            Self::Workspaces => BackupPart::Workspaces,
            Self::Board(_) | Self::Inbox | Self::Picture(_) => BackupPart::Boards,
            Self::Media(_) => BackupPart::Media,
            Self::Widget(_) | Self::WidgetData(_) => BackupPart::Widgets,
        })
    }

    /// Most bytes, for writing and for reading, so that a backup can always be read again.
    pub fn limit(&self) -> u64 {
        match self {
            Self::Manifest => MB / 4,
            Self::Settings => 4 * MB,
            Self::Look(_) => looks::MAX_FILE_BYTES as u64,
            Self::Notes | Self::Snippets => 64 * MB,
            Self::Tasks | Self::Habits | Self::Reminders | Self::Reading | Self::Rewards | Self::Workspaces | Self::Inbox => 16 * MB,
            Self::Board(_) => MAX_BOARD_BYTES as u64,
            Self::Picture(_) => MAX_PICTURE_BYTES as u64,
            Self::Media(_) => 2048 * MB,
            Self::Widget(_) => guests::MAX_PACKAGE_BYTES as u64,
            Self::WidgetData(_) => guests::MAX_DATA as u64,
        }
    }

    /// Pictures and videos gain nothing from packing. Without it they cannot be a bomb either.
    pub fn is_packed(&self) -> bool {
        !matches!(self, Self::Picture(_) | Self::Media(_) | Self::Widget(_))
    }
}

/// Lower case extension of a picture or video the app can show. No SVG, it can hold a program.
pub fn media_extension(path: &str) -> Option<&'static str> {
    let extension = path.rsplit_once('.')?.1;
    MEDIA_EXTENSIONS.into_iter().find(|known| extension.eq_ignore_ascii_case(known))
}

/// Name of a picture or video from the SHA-256 of its content. The same file always has the same name.
pub fn media_name(hash: &[u8], extension: &str) -> String {
    let id: String = hash[..8].iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{id}.{extension}")
}

pub fn is_media_name(file: &str) -> bool {
    file.split_once('.')
        .is_some_and(|(id, extension)| is_generated(id) && MEDIA_EXTENSIONS.contains(&extension))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_read_as_it_is_written() {
        let id = "0123456789abcdef";
        for (name, part) in [
            ("settings.json", BackupPart::Settings),
            ("looks/mein-look-2.json", BackupPart::Looks),
            ("notes.json", BackupPart::Notes),
            ("tasks.json", BackupPart::Lists),
            ("habits.json", BackupPart::Lists),
            ("reminders.json", BackupPart::Lists),
            ("reading.json", BackupPart::Lists),
            ("rewards.json", BackupPart::Lists),
            ("snippets.json", BackupPart::Snippets),
            ("workspaces.json", BackupPart::Workspaces),
            ("boards/inbox.json", BackupPart::Boards),
            (&format!("boards/{id}.json"), BackupPart::Boards),
            (&format!("boards/images/{id}.webp"), BackupPart::Boards),
            (&format!("media/{id}.mp4"), BackupPart::Media),
            ("widgets/sanduhr.noblewidget", BackupPart::Widgets),
            ("widgets/sanduhr.json", BackupPart::Widgets),
        ] {
            let Parsed::Entry(entry) = parse(name) else {
                panic!("{name} is refused");
            };
            assert_eq!((entry.name().as_str(), entry.part()), (name, Some(part)));
        }
        assert!(matches!(parse("manifest.json"), Parsed::Entry(Entry::Manifest)));
        assert!(matches!(parse("boards/images/"), Parsed::Folder));
    }

    #[test]
    fn nothing_else_gets_through() {
        for name in [
            "",
            "/",
            "../settings.json",
            "looks/../settings.json",
            "C:\\x.json",
            "C:/x.json",
            "\\\\srv\\a",
            "//srv/a",
            "/settings.json",
            "./settings.json",
            "settings.json:ads",
            "settings.json ",
            "settings.json/",
            "rewards.json/a",
            "snippets.json/",
            "Settings.json",
            "NUL",
            "looks/con.json",
            "looks/nul.json",
            "looks/A.json",
            "looks/a.json.",
            "looks/a/b.json",
            "looks\\a.json",
            "looks/a\u{202e}.json",
            "boards/abc.json",
            "boards/images/0123456789abcdef.svg",
            "boards/images/0123456789abcdef.PNG",
            "media/0123456789abcdef.exe",
            "media/0123456789abcdef.svg",
            "media/holiday.png",
            "widgets/x/evil.noblewidget",
            "widgets/com1.noblewidget",
            &format!("looks/{}.json", "a".repeat(300)),
            &"a".repeat(300),
        ] {
            assert!(matches!(parse(name), Parsed::Wrong), "{name}");
        }
    }

    #[test]
    fn a_part_of_a_newer_version_is_named() {
        for (name, part) in [
            ("habits2.json", "habits2.json"),
            ("recipes/a/b.json", "recipes"),
            ("recipes/", "recipes"),
        ] {
            assert!(matches!(parse(name), Parsed::Unknown(first) if first == part), "{name}");
        }
    }

    #[test]
    fn media_is_known_by_its_extension() {
        assert_eq!(media_extension(r"D:\Bilder\See.JPG"), Some("jpg"));
        for path in [r"D:\Bilder\See.svg", r"D:\Bilder\See", "", ".", r"\\srv\a.png.exe"] {
            assert_eq!(media_extension(path), None, "{path}");
        }
        let name = media_name(&[0xab; 32], "png");
        assert_eq!(name, "abababababababab.png");
        assert!(is_media_name(&name));
    }
}

use std::path::Path;

/// Longest name without extension, in the units Windows counts. The rest of the 260 characters of
/// a path is left to the folder.
const MAX_NAME: usize = 120;
const MAX_TITLE: usize = 300;
/// Windows opens a device instead of a file for these names, whatever the extension is.
const DEVICES: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];

/// The only kinds of files that are kept. A server decides about the extension, and among the others
/// are programs, shortcuts and playlists.
#[rustfmt::skip]
const MEDIA: [&str; 26] = [
    "mp4", "m4v", "mov", "mkv", "webm", "avi", "flv", "ts", "m2ts", "mpg", "mpeg", "3gp", "3g2", "ogv", "wmv",
    "mp3", "m4a", "m4b", "aac", "opus", "ogg", "oga", "wav", "flac", "mka", "weba",
];

/// Whether the name of a downloaded file is one of a video or of sound.
pub fn is_media(file: &Path) -> bool {
    let extension = file.extension().and_then(|e| e.to_str()).unwrap_or_default();
    MEDIA.iter().any(|known| extension.eq_ignore_ascii_case(known))
}

/// Makes a title of a web page safe to show: one line, no invisible control characters.
pub fn clean_title(title: &str) -> String {
    // The last range turns the direction of writing and could fake another extension.
    let is_invisible = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let title: String = title.chars().map(|c| if is_invisible(c) { ' ' } else { c }).collect();
    let words: Vec<&str> = title.split_whitespace().collect();
    words.join(" ").chars().take(MAX_TITLE).collect()
}

/// Name for the finished file that Windows accepts and that is not taken yet.
pub fn file_name(title: &str, extension: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let stem = stem(title);
    let extension: String = extension.chars().filter(char::is_ascii_alphanumeric).take(10).collect();
    let dot = if extension.is_empty() { "" } else { "." };
    let mut name = format!("{stem}{dot}{extension}");
    let mut number = 2;
    while is_taken(&name) {
        name = format!("{stem} ({number}){dot}{extension}");
        number += 1;
    }
    name
}

fn stem(title: &str) -> String {
    let mut text = String::new();
    for c in clean_title(title).chars() {
        match c {
            ':' | '/' | '\\' | '|' => text.push('-'),
            '"' => text.push('\''),
            '<' | '>' | '?' | '*' => {}
            c => text.push(c),
        }
    }
    let mut length = 0;
    let end = text.char_indices().find(|(_, c)| {
        length += c.len_utf16();
        length > MAX_NAME
    });
    if let Some((end, _)) = end {
        text.truncate(end);
    }
    // Windows drops dots and spaces at the end. A dot in front hides files elsewhere.
    let text = text.trim_end_matches(['.', ' ']).trim_start_matches(['.', ' ']);
    let first = text.split('.').next().unwrap_or_default().trim_end();
    let is_port = |name: &str| {
        let number = name.get(3..).filter(|rest| rest.chars().count() == 1);
        let prefix = name.get(..3).unwrap_or_default();
        number.is_some_and(|n| "0123456789¹²³".contains(n)) && ["COM", "LPT"].iter().any(|port| prefix.eq_ignore_ascii_case(port))
    };
    match text {
        "" => "Download".into(),
        _ if is_port(first) || DEVICES.iter().any(|device| first.eq_ignore_ascii_case(device)) => format!("_{text}"),
        _ => text.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(title: &str) -> String {
        file_name(title, "mp4", |_| false)
    }

    #[test]
    fn names_are_valid_on_windows() {
        assert_eq!(
            name("Käse & \"Brot\": 100% / Test? 日本語"),
            "Käse & 'Brot'- 100% - Test 日本語.mp4"
        );
        assert_eq!(name("..\\..\\Windows\\x"), "-..-Windows-x.mp4");
        assert_eq!(name("Ende... "), "Ende.mp4");
        assert_eq!(name("a\r\n\tb\u{0}c"), "a b c.mp4");
        for empty in ["", "   ", "...", "???", "\u{202e}"] {
            assert_eq!(name(empty), "Download.mp4", "{empty:?}");
        }
        for device in ["con", "NUL", "Com1", "LPT9.old", "aux .x"] {
            assert!(name(device).starts_with('_'), "{device}");
        }
        for fine in ["Console", "COM10", "Komma", "comü"] {
            assert!(!name(fine).starts_with('_'), "{fine}");
        }
    }

    #[test]
    fn only_video_and_sound_are_kept() {
        for fine in ["media.mp4", "media.MP3", "media.f137.webm"] {
            assert!(is_media(Path::new(fine)), "{fine}");
        }
        for bad in [
            "media.exe",
            "media.url",
            "media.lnk",
            "media.asx",
            "media.m3u8",
            "media.mhtml",
            "media.mp4.exe",
            "media",
            ".mp4",
            "",
        ] {
            assert!(!is_media(Path::new(bad)), "{bad}");
        }
    }

    #[test]
    fn a_reversed_title_cannot_fake_the_extension() {
        assert_eq!(name("song\u{202e}gpj.exe"), "song gpj.exe.mp4");
    }

    #[test]
    fn long_names_are_cut_between_characters() {
        // Each of these takes two units.
        let cut = name(&"😀".repeat(200));
        assert_eq!(cut, format!("{}.mp4", "😀".repeat(60)));
        assert!(name(&"ab. ".repeat(100)).ends_with("ab.mp4"));
    }

    #[test]
    fn a_taken_name_gets_a_number() {
        let taken = ["Film.mp4", "Film (2).mp4"];
        assert_eq!(file_name("Film", "mp4", |name| taken.contains(&name)), "Film (3).mp4");
        assert_eq!(file_name("Film", "m/../4a", |_| false), "Film.m4a");
        assert_eq!(file_name("Film", "", |_| false), "Film");
    }
}

//! Texts the user keeps to insert them again: their limits, how they have to look for a terminal, and
//! the file for passing them on.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::clipboard::with_windows_breaks;
use crate::model::TextSnippet;
use crate::store::{new_id, Item};
use crate::{CoreError, Result};

pub const MAX_TITLE: usize = 100;
pub const MAX_TEXT: usize = 20_000;
pub const MAX_KEYWORDS: usize = 200;
pub const MAX_FIELDS: usize = 12;
pub const MAX_FIELD: usize = 32;
/// Characters of a text with all its fields filled in.
pub const MAX_INSERT: usize = 200_000;
/// Of a file to import. Nobody types as many snippets, so an own file always fits.
pub const MAX_FILE_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_IMPORT: usize = 5000;

/// Lower case, starts with a letter, then letters, digits, `_` or `-`.
pub fn is_field(name: &str) -> bool {
    let is_part = |c: char| c.is_alphabetic() || c.is_numeric() || c == '_' || c == '-';
    (1..=MAX_FIELD).contains(&name.chars().count())
        && name.starts_with(char::is_alphabetic)
        && name.chars().all(is_part)
        && name.to_lowercase() == name
}

/// What a text is inserted into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Other,
    /// Runs every line as soon as it arrives.
    Terminal,
    /// A terminal that asks by itself before it takes several lines.
    AskingTerminal,
}

const TERMINAL_CLASSES: [&str; 5] = ["ConsoleWindowClass", "PuTTY", "KiTTY", "mintty", "VirtualConsoleClass"];
const ASKING_CLASS: &str = "CASCADIA_HOSTING_WINDOW_CLASS";
const TERMINAL_PROGRAMS: [&str; 9] = [
    "alacritty.exe",
    "wezterm-gui.exe",
    "mobaxterm.exe",
    "securecrt.exe",
    "tabby.exe",
    "hyper.exe",
    "conemu.exe",
    "conemu64.exe",
    "termius.exe",
];

/// From the class of a window and the file name of its program. The class comes first, because the window
/// of a console reports the program that runs in it.
pub fn target(class: &str, process: &str) -> Target {
    let is_one_of = |names: &[&str], name: &str| names.iter().any(|known| known.eq_ignore_ascii_case(name));
    if class.eq_ignore_ascii_case(ASKING_CLASS) {
        Target::AskingTerminal
    } else if is_one_of(&TERMINAL_CLASSES, class) || is_one_of(&TERMINAL_PROGRAMS, process) {
        Target::Terminal
    } else {
        Target::Other
    }
}

/// With the line breaks of Windows. A terminal gets none at the end, so that the last line waits for the user.
pub fn prepare(text: &str, target: &Target) -> String {
    let text = match target {
        Target::Other => text,
        Target::Terminal | Target::AskingTerminal => text.trim_end_matches(['\r', '\n']),
    };
    with_windows_breaks(text)
}

/// Whether inserting this could run something before the user has seen it.
pub fn needs_question(prepared: &str, target: &Target) -> bool {
    match target {
        Target::Other => false,
        Target::Terminal => prepared.chars().any(|c| c.is_control() && c != '\t'),
        Target::AskingTerminal => prepared.chars().any(|c| c.is_control() && !matches!(c, '\t' | '\r' | '\n')),
    }
}

/// A text as base64 in a file, see [`TextSnippet::text`].
pub mod base64_text {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use serde::de::Error;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(text: &str, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&STANDARD.encode(text))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
        let bytes = STANDARD.decode(String::deserialize(deserializer)?).map_err(D::Error::custom)?;
        String::from_utf8(bytes).map_err(D::Error::custom)
    }
}

const FORMAT: u64 = 1;

/// As it stands in the file.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Plain {
    title: String,
    text: String,
    keywords: String,
    fields: Vec<String>,
}

#[derive(Serialize)]
struct Exported {
    format: u64,
    snippets: Vec<Plain>,
}

/// The entries stay raw, so that one that is wrong does not cost the others.
#[derive(Deserialize)]
struct Imported {
    format: u64,
    snippets: Vec<Value>,
}

/// A file that people can read and change.
pub fn export(list: &[TextSnippet]) -> Result<Vec<u8>> {
    let plain = |snippet: &TextSnippet| Plain {
        title: snippet.title.clone(),
        text: snippet.text.clone(),
        keywords: snippet.keywords.clone(),
        fields: snippet.fields.clone(),
    };
    let file = Exported {
        format: FORMAT,
        snippets: list.iter().map(plain).collect(),
    };
    serde_json::to_vec_pretty(&file).map_err(|error| CoreError::Invalid(error.to_string()))
}

/// The usable entries of a file, each one once and with a new id, and how many are not usable. The caller sets
/// their times. Errors: `this is not a file with text snippets`, `the file is too large`.
pub fn import(bytes: &[u8]) -> Result<(Vec<TextSnippet>, usize)> {
    let too_large = || CoreError::Invalid("the file is too large".into());
    if bytes.len() > MAX_FILE_BYTES {
        return Err(too_large());
    }
    let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let file = serde_json::from_slice::<Imported>(json).ok().filter(|file| file.format == FORMAT);
    let Some(file) = file else {
        return Err(CoreError::Invalid("this is not a file with text snippets".into()));
    };
    if file.snippets.len() > MAX_IMPORT {
        return Err(too_large());
    }
    let (mut found, mut skipped) = (Vec::<TextSnippet>::new(), 0);
    for entry in file.snippets {
        let Ok(entry) = serde_json::from_value::<Plain>(entry) else {
            skipped += 1;
            continue;
        };
        let snippet = TextSnippet {
            id: new_id(),
            title: entry.title,
            // A text field of the UI only knows this line break.
            text: entry.text.replace("\r\n", "\n").replace('\r', "\n"),
            keywords: entry.keywords,
            fields: entry.fields,
            ..TextSnippet::default()
        };
        let is_known = found.iter().any(|known| known.title == snippet.title && known.text == snippet.text);
        if snippet.validate().is_err() {
            skipped += 1;
        } else if !is_known {
            found.push(snippet);
        }
    }
    Ok((found, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn snippet(title: &str, text: &str) -> TextSnippet {
        TextSnippet {
            id: "s".into(),
            title: title.into(),
            text: text.into(),
            ..TextSnippet::default()
        }
    }

    #[test]
    fn every_text_survives_the_file() {
        for text in ["{{7*7}}", "Grüße 🦊\n\ttab", "<?php system($_GET[0]); ?>", "a\u{202e}b\u{200b}"] {
            let json = serde_json::to_string(&snippet("x", text)).unwrap();
            assert!(!json.contains(text) && json.contains("\"text64\""), "{json}");
            assert_eq!(serde_json::from_str::<TextSnippet>(&json).unwrap().text, text);
        }
        for broken in ["%%%", "Zm9v=", "/w=="] {
            assert!(
                serde_json::from_value::<TextSnippet>(json!({ "text64": broken })).is_err(),
                "{broken}"
            );
        }
    }

    /// What a tester keeps. Nothing but line breaks may ever change in it.
    const PAYLOADS: [&str; 14] = [
        "{\"a\":\"{{7*7}}\",\"b\":{\"c\":[1,{}]}}",
        "${HOME} $(id) `id` %COMSPEC% $env:PATH",
        "{{config.items()}}{% for x in y %}{{ x }}{% endfor %}#{7*7}${{<%[%'\"}}%\\.",
        r"\\srv\c$\x\..\..\windows\win.ini \x00\x41\u0000 \n\t",
        "%00%0d%0a%252e%252e%2f",
        "' OR '1'='1' -- -",
        "<img src=x onerror=alert(1)>",
        "\tGET / HTTP/1.1\n\tHost: x\n\n",
        "\u{1b}[31m\u{7}\u{8}\u{1}\u{7f}\u{85}",
        "\u{feff}a\u{200b}b\u{202e}c\u{a0}d\u{2028}e",
        "e\u{301} \u{1f98a}\u{1f469}\u{200d}\u{1f4bb} \u{10ffff}\u{fffd}",
        "  spaces at both ends  ",
        "\n",
        "a && b || c; d | e > f 2>&1 & ^g !h!",
    ];

    #[test]
    fn nothing_changes_in_a_payload() {
        for text in PAYLOADS {
            let one = snippet("x", text);
            one.validate().unwrap();
            let json = serde_json::to_string(&one).unwrap();
            assert_eq!(serde_json::from_str::<TextSnippet>(&json).unwrap().text, text);
            assert_eq!(import(&export(&[one]).unwrap()).unwrap().0[0].text, text);
            assert_eq!(prepare(text, &Target::Other), text.replace('\n', "\r\n"), "{text:?}");
            let typed = prepare(text, &Target::Terminal);
            assert_eq!(typed, text.trim_end_matches('\n').replace('\n', "\r\n"), "{text:?}");
        }
    }

    #[test]
    fn limits() {
        let refused = |change: &dyn Fn(&mut TextSnippet)| {
            let mut item = snippet("Portscan", "nmap");
            assert!(item.validate().is_ok());
            change(&mut item);
            item.validate().is_err()
        };
        assert!(refused(&|s| s.title = "  ".into()));
        assert!(refused(&|s| s.title = "x".repeat(MAX_TITLE + 1)));
        assert!(!refused(&|s| s.title = "ü".repeat(MAX_TITLE)));
        assert!(refused(&|s| s.text = String::new()));
        assert!(refused(&|s| s.text = "a\0b".into()));
        assert!(refused(&|s| s.text = "x".repeat(MAX_TEXT + 1)));
        assert!(!refused(&|s| s.text = " ".into()), "a text is never judged");
        assert!(refused(&|s| s.keywords = "x".repeat(MAX_KEYWORDS + 1)));
        assert!(refused(&|s| s.fields = vec!["a".into(); MAX_FIELDS + 1]));
        for name in ["ziel", "übung_2", "a-b", "x"] {
            assert!(!refused(&|s| s.fields = vec![name.into()]), "{name}");
        }
        for name in ["", "Ziel", "1a", "_a", "{ziel}", "a b", "a.b", &"a".repeat(MAX_FIELD + 1)] {
            assert!(refused(&|s| s.fields = vec![name.into()]), "{name}");
        }
    }

    #[test]
    fn terminals_are_recognized() {
        for class in TERMINAL_CLASSES {
            assert_eq!(target(class, "cmd.exe"), Target::Terminal, "{class}");
            assert_eq!(target(&class.to_uppercase(), ""), Target::Terminal, "{class}");
        }
        for program in TERMINAL_PROGRAMS {
            assert_eq!(target("Window Class", program), Target::Terminal, "{program}");
        }
        assert_eq!(target("x", "Alacritty.EXE"), Target::Terminal);
        assert_eq!(target(ASKING_CLASS, "WindowsTerminal.exe"), Target::AskingTerminal);
        assert_eq!(target(ASKING_CLASS, "hyper.exe"), Target::AskingTerminal, "the class comes first");
        assert_eq!(target("Notepad", "notepad.exe"), Target::Other);
        assert_eq!(target("", ""), Target::Other);
    }

    #[test]
    fn a_terminal_waits_at_the_last_line() {
        assert_eq!(prepare("a\nb\n", &Target::Terminal), "a\r\nb");
        assert_eq!(prepare("a\nb\r\n\n", &Target::AskingTerminal), "a\r\nb");
        assert_eq!(prepare("a\nb\n", &Target::Other), "a\r\nb\r\n");
        assert_eq!(prepare("a\r\nb", &Target::Other), "a\r\nb", "nothing is doubled");
    }

    #[test]
    fn what_a_terminal_would_run_needs_a_question() {
        let asks = |text: &str, target| needs_question(&prepare(text, &target), &target);
        assert!(!asks("nmap -sV\n", Target::Terminal) && !asks("a\tb", Target::Terminal));
        assert!(asks("a\nb", Target::Terminal) && !asks("a\nb", Target::AskingTerminal));
        assert!(asks("\u{1b}[201~", Target::Terminal) && asks("\u{1b}[201~", Target::AskingTerminal));
        assert!(!asks("a\nb\u{1b}", Target::Other));
    }

    #[test]
    fn a_file_can_be_passed_on() {
        let mut one = snippet("Portscan", "nmap -sV {ziel}\nläuft");
        (one.keywords, one.fields, one.created_at) = ("nmap".into(), vec!["ziel".into()], 5);
        let file = export(&[one.clone(), snippet("Portscan", "anders")]).unwrap();
        let text = String::from_utf8(file.clone()).unwrap();
        assert!(text.contains(r"nmap -sV {ziel}\nläuft") && !text.contains("text64") && !text.contains("\"id\""));
        let (back, skipped) = import(&file).unwrap();
        assert_eq!((back.len(), skipped), (2, 0));
        assert_ne!(back[0].id, back[1].id);
        let expected = TextSnippet {
            id: back[0].id.clone(),
            created_at: 0,
            ..one
        };
        assert_eq!(back[0], expected);
    }

    #[test]
    fn a_large_collection_comes_back() {
        let list: Vec<_> = (0..1200).map(|n| snippet(&format!("Payload {n}"), &"x".repeat(4000))).collect();
        let file = export(&list).unwrap();
        assert!(file.len() > 4 * 1024 * 1024);
        let (back, skipped) = import(&file).unwrap();
        assert_eq!((back.len(), skipped), (1200, 0));
    }

    #[test]
    fn a_file_of_somebody_else_is_checked() {
        let file = |value: Value| import(value.to_string().as_bytes());
        let (found, skipped) = file(json!({ "format": 1, "snippets": [
            { "title": "a", "text": "x\r\ny\rz" },
            { "title": "a", "text": "x\ny\nz", "keywords": "again" },
            { "title": "b", "text": "" },
            { "title": "c", "text": "x", "fields": ["Ziel"] },
            { "title": 7, "text": "x" },
            null,
        ], "later": true }))
        .unwrap();
        assert_eq!((found.len(), skipped), (1, 4), "the same one twice is fine");
        assert_eq!((found[0].text.as_str(), found[0].fields.len()), ("x\ny\nz", 0));
        assert!(import(b"\xEF\xBB\xBF{\"format\":1,\"snippets\":[]}").unwrap().0.is_empty());

        let message = |result: Result<(Vec<TextSnippet>, usize)>| result.unwrap_err().to_string();
        for wrong in [json!({ "format": 2, "snippets": [] }), json!([]), json!({ "snippets": [] })] {
            assert_eq!(message(file(wrong)), "this is not a file with text snippets");
        }
        assert_eq!(message(import(b"no json")), "this is not a file with text snippets");
        let many = vec![json!({ "title": "a", "text": "x" }); MAX_IMPORT + 1];
        assert_eq!(message(file(json!({ "format": 1, "snippets": many }))), "the file is too large");
        assert_eq!(message(import(&vec![b' '; MAX_FILE_BYTES + 1])), "the file is too large");
    }
}

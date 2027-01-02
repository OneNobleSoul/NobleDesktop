//! The problem report: a text the user reads, changes and passes on.
//!
//! It is built from a fixed list of facts, never from the settings as a whole, so a field somebody
//! adds to the settings later cannot end up in it.

use crate::model::{DockScreens, ModuleId, SecondCompanion, Settings, WallpaperKind, HOTKEY_ACTIONS};
use serde::Serialize;
use std::collections::BTreeMap;
use std::net::{Ipv4Addr, Ipv6Addr};

/// GitHub accepts a little more in one text.
pub const MAX_CHARS: usize = 60_000;
/// Lines of the log in a report, and characters in one of them.
const MAX_LOG_LINES: usize = 200;
const MAX_LINE: usize = 400;
/// Names shorter than this only count as a whole word, otherwise `Tim` would be found in `timeout`.
const SHORT_NAME: usize = 5;

/// Everything a look may name, as in `ui/src/lib`. Anything else was written by somebody.
pub const SCENES: &[&str] = &[
    "aurora",
    "dunes",
    "ocean",
    "rainWindow",
    "cityNight",
    "galaxy",
    "nebula",
    "mountains",
    "forestMist",
    "sakuraHill",
    "lavaLamp",
    "silk",
    "topography",
    "gridHorizon",
    "terminalRain",
    "blueprint",
    "bokeh",
    "underwater",
    "snowfield",
    "desertNight",
    "paperFolds",
    "marble",
    "inkWater",
    "hexGrid",
    "circuits",
    "candle",
    "cloudSea",
    "meadow",
    "autumnLake",
    "lighthouse",
    "planet",
    "gradientMesh",
    "koiPond",
    "nightTrain",
];
pub const SKINS: &[&str] = &[
    "midnight",
    "snow",
    "ginger",
    "tuxedo",
    "calico",
    "siamese",
    "greyTabby",
    "russianBlue",
    "sphynx",
    "bengal",
    "maine",
    "cream",
    "tortoise",
    "lilac",
    "ghost",
    "neon",
    "galaxy",
    "pixel",
    "fox",
    "arcticFox",
    "shiba",
    "rabbit",
    "redPanda",
];
pub const WIDGETS: &[&str] = &[
    "clock",
    "analogClock",
    "calendar",
    "weather",
    "tasks",
    "note",
    "habits",
    "water",
    "board",
    "reminders",
    "reading",
    "focus",
    "media",
    "system",
    "network",
    "disks",
    "mixer",
    "clipboard",
    "shelf",
    "photo",
    "countdown",
    "worldClock",
    "launcher",
    "messages",
    "moon",
    "quote",
    "playtime",
    "crosshair",
    "agents",
];

/// Everything a report may say. Names of scenes, widgets, skins and the like are only given when they
/// are on the built-in list, otherwise as `other`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Facts {
    pub version: String,
    /// Such as `10.0.26100`.
    pub windows: String,
    pub webview: String,
    pub language: String,
    pub minutes_running: u64,
    /// The run before ended without cleaning up.
    pub crashed_before: bool,
    pub monitors: Vec<MonitorFacts>,
    /// Name and driver version.
    pub graphics: Vec<(String, String)>,
    /// What the web view draws with.
    pub renderer: String,
    /// Title and lines of the other sections: modules, look, performance, dock, hotkeys, changes in
    /// Windows with their age, numbers of things. Numbers and ids only, no text of the user.
    pub sections: Vec<(&'static str, Vec<String>)>,
}

/// A monitor without its device name.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MonitorFacts {
    pub index: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f64,
    pub primary: bool,
}

impl Facts {
    /// The report with English headings, at most [`MAX_CHARS`]. `log` comes last, each line through
    /// [`redact`]. When it gets too long, the oldest lines of the log go first.
    pub fn render(&self, log: &str, secrets: &[String]) -> String {
        let mut text = String::from("NobleDesktop problem report\n");
        let mut section = |title: &str, lines: &[String]| {
            text.push_str(&format!("\n{title}\n"));
            for line in lines {
                text.push_str(&format!("  {}\n", shortened(&clean(line))));
            }
        };
        section(
            "App",
            &[
                format!("version {}, running for {} minutes", known(&self.version), self.minutes_running),
                if self.crashed_before {
                    "the last run did not end normally".into()
                } else {
                    "the last run ended normally".into()
                },
                format!(
                    "Windows {}, WebView2 {}, language {}",
                    known(&self.windows),
                    known(&self.webview),
                    known(&self.language)
                ),
            ],
        );
        let monitors = self.monitors.iter().map(|m| {
            let primary = if m.primary { ", primary" } else { "" };
            format!(
                "{}: {} x {} at {},{}, scale {}{primary}",
                m.index, m.width, m.height, m.x, m.y, m.scale
            )
        });
        section("Monitors", &or_unknown(monitors.collect()));
        let cards = self
            .graphics
            .iter()
            .map(|(name, driver)| format!("{}, driver {}", known(name), known(driver)));
        let mut graphics = or_unknown(cards.collect());
        graphics.push(format!("renderer: {}", known(&self.renderer)));
        section("Graphics", &graphics);
        for (title, lines) in &self.sections {
            section(title, lines);
        }

        text.push_str("\nLog\n");
        let mut left = MAX_CHARS.saturating_sub(text.chars().count());
        let mut lines = Vec::new();
        for line in log.lines().rev().filter(|line| !line.trim().is_empty()).take(MAX_LOG_LINES) {
            let line = format!("  {}\n", shortened(&redact(line, secrets)));
            let Some(rest) = left.checked_sub(line.chars().count()) else {
                break;
            };
            left = rest;
            lines.push(line);
        }
        if lines.is_empty() {
            lines.push("  empty\n".into());
        }
        text.extend(lines.into_iter().rev());
        text.chars().take(MAX_CHARS).collect()
    }
}

fn known(text: &str) -> &str {
    Some(text.trim()).filter(|text| !text.is_empty()).unwrap_or("unknown")
}

fn or_unknown(lines: Vec<String>) -> Vec<String> {
    if lines.is_empty() {
        vec!["unknown".into()]
    } else {
        lines
    }
}

fn shortened(line: &str) -> String {
    match line.char_indices().nth(MAX_LINE) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_owned(),
    }
}

/// How many things there are, and the changes in Windows with their age.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Numbers {
    /// What is counted and how many there are.
    pub counts: Vec<(&'static str, usize)>,
    /// Id of a change and its age in days.
    pub changes: Vec<(&'static str, i64)>,
    /// Combinations another program holds.
    pub taken_hotkeys: Vec<String>,
}

/// The sections about the settings. Takes single values out of them, each from a fixed list or a number.
pub fn sections(settings: &Settings, numbers: &Numbers) -> Vec<(&'static str, Vec<String>)> {
    let modules = |on: bool| {
        let names = settings
            .modules
            .iter()
            .filter(|(_, is_on)| **is_on == on)
            .map(|(module, _)| id(module));
        listed(names.collect())
    };
    let is_on = |module: ModuleId| settings.modules.get(&module).copied().unwrap_or(false);

    let look = &settings.appearance;
    let wallpaper = match look.wallpaper.kind {
        WallpaperKind::Scene => format!("scene {}", built_in(SCENES, &look.wallpaper.scene)),
        kind => id(&kind),
    };
    let mut widgets: BTreeMap<&str, usize> = BTreeMap::new();
    for widget in &look.widgets {
        *widgets.entry(built_in(WIDGETS, &widget.kind)).or_default() += 1;
    }

    let defaults = Settings::default();
    let changed = HOTKEY_ACTIONS.iter().map(|(action, _)| *action);
    let changed = changed.filter(|action| settings.hotkeys.get(*action) != defaults.hotkeys.get(*action));
    let taken = numbers
        .taken_hotkeys
        .iter()
        .map(|keys| keys.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '+').collect());

    let speed = &settings.performance;
    let pauses = [
        (speed.pause_on_fullscreen, "full screen"),
        (speed.pause_on_battery, "battery"),
        (speed.pause_when_covered, "covered"),
    ];
    let pauses = pauses.iter().filter(|(on, _)| *on).map(|(_, name)| (*name).to_owned());

    vec![
        (
            "Modules",
            vec![format!("on: {}", modules(true)), format!("off: {}", modules(false))],
        ),
        (
            "Look",
            vec![
                format!(
                    "{wallpaper}, material {}, effect {}",
                    id(&look.surface.material),
                    id(&look.effects.kind)
                ),
                format!(
                    "companion {} {}, screen {}{}{}{}{}, cursor {} {} px",
                    built_in(SKINS, &look.companion.skin),
                    id(&look.companion.behavior),
                    settings.companion.monitor + 1,
                    if settings.companion.everywhere { " and all others" } else { "" },
                    match (settings.companion.behind, settings.companion.climb) {
                        (true, _) => ", behind the windows",
                        (false, true) => "",
                        (false, false) => ", does not climb",
                    },
                    if settings.companion.awake { ", always awake" } else { "" },
                    second_animal(&settings.companion.second),
                    id(&look.cursor.shape),
                    look.cursor.size
                ),
                format!(
                    "widgets: {}",
                    listed(widgets.iter().map(|(kind, count)| format!("{kind} {count}")).collect())
                ),
            ],
        ),
        (
            "Dock",
            vec![format!(
                "{}, {} px, taskbar {}, {}{}",
                id(&look.dock.edge),
                look.dock.icon_size,
                if settings.dock.hide_taskbar && is_on(ModuleId::Dock) {
                    "hidden"
                } else {
                    "visible"
                },
                if settings.dock.autohide { "hides itself" } else { "always there" },
                match settings.dock.screens {
                    DockScreens::Main => "",
                    DockScreens::All => ", on all screens",
                    DockScreens::Chosen => ", on chosen screens",
                }
            )],
        ),
        (
            "Performance",
            vec![
                format!("{} pictures per second, scale {}", speed.wallpaper_fps, speed.render_scale),
                format!("pauses for: {}", listed(pauses.collect())),
            ],
        ),
        (
            "Start and discreet mode",
            vec![
                format!(
                    "with Windows: {}, hidden: {}",
                    yes(settings.startup.autostart),
                    yes(settings.startup.start_hidden)
                ),
                format!("asks for new versions: {}", yes(settings.startup.check_updates)),
                format!(
                    "discreet: {}, in calls: {}",
                    yes(settings.discreet.enabled),
                    yes(settings.discreet.auto)
                ),
            ],
        ),
        (
            "Hotkeys",
            vec![
                format!("changed: {}", listed(changed.map(str::to_owned).collect())),
                format!("taken by another program: {}", listed(taken.collect())),
            ],
        ),
        (
            "Changed in Windows",
            vec![listed(
                numbers
                    .changes
                    .iter()
                    .map(|(name, days)| format!("{name} for {days} days"))
                    .collect(),
            )],
        ),
        (
            "Numbers",
            vec![listed(
                numbers.counts.iter().map(|(name, count)| format!("{name} {count}")).collect(),
            )],
        ),
    ]
}

fn yes(on: bool) -> &'static str {
    if on {
        "yes"
    } else {
        "no"
    }
}

fn listed(items: Vec<String>) -> String {
    if items.is_empty() {
        "none".into()
    } else {
        items.join(", ")
    }
}

/// Without its name, which the user has chosen.
fn second_animal(second: &SecondCompanion) -> String {
    if !second.enabled {
        return String::new();
    }
    let place = if second.apart {
        format!("own screen {}", second.monitor + 1)
    } else {
        "with the first".into()
    };
    format!(
        ", second {} {}, {place}",
        built_in(SKINS, &second.look.skin),
        id(&second.look.behavior)
    )
}

fn built_in<'a>(list: &[&'a str], id: &str) -> &'a str {
    list.iter().find(|known| **known == id).copied().unwrap_or("other")
}

/// Name of a value in the settings file. Only for enums without text in them.
fn id(value: &impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => name,
        _ => "other".into(),
    }
}

/// Takes everything personal out of a line of the log, rather too much than too little. In this
/// order: control and direction characters, what stands in quotes or backticks, links, paths
/// except for the extension, mail and IP addresses, and the names in `secrets` without regard to
/// case. Version numbers, error codes and places in the source code stay. A second run changes nothing.
pub fn redact(line: &str, secrets: &[String]) -> String {
    let line = without_quotes(&clean(line));
    let line = without_addresses(&without_paths(&without_links(&line)));
    without_names(&line, secrets)
}

/// One line without characters that do something instead of being read.
fn clean(line: &str) -> String {
    line.chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| {
            !c.is_control() && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
        })
        .collect()
}

/// Errors of serde and panics about a wrong place in a text quote what they have read.
fn without_quotes(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((at, open)) = rest.char_indices().find(|(_, c)| "\"`'„“‚‘»«”".contains(*c)) {
        let inside = &rest[at + open.len_utf8()..];
        let ends = match open {
            '"' | '`' | '\'' => String::from(open),
            '„' => "“”\"".into(),
            '“' | '”' => "”\"".into(),
            '‚' => "‘’'".into(),
            '‘' => "’'".into(),
            '»' => "«".into(),
            _ => "»".into(),
        };
        let mut is_escaped = false;
        let end = inside.char_indices().find(|(at, c)| {
            if std::mem::take(&mut is_escaped) {
                return false;
            }
            is_escaped = *c == '\\';
            // An apostrophe stands between two letters.
            ends.contains(*c) && !(*c == '\'' && inside[at + 1..].starts_with(char::is_alphanumeric))
        });
        out.push_str(&rest[..at]);
        out.push(open);
        let is_apostrophe = open == '\'' && (end.is_none() || rest[..at].ends_with(char::is_alphanumeric));
        rest = match end {
            _ if is_apostrophe => inside,
            Some((end, close)) => {
                out.push('…');
                out.push(close);
                &inside[end + close.len_utf8()..]
            }
            // Whatever it is, it goes on until the end.
            None => {
                out.push('…');
                return out;
            }
        };
    }
    out + rest
}

fn without_links(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    loop {
        let scheme = rest.find("://").map(|at| {
            let is_scheme = |c: char| c.is_ascii_alphanumeric() || "+-.".contains(c);
            rest[..at].trim_end_matches(is_scheme).len()
        });
        let name = (0..rest.len()).find(|&at| {
            let is_edge = !rest.as_bytes()[..at].last().is_some_and(u8::is_ascii_alphanumeric);
            is_edge
                && rest.as_bytes()[at..]
                    .get(..4)
                    .is_some_and(|start| start.eq_ignore_ascii_case(b"www."))
        });
        let Some(at) = [scheme, name].into_iter().flatten().min() else {
            return out + rest;
        };
        out.push_str(&rest[..at]);
        out.push_str("<link>");
        let is_end = |c: char| c == ' ' || "\"'<>".contains(c);
        rest = &rest[at..];
        rest = &rest[rest.find(is_end).unwrap_or(rest.len())..];
    }
}

/// Ends of a folder name cannot be told from the text around it. So everything goes up to a character no
/// file name has, or to the colon in front of an error.
fn without_paths(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = path_start(rest) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        // These hold characters that would end the path.
        let skip = ["\\\\?\\", "\\\\.\\", "\\??\\", "file:"]
            .iter()
            .find(|start| rest.starts_with(**start));
        let skip = skip.map_or(2, |start| start.len());
        let end = rest.char_indices().find(|(at, c)| {
            let is_drive = || rest[at + 1..].starts_with(['\\', '/']);
            *at >= skip && ("<>\"|?*".contains(*c) || *c == ':' && !is_drive())
        });
        let path = &rest[..end.map_or(rest.len(), |(at, _)| at)];
        let name = path.trim_end_matches([' ', ')', ',', ';', '.', '\'']).rsplit(['\\', '/']).next();
        let extension = name.and_then(|name| Some(name.rsplit_once('.')?.1));
        out.push_str("<path>");
        if let Some(extension) = extension.filter(|e| (1..=5).contains(&e.len()) && e.bytes().all(|b| b.is_ascii_alphanumeric())) {
            out.push('.');
            out.push_str(&extension.to_ascii_lowercase());
        }
        rest = &rest[path.len()..];
    }
    out + rest
}

fn path_start(text: &str) -> Option<usize> {
    const STARTS: [&str; 9] = [
        "\\\\",
        "\\??\\",
        "\\device\\",
        "\\users\\",
        "/users/",
        "/home/",
        "/root/",
        "/mnt/",
        "file:",
    ];
    let bytes = text.as_bytes();
    (0..bytes.len()).find(|&at| {
        let is_edge = at == 0 || !bytes[at - 1].is_ascii_alphanumeric();
        let here = &bytes[at..];
        let starts = |start: &str| here.get(..start.len()).is_some_and(|b| b.eq_ignore_ascii_case(start.as_bytes()));
        let is_drive = here[0].is_ascii_alphabetic() && here.get(1) == Some(&b':') && matches!(here.get(2), Some(b'\\' | b'/'));
        let is_share = here.starts_with(b"//") && here.get(2).is_some_and(u8::is_ascii_alphanumeric);
        is_edge && (is_drive || is_share) || STARTS.iter().any(|start| starts(start))
    })
}

/// Mail and IP addresses, network cards and accounts.
fn without_addresses(text: &str) -> String {
    let is_part = |c: char| c.is_alphanumeric() || "._-+@:%".contains(c);
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(is_part) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let word = &rest[..rest.find(|c| !is_part(c)).unwrap_or(rest.len())];
        rest = &rest[word.len()..];
        let core = word.trim_end_matches([':', '.', '-']);
        match address_kind(core) {
            Some(kind) => {
                out.push_str(kind);
                out.push_str(&word[core.len()..]);
            }
            None => out.push_str(word),
        }
    }
    out + rest
}

fn address_kind(word: &str) -> Option<&'static str> {
    // `2560x1440@1.25` is a monitor.
    if word.split_once('@').is_some_and(|(_, host)| host.contains(char::is_alphabetic)) {
        return Some("<mail>");
    }
    if word.starts_with("S-1-") {
        return Some("<account>");
    }
    let host = word.split('%').next().unwrap_or_default();
    let without_port = host.split_once(':').map_or(host, |(host, _)| host);
    if without_port.parse::<Ipv4Addr>().is_ok() || host.len() > 2 && host.parse::<Ipv6Addr>().is_ok() {
        return Some("<ip>");
    }
    let is_card = [':', '-'].iter().any(|separator| {
        let parts: Vec<&str> = word.split(*separator).collect();
        parts.len() == 6
            && parts
                .iter()
                .all(|part| part.len() == 2 && part.bytes().all(|b| b.is_ascii_hexdigit()))
    });
    is_card.then_some("<card>")
}

/// A name inside of a longer word takes the whole word along, because the rest would give it away.
fn without_names(text: &str, secrets: &[String]) -> String {
    let fold = |c: char| c.to_lowercase().next().unwrap_or(c);
    let chars: Vec<char> = text.chars().collect();
    let folded: Vec<char> = chars.iter().map(|c| fold(*c)).collect();
    let mut is_hidden = vec![false; chars.len()];
    for secret in secrets {
        let name: Vec<char> = secret.trim().chars().map(fold).collect();
        // A single letter says nothing and is everywhere.
        if name.len() < 2 {
            continue;
        }
        for (at, found) in folded.windows(name.len()).enumerate() {
            if found != name {
                continue;
            }
            let (mut start, mut end) = (at, at + name.len());
            while start > 0 && chars[start].is_alphanumeric() && chars[start - 1].is_alphanumeric() {
                start -= 1;
            }
            while end < chars.len() && chars[end - 1].is_alphanumeric() && chars[end].is_alphanumeric() {
                end += 1;
            }
            let is_whole = end - start == name.len();
            let is_ours = folded[start..end].iter().collect::<String>() == "nobledesktop";
            if is_whole || name.len() >= SHORT_NAME && !is_ours {
                is_hidden[start..end].fill(true);
            }
        }
    }
    let mut out = String::new();
    for (at, c) in chars.into_iter().enumerate() {
        match (is_hidden[at], at > 0 && is_hidden[at - 1]) {
            (false, _) => out.push(c),
            (true, false) => out.push_str("<name>"),
            (true, true) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Cursor, PinnedApp, WidgetInstance};

    fn secrets() -> Vec<String> {
        ["Mara Müller", "Mara", "Müller", "DESKTOP-7QX41", "Familienchat", "Tim", "M", ""]
            .map(String::from)
            .to_vec()
    }

    /// Runs every line twice, because the log is written through the same function.
    fn check(cases: &[(&str, &str)]) {
        for (line, expected) in cases {
            let once = redact(line, &secrets());
            assert_eq!(once, *expected, "{line}");
            assert_eq!(redact(&once, &secrets()), once, "twice: {line}");
        }
    }

    #[test]
    fn paths_lose_everything_but_the_extension() {
        check(&[
            (
                r"C:\Users\Mara\AppData\Roaming\NobleDesktop\notes.json: Access is denied. (os error 5)",
                "<path>.json: Access is denied. (os error 5)",
            ),
            (
                r"media: \\nas\mara privat\Urlaub 2026 (1).JPG: not found",
                "media: <path>.jpg: not found",
            ),
            (r"moved C:\Geheim\a b.txt, D:\Noch Geheimer\c.png: busy", "moved <path>.png: busy"),
            (r"open d:/Fotos/Mara.PNG because Anna has it open", "open <path>"),
            (r"(C:\Users\Mara\x.toml)", "(<path>.toml"),
            (r"\\?\UNC\nas\privat\x.exe: 5", "<path>.exe: 5"),
            (r"\\?\C:\Users\Mara\x.exe: 5", "<path>.exe: 5"),
            (r"\??\C:\Users\Mara\x.exe: 5", "<path>.exe: 5"),
            (r"\Device\HarddiskVolume3\Users\Mara\x.exe", "<path>.exe"),
            ("//nas/privat/liste.ods: gone", "<path>.ods: gone"),
            ("/home/mara/Dokumente/liste.ods: gone", "<path>.ods: gone"),
            ("/Users/mara/x: gone", "<path>: gone"),
            ("file:C:/Users/mara/x.html", "<path>.html"),
            (r"C:\Users\Mara\AppData\Local\Geheimes Projekt", "<path>"),
            (r"C:\a\Brief.An Anna: x", "<path>: x"),
        ]);
    }

    #[test]
    fn links_and_addresses_go() {
        check(&[
            (
                "weather: https://api.open-meteo.com/v1/forecast?latitude=52.5&longitude=13.4 timed out",
                "weather: <link> timed out",
            ),
            ("ical (webcal://host/private-3f2a/basic.ics) failed", "ical (<link> failed"),
            ("see WWW.example.org/mara, please", "see <link> please"),
            ("awww. nothing", "awww. nothing"),
            ("https://a.example https://b.example", "<link> <link>"),
            ("mail mara@example.org, retry", "mail <mail>, retry"),
            ("to=mara.m+x@müller.example.", "to=<mail>."),
            ("matrix @mara:example.org", "matrix <mail>"),
            ("peer=192.168.178.24:443 and 10.0.0.1.", "peer=<ip> and <ip>."),
            (
                "fe80::1ff:fe23:4567:890a%12 and [2001:db8::1]:8080 and ::1",
                "<ip> and [<ip>]:8080 and <ip>",
            ),
            ("card 00-1A-2b-3C-4d-5E and 00:1A:2b:3C:4d:5E", "card <card> and <card>"),
            ("account S-1-5-21-1111111111-2222222222-3333333333-1001", "account <account>"),
        ]);
    }

    #[test]
    fn quoted_texts_go() {
        check(&[
            (
                r#"settings: invalid type: string "Liebes \"Tagebuch\" heute", expected u32 at line 3 column 9"#,
                r#"settings: invalid type: string "…", expected u32 at line 3 column 9"#,
            ),
            (
                "panic: byte index 1 is not a char boundary; it is inside 'ü' (bytes 0..2) of `über Geld reden",
                "panic: byte index 1 is not a char boundary; it is inside '…' (bytes 0..2) of `…",
            ),
            (
                "unknown variant `mein Geheimnis`, expected one of `a`, `b`",
                "unknown variant `…`, expected one of `…`, `…`",
            ),
            ("Der Ordner „Steuer 2026“ fehlt, »Anna« auch", "Der Ordner „…“ fehlt, »…« auch"),
            ("the look 'Mara's look' doesn't exist", "the look '…' doesn't exist"),
            (
                r#"boards: Io("C:\\Users\\Mara\\a b.json", Os { code: 5 })"#,
                r#"boards: Io("…", Os { code: 5 })"#,
            ),
        ]);
    }

    #[test]
    fn names_go_without_regard_to_case() {
        check(&[
            (
                "service familienCHAT of mara müller on desktop-7qx41 failed",
                "service <name> of <name> on <name> failed",
            ),
            (
                "user MARA, folder MÜLLERS, host x-desktop-7qx41",
                "user <name>, folder <name>, host x-<name>",
            ),
            // What is left of a longer word would tell the name.
            ("FamilienchatNeu", "<name>"),
            ("Tim has a timeout of 5 M", "<name> has a timeout of 5 M"),
        ]);
        let owner = ["Noble".to_owned()];
        assert_eq!(
            redact("NobleDesktop 0.1.0 starts for noble", &owner),
            "NobleDesktop 0.1.0 starts for <name>"
        );
    }

    #[test]
    fn what_helps_to_find_the_fault_stays() {
        for line in [
            "2026-12-30 09:12:04 NobleDesktop 0.3.0 starts on Windows build 26100",
            "webview 131.0.2903.86 driver 31.0.15.3623",
            "monitors: 2560x1440@1.25 1920x1080@1",
            "panic: panicked at src\\windows.rs:233:9: window wallpaper-0: SetWindowPos failed (0x80070005)",
            "noble_win::apps: element not found. (0x80070490)",
            "hotkey Ctrl+Alt+V: taken",
            "script in hub: TypeError: x is not a function",
            "",
        ] {
            assert_eq!(redact(line, &secrets()), line);
        }
    }

    #[test]
    fn a_line_stays_one_line() {
        assert_eq!(redact("a\r\nb\tc\u{202e}gnp.exe\0\u{feff}", &[]), "a  b cgnp.exe");
    }

    #[test]
    fn any_text_survives() {
        // Places in the text are bytes, so letters of several bytes must not be cut.
        for text in [
            "ü:\\ö",
            "„",
            "'",
            "\\",
            "://",
            "www.",
            "ä@ö",
            "C:\\ü.ü",
            "…\"…",
            "file:",
            "\\\\",
            "a'b'c",
            "»ü",
            "\\\\?\\ü",
            "İstanbul",
        ] {
            for secret in ["ü", "İstanbul", "ö.ö"] {
                redact(text, &[secret.to_owned()]);
            }
        }
    }

    #[test]
    fn the_report_shows_the_facts_and_the_log() {
        let facts = Facts {
            version: "0.1.0".into(),
            windows: "10.0.26100".into(),
            language: "de".into(),
            minutes_running: 41,
            crashed_before: true,
            monitors: vec![MonitorFacts {
                width: 2560,
                height: 1440,
                scale: 1.25,
                primary: true,
                ..MonitorFacts::default()
            }],
            graphics: vec![("Card\r\nLog".into(), String::new())],
            sections: vec![("Numbers", vec!["notes 5".into()])],
            ..Facts::default()
        };
        let text = facts.render("first\n\n  C:\\Users\\Mara\\x.txt: no\n", &secrets());
        assert_eq!(
            text,
            "NobleDesktop problem report\n\nApp\n  version 0.1.0, running for 41 minutes\n  the last run did not end normally\n  \
             Windows 10.0.26100, WebView2 unknown, language de\n\nMonitors\n  0: 2560 x 1440 at 0,0, scale 1.25, primary\n\n\
             Graphics\n  Card  Log, driver unknown\n  renderer: unknown\n\nNumbers\n  notes 5\n\nLog\n  first\n    <path>.txt: no\n"
        );
        let empty = Facts::default().render("", &[]);
        assert!(
            empty.contains("Monitors\n  unknown\n") && empty.ends_with("Log\n  empty\n"),
            "{empty}"
        );
    }

    #[test]
    fn the_oldest_lines_go_first() {
        let log = |count: usize, text: &str| (0..count).map(|n| format!("line {n} {text}\n")).collect::<String>();
        let report = Facts::default().render(&log(1000, ""), &[]);
        assert!(report.ends_with("  line 999 \n") && report.contains("line 800 ") && !report.contains("line 799 "));

        let report = Facts::default().render(&log(1000, &"ü ".repeat(5000)), &[]);
        assert!(report.chars().count() <= MAX_CHARS && report.contains("line 999 ") && !report.contains("line 800 "));
        assert!(report.lines().all(|line| line.chars().count() < MAX_LINE + 10));
    }

    /// Whatever the user can write down has to stay out.
    #[test]
    fn no_text_of_the_user_gets_in() {
        const PRIVATE: &str = "private";
        fn fill(value: &mut serde_json::Value) {
            match value {
                serde_json::Value::String(text) => *text = PRIVATE.into(),
                serde_json::Value::Array(list) => list.iter_mut().for_each(fill),
                serde_json::Value::Object(fields) => fields.values_mut().for_each(fill),
                _ => {}
            }
        }
        let mut settings = Settings::default();
        settings.appearance.wallpaper.scene = PRIVATE.into();
        settings.appearance.companion.skin = PRIVATE.into();
        settings.appearance.companion.name = PRIVATE.into();
        settings.companion.second.enabled = true;
        settings.companion.second.look.name = PRIVATE.into();
        settings.companion.second.look.skin = PRIVATE.into();
        settings.screenshot.folder = PRIVATE.into();
        settings.appearance.widgets = ["clock", "clock", "guest-private", PRIVATE]
            .map(|kind| WidgetInstance {
                kind: kind.into(),
                ..WidgetInstance::default()
            })
            .to_vec();
        settings.appearance.cursor = Cursor::default();
        settings.dock.pinned = vec![PinnedApp {
            name: PRIVATE.into(),
            target: PRIVATE.into(),
            id: PRIVATE.into(),
        }];
        settings.hotkeys.insert("palette".into(), PRIVATE.into());
        settings.hotkeys.insert(PRIVATE.into(), PRIVATE.into());
        settings.active_look = Some(PRIVATE.into());
        // The rest at once: every list and text that the settings allow to be anything.
        let mut weather = serde_json::to_value(&settings.weather).unwrap();
        fill(&mut weather["label"]);
        settings.weather = serde_json::from_value(weather).unwrap();
        settings.guard.keywords = vec![PRIVATE.into()];
        settings.blocker.domains = vec![PRIVATE.into()];
        settings.recorder.folder = PRIVATE.into();

        let numbers = Numbers {
            counts: vec![("notes", 5)],
            changes: vec![("hosts", 3)],
            taken_hotkeys: vec!["Ctrl+Alt+V".into()],
        };
        let facts = Facts {
            sections: sections(&settings, &numbers),
            ..Facts::default()
        };
        let report = facts.render("", &[]);
        assert!(!report.to_lowercase().contains(PRIVATE), "{report}");
        for part in [
            "scene other",
            "companion other roam",
            "second other roam, with the first",
            "clock 2, other 2",
            "changed: palette",
            "Ctrl+Alt+V",
            "hosts for 3 days",
            "notes 5",
        ] {
            assert!(report.contains(part), "{part}: {report}");
        }
    }

    #[test]
    fn docks_and_animals_are_only_named_when_there_are_more() {
        let lines = |change: &dyn Fn(&mut Settings)| {
            let mut settings = Settings::default();
            change(&mut settings);
            format!("{:?}", sections(&settings, &Numbers::default()))
        };
        let usual = lines(&|_| {});
        assert!(!usual.contains(", second") && !usual.contains("on all screens"), "{usual}");
        assert!(lines(&|s| s.dock.screens = DockScreens::All).contains("always there, on all screens"));
        assert!(lines(&|s| s.dock.screens = DockScreens::Chosen).contains("always there, on chosen screens"));
        let apart = lines(&|s| (s.companion.second.enabled, s.companion.second.apart) = (true, true));
        assert!(
            apart.contains(", second ginger roam, own screen 2, cursor") && !apart.contains("Mia"),
            "{apart}"
        );
    }

    /// The names come from the UI, which has the lists.
    #[test]
    fn built_in_names_match_the_ui() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/lib/");
        for (file, list, names) in [
            ("scenes/catalog.ts", "SCENE_IDS", SCENES),
            ("companion/skins.ts", "SKIN_IDS", SKINS),
            ("widgets/registry.ts", "WIDGET_KINDS", WIDGETS),
        ] {
            let text = std::fs::read_to_string(format!("{root}{file}")).unwrap();
            let start = text.find(&format!("export const {list} = [")).unwrap();
            let body = &text[start..][..text[start..].find("] as const").unwrap()];
            let ui: Vec<&str> = body.split('\'').skip(1).step_by(2).collect();
            assert_eq!(ui, names, "{file}");
        }
    }
}

//! Looks: built-in ones, the user's own collection and the exchange format for files.
//!
//! Look files come from strangers. Reading one validates every field, and nothing in it can point
//! to a file or a network share.

use crate::model::{Appearance, AppearancePart, CompanionBed, LocalText, Look, Settings, WallpaperKind, Wear, WidgetInstance};
use crate::store::write_atomic;
use crate::{CoreError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/builtin_looks.rs"));
}

/// Version of the file format.
pub const FORMAT: u32 = 1;
/// Largest look file that is read.
pub const MAX_FILE_BYTES: usize = 256 * 1024;

const MAX_ID: usize = 48;
const MAX_NAME: usize = 60;
const MAX_DESCRIPTION: usize = 300;
const MAX_AUTHOR: usize = 60;
const MAX_TAGS: usize = 12;
const MAX_TAG: usize = 24;

/// Windows treats these as devices, with any extension.
const RESERVED_NAMES: [&str; 4] = ["con", "prn", "aux", "nul"];

/// The looks that ship with the app, in the order of their file names.
pub fn builtin() -> Vec<Look> {
    let parsed = embedded::FILES.iter().filter_map(|bytes| parse_look(bytes).ok());
    parsed.map(|look| Look { builtin: true, ..look }).collect()
}

/// Reads a look file from an untrusted source.
///
/// Missing fields get the default appearance. References to local files are removed, see [`serialize_look`].
pub fn parse_look(bytes: &[u8]) -> Result<Look> {
    let mut look = read_look(bytes)?;
    remove_local_files(&mut look.appearance);
    Ok(look)
}

/// Writes a look for sharing. Paths of images and videos are left out: they do not work on another
/// PC and often contain the name of the user.
pub fn serialize_look(look: &Look) -> Result<Vec<u8>> {
    let mut shared = checked(look.clone())?;
    remove_local_files(&mut shared.appearance);
    to_file(&shared)
}

/// Puts a look into the settings, except for the parts the user wants to keep.
///
/// A look that brings no clothes or bed of its own leaves those of the companion alone.
/// A mix of two looks is no longer the chosen look, so `active_look` stays empty in that case.
pub fn apply(settings: &mut Settings, look: &Look, keep: &[AppearancePart]) {
    let current = std::mem::replace(&mut settings.appearance, look.appearance.clone());
    let next = &mut settings.appearance;
    if next.companion.wear == Wear::default() {
        next.companion.wear = current.companion.wear;
    }
    if next.companion.bed == CompanionBed::default() {
        next.companion.bed = current.companion.bed;
    }
    for part in keep {
        copy_part(*part, &current, next);
    }
    settings.active_look = keep.is_empty().then(|| look.id.clone());
}

fn copy_part(part: AppearancePart, from: &Appearance, to: &mut Appearance) {
    match part {
        AppearancePart::Wallpaper => to.wallpaper.clone_from(&from.wallpaper),
        AppearancePart::Palette => to.palette.clone_from(&from.palette),
        AppearancePart::Material => to.surface.clone_from(&from.surface),
        AppearancePart::Effects => to.effects.clone_from(&from.effects),
        AppearancePart::Companion => to.companion.clone_from(&from.companion),
        AppearancePart::Cursor => to.cursor.clone_from(&from.cursor),
        AppearancePart::Dock => to.dock.clone_from(&from.dock),
        AppearancePart::Widgets => to.widgets.clone_from(&from.widgets),
    }
}

/// What a look for a game leaves alone: a dock that moves changes the space for windows while the game
/// starts, and many games show the pointer.
const NOT_IN_GAMES: [AppearancePart; 2] = [AppearancePart::Dock, AppearancePart::Cursor];
const IN_GAMES: [AppearancePart; 6] = [
    AppearancePart::Wallpaper,
    AppearancePart::Palette,
    AppearancePart::Material,
    AppearancePart::Effects,
    AppearancePart::Companion,
    AppearancePart::Widgets,
];

/// An appearance and the look it came from.
pub type Face = (Appearance, Option<String>);

/// The look from before a game, and what was set for the game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeptLook {
    before: Face,
    set: Appearance,
}

impl KeptLook {
    /// Puts a look into the settings for the time of a game. They name no chosen look then, so that one the
    /// user chooses meanwhile can be told apart.
    pub fn apply(settings: &mut Settings, look: &Look) -> Self {
        let before = (settings.appearance.clone(), settings.active_look.clone());
        apply(settings, look, &NOT_IN_GAMES);
        sanitize(&mut settings.appearance);
        let set = settings.appearance.clone();
        Self { before, set }
    }

    /// Gives back every part that is still as the game got it, and returns the look from before when something
    /// of the user stays. Nobody would see that one again otherwise.
    pub fn give_back(&self, settings: &mut Settings) -> Option<&Face> {
        let mut face = (std::mem::take(&mut settings.appearance), settings.active_look.take());
        let is_back = self.take_out(&mut face);
        (settings.appearance, settings.active_look) = face;
        (!is_back).then_some(&self.before)
    }

    /// For a way back that was noted during the game: it must not lead to the look of the game.
    pub fn mend(&self, face: &mut Face) {
        if face.1.is_none() && IN_GAMES.iter().all(|part| self.is_untouched(*part, &face.0)) {
            self.take_out(face);
        }
    }

    /// Returns whether all of it is as before, apart from the parts a game leaves alone.
    fn take_out(&self, face: &mut Face) -> bool {
        // Written down, but the app has crashed before the look was set.
        if *face == self.before {
            return true;
        }
        let (now, active_look) = face;
        if active_look.is_some() {
            return false;
        }
        let (before, look_before) = &self.before;
        for part in IN_GAMES {
            if self.is_untouched(part, now) {
                copy_part(part, before, now);
            }
        }
        if now == before {
            active_look.clone_from(look_before);
        }
        IN_GAMES.iter().all(|part| is_same(*part, before, now))
    }

    /// Whether a part is still as the game got it. Widgets note in their options what they show, so those of the
    /// game only count as changed when the user arranges them. Without widgets of its own the game shows those
    /// of the user, and then every change counts.
    fn is_untouched(&self, part: AppearancePart, now: &Appearance) -> bool {
        let is_only_used =
            || part == AppearancePart::Widgets && has_same_places(&self.set, now) && !has_same_places(&self.set, &self.before.0);
        is_same(part, &self.set, now) || is_only_used()
    }
}

/// The same widgets in the same places, whatever they show.
fn has_same_places(a: &Appearance, b: &Appearance) -> bool {
    let place = |widget: &WidgetInstance| WidgetInstance {
        config: Default::default(),
        ..widget.clone()
    };
    a.widgets.iter().map(place).eq(b.widgets.iter().map(place))
}

fn is_same(part: AppearancePart, a: &Appearance, b: &Appearance) -> bool {
    let mut copy = b.clone();
    copy_part(part, a, &mut copy);
    copy == *b
}

/// Parses and validates without touching local paths, which are fine in the user's own collection.
fn read_look(bytes: &[u8]) -> Result<Look> {
    if bytes.len() > MAX_FILE_BYTES {
        return invalid("the file is too large for a look");
    }
    let json = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let look: Look = serde_json::from_slice(json).map_err(|e| CoreError::Invalid(format!("not a look file: {e}")))?;
    if look.format != FORMAT {
        return invalid(&format!("look format {} is not supported", look.format));
    }
    checked(look)
}

/// Validates all texts and brings the appearance into its documented ranges.
fn checked(mut look: Look) -> Result<Look> {
    check_id(&look.id)?;
    check_text("name", &look.name, 1, MAX_NAME)?;
    check_text("description", &look.description, 0, MAX_DESCRIPTION)?;
    check_string("author", &look.author, 0, MAX_AUTHOR)?;
    if look.tags.len() > MAX_TAGS {
        return invalid(&format!("more than {MAX_TAGS} tags"));
    }
    for tag in &look.tags {
        check_string("tag", tag, 1, MAX_TAG)?;
    }
    sanitize(&mut look.appearance);
    look.format = FORMAT;
    look.builtin = false;
    Ok(look)
}

fn sanitize(appearance: &mut Appearance) {
    crate::sanitize::sanitize_appearance(appearance);
}

/// The id becomes a file name, so the allowed characters are also the protection against path traversal.
pub fn check_id(id: &str) -> Result<()> {
    let allowed = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if !(1..=MAX_ID).contains(&id.len()) || !id.bytes().all(allowed) {
        return invalid("the id needs 1 to 48 characters from a-z, 0-9 and -");
    }
    if is_device_name(id) {
        return invalid(&format!("Windows does not allow the name {id}"));
    }
    Ok(())
}

/// Whether Windows would open a device instead of a file with this name. Without extension.
pub(crate) fn is_device_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let is_numbered = matches!(name.as_bytes(), [b'c', b'o', b'm', b'0'..=b'9'] | [b'l', b'p', b't', b'0'..=b'9']);
    RESERVED_NAMES.contains(&name.as_str()) || is_numbered
}

pub(crate) fn check_text(field: &str, text: &LocalText, min: usize, max: usize) -> Result<()> {
    match text {
        LocalText::Plain(text) => check_string(field, text, min, max),
        LocalText::Localized { de, en } => {
            check_string(field, de, min, max)?;
            check_string(field, en, min, max)
        }
    }
}

pub(crate) fn check_string(field: &str, text: &str, min: usize, max: usize) -> Result<()> {
    let length = text.trim().chars().count();
    if length < min || text.chars().count() > max {
        return invalid(&format!("{field} needs {min} to {max} characters"));
    }
    if text.chars().any(char::is_control) {
        return invalid(&format!("{field} contains control characters"));
    }
    Ok(())
}

fn invalid<T>(message: &str) -> Result<T> {
    Err(CoreError::Invalid(message.to_owned()))
}

/// Takes every reference to a file out of an appearance. The wallpaper falls back to its scene.
///
/// This is more than tidiness: opening `\\server\share\x.png` sends the user's Windows login to that server.
fn remove_local_files(appearance: &mut Appearance) {
    map_files(appearance, &mut |_| None);
}

/// Start of the references a backup has instead of paths, see [`map_files`].
pub const BACKUP_PREFIX: &str = "backup:";

/// Gives every reference to a file in an appearance another text: the path of the wallpaper and all
/// texts in the options of widgets that are a path or start with [`BACKUP_PREFIX`]. `None` clears
/// it, and a wallpaper without its picture falls back to the scene.
pub fn map_files(appearance: &mut Appearance, map: &mut dyn FnMut(&str) -> Option<String>) {
    let wallpaper = &mut appearance.wallpaper;
    if !wallpaper.path.is_empty() {
        wallpaper.path = map(&wallpaper.path).unwrap_or_default();
    }
    if wallpaper.path.is_empty() && matches!(wallpaper.kind, WallpaperKind::Image | WallpaperKind::Video) {
        wallpaper.kind = WallpaperKind::Scene;
    }
    for widget in &mut appearance.widgets {
        widget.config.values_mut().for_each(|value| map_texts(value, map));
    }
}

fn map_texts(value: &mut Value, map: &mut dyn FnMut(&str) -> Option<String>) {
    match value {
        Value::String(text) if is_file_reference(text) || text.starts_with(BACKUP_PREFIX) => *text = map(text).unwrap_or_default(),
        Value::Array(items) => items.iter_mut().for_each(|item| map_texts(item, map)),
        Value::Object(fields) => fields.values_mut().for_each(|field| map_texts(field, map)),
        _ => {}
    }
}

/// Absolute Windows and Unix paths, network shares, device paths and file URLs.
fn is_file_reference(text: &str) -> bool {
    let text = text.trim_start();
    let has_drive = matches!(text.as_bytes(), [letter, b':', b'/' | b'\\', ..] if letter.is_ascii_alphabetic());
    let is_url = text.get(..5).is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:"));
    text.starts_with(['/', '\\']) || has_drive || is_url
}

fn to_file(look: &Look) -> Result<Vec<u8>> {
    let failed = |e: serde_json::Error| CoreError::Invalid(format!("cannot save the look: {e}"));
    let mut value = serde_json::to_value(look).map_err(failed)?;
    if let Some(fields) = value.as_object_mut() {
        fields.remove("builtin");
    }
    let mut bytes = serde_json::to_vec_pretty(&value).map_err(failed)?;
    bytes.push(b'\n');
    if bytes.len() > MAX_FILE_BYTES {
        return invalid("the look is too large");
    }
    Ok(bytes)
}

/// Built-in looks plus the user's own ones, which live in a folder with one file each.
#[derive(Debug)]
pub struct LookStore {
    dir: PathBuf,
    builtin: Vec<Look>,
    own: Vec<Look>,
}

impl LookStore {
    /// Loads all looks from `dir` and creates the folder when needed. Files that are not valid looks are skipped.
    pub fn open(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir).map_err(|e| CoreError::io(dir, e))?;
        let builtin = builtin();
        let mut own: Vec<Look> = Vec::new();
        for entry in fs::read_dir(dir).map_err(|e| CoreError::io(dir, e))?.flatten() {
            if let Some(look) = load_own(&entry) {
                if !contains(&builtin, &look.id) {
                    own.push(look);
                }
            }
        }
        own.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self {
            dir: dir.to_owned(),
            builtin,
            own,
        })
    }

    /// Built-in looks first, then the user's own ones by id.
    pub fn list(&self) -> Vec<Look> {
        self.builtin.iter().chain(&self.own).cloned().collect()
    }

    pub fn get(&self, id: &str) -> Option<&Look> {
        self.builtin.iter().chain(&self.own).find(|look| look.id == id)
    }

    /// Saves a look of the user. An own look with the same id is replaced, a built-in one never is.
    pub fn save(&mut self, look: Look) -> Result<Look> {
        let look = checked(look)?;
        self.refuse_builtin(&look.id)?;
        write_atomic(&self.file(&look.id), &to_file(&look)?)?;
        match self.own.binary_search_by(|own| own.id.cmp(&look.id)) {
            Ok(at) => self.own[at] = look.clone(),
            Err(at) => self.own.insert(at, look.clone()),
        }
        Ok(look)
    }

    /// Adds a look from an untrusted file. It gets a free id, so it never replaces an existing look.
    pub fn import(&mut self, bytes: &[u8]) -> Result<Look> {
        let mut look = parse_look(bytes)?;
        look.id = self.free_id(&look.id);
        self.save(look)
    }

    /// Deletes a look of the user.
    pub fn delete(&mut self, id: &str) -> Result<()> {
        self.refuse_builtin(id)?;
        let Some(at) = self.own.iter().position(|look| look.id == id) else {
            return Err(CoreError::NotFound(format!("look {id}")));
        };
        let file = self.file(id);
        // `write_atomic` keeps the previous version next to the file.
        for path in [file.with_extension("json.bak"), file] {
            match fs::remove_file(&path) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(CoreError::io(path, e)),
                _ => {}
            }
        }
        self.own.remove(at);
        Ok(())
    }

    /// `name`, or `name-2`, `name-3` and so on when it is taken.
    fn free_id(&self, id: &str) -> String {
        let mut candidate = id.to_owned();
        let mut number = 2;
        while self.get(&candidate).is_some() {
            let suffix = format!("-{number}");
            let kept = id.len().min(MAX_ID - suffix.len());
            candidate = format!("{}{suffix}", &id[..kept]);
            number += 1;
        }
        candidate
    }

    fn refuse_builtin(&self, id: &str) -> Result<()> {
        if contains(&self.builtin, id) {
            return Err(CoreError::Refused(format!("{id} is a built-in look")));
        }
        Ok(())
    }

    fn file(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }
}

fn contains(looks: &[Look], id: &str) -> bool {
    looks.iter().any(|look| look.id == id)
}

/// Reads one file of the collection. The file name has to match the id, otherwise saving and
/// deleting would act on a different file than the one that was loaded.
fn load_own(entry: &fs::DirEntry) -> Option<Look> {
    let is_file = entry.file_type().is_ok_and(|t| t.is_file());
    let path = entry.path();
    if !is_file || path.extension()? != "json" {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(&path)
        .and_then(|file| file.take(MAX_FILE_BYTES as u64 + 1).read_to_end(&mut bytes))
        .ok()?;
    read_look(&bytes)
        .ok()
        .filter(|look| path.file_stem().is_some_and(|stem| stem == look.id.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Fit, HeadWear, Material, NeckWear, WidgetInstance};
    use serde_json::json;

    fn file(changes: Value) -> Vec<u8> {
        let mut look = json!({
            "format": 1, "id": "forest", "name": "Forest", "author": "Someone",
            "appearance": { "surface": { "material": "paper" } }
        });
        for (key, value) in changes.as_object().unwrap() {
            look[key] = value.clone();
        }
        look.to_string().into_bytes()
    }

    fn look(id: &str) -> Look {
        parse_look(&file(json!({ "id": id }))).unwrap()
    }

    fn message(changes: Value) -> String {
        parse_look(&file(changes)).unwrap_err().to_string()
    }

    #[test]
    fn every_embedded_look_is_valid() {
        let looks = builtin();
        for bytes in embedded::FILES {
            parse_look(bytes).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&bytes[..80])));
        }
        assert_eq!(looks.len(), embedded::FILES.len());
        assert!(!looks.is_empty());
        for (i, look) in looks.iter().enumerate() {
            assert!(look.builtin);
            assert!(!contains(&looks[..i], &look.id), "{} exists twice", look.id);
        }
    }

    #[test]
    fn missing_fields_come_from_the_default_appearance() {
        let look = parse_look(&file(json!({}))).unwrap();
        assert_eq!(look.appearance.surface.material, Material::Paper);
        let expected = Appearance {
            surface: look.appearance.surface.clone(),
            ..Default::default()
        };
        assert_eq!(look.appearance, expected);
        assert_eq!(look.appearance.surface.radius, Appearance::default().surface.radius);
    }

    #[test]
    fn accepts_a_byte_order_mark_and_unknown_fields() {
        let mut bytes = b"\xef\xbb\xbf".to_vec();
        bytes.extend(file(json!({ "future": 1, "builtin": true })));
        assert!(!parse_look(&bytes).unwrap().builtin);
    }

    #[test]
    fn refuses_other_formats_and_broken_files() {
        for format in [json!(0), json!(2), json!("1"), json!(null), json!(-1)] {
            assert!(parse_look(&file(json!({ "format": format }))).is_err());
        }
        assert!(parse_look(br#"{"id":"forest","name":"Forest"}"#).is_err());
        for bytes in [&b""[..], b"null", b"[]", b"{", b"\xff\xfe", "[".repeat(100_000).as_bytes()] {
            assert!(parse_look(bytes).is_err());
        }
        let mut large = file(json!({}));
        large.resize(MAX_FILE_BYTES + 1, b' ');
        assert!(parse_look(&large).is_err());
        large.pop();
        assert!(parse_look(&large).is_ok());
    }

    #[test]
    fn refuses_ids_that_are_unsafe_as_file_names() {
        let too_long = "a".repeat(49);
        for id in [
            "", "..", "../x", "a/b", "a\\b", "A", "a.b", "ä", "a b", "con", "nul", "com1", "lpt9", &too_long,
        ] {
            assert!(parse_look(&file(json!({ "id": id }))).is_err(), "{id}");
        }
        for id in ["a", "-", "com", "com10", "concrete", "night-2", &too_long[1..]] {
            assert!(parse_look(&file(json!({ "id": id }))).is_ok(), "{id}");
        }
    }

    #[test]
    fn checks_the_length_of_all_texts() {
        assert!(message(json!({ "name": "" })).contains("name"));
        assert!(message(json!({ "name": "  " })).contains("name"));
        assert!(message(json!({ "name": "x".repeat(61) })).contains("name"));
        assert!(message(json!({ "name": {"de": "Wald", "en": ""} })).contains("name"));
        assert!(message(json!({ "name": "a\u{0}b" })).contains("control"));
        assert!(message(json!({ "description": "x".repeat(301) })).contains("description"));
        assert!(message(json!({ "author": "x".repeat(61) })).contains("author"));
        assert!(message(json!({ "tags": ["x".repeat(25)] })).contains("tag"));
        assert!(message(json!({ "tags": [""] })).contains("tag"));
        assert!(message(json!({ "tags": vec!["x"; 13] })).contains("tags"));
        assert!(parse_look(&file(json!({ "name": "ä".repeat(60) }))).is_ok());
    }

    #[test]
    fn imported_wallpapers_fall_back_to_the_scene() {
        for kind in ["image", "video"] {
            let wallpaper = json!({ "kind": kind, "path": "C:\\Users\\me\\x.png", "scene": "ocean", "fit": "contain" });
            let look = parse_look(&file(json!({ "appearance": { "wallpaper": wallpaper } }))).unwrap();
            assert_eq!(look.appearance.wallpaper.kind, WallpaperKind::Scene);
            assert_eq!(look.appearance.wallpaper.scene, "ocean");
            assert_eq!(look.appearance.wallpaper.fit, Fit::Contain);
            assert!(look.appearance.wallpaper.path.is_empty());
        }
        let color = json!({ "appearance": { "wallpaper": { "kind": "color", "path": "/etc/passwd" } } });
        let look = parse_look(&file(color)).unwrap();
        assert_eq!(look.appearance.wallpaper.kind, WallpaperKind::Color);
        assert!(look.appearance.wallpaper.path.is_empty());
    }

    #[test]
    fn imported_widgets_cannot_point_to_files() {
        let config = json!({
            "image": "\\\\evil.example\\share\\x.png",
            "list": ["C:/x.png", { "deep": "FILE:///c:/x" }, "/etc/passwd", " \\\\?\\C:\\x"],
            "text": "A: milk", "url": "https://example.com", "size": 3
        });
        let widget = json!({ "id": "w", "kind": "photo", "w": 200, "h": 200, "config": config });
        let look = parse_look(&file(json!({ "appearance": { "widgets": [widget] } }))).unwrap();
        let config = Value::Object(look.appearance.widgets[0].config.clone());
        assert_eq!(
            config,
            json!({
                "image": "", "list": ["", { "deep": "" }, "", ""],
                "text": "A: milk", "url": "https://example.com", "size": 3
            })
        );
    }

    #[test]
    fn files_get_other_names() {
        let config = json!({
            "image": "D:\\dog.png", "list": ["backup:media/0123456789abcdef.png"], "text": "A: milk"
        });
        let mut appearance = Appearance {
            widgets: vec![WidgetInstance {
                config: config.as_object().unwrap().clone(),
                ..Default::default()
            }],
            ..Default::default()
        };
        appearance.wallpaper.kind = WallpaperKind::Video;
        appearance.wallpaper.path = "C:\\cat.mp4".into();

        let mut seen = vec![];
        map_files(&mut appearance, &mut |file| {
            seen.push(file.to_owned());
            (!file.starts_with("D:")).then(|| format!("{BACKUP_PREFIX}{}", seen.len()))
        });
        assert_eq!(seen, ["C:\\cat.mp4", "D:\\dog.png", "backup:media/0123456789abcdef.png"]);
        assert_eq!(appearance.wallpaper.kind, WallpaperKind::Video);
        assert_eq!(appearance.wallpaper.path, "backup:1");
        let config = Value::Object(appearance.widgets[0].config.clone());
        assert_eq!(config, json!({ "image": "", "list": ["backup:3"], "text": "A: milk" }));

        map_files(&mut appearance, &mut |_| None);
        assert_eq!(appearance.wallpaper.kind, WallpaperKind::Scene, "no picture is left");
        map_files(&mut appearance, &mut |file| panic!("{file} is still there"));
    }

    #[test]
    fn shared_files_contain_no_private_paths() {
        let mut look = look("forest");
        look.builtin = true;
        look.appearance.wallpaper.kind = WallpaperKind::Image;
        look.appearance.wallpaper.path = "C:\\Users\\Real Name\\cat.png".into();
        look.appearance.widgets.push(WidgetInstance {
            id: "photo".into(),
            config: json!({ "image": "D:\\Real Name\\dog.png" }).as_object().unwrap().clone(),
            ..Default::default()
        });
        let bytes = serialize_look(&look).unwrap();
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(!text.contains("Real Name") && !text.contains("builtin"), "{text}");
        assert_eq!(parse_look(&bytes).unwrap().id, "forest");
    }

    #[test]
    fn serialize_refuses_invalid_looks() {
        assert!(serialize_look(&Look::default()).is_err());
    }

    #[test]
    fn a_shared_look_survives_the_round_trip() {
        for original in builtin() {
            let copy = parse_look(&serialize_look(&original).unwrap()).unwrap();
            assert_eq!(Look { builtin: true, ..copy }, original);
        }
    }

    #[test]
    fn apply_keeps_the_chosen_parts() {
        let mut target = look("forest");
        target.appearance.palette.accent = "#112233".into();
        target.appearance.dock.icon_size = 60;
        let mut settings = Settings::default();
        settings.appearance.wallpaper.scene = "ocean".into();
        settings.appearance.cursor.size = 48;

        let mut all = settings.clone();
        apply(&mut all, &target, &[]);
        assert_eq!(all.appearance, target.appearance);
        assert_eq!(all.active_look.as_deref(), Some("forest"));

        let mut mixed = settings.clone();
        apply(
            &mut mixed,
            &target,
            &[AppearancePart::Wallpaper, AppearancePart::Cursor, AppearancePart::Cursor],
        );
        assert_eq!(mixed.appearance.wallpaper, settings.appearance.wallpaper);
        assert_eq!(mixed.appearance.cursor, settings.appearance.cursor);
        assert_eq!(mixed.appearance.palette, target.appearance.palette);
        assert_eq!(mixed.active_look, None);

        use AppearancePart::*;
        let mut untouched = settings.clone();
        apply(
            &mut untouched,
            &target,
            &[Wallpaper, Palette, Material, Effects, Companion, Cursor, Dock, Widgets],
        );
        assert_eq!(untouched.appearance, settings.appearance);
    }

    #[test]
    fn a_look_without_clothes_does_not_undress_the_companion() {
        let mut settings = Settings::default();
        settings.appearance.companion.wear.head = HeadWear::Crown;
        settings.appearance.companion.bed = CompanionBed::Box;
        for look in builtin() {
            apply(&mut settings, &look, &[]);
            let companion = &settings.appearance.companion;
            assert_eq!(companion.wear.head, HeadWear::Crown, "{}", look.id);
            assert_eq!(companion.bed, CompanionBed::Box, "{}", look.id);
        }
        let mut dressed = look("forest");
        dressed.appearance.companion.wear.neck = NeckWear::Scarf;
        apply(&mut settings, &dressed, &[]);
        assert_eq!(
            settings.appearance.companion.wear, dressed.appearance.companion.wear,
            "one with clothes changes all of them"
        );
    }

    /// Settings with the look `own`, and one for a game that changes every part.
    fn before_a_game() -> (Settings, Look) {
        let mut settings = Settings::default();
        let mut own = look("own");
        own.appearance.dock.icon_size = 60;
        own.appearance.wallpaper.scene = "ocean".into();
        apply(&mut settings, &own, &[]);
        let mut game = look("arena");
        game.appearance.wallpaper.scene = "aurora".into();
        game.appearance.palette.accent = "#112233".into();
        game.appearance.effects.intensity = 0.9;
        game.appearance.companion.bed = CompanionBed::Box;
        game.appearance.cursor.size = 64;
        game.appearance.dock.icon_size = 32;
        game.appearance.widgets.push(WidgetInstance {
            id: "clock".into(),
            kind: "clock".into(),
            w: 200.0,
            h: 200.0,
            config: json!({ "zoom": 0.1 + 0.2 }).as_object().unwrap().clone(),
            ..Default::default()
        });
        (settings, game)
    }

    #[test]
    fn a_game_gets_a_look_and_gives_it_back() {
        let (own, game) = before_a_game();
        let mut settings = own.clone();
        let kept = KeptLook::apply(&mut settings, &game);
        assert_eq!(settings.appearance.wallpaper.scene, "aurora");
        assert_eq!(settings.appearance.widgets.len(), 1);
        assert_eq!(settings.appearance.dock, own.appearance.dock, "the work area stays");
        assert_eq!(settings.appearance.cursor, own.appearance.cursor, "so does the pointer");
        assert_eq!(settings.active_look, None);
        let mut saved = settings.clone();
        crate::sanitize::sanitize_settings(&mut saved);
        assert_eq!(saved, settings, "the settings keep it as it is");

        assert_eq!(kept.give_back(&mut settings), None);
        assert_eq!(settings, own);
        assert_eq!(kept.give_back(&mut settings), None, "nothing happens twice");
        assert_eq!(settings, own);
    }

    #[test]
    fn what_the_user_changes_in_a_game_stays() {
        let (own, game) = before_a_game();
        let start = || {
            let mut settings = own.clone();
            let kept = KeptLook::apply(&mut settings, &game);
            (settings, kept)
        };

        let (mut settings, kept) = start();
        settings.appearance.palette.accent = "#ff0000".into();
        assert_eq!(kept.give_back(&mut settings), Some(&kept.before));
        assert_eq!(settings.appearance.palette.accent, "#ff0000");
        assert_eq!(settings.appearance.wallpaper, own.appearance.wallpaper);
        assert_eq!(settings.appearance.widgets, own.appearance.widgets);
        assert_eq!(settings.active_look, None, "a mix is no look");

        let (mut settings, kept) = start();
        settings.appearance.dock.icon_size = 70;
        assert_eq!(kept.give_back(&mut settings), None, "nothing of the old look is lost");
        assert_eq!((settings.appearance.dock.icon_size, &settings.active_look), (70, &None));
        assert_eq!(settings.appearance.palette, own.appearance.palette);

        // Another look, or the one of the game itself.
        for chosen in [look("other"), game.clone()] {
            let (mut settings, kept) = start();
            apply(&mut settings, &chosen, &[]);
            let now = settings.clone();
            assert_eq!(kept.give_back(&mut settings), Some(&kept.before));
            assert_eq!(settings, now, "{}", chosen.id);
        }
    }

    #[test]
    fn widgets_that_were_used_in_a_game_go_with_its_look() {
        let note = |settings: &mut Settings| {
            settings.appearance.widgets[0].config.insert("noteId".into(), "n1".into());
        };
        let (before, game) = before_a_game();
        let mut settings = before.clone();
        let kept = KeptLook::apply(&mut settings, &game);
        note(&mut settings);
        let mut noted = (settings.appearance.clone(), None);
        kept.mend(&mut noted);
        assert_eq!(noted.0.widgets, before.appearance.widgets);
        let mut moved = settings.clone();
        assert_eq!(kept.give_back(&mut settings), None);
        assert_eq!(settings, before);

        moved.appearance.widgets[0].x = 0.5;
        let arranged = moved.appearance.widgets.clone();
        assert!(kept.give_back(&mut moved).is_some());
        assert_eq!(moved.appearance.widgets, arranged, "the user wants them there");

        // The look of the game shows the same widgets as the desk.
        let (mut settings, game) = before_a_game();
        settings.appearance.widgets.clone_from(&game.appearance.widgets);
        let kept = KeptLook::apply(&mut settings, &game);
        note(&mut settings);
        kept.give_back(&mut settings);
        assert!(
            settings.appearance.widgets[0].config.contains_key("noteId"),
            "these are the ones of the user"
        );
    }

    #[test]
    fn a_way_back_does_not_lead_into_the_game() {
        let (own, game) = before_a_game();
        let mut settings = own.clone();
        let kept = KeptLook::apply(&mut settings, &game);
        let mut noted = (settings.appearance.clone(), None);
        noted.0.cursor.size = 90;
        kept.mend(&mut noted);
        assert_eq!(noted.0.wallpaper, own.appearance.wallpaper);
        assert_eq!(noted.0.cursor.size, 90);
        for other in [(own.appearance.clone(), None), (settings.appearance.clone(), Some("arena".into()))] {
            let mut same = other.clone();
            kept.mend(&mut same);
            assert_eq!(same, other);
        }
    }

    #[test]
    fn after_a_crash_the_look_comes_back_from_the_files() {
        let (own, game) = before_a_game();
        let read = |settings: &Settings| -> Settings { serde_json::from_str(&serde_json::to_string_pretty(settings).unwrap()).unwrap() };
        let mut settings = own.clone();
        let kept = KeptLook::apply(&mut settings, &game);
        let kept: KeptLook = serde_json::from_slice(&serde_json::to_vec_pretty(&kept).unwrap()).unwrap();
        let mut settings = read(&settings);
        assert_eq!(kept.give_back(&mut settings), None);
        assert_eq!(settings, read(&own));
        // The look was written down, and the app has crashed before it was set.
        let mut settings = read(&own);
        assert_eq!(kept.give_back(&mut settings), None);
        assert_eq!(settings, read(&own));
    }

    #[test]
    fn store_saves_replaces_and_deletes() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = LookStore::open(dir.path()).unwrap();
        let mut own = look("forest");
        own.appearance.wallpaper.kind = WallpaperKind::Image;
        own.appearance.wallpaper.path = "C:\\pictures\\cat.png".into();
        store.save(own.clone()).unwrap();
        own.author = "Me".into();
        store.save(own.clone()).unwrap();
        store.save(look("abc")).unwrap();

        let reopened = LookStore::open(dir.path()).unwrap();
        assert_eq!(reopened.list(), store.list());
        assert_eq!(reopened.get("forest"), Some(&own), "own looks keep their local wallpaper");
        assert!(reopened.list().first().unwrap().builtin);

        store.delete("forest").unwrap();
        assert!(matches!(store.delete("forest"), Err(CoreError::NotFound(_))));
        let left: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left, ["abc.json"]);
    }

    #[test]
    fn store_protects_builtin_looks() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = LookStore::open(dir.path()).unwrap();
        let id = builtin()[0].id.clone();
        assert!(matches!(store.save(look(&id)), Err(CoreError::Refused(_))));
        assert!(matches!(store.delete(&id), Err(CoreError::Refused(_))));
        fs::write(dir.path().join(format!("{id}.json")), to_file(&look(&id)).unwrap()).unwrap();
        assert_eq!(LookStore::open(dir.path()).unwrap().list(), builtin());
    }

    #[test]
    fn store_never_leaves_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.json");
        fs::write(&outside, "{}").unwrap();
        let mut store = LookStore::open(&dir.path().join("looks")).unwrap();
        for id in ["../outside", "..\\outside", "/tmp/x", "sub/x"] {
            let bad = Look {
                id: id.into(),
                ..look("a")
            };
            assert!(store.save(bad).is_err());
            assert!(store.delete(id).is_err());
        }
        assert_eq!(fs::read_to_string(outside).unwrap(), "{}");
    }

    #[test]
    fn import_picks_a_free_id() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = LookStore::open(dir.path()).unwrap();
        let id = builtin()[0].id.clone();
        let bytes = file(json!({ "id": id }));
        assert_eq!(store.import(&bytes).unwrap().id, format!("{id}-2"));
        assert_eq!(store.import(&bytes).unwrap().id, format!("{id}-3"));
        let longest = file(json!({ "id": "x".repeat(MAX_ID) }));
        store.import(&longest).unwrap();
        assert_eq!(store.import(&longest).unwrap().id, format!("{}-2", "x".repeat(MAX_ID - 2)));
    }

    #[test]
    fn store_skips_files_it_cannot_trust() {
        let dir = tempfile::tempdir().unwrap();
        let put = |name: &str, bytes: &[u8]| fs::write(dir.path().join(name), bytes).unwrap();
        put("good.json", &to_file(&look("good")).unwrap());
        put("renamed.json", &to_file(&look("original")).unwrap());
        put("broken.json", b"{");
        put("notes.txt", &to_file(&look("notes")).unwrap());
        put("good.json.bak", b"{");
        put("huge.json", &vec![b' '; MAX_FILE_BYTES + 10]);
        fs::create_dir(dir.path().join("folder.json")).unwrap();
        let store = LookStore::open(dir.path()).unwrap();
        let own: Vec<_> = store.own.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(own, ["good"]);
    }

    #[cfg(unix)]
    #[test]
    fn store_ignores_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        fs::write(&target, to_file(&look("linked")).unwrap()).unwrap();
        let looks = dir.path().join("looks");
        fs::create_dir(&looks).unwrap();
        std::os::unix::fs::symlink(&target, looks.join("linked.json")).unwrap();
        assert!(LookStore::open(&looks).unwrap().own.is_empty());
    }
}

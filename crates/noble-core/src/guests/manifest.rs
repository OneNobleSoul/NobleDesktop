//! Checks of `widget.json`. People write it by hand, so every message names the field that is wrong.

use super::{printable, GuestOption, GuestValue, Manifest, Size};
use crate::looks::{check_id, check_string};
use crate::model::LocalText;
use crate::reminders::is_date;
use crate::{CoreError, Result};
use serde::Deserialize;
use std::collections::HashSet;

const FORMAT: u32 = 1;
const SMALLEST: Size = Size { w: 80, h: 80 };
const LARGEST: Size = Size { w: 1200, h: 960 };

const MAX_NAME: usize = 60;
const MAX_DESCRIPTION: usize = 300;
const MAX_VERSION: usize = 20;
const MAX_OPTIONS: usize = 12;
const MAX_KEY: usize = 32;
const MAX_HINT: usize = 120;
const MAX_TEXT: usize = 120;
const MAX_LINES: usize = 2000;
const MAX_ZONE: usize = 64;

impl Manifest {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self> {
        #[derive(Deserialize)]
        struct Format {
            format: u32,
        }
        // Some editors add a byte order mark, JSON does not allow it.
        let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        // A later format may look different everywhere else.
        if serde_json::from_slice::<Format>(json).map_err(not_readable)?.format != FORMAT {
            return Err(CoreError::Invalid("this widget needs a newer version of NobleDesktop".into()));
        }
        let manifest: Self = serde_json::from_slice(json).map_err(not_readable)?;
        manifest.check()?;
        Ok(manifest)
    }

    fn check(&self) -> Result<()> {
        check_id(&self.id).map_err(|error| wrong(&format!("id: {error}")))?;
        check_text("name:", &self.name, 1, MAX_NAME)?;
        check_text("description:", &self.description, 0, MAX_DESCRIPTION)?;
        check_line("author:", &self.author, 0, MAX_NAME)?;
        if !is_word(&self.version, MAX_VERSION, b".+-") {
            return Err(wrong("version: needs 1 to 20 characters from 0-9, A-Z, a-z and .+-"));
        }
        for (field, size) in [("size", Some(self.size)), ("min", self.min), ("max", self.max)] {
            if size.is_some_and(|size| !fits(SMALLEST, size) || !fits(size, LARGEST)) {
                return Err(wrong(&format!("{field}: must be between 80 x 80 and 1200 x 960")));
            }
        }
        if self.min.is_some_and(|min| !fits(min, self.size)) {
            return Err(wrong("min: must not be larger than size"));
        }
        if self.max.is_some_and(|max| !fits(self.size, max)) {
            return Err(wrong("max: must not be smaller than size"));
        }
        if self.options.len() > MAX_OPTIONS {
            return Err(wrong(&format!("options: at most {MAX_OPTIONS}")));
        }
        for (index, option) in self.options.iter().enumerate() {
            check_option(option, &self.options[..index], index + 1)?;
        }
        Ok(())
    }
}

/// `inner` is not larger than `outer` in any direction.
fn fits(inner: Size, outer: Size) -> bool {
    inner.w <= outer.w && inner.h <= outer.h
}

fn check_option(option: &GuestOption, earlier: &[GuestOption], number: usize) -> Result<()> {
    let key = &option.key;
    if !is_word(key, MAX_KEY, b"_") || !key.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err(wrong(&format!(
            "option {number}: key: needs 1 to 32 characters from A-Z, a-z, 0-9 and _ with a letter in front"
        )));
    }
    let wrong = |reason: &str| wrong(&format!("option {key}: {reason}"));
    // Every own widget has this one already.
    if key == "surface" || earlier.iter().any(|other| other.key == *key) {
        return Err(wrong("the key is taken"));
    }
    check_text(&format!("option {key}: label:"), &option.label, 1, MAX_NAME)?;
    if let Some(when) = &option.when {
        let Some(other) = earlier.iter().find(|other| other.key == when.key) else {
            return Err(wrong("when: has to name an option before this one"));
        };
        if let GuestValue::Choice { options, .. } = &other.value {
            if !options.iter().any(|choice| choice.value == when.value) {
                return Err(wrong("when: the other option has no such value"));
            }
        }
    }
    let field = format!("option {key}: default:");
    match &option.value {
        GuestValue::Text { default } => check_line(&field, default, 0, MAX_TEXT),
        GuestValue::Date { default } if default.is_empty() || is_date(default) => Ok(()),
        GuestValue::Date { .. } => Err(wrong("default: must be empty or a date like 2026-12-31")),
        GuestValue::Timezone { default } if default.is_empty() || is_word(default, MAX_ZONE, b"/_+-") => Ok(()),
        GuestValue::Timezone { .. } => Err(wrong("default: must be empty or a time zone like Europe/Berlin")),
        GuestValue::Toggle { .. } => Ok(()),
        GuestValue::Number { default, min, max } if min < max && (min..=max).contains(&default) => Ok(()),
        GuestValue::Number { .. } => Err(wrong("default: must be between min and max, and min below max")),
        GuestValue::Lines { default, hint } => {
            check_text(&format!("option {key}: hint:"), hint, 0, MAX_HINT)?;
            if default.chars().count() > MAX_LINES {
                return Err(wrong(&format!("default: needs 0 to {MAX_LINES} characters")));
            }
            default.lines().try_for_each(|line| check_line(&field, line, 0, MAX_LINES))
        }
        GuestValue::Choice { default, options } => {
            if !(2..=12).contains(&options.len()) {
                return Err(wrong("options: needs 2 to 12 entries"));
            }
            let mut values = HashSet::new();
            for choice in options {
                if !is_word(&choice.value, MAX_KEY, b"_-") || !values.insert(choice.value.as_str()) {
                    return Err(wrong(
                        "options: every value needs 1 to 32 characters from A-Z, a-z, 0-9, _ and -, and only once",
                    ));
                }
                check_text(&format!("option {key}: options: label:"), &choice.label, 1, MAX_NAME)?;
            }
            if !values.contains(default.as_str()) {
                return Err(wrong("default: must be one of the values"));
            }
            Ok(())
        }
    }
}

/// 1 to `max` letters, digits and some other characters of ASCII.
fn is_word(text: &str, max: usize, others: &[u8]) -> bool {
    (1..=max).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_alphanumeric() || others.contains(&b))
}

fn check_text(field: &str, text: &LocalText, min: usize, max: usize) -> Result<()> {
    match text {
        LocalText::Plain(text) => check_line(field, text, min, max),
        LocalText::Localized { de, en } => check_line(field, de, min, max).and_then(|()| check_line(field, en, min, max)),
    }
}

fn check_line(field: &str, text: &str, min: usize, max: usize) -> Result<()> {
    check_string(field, text, min, max).map_err(|error| wrong(&error.to_string()))?;
    // They turn the direction of writing, also of our own words around the text.
    if text.contains(|c| matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')) {
        return Err(wrong(&format!("{field} contains control characters")));
    }
    Ok(())
}

fn not_readable(error: serde_json::Error) -> CoreError {
    let text = "data did not match any variant of untagged enum LocalText";
    wrong(&error.to_string().replace(text, "a text or one each for de and en is expected"))
}

fn wrong(reason: &str) -> CoreError {
    CoreError::Invalid(format!("widget.json: {}", printable(reason)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn sample() -> Value {
        json!({
            "format": 1, "id": "sanduhr", "name": { "de": "Sanduhr", "en": "Hourglass" }, "version": "1.0",
            "size": { "w": 220, "h": 260 },
            "options": [
                { "key": "sand", "label": "Sand", "type": "choice", "default": "gold",
                  "options": [{ "value": "gold", "label": "Gold" }, { "value": "own", "label": "Own" }] },
                { "key": "minutes", "label": "Minutes", "type": "number", "default": 5, "min": 1, "max": 60,
                  "when": { "key": "sand", "value": "own" } }
            ]
        })
    }

    /// Reads the sample with another value at a JSON pointer.
    fn with(pointer: &str, value: Value) -> std::result::Result<Manifest, String> {
        let mut manifest = sample();
        let (parent, field) = pointer.rsplit_once('/').unwrap();
        match manifest.pointer_mut(parent).unwrap() {
            Value::Array(items) => items[field.parse::<usize>().unwrap()] = value,
            parent => parent[field] = value,
        }
        Manifest::parse(&serde_json::to_vec(&manifest).unwrap()).map_err(|error| error.to_string())
    }

    #[test]
    fn a_good_manifest_passes() {
        let manifest = with("/author", json!("Jemand")).unwrap();
        assert_eq!((manifest.id.as_str(), manifest.options.len()), ("sanduhr", 2));
        let mark = [b"\xEF\xBB\xBF".to_vec(), serde_json::to_vec(&sample()).unwrap()].concat();
        Manifest::parse(&mark).unwrap();
        for (pointer, value) in [
            ("/name", json!("x".repeat(60))),
            ("/name", json!("سماء 🌙")),
            ("/description", json!("")),
            ("/version", json!("1.0.0-beta+4")),
            ("/size", json!({ "w": 1200, "h": 80 })),
            ("/min", json!({ "w": 220, "h": 260 })),
            ("/max", json!({ "w": 220, "h": 260 })),
            ("/min", Value::Null),
            ("/options/0", json!({ "key": "d", "label": "D", "type": "date", "default": "" })),
        ] {
            // The second option asks for a value of the first one, which is another one here.
            let mut manifest = sample();
            manifest["options"][1].as_object_mut().unwrap().remove("when");
            let result = if pointer == "/options/0" {
                manifest["options"][0] = value.clone();
                Manifest::parse(&serde_json::to_vec(&manifest).unwrap()).map_err(|error| error.to_string())
            } else {
                with(pointer, value.clone())
            };
            result.unwrap_or_else(|error| panic!("{pointer} {value}: {error}"));
        }
    }

    #[test]
    fn names_the_field_that_is_wrong() {
        let long = |length: usize| json!("x".repeat(length));
        for (pointer, value, message) in [
            ("/id", json!("CON"), "widget.json: id: "),
            ("/id", json!("con"), "widget.json: id: Windows does not allow the name con"),
            ("/id", json!("../x"), "widget.json: id: "),
            ("/id", long(49), "widget.json: id: "),
            ("/name", json!("  "), "widget.json: name: needs 1 to 60 characters"),
            ("/name", long(61), "widget.json: name: needs 1 to 60 characters"),
            ("/name", json!({ "de": "a", "en": "" }), "widget.json: name: needs"),
            ("/name", json!("a\u{202e}b"), "widget.json: name: contains control characters"),
            ("/name", json!(5), "widget.json: a text or one each for de and en is expected"),
            ("/description", long(301), "widget.json: description: "),
            ("/author", long(61), "widget.json: author: "),
            ("/author", json!("a\nb"), "widget.json: author: contains control characters"),
            ("/version", json!(""), "widget.json: version: "),
            ("/version", json!("1 0"), "widget.json: version: "),
            ("/version", long(21), "widget.json: version: "),
            ("/size", json!({ "w": 79, "h": 100 }), "widget.json: size: must be between"),
            ("/size", json!({ "w": 100, "h": 961 }), "widget.json: size: must be between"),
            ("/size", json!({ "w": -1, "h": 100 }), "widget.json: invalid value: integer `-1`"),
            ("/min", json!({ "w": 10, "h": 100 }), "widget.json: min: must be between"),
            (
                "/min",
                json!({ "w": 221, "h": 100 }),
                "widget.json: min: must not be larger than size",
            ),
            (
                "/max",
                json!({ "w": 400, "h": 259 }),
                "widget.json: max: must not be smaller than size",
            ),
            (
                "/options",
                json!(vec![sample()["options"][0].clone(); 13]),
                "widget.json: options: at most 12",
            ),
            ("/options/0/key", json!("1a"), "widget.json: option 1: key: "),
            ("/options/0/key", json!("a-b"), "widget.json: option 1: key: "),
            ("/options/0/key", json!("surface"), "widget.json: option surface: the key is taken"),
            ("/options/1/key", json!("sand"), "widget.json: option sand: the key is taken"),
            ("/options/1/label", json!(""), "widget.json: option minutes: label: needs"),
            ("/options/1/default", json!(61), "widget.json: option minutes: default: "),
            ("/options/1/min", json!(60), "widget.json: option minutes: default: "),
            ("/options/1/when/key", json!("minutes"), "widget.json: option minutes: when: "),
            ("/options/1/when/value", json!("silver"), "widget.json: option minutes: when: "),
            ("/options/0/default", json!("silver"), "widget.json: option sand: default: "),
            ("/options/0/options/1/value", json!("gold"), "widget.json: option sand: options: "),
            ("/options/0/options/1/value", json!("a b"), "widget.json: option sand: options: "),
            (
                "/options/0/options",
                json!([{ "value": "gold", "label": "Gold" }]),
                "widget.json: option sand: options: ",
            ),
            ("/options/0/type", json!("image"), "widget.json: unknown variant `image`"),
        ] {
            let error = with(pointer, value.clone()).expect_err(pointer);
            assert!(error.starts_with(message), "{pointer} {value}: {error}");
        }
    }

    #[test]
    fn checks_how_an_option_starts() {
        let option = |kind: &str, default: &str| json!({ "key": "a", "label": "A", "type": kind, "default": default, "hint": "" });
        let long = "x".repeat(2001);
        for (kind, good, bad) in [
            ("text", "Husum", &long[..121]),
            ("text", "", "a\tb"),
            ("date", "2026-12-31", "2026-02-31"),
            ("timezone", "America/Argentina/Buenos_Aires", "Europe Berlin"),
            ("lines", "one\ntwo", &long),
            ("lines", "", "one\u{7}"),
        ] {
            let read = |default: &str| {
                let mut manifest = sample();
                manifest["options"] = json!([option(kind, default)]);
                Manifest::parse(&serde_json::to_vec(&manifest).unwrap())
            };
            read(good).unwrap();
            let error = read(bad).unwrap_err().to_string();
            assert!(error.starts_with("widget.json: option a: default: "), "{error}");
        }
    }

    #[test]
    fn a_later_format_may_look_different() {
        let error = with("/format", json!(2)).unwrap_err();
        assert_eq!(error, "this widget needs a newer version of NobleDesktop");
        let error = Manifest::parse(br#"{ "format": 2, "widgets": [] }"#).unwrap_err().to_string();
        assert_eq!(error, "this widget needs a newer version of NobleDesktop");
        for broken in ["", "[]", "{", "null", r#"{ "format": "1" }"#, r#"{ "format": 1 }"#, "\u{0}"] {
            let error = Manifest::parse(broken.as_bytes()).unwrap_err().to_string();
            assert!(error.starts_with("widget.json: "), "{broken}: {error}");
        }
        // Deeply nested, which would use up the stack of a careless reader.
        let deep = format!(r#"{{ "format": 1, "x": {} }}"#, "[".repeat(100_000));
        assert!(Manifest::parse(deep.as_bytes()).is_err());
    }
}

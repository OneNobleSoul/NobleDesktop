//! Inserts text snippets and passes them on as a file. The list itself goes through `items`.

use std::time::Duration;

use noble_core::clipboard::looks_secret;
use noble_core::model::TextSnippet;
use noble_core::snippets::{self, Target};
use noble_win::{appwindows, clipboard, input};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use super::clipboard::paste_target;
use super::items::Changed;
use super::{blocking, only_hub, only_in, read_limited};
use crate::error::{AppError, Result};
use crate::state::{lock, now_ms, AppState};
use crate::tray;
use crate::windows::{self, FLYOUT};

/// A key held down longer than this is not waited for any more.
const RELEASE: Duration = Duration::from_secs(1);

#[derive(Debug, Serialize)]
pub struct ClipText {
    pub text: String,
    /// Marked as private, or it looks like a password.
    pub secret: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum How {
    /// Comes back with a question when a terminal would run the text at once.
    Ask,
    Always,
    Copy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Pasted,
    Copied,
    Ask,
}

#[derive(Debug, Serialize)]
pub struct SnippetPasted {
    pub outcome: Outcome,
    /// Program such as `cmd.exe`, only for [`Outcome::Ask`].
    pub app: String,
}

impl SnippetPasted {
    fn new(outcome: Outcome) -> Self {
        Self {
            outcome,
            app: String::new(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Imported {
    pub added: u32,
    /// Were there already.
    pub known: u32,
}

fn check_length(text: &str) -> Result<()> {
    if (1..=snippets::MAX_INSERT).contains(&text.chars().count()) {
        Ok(())
    } else {
        Err(AppError::msg("the text is empty or too long"))
    }
}

/// Text in the clipboard, for the placeholder with that name. `None` without any.
#[tauri::command]
pub async fn snippet_clipboard(window: WebviewWindow) -> Result<Option<ClipText>> {
    only_in(&window, &[FLYOUT])?;
    blocking(|| {
        let Some((text, is_private)) = clipboard::current_text()?.filter(|(text, _)| !text.is_empty()) else {
            return Ok(None);
        };
        // More than that cannot be inserted anyway.
        check_length(&text)?;
        let secret = is_private || looks_secret(&text);
        Ok(Some(ClipText { text, secret }))
    })
    .await
}

/// Inserts a filled text into the window that had the keyboard before. No history keeps it, neither ours nor
/// the one of Windows. Error `the text is empty or too long` outside of 1 to 200000 characters.
#[tauri::command]
pub async fn snippet_paste(window: WebviewWindow, app: AppHandle, text: String, how: How) -> Result<SnippetPasted> {
    only_in(&window, &[FLYOUT])?;
    blocking(move || paste(&app, &text, how)).await
}

fn paste(app: &AppHandle, text: &str, how: How) -> Result<SnippetPasted> {
    check_length(text)?;
    let found = paste_target(app);
    let target = found
        .as_ref()
        .map_or(Target::Other, |(_, kind)| snippets::target(&kind.class, &kind.process));
    let text = snippets::prepare(text, &target);
    // The panel stays open, its page confirms the copy and closes it.
    let copy_only = || {
        clipboard::write_secret(&text)?;
        Ok(SnippetPasted::new(Outcome::Copied))
    };
    let Some((window, kind)) = found.filter(|_| how != How::Copy) else {
        return copy_only();
    };
    if how == How::Ask && snippets::needs_question(&text, &target) {
        return Ok(SnippetPasted {
            outcome: Outcome::Ask,
            app: kind.process,
        });
    }
    // An Enter that is still down would repeat in the terminal and run the line that should wait there.
    if target != Target::Other && !input::wait_until_released(input::ENTER, RELEASE) {
        return copy_only();
    }
    clipboard::write_secret(&text)?;
    windows::hide_flyout(app)?;
    appwindows::paste_into(window)?;
    Ok(SnippetPasted::new(Outcome::Pasted))
}

/// `None` when the dialog was cancelled.
#[tauri::command]
pub async fn snippets_export(window: WebviewWindow, app: AppHandle) -> Result<Option<String>> {
    only_hub(&window)?;
    blocking(move || {
        let state = app.state::<AppState>();
        let name = if tray::is_german(&state.settings()) {
            "textbausteine.json"
        } else {
            "snippets.json"
        };
        let dialog = app
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter("JSON", &["json"])
            .set_file_name(name);
        let Some(path) = dialog.blocking_save_file().and_then(|p| p.into_path().ok()) else {
            return Ok(None);
        };
        let file = snippets::export(lock(&state.items.snippets).list())?;
        // Not `write_atomic`: that would put its backup next to files of the user.
        std::fs::write(&path, file)?;
        Ok(Some(path.display().to_string()))
    })
    .await
}

/// Adds the entries of a file. `None` when the dialog was cancelled.
#[tauri::command]
pub async fn snippets_import(window: WebviewWindow, app: AppHandle) -> Result<Option<Imported>> {
    only_hub(&window)?;
    blocking(move || {
        let dialog = app.dialog().file().set_parent(&window).add_filter("JSON", &["json"]);
        let Some(path) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else {
            return Ok(None);
        };
        let found = snippets::import(&read_limited(&path, snippets::MAX_FILE_BYTES)?)?;
        let state = app.state::<AppState>();
        let counts = {
            let mut stored = lock(&state.items.snippets);
            let (list, counts) = merged(stored.list().to_vec(), found, now_ms());
            if counts.added > 0 {
                stored.replace_all(list)?;
            }
            counts
        };
        app.emit("items", Changed { kind: "snippets" })?;
        Ok(Some(counts))
    })
    .await
}

/// The list with what is new in `found`. The same title with the same text is not.
fn merged(mut list: Vec<TextSnippet>, found: Vec<TextSnippet>, now: i64) -> (Vec<TextSnippet>, Imported) {
    let (known, new): (Vec<_>, Vec<_>) = found
        .into_iter()
        .partition(|entry| list.iter().any(|old| (&old.title, &old.text) == (&entry.title, &entry.text)));
    let counts = Imported {
        added: new.len() as u32,
        known: known.len() as u32,
    };
    list.extend(new.into_iter().map(|entry| TextSnippet {
        created_at: now,
        updated_at: now,
        ..entry
    }));
    (list, counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snippet(id: &str, title: &str, text: &str) -> TextSnippet {
        TextSnippet {
            id: id.into(),
            title: title.into(),
            text: text.into(),
            ..TextSnippet::default()
        }
    }

    #[test]
    fn importing_keeps_what_is_there() {
        let list = vec![snippet("a", "Portscan", "nmap")];
        let found = vec![
            snippet("x", "Portscan", "nmap"),
            snippet("y", "Portscan", "nmap -sV"),
            snippet("z", "Ports", "nmap"),
        ];
        let (list, counts) = merged(list, found, 7);
        assert_eq!((counts.added, counts.known), (2, 1));
        let ids: Vec<&str> = list.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids, ["a", "y", "z"]);
        assert_eq!((list[0].created_at, list[1].created_at, list[2].updated_at), (0, 7, 7));
    }

    #[test]
    fn a_text_has_to_have_a_length() {
        assert!(check_length("").is_err() && check_length(" ").is_ok());
        assert!(check_length(&"ü".repeat(snippets::MAX_INSERT)).is_ok());
        assert!(check_length(&"x".repeat(snippets::MAX_INSERT + 1)).is_err());
    }

    #[test]
    fn json_matches_the_ui_types() {
        let answer = SnippetPasted {
            outcome: Outcome::Ask,
            app: "cmd.exe".into(),
        };
        assert_eq!(
            serde_json::to_value(answer).unwrap(),
            serde_json::json!({ "outcome": "ask", "app": "cmd.exe" })
        );
        for (name, how) in [("ask", How::Ask), ("always", How::Always), ("copy", How::Copy)] {
            assert_eq!(serde_json::from_value::<How>(name.into()).unwrap(), how);
        }
    }
}

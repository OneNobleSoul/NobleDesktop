//! Copies text from the screen: the user selects an area, Windows reads it. Nothing leaves the PC, no
//! picture is stored and no text goes into the log.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use noble_core::clipboard::{is_excluded, looks_secret};
use noble_core::model::Settings;
use noble_core::ocr::{factor, layout, ScreenText, ScreenTextForm, ScreenTextResult};
use noble_win::clipboard::{write_secret, write_text, ClipContent, ClipEvent};
use noble_win::label::{self, Tone};
use noble_win::monitors::Rect;
use noble_win::screen::{self, Picked, Picture};
use noble_win::{appwindows, ocr, WinError};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, Result};
use crate::log::log;
use crate::services::remember_clip;
use crate::state::{lock, now_ms, AppState};
use crate::tray;
use crate::windows::{self, handle, FLYOUT};

/// How long the last result can still be corrected, in milliseconds.
const KEPT_MS: i64 = 10 * 60 * 1000;

/// Longest text that can be copied after it was edited, in characters.
const MAX_CHARS: usize = 200_000;

/// From the hotkey until the area is selected or the selection is cancelled.
static SELECTING: AtomicBool = AtomicBool::new(false);

/// Hides the flyout and opens the selection on a thread of its own. Returns at once. Cancels a selection
/// that is open already. The result goes to the clipboard, to the label and, unless it is a secret or from
/// an excluded program, to the history.
pub fn start(app: &AppHandle) -> Result<()> {
    if SELECTING.swap(true, Ordering::AcqRel) {
        screen::close_picker();
        return Ok(());
    }
    let selecting = Selecting;
    let app = app.clone();
    std::thread::Builder::new().name("screen-text".into()).spawn(move || {
        let words = Words::of(&app.state::<AppState>().settings());
        let mut near = None;
        if let Err(error) = run(&app, words, selecting, &mut near) {
            log!("text from the screen: {error}");
            complain(words, &error, near);
        }
    })?;
    Ok(())
}

/// Ends with the selection, however that ends.
struct Selecting;

impl Drop for Selecting {
    fn drop(&mut self) {
        SELECTING.store(false, Ordering::Release);
    }
}

fn run(app: &AppHandle, words: &Words, selecting: Selecting, near: &mut Option<Rect>) -> Result<()> {
    label::hide();
    // Nobody should draw a frame first and hear afterwards that it was for nothing.
    if ocr::languages()?.is_empty() {
        return Err(WinError::NoOcrLanguage.into());
    }
    leave_flyout(app);
    let picked = screen::pick(words.hint)?;
    drop(selecting);
    let Some(Picked { area, scale, picture }) = picked else {
        return Ok(());
    };
    *near = Some(area);
    let settings = app.state::<AppState>().settings();
    let (source_app, is_excluded) = source(area, &settings);
    // It is only a sign that something happens.
    say(words.reading, "", *near, Tone::Normal, None);
    let text = recognise(&picture, scale, &settings.screen_text.language)?;
    drop(picture);
    if text.lines.is_empty() {
        say(words.nothing, "", *near, Tone::Warning, None);
        return Ok(());
    }
    let secret = is_excluded || looks_secret(&text.lines);
    let best = match text.form {
        ScreenTextForm::Lines => text.lines.clone(),
        ScreenTextForm::Table => text.table.clone(),
    };
    *lock(&app.state::<AppState>().screen_text) = Some(ScreenTextResult {
        text,
        secret,
        at: now_ms(),
    });
    let open = {
        let app = app.clone();
        Box::new(move || windows::toggle_flyout(&app, "text"))
    };
    if let Err(error) = publish(app, &best, secret, source_app) {
        // Another program may hold the clipboard. The text is not lost, the panel has it.
        log!("text from the screen: {error}");
        say(words.not_copied, words.edit, *near, Tone::Warning, Some(open));
        return Ok(());
    }
    let (title, detail) = words.done(&best, secret);
    say(&title, &detail, *near, Tone::Normal, Some(open));
    Ok(())
}

fn say(text: &str, detail: &str, near: Option<Rect>, tone: Tone, on_click: Option<label::OnClick>) {
    match label::show(text, detail, near, tone, on_click) {
        Ok(()) | Err(WinError::Unsupported) => {}
        Err(error) => log!("label: {error}"),
    }
}

/// The panel would be on the picture, and the program before gets the focus back.
fn leave_flyout(app: &AppHandle) {
    let Some(flyout) = app.get_webview_window(FLYOUT) else { return };
    if !noble_win::desktop::is_visible(handle(&flyout)) {
        return;
    }
    if screen::can_hide_from_capture() {
        // It may fade out slowly. Before it is shown again, `discreet::guard` puts this right.
        let _ = screen::hide_from_capture(handle(&flyout), true);
    }
    if let Err(error) = windows::hide_flyout(app) {
        log!("flyout: {error}");
    }
    let before = lock(&app.state::<AppState>().runtime).paste_target;
    if before != 0 {
        // That window may be closed by now.
        let _ = appwindows::activate(before);
    }
    if !screen::can_hide_from_capture() {
        std::thread::sleep(Duration::from_millis(300));
    }
    screen::wait_for_screen();
}

/// The program in the middle of the area, and whether one below the area is not to be recorded.
fn source(area: Rect, settings: &Settings) -> (String, bool) {
    let programs: Vec<String> = spots(area).into_iter().filter_map(|(x, y)| appwindows::program_at(x, y)).collect();
    let is_private = programs.iter().any(|program| is_excluded(program, &settings.clipboard));
    let (x, y) = spots(area)[0];
    (appwindows::program_at(x, y).unwrap_or_default(), is_private)
}

/// The middle first, then places close to the edges and corners.
fn spots(area: Rect) -> [(i32, i32); 9] {
    let (x, y) = (area.x + area.w / 2, area.y + area.h / 2);
    let (dx, dy) = ((area.w / 2 - 2).max(0), (area.h / 2 - 2).max(0));
    [(0, 0), (-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].map(|(h, v)| (x + h * dx, y + v * dy))
}

fn recognise(picture: &Picture, scale: f64, tag: &str) -> Result<ScreenText> {
    let max = ocr::max_side()?;
    let read = |factor: f64| -> Result<ScreenText> {
        let (width, height, bgra) = noble_image::scale_for_reading(picture.width, picture.height, picture.bgra.clone(), factor)?;
        let (tag, lines) = ocr::read(&Picture { width, height, bgra }, tag)?;
        Ok(layout(&lines, &tag))
    };
    let usual = factor(picture.width, picture.height, scale, max);
    let largest = factor(picture.width, picture.height, 1.0, max);
    let text = read(usual)?;
    // Tiny text also exists on a screen with a high scale.
    if text.lines.is_empty() && largest > usual {
        return read(largest);
    }
    Ok(text)
}

/// Writes the text with the line breaks of Windows. A secret stays out of every history.
fn publish(app: &AppHandle, text: &str, secret: bool, source_app: String) -> Result<()> {
    let text = with_windows_breaks(text);
    if secret {
        return Ok(write_secret(&text)?);
    }
    write_text(&text)?;
    let clip = ClipEvent {
        content: ClipContent::Text(text),
        source_app,
    };
    if let Err(error) = remember_clip(app, clip) {
        // It is in the clipboard all the same.
        log!("clipboard history: {error}");
    }
    Ok(())
}

fn with_windows_breaks(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

fn complain(words: &Words, error: &AppError, near: Option<Rect>) {
    let (text, detail, on_click): (_, _, Option<label::OnClick>) = match error {
        AppError::Win(WinError::NoOcrLanguage) => (words.no_language, words.add_language, Some(Box::new(open_languages))),
        _ => (words.failed, "", None),
    };
    say(text, detail, near, Tone::Warning, on_click);
}

fn open_languages() {
    if let Err(error) = noble_win::apps::open_settings("regionlanguage") {
        log!("settings of Windows: {error}");
    }
}

/// The last result, until it is ten minutes old or replaced.
pub fn last(app: &AppHandle) -> Option<ScreenTextResult> {
    let state = app.state::<AppState>();
    let mut last = lock(&state.screen_text);
    let result = last.as_mut()?;
    if (0..KEPT_MS).contains(&(now_ms() - result.at)) {
        return Some(result.clone());
    }
    // The rest still tells that it was a secret, in case the panel is open all the time.
    result.text = ScreenText::default();
    None
}

/// Copies a text the user has edited, like a fresh result. What was a secret stays one. Error
/// `the text is empty or too long` outside of 1 to 200000 characters.
pub fn copy(app: &AppHandle, text: &str) -> Result<()> {
    if text.trim().is_empty() || text.chars().count() > MAX_CHARS {
        return Err(AppError::msg("the text is empty or too long"));
    }
    let was_secret = lock(&app.state::<AppState>().screen_text)
        .as_ref()
        .is_some_and(|result| result.secret);
    publish(app, text, was_secret || looks_secret(text), String::new())
}

/// Texts on the screen that no page shows.
struct Words {
    german: bool,
    hint: &'static str,
    reading: &'static str,
    nothing: &'static str,
    no_language: &'static str,
    add_language: &'static str,
    failed: &'static str,
    not_copied: &'static str,
    edit: &'static str,
}

const GERMAN: Words = Words {
    german: true,
    hint: "Ziehe einen Rahmen um den Text. Esc bricht ab.",
    reading: "Lese Text",
    nothing: "Kein Text gefunden. Manche Programme verbergen ihre Fenster vor Bildschirmfotos.",
    no_language: "Keine Sprache für Texterkennung installiert",
    add_language: "Klicken öffnet die Einstellungen von Windows",
    failed: "Der Bildschirm ließ sich nicht lesen",
    not_copied: "Kopieren hat nicht geklappt",
    edit: "Klicken zum Bearbeiten",
};

const ENGLISH: Words = Words {
    german: false,
    hint: "Drag a frame around the text. Esc cancels.",
    reading: "Reading text",
    nothing: "No text found. Some programs hide their windows from screenshots.",
    no_language: "No language for text recognition installed",
    add_language: "Click to open the settings of Windows",
    failed: "The screen could not be read",
    not_copied: "Copying did not work",
    edit: "Click to edit",
};

impl Words {
    fn of(settings: &Settings) -> &'static Self {
        if tray::is_german(settings) {
            &GERMAN
        } else {
            &ENGLISH
        }
    }

    /// Text and detail of the label. A secret is not shown.
    fn done(&self, text: &str, secret: bool) -> (String, String) {
        if secret {
            let title = if self.german {
                "Geheimnis kopiert. Es steht nicht im Verlauf."
            } else {
                "Secret copied. It is not in the history."
            };
            return (title.into(), self.edit.into());
        }
        let title = match (self.german, text.chars().filter(|c| *c != '\n').count()) {
            (true, count) => format!("{count} Zeichen kopiert"),
            (false, 1) => "1 character copied".into(),
            (false, count) => format!("{count} characters copied"),
        };
        let first: String = text
            .lines()
            .next()
            .unwrap_or_default()
            .replace('\t', "  ")
            .chars()
            .take(80)
            .collect();
        (title, format!("{first}\n{}", self.edit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_shows_the_first_line_but_no_secret() {
        let (title, detail) = GERMAN.done("Tee\t4,50\nMilch\t1,20", false);
        assert_eq!(
            (title.as_str(), detail.as_str()),
            ("18 Zeichen kopiert", "Tee  4,50\nKlicken zum Bearbeiten")
        );
        assert_eq!(ENGLISH.done("x", false).0, "1 character copied");
        let long = ENGLISH.done(&"ä".repeat(500), false);
        assert_eq!(long.0, "500 characters copied");
        assert_eq!(long.1.lines().next().unwrap().chars().count(), 80);
        for words in [GERMAN, ENGLISH] {
            let (title, detail) = words.done("xK9#mP2$vL5!", true);
            assert!(!format!("{title}{detail}").contains("xK9"));
        }
    }

    #[test]
    fn line_breaks_are_those_of_windows() {
        assert_eq!(with_windows_breaks("a\nb\r\nc"), "a\r\nb\r\nc");
    }

    #[test]
    fn programs_are_asked_all_over_the_area() {
        let area = Rect::new(-100, 50, 200, 100);
        let spots = spots(area);
        assert_eq!(spots[0], (0, 100), "the middle comes first");
        assert!(spots.contains(&(-98, 52)) && spots.contains(&(98, 148)), "{spots:?}");
        for (x, y) in spots.into_iter().chain(super::spots(Rect::new(5, 5, 1, 1))) {
            let spot = Rect::new(x, y, 1, 1);
            assert!(area.contains(&spot) || (x, y) == (5, 5), "{spot:?}");
        }
    }
}

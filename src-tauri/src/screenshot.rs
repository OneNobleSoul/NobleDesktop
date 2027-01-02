//! Pictures of the screen: the user selects an area and draws on it in a window of its own. A picture only
//! lives in memory until the user copies or saves it.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use noble_core::model::Settings;
use noble_image::ImageError;
use noble_win::folders::Folder;
use noble_win::label::{self, Tone};
use noble_win::monitors::{Monitor, Rect};
use noble_win::screen::Picked;
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, Window};

use crate::discreet::{self, LeftOut};
use crate::error::{AppError, Result};
use crate::log::log;
use crate::pick::{self, Selecting};
use crate::state::{lock, AppState};
use crate::windows::{self, is_dock, is_shot, ISLAND};
use crate::{app as life, beside, crashes, tray, userfile, worker};

/// Each picture of a 4K screen takes more than 100 MB, in the page and here.
const MAX_OPEN: usize = 6;

/// A page that has not answered for so long has crashed, and its window may close.
const ANSWERS_WITHIN: Duration = Duration::from_secs(3);

/// Smallest size of an editor in CSS pixels, and what its bars take away from the picture.
const SMALLEST: (f64, f64) = (720.0, 480.0);
const BARS: (f64, f64) = (32.0, 148.0);

/// The user wants to end the app, and an editor asks about its picture.
static QUIT_AFTER: AtomicBool = AtomicBool::new(false);

/// The picture of an editor window.
pub struct Shot {
    /// Part of its address.
    pub id: String,
    pub bmp: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
    /// Of its monitor.
    pub scale: f64,
    /// Written by this editor. The next save replaces it.
    pub file: Option<PathBuf>,
    /// Something would be lost with the window. Only its page knows that.
    pub unsaved: bool,
    /// Since when the page owes an answer about its picture.
    pub asked: Option<Instant>,
}

#[derive(Debug, PartialEq)]
enum Ending {
    Now,
    /// The page has to ask the user.
    Ask,
    /// It was asked a moment ago.
    Wait,
}

impl Shot {
    fn ending(&mut self, now: Instant) -> Ending {
        match self.asked {
            _ if !self.unsaved => Ending::Now,
            None => {
                self.asked = Some(now);
                Ending::Ask
            }
            // Otherwise a page that hangs would keep its window for ever.
            Some(at) if now.saturating_duration_since(at) > ANSWERS_WITHIN => Ending::Now,
            Some(_) => Ending::Wait,
        }
    }
}

/// Opens the selection on a thread of its own and returns at once. Cancels a selection that is open already.
/// Errors: `a game fills the screen`.
pub fn start(app: &AppHandle) -> Result<()> {
    let Some(selecting) = pick::begin(app)? else { return Ok(()) };
    let app = app.clone();
    std::thread::Builder::new().name("screenshot".into()).spawn(move || {
        let words = Words::of(&app.state::<AppState>().settings());
        let mut near = None;
        if let Err(error) = run(&app, words, selecting, &mut near) {
            log!("screenshot: {error}");
            let text = match error {
                AppError::Image(ImageError::TooLarge) => words.too_large,
                _ => words.failed,
            };
            pick::say(text, "", near, Tone::Warning, None);
        }
    })?;
    Ok(())
}

fn run(app: &AppHandle, words: &Words, selecting: Selecting, near: &mut Option<Rect>) -> Result<()> {
    label::hide();
    let state = app.state::<AppState>();
    if lock(&state.shots).len() >= MAX_OPEN {
        pick::say(words.enough, "", None, Tone::Warning, None);
        return Ok(());
    }
    pick::leave_flyout(app);
    let left = clear_view(app);
    let picked = pick::area(app, selecting, words.hint);
    drop(left);
    let Some(Picked { area, scale, picture }) = picked? else {
        return Ok(());
    };
    *near = Some(area);
    let shot = Shot {
        id: noble_core::store::new_id(),
        bmp: Arc::new(noble_image::bmp(picture.width, picture.height, &picture.bgra)?),
        width: picture.width,
        height: picture.height,
        scale,
        file: None,
        unsaved: false,
        asked: None,
    };
    drop(picture);
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    let label = format!("shot-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    lock(&state.shots).insert(label.clone(), shot);
    let german = words.german;
    worker::queue(app, move |app| {
        if let Err(error) = open(app, &label, area) {
            log!("the window for a screenshot: {error}");
            lock(&app.state::<AppState>().shots).remove(&label);
            pick::say(Words::in_language(german).failed, "", Some(area), Tone::Warning, None);
        }
    });
    Ok(())
}

/// The window with the editor, on the monitor the picture comes from.
fn open(app: &AppHandle, label: &str, area: Rect) -> Result<()> {
    let monitors = windows::monitors(app);
    let middle = Rect::new(area.x + area.w / 2, area.y + area.h / 2, 1, 1);
    let monitor = monitors
        .iter()
        .find(|monitor| monitor.bounds().contains(&middle))
        .or(monitors.first())
        .ok_or_else(|| AppError::msg("no monitor found"))?;
    let rect = shot_rect(area, monitor);
    let css = |px: i32| f64::from(px) / monitor.scale;
    let window = windows::builder(app, label, "view=shot")
        .min_inner_size(SMALLEST.0.min(css(rect.w)), SMALLEST.1.min(css(rect.h)))
        .decorations(false)
        .shadow(true)
        .background_color(windows::NIGHT)
        .build()
        .inspect(crashes::watch)?;
    windows::set_rect(&window, rect)?;
    windows::bring_to_front(&window)?;
    // The scale of another monitor may only arrive once the window is visible.
    windows::set_rect(&window, rect)
}

/// As large as the picture needs, but the desktop stays visible around it. In the middle of what the dock leaves
/// free.
fn shot_rect(picture: Rect, monitor: &Monitor) -> Rect {
    let area = monitor.work_area();
    let side = |picture: i32, bars: f64, smallest: f64, free: i32| {
        let wanted = f64::from(picture) + bars * monitor.scale;
        let most = f64::from(free);
        wanted.min(most * 0.92).max(smallest * monitor.scale).min(most).round() as i32
    };
    let w = side(picture.w, BARS.0, SMALLEST.0, area.w);
    let h = side(picture.h, BARS.1, SMALLEST.1, area.h);
    Rect::new(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2, w, h)
}

/// Writes the finished PNG of an editor and returns its path. The next one replaces that file, so a version
/// with something the user has blacked out since does not stay behind.
pub fn save(app: &AppHandle, label: &str, png: &[u8]) -> Result<PathBuf> {
    let state = app.state::<AppState>();
    let before = match lock(&state.shots).get(label) {
        Some(shot) => shot.file.clone(),
        None => return gone(),
    };
    let path = match before {
        Some(path) => {
            replace(&path, png)?;
            path
        }
        None => {
            let folder = userfile::folder(&state.settings().screenshot.folder, Folder::Pictures)?;
            create(&folder, &userfile::stamp()?, png)?
        }
    };
    if let Some(shot) = lock(&state.shots).get_mut(label) {
        shot.file = Some(path.clone());
    }
    Ok(path)
}

pub fn gone<T>() -> Result<T> {
    Err(AppError::msg("the picture is gone"))
}

/// A new file. Never touches one that is there already.
fn create(folder: &Path, stamp: &str, png: &[u8]) -> Result<PathBuf> {
    for number in 1..100 {
        let name = match number {
            1 => format!("NobleDesktop {stamp}.png"),
            _ => format!("NobleDesktop {stamp} ({number}).png"),
        };
        let path = folder.join(name);
        match write_new(&path, png) {
            Err(AppError::Io(error)) if error.kind() == ErrorKind::AlreadyExists => {}
            result => return result.map(|()| path),
        }
    }
    Err(AppError::msg("there is no free name for the picture"))
}

/// Puts a complete new file in the place of the old one. `write_atomic` would keep a copy of it, and writing
/// into it could leave the end of a longer one.
fn replace(path: &Path, png: &[u8]) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = path.with_extension("png.part");
    // Of a run that was cut off.
    let _ = std::fs::remove_file(&part);
    write_new(&part, png)?;
    std::fs::rename(&part, path).map_err(|error| {
        let _ = std::fs::remove_file(&part);
        error.into()
    })
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    written.map_err(|error| {
        // Half a picture helps nobody.
        let _ = std::fs::remove_file(path);
        error.into()
    })
}

/// Whether something would be lost, as the page says. That is also its answer when it was asked. When the user
/// `stays` with the picture, the app no longer wants to end.
pub fn answered(app: &AppHandle, label: &str, unsaved: bool, stays: bool) {
    if let Some(shot) = lock(&app.state::<AppState>().shots).get_mut(label) {
        shot.unsaved = unsaved;
        shot.asked = None;
    }
    if stays {
        QUIT_AFTER.store(false, Ordering::Relaxed);
    }
}

/// Whether this editor may close now. Otherwise its page asks the user about the picture, or closes by itself
/// when nobody has changed it.
pub fn closes(window: &Window) -> bool {
    let ending = match lock(&window.state::<AppState>().shots).get_mut(window.label()) {
        Some(shot) => shot.ending(Instant::now()),
        None => Ending::Now,
    };
    if ending == Ending::Ask {
        ask(window.app_handle(), window.label(), false);
    }
    ending == Ending::Now
}

/// True when a picture would be lost. Its editor comes to the front and asks. When the user lets the picture go,
/// the app ends after all.
pub fn has_unsaved(app: &AppHandle) -> bool {
    let waiting = lock(&app.state::<AppState>().shots)
        .iter_mut()
        .find_map(|(label, shot)| match shot.ending(Instant::now()) {
            Ending::Now => None,
            _ => Some(label.clone()),
        });
    let Some(label) = waiting else { return false };
    QUIT_AFTER.store(true, Ordering::Relaxed);
    if let Some(window) = app.get_webview_window(&label) {
        if let Err(error) = windows::bring_to_front(&window) {
            log!("the window of a screenshot: {error}");
        }
    }
    ask(app, &label, true);
    true
}

fn ask(app: &AppHandle, label: &str, quitting: bool) {
    if let Err(error) = app.emit_to(label, "shot:ask", json!({ "quitting": quitting })) {
        log!("the window of a screenshot: {error}");
    }
}

/// A window has closed. Frees its picture, and goes on with the end of the app when that has waited for it.
pub fn closed(app: &AppHandle, label: &str) {
    let was_shot = lock(&app.state::<AppState>().shots).remove(label).is_some();
    if was_shot && QUIT_AFTER.swap(false, Ordering::Relaxed) {
        life::quit(app);
    }
}

/// What lies above the programs is not part of the picture, unless the user wants it. An editor never is.
fn clear_view(app: &AppHandle) -> LeftOut {
    let keep_own = app.state::<AppState>().settings().screenshot.keep_own;
    discreet::leave_out(app, |label| is_shot(label) || !keep_own && is_extra(label))
}

fn is_extra(label: &str) -> bool {
    // The companion is in an overlay, or in a den when it lives behind the programs.
    let has_companion = ["overlay-", "den-"].iter().any(|view| label.starts_with(view));
    label == ISLAND || is_dock(label) || beside::is_view(label) || has_companion
}

/// Texts on the screen that no page shows.
struct Words {
    german: bool,
    hint: &'static str,
    enough: &'static str,
    too_large: &'static str,
    failed: &'static str,
}

const GERMAN: Words = Words {
    german: true,
    hint: "Ziehe einen Rahmen. A nimmt den ganzen Bildschirm, Esc bricht ab.",
    enough: "Es sind schon 6 Bilder offen.",
    too_large: "Das Bild ist zu groß.",
    failed: "Das Bildschirmfoto hat nicht geklappt.",
};

const ENGLISH: Words = Words {
    german: false,
    hint: "Drag a frame. A takes the whole screen, Esc cancels.",
    enough: "6 pictures are open already.",
    too_large: "The picture is too large.",
    failed: "The screenshot did not work.",
};

impl Words {
    fn of(settings: &Settings) -> &'static Self {
        Self::in_language(tray::is_german(settings))
    }

    fn in_language(german: bool) -> &'static Self {
        if german {
            &GERMAN
        } else {
            &ENGLISH
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desktop_and_the_hub_stay_on_the_picture() {
        let gone = ["dock-1", "island", "overlay-0", "den-0", "beside-1"];
        let kept = ["hub", "flyout", "wallpaper-0", "desk-0", "message-own-1"];
        assert_eq!(gone.map(is_extra), [true; 5]);
        assert_eq!(kept.map(is_extra), [false; 5]);
    }

    fn monitor(width: i32, height: i32, scale: f64) -> Monitor {
        Monitor {
            index: 1,
            name: String::new(),
            x: -width,
            y: 100,
            width,
            height,
            scale,
            primary: false,
            work_x: -width,
            work_y: 100,
            work_width: width,
            work_height: height - (60.0 * scale) as i32,
        }
    }

    #[test]
    fn an_editor_is_as_large_as_its_picture_allows() {
        let size = |w, h, monitor: &Monitor| {
            let rect = shot_rect(Rect::new(5, 5, w, h), monitor);
            assert!(monitor.work_area().contains(&rect), "{rect:?}");
            let (left, right) = (rect.x - monitor.work_x, monitor.work_area().right() - rect.right());
            assert!((left - right).abs() <= 1, "in the middle: {left} and {right}");
            (rect.w, rect.h)
        };
        let usual = monitor(1920, 1080, 1.0);
        assert_eq!(size(900, 500, &usual), (932, 648));
        assert_eq!(size(20, 10, &usual), (720, 480));
        assert_eq!(size(1920, 1080, &usual), (1766, 938), "92 % of the free area");
        assert_eq!(size(300, 4000, &usual), (720, 938));
        for scale in [1.5, 2.0] {
            let sharp = monitor(3840, 2160, scale);
            let px = |css: f64| (css * scale).round() as i32;
            assert_eq!(size(1800, 1000, &sharp), (1800 + px(32.0), 1000 + px(148.0)));
            assert_eq!(size(10, 10, &sharp), (px(720.0), px(480.0)));
        }
        // Smaller than the smallest window.
        assert_eq!(size(800, 600, &monitor(1024, 768, 2.0)), (1024, 648));
    }

    fn shot() -> Shot {
        Shot {
            id: "x".into(),
            bmp: Arc::default(),
            width: 1,
            height: 1,
            scale: 1.0,
            file: None,
            unsaved: false,
            asked: None,
        }
    }

    #[test]
    fn only_a_picture_with_changes_asks_before_it_goes() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut shot = shot();
        assert_eq!(shot.ending(at(0)), Ending::Now);
        shot.unsaved = true;
        assert_eq!(shot.ending(at(0)), Ending::Ask);
        assert_eq!(shot.ending(at(300)), Ending::Wait, "a double click does not throw it away");
        assert_eq!(shot.ending(at(3_001)), Ending::Now, "the page hangs");
        // The page has answered, and the user has kept it. Much later the same question comes again.
        shot.asked = None;
        assert_eq!(shot.ending(at(90_000)), Ending::Ask);
        shot.unsaved = false;
        assert_eq!(shot.ending(at(90_001)), Ending::Now);
    }

    /// An empty folder that goes with the test.
    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("noble-shot-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }

        fn files(&self) -> Vec<(String, Vec<u8>)> {
            let mut files: Vec<_> = std::fs::read_dir(&self.0)
                .unwrap()
                .map(|entry| entry.unwrap())
                .map(|entry| (entry.file_name().into_string().unwrap(), std::fs::read(entry.path()).unwrap()))
                .collect();
            files.sort();
            files
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const STAMP: &str = "2027-01-02 14.05.33";

    #[test]
    fn a_new_picture_never_replaces_another_one() {
        let place = Place::new("new");
        let first = create(&place.0, STAMP, b"first").unwrap();
        let second = create(&place.0, STAMP, b"second").unwrap();
        assert!(first.ends_with("NobleDesktop 2027-01-02 14.05.33.png"));
        assert!(second.ends_with("NobleDesktop 2027-01-02 14.05.33 (2).png"));
        let content: Vec<_> = place.files().into_iter().map(|(_, bytes)| bytes).collect();
        assert_eq!(content, [b"second".to_vec(), b"first".to_vec()]);
        assert!(create(&place.0.join("missing"), STAMP, b"x").is_err());
    }

    #[test]
    fn saving_again_leaves_nothing_of_the_picture_before() {
        let place = Place::new("again");
        let path = create(&place.0, STAMP, b"the password is on this one").unwrap();
        replace(&path, b"black").unwrap();
        // What a crash has left behind is in nobody's way and goes, too.
        std::fs::write(path.with_extension("png.part"), b"half of the password").unwrap();
        replace(&path, b"black again").unwrap();
        let name = format!("NobleDesktop {STAMP}.png");
        assert_eq!(place.files(), [(name.clone(), b"black again".to_vec())]);
        // The user has moved the file or its whole folder away.
        std::fs::remove_dir_all(&place.0).unwrap();
        replace(&path, b"new").unwrap();
        assert_eq!(place.files(), [(name, b"new".to_vec())]);
    }

    #[test]
    fn a_picture_that_cannot_be_replaced_leaves_no_half_file() {
        let place = Place::new("error");
        // A folder stands where the picture should go.
        let path = place.0.join("x.png");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("inside"), b"").unwrap();
        assert!(replace(&path, b"new").is_err());
        let names: Vec<_> = std::fs::read_dir(&place.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["x.png"]);
    }
}

//! Calendars of the user: loading them, keeping them and reminding of appointments.
//!
//! The list lies in `calendars.bin` and the last answer of each calendar in `calendar-<id>.bin`, both
//! encrypted for the Windows user, because a link is like a password. Neither log nor error nor event
//! contains a link or a path.

use std::collections::{HashMap, HashSet};
use std::panic::catch_unwind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use noble_core::calendar::ics::Calendar;
use noble_core::calendar::{
    self as core, Appointment, CalendarAdded, CalendarChange, CalendarDraft, CalendarInfo, CalendarProblem, CalendarSource, DueAppointment,
    StoredCalendar, TimeZone,
};
use noble_core::model::ModuleId;
use noble_core::store::{new_id, read_with, renew_backup, write_atomic};
use noble_core::CoreError;
use noble_win::http::{self, HttpError, Request};
use noble_win::secret;
use tauri::{AppHandle, Emitter, Manager};
use time::Date;

use crate::commands::read_limited;
use crate::error::{AppError, Result};
use crate::log::log;
use crate::services::{every, notify_private};
use crate::state::{lock, now_local, now_ms, read_sealed, seal, AppState, Paths};
use crate::tray;
use crate::windows::{enabled, ISLAND};

const ANSWER_TIME: Duration = Duration::from_secs(30);
/// Pause between two requests the user asks for.
const MANUAL_PAUSE: Duration = Duration::from_secs(10);
/// Right after the start there is enough to do, and often no network yet.
const FIRST_REQUEST: Duration = Duration::from_secs(20);
/// Appointments the island can announce at the same time.
const MAX_ANNOUNCED: usize = 4;
/// Links to meetings that are kept. More only add up when somebody looks through many months.
const MAX_LINKS: usize = 20_000;

/// Held while the list or an answer is written, so that no change gets lost between two threads. Only who
/// holds it changes the list in memory. Never taken while [`AppState::calendars`] is locked.
static SAVING: Mutex<()> = Mutex::new(());

/// What the app knows about the calendars while it runs.
#[derive(Default)]
pub struct Calendars {
    stored: Vec<StoredCalendar>,
    /// What they contain, by id. Read after the start.
    loaded: HashMap<String, Arc<Calendar>>,
    /// Links to meetings, by the id of the appointment. Empty for one without.
    links: HashMap<String, String>,
    /// Calendars that are being asked.
    busy: HashSet<String>,
    /// When the user last asked for one.
    asked: HashMap<String, Instant>,
    /// Counts what has changed.
    version: u64,
}

impl Calendars {
    /// Reads the list at the start. The stored answers are read by the service.
    pub fn open(paths: &Paths) -> Self {
        let list = read_sealed::<Vec<StoredCalendar>>(&paths.calendars_file());
        let mut stored = list.value.unwrap_or_default();
        core::sanitize(&mut stored);
        if list.complete {
            remove_orphans(&paths.data, &stored);
        } else {
            log!("calendar: the list could not be read completely");
        }
        Self { stored, ..Self::default() }
    }

    fn find(&self, id: &str) -> Result<&StoredCalendar> {
        let found = self.stored.iter().find(|calendar| calendar.id == id);
        found.ok_or_else(|| CoreError::NotFound(id.to_owned()).into())
    }

    fn info(&self, calendar: &StoredCalendar) -> CalendarInfo {
        calendar.info(self.loaded.get(&calendar.id).map(Arc::as_ref))
    }

    /// The calendars with their content, to look for appointments without holding the lock.
    fn with_content(&self, is_wanted: impl Fn(&StoredCalendar) -> bool) -> Vec<(StoredCalendar, Arc<Calendar>)> {
        let wanted = self.stored.iter().filter(|calendar| calendar.enabled && is_wanted(calendar));
        wanted
            .filter_map(|calendar| Some((calendar.clone(), self.loaded.get(&calendar.id)?.clone())))
            .collect()
    }
}

// Files -----------------------------------------------------------------------

/// The last answer of a calendar, as it came and sealed. Ids are checked when the list is read.
fn content_file(data: &Path, id: &str) -> PathBuf {
    data.join(format!("calendar-{id}.bin"))
}

/// Deletes a stored answer with everything `write_atomic` and `read_with` may have left beside it.
fn remove_content(data: &Path, id: &str) {
    for suffix in ["", ".bak", ".tmp", ".corrupt"] {
        let mut file = content_file(data, id).into_os_string();
        file.push(suffix);
        if let Err(error) = std::fs::remove_file(&file) {
            if error.kind() != std::io::ErrorKind::NotFound {
                log!("calendar: a stored answer stays: {error}");
            }
        }
    }
}

/// Answers of calendars that are gone, left when the app ended in between.
fn remove_orphans(data: &Path, stored: &[StoredCalendar]) {
    let Ok(files) = std::fs::read_dir(data) else { return };
    let names = files.flatten().filter_map(|file| file.file_name().into_string().ok());
    let ids: HashSet<String> = names
        .filter_map(|name| Some(name.strip_prefix("calendar-")?.split_once(".bin")?.0.to_owned()))
        .collect();
    for id in ids.iter().filter(|id| stored.iter().all(|calendar| calendar.id != **id)) {
        remove_content(data, id);
    }
}

fn read_content(data: &Path, id: &str) -> Option<Calendar> {
    read_with(&content_file(data, id), |sealed| read(&secret::unprotect(sealed).ok()?).ok()).value
}

fn write_content(data: &Path, id: &str, bytes: &[u8]) -> Result<()> {
    Ok(write_atomic(&content_file(data, id), &secret::protect(bytes)?)?)
}

/// Anybody can have written these bytes. Should the reader panic over them, the attempt still has to be
/// noted, or the service would load the calendar again every five seconds.
fn read(bytes: &[u8]) -> std::result::Result<Calendar, CalendarProblem> {
    catch_unwind(|| core::read(bytes, now_local().date(), &TimeZone::system())).unwrap_or(Err(CalendarProblem::Format))
}

/// Writes the list and uses it, together with new content of one calendar, when that has worked. Only
/// with [`SAVING`].
fn save(state: &AppState, list: Vec<StoredCalendar>, content: Option<(&str, Arc<Calendar>)>) -> Result<()> {
    write_atomic(&state.paths.calendars_file(), &seal(&list)?)?;
    let mut calendars = lock(&state.calendars);
    calendars.stored = list;
    calendars.loaded.extend(content.map(|(id, content)| (id.to_owned(), content)));
    calendars.version += 1;
    Ok(())
}

// Loading ---------------------------------------------------------------------

/// A calendar from its server or file.
struct Content {
    bytes: Vec<u8>,
    calendar: Arc<Calendar>,
    etag: String,
    last_modified: String,
}

/// Reads a calendar. `None` when nothing has changed since `etag` and `last_modified`.
fn fetch(source: &CalendarSource, etag: &str, last_modified: &str) -> std::result::Result<Option<Content>, CalendarProblem> {
    let content = match source {
        CalendarSource::Link(link) => ask(link, etag, last_modified)?,
        CalendarSource::File(path) => read_file(path, etag)?,
    };
    let Some((bytes, etag, last_modified)) = content else {
        return Ok(None);
    };
    let calendar = Arc::new(read(&bytes)?);
    Ok(Some(Content {
        bytes,
        calendar,
        etag,
        last_modified,
    }))
}

/// Body, `ETag` and `Last-Modified`.
type Answer = Option<(Vec<u8>, String, String)>;

fn ask(link: &str, etag: &str, last_modified: &str) -> std::result::Result<Answer, CalendarProblem> {
    let reply = http::get(&Request {
        url: link,
        accept: "text/calendar, */*;q=0.5",
        etag,
        last_modified,
        max_bytes: core::MAX_BYTES,
        timeout: ANSWER_TIME,
        // The link was checked when it was added.
        allow_plain: link.starts_with("http:"),
        may_follow: &core::may_follow,
    });
    match reply {
        Ok(reply) if reply.status == 200 => Ok(Some((reply.body, reply.etag, reply.last_modified))),
        Ok(reply) => match problem_of(reply.status) {
            CalendarProblem::None if !(etag.is_empty() && last_modified.is_empty()) => Ok(None),
            CalendarProblem::None | CalendarProblem::Status => {
                log!("calendar: a server answers with {}", reply.status);
                Err(CalendarProblem::Status)
            }
            problem => Err(problem),
        },
        Err(error) => {
            if let HttpError::Other(_) = error {
                log!("calendar: {error}");
            }
            Err(problem_from(error))
        }
    }
}

/// What a status other than 200 means. `None` for 304.
fn problem_of(status: u16) -> CalendarProblem {
    match status {
        304 => CalendarProblem::None,
        401 | 403 | 407 => CalendarProblem::Denied,
        404 | 410 => CalendarProblem::Missing,
        _ => CalendarProblem::Status,
    }
}

fn problem_from(error: HttpError) -> CalendarProblem {
    match error {
        HttpError::Address => CalendarProblem::Address,
        HttpError::Insecure => CalendarProblem::Insecure,
        HttpError::Offline => CalendarProblem::Offline,
        HttpError::Timeout => CalendarProblem::Timeout,
        HttpError::Certificate => CalendarProblem::Certificate,
        HttpError::Redirect => CalendarProblem::Redirect,
        HttpError::TooLarge => CalendarProblem::Large,
        HttpError::Other(_) => CalendarProblem::Status,
    }
}

/// Reads a file. Its time and size stand for the `ETag`.
fn read_file(path: &Path, etag: &str) -> std::result::Result<Answer, CalendarProblem> {
    let about = std::fs::metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file)
        .ok_or(CalendarProblem::File)?;
    let changed = about
        .modified()
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .unwrap_or_default();
    let stamp = format!("{}-{}", changed.as_millis(), about.len());
    if stamp == etag {
        return Ok(None);
    }
    let bytes = read_limited(path, core::MAX_BYTES as usize).map_err(|_| CalendarProblem::File)?;
    if bytes.len() as u64 > core::MAX_BYTES {
        return Err(CalendarProblem::Large);
    }
    Ok(Some((bytes, stamp, String::new())))
}

/// A request to a calendar. Only one at a time, until this goes.
struct Busy<'a>(&'a AppHandle, &'a str);

impl<'a> Busy<'a> {
    fn begin(app: &'a AppHandle, id: &'a str) -> Option<Self> {
        let is_free = lock(&app.state::<AppState>().calendars).busy.insert(id.to_owned());
        is_free.then_some(Self(app, id))
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        lock(&self.0.state::<AppState>().calendars).busy.remove(self.1);
    }
}

/// Loads a known calendar again and keeps what has come. Errors stay in the log and at the calendar.
fn reload(app: &AppHandle, id: &str) {
    let Some(_busy) = Busy::begin(app, id) else { return };
    let state = app.state::<AppState>();
    let known = {
        let calendars = lock(&state.calendars);
        // Without the content an answer of `nothing new` would help nobody.
        calendars
            .find(id)
            .ok()
            .cloned()
            .map(|calendar| (calendar, calendars.loaded.contains_key(id)))
    };
    let Some((before, has_content)) = known else { return };
    let (etag, last_modified) = if has_content {
        (&*before.etag, &*before.last_modified)
    } else {
        ("", "")
    };
    let result = fetch(&before.source, etag, last_modified);
    match keep(&state, &before, result) {
        Ok(true) => tell(app),
        Ok(false) => {}
        Err(error) => log!("calendar: {error}"),
    }
}

/// Stores how an attempt has ended. False when nothing is to be told, also because the calendar was removed
/// or got another link meanwhile.
fn keep(state: &AppState, before: &StoredCalendar, result: std::result::Result<Option<Content>, CalendarProblem>) -> Result<bool> {
    let _order = lock(&SAVING);
    let mut list = lock(&state.calendars).stored.clone();
    let Some(calendar) = list
        .iter_mut()
        .find(|calendar| calendar.id == before.id && calendar.source == before.source)
    else {
        return Ok(false);
    };
    let is_file = matches!(calendar.source, CalendarSource::File(_));
    let (content, problem) = match result {
        Ok(content) => (content, CalendarProblem::None),
        Err(problem) => (None, problem),
    };
    if is_file && content.is_none() && problem == calendar.problem {
        // Files are looked at every minute. That alone is not worth writing down.
        if let Some(calendar) = lock(&state.calendars).stored.iter_mut().find(|calendar| calendar.id == before.id) {
            calendar.tried_at = now_ms();
        }
        return Ok(false);
    }
    let loaded_at = calendar.updated_at;
    calendar.tried(now_ms(), problem);
    if let Some(content) = &content {
        content.etag.clone_into(&mut calendar.etag);
        content.last_modified.clone_into(&mut calendar.last_modified);
        write_content(&state.paths.data, &before.id, &content.bytes)?;
    } else if is_file {
        // The file is as old as it was.
        calendar.updated_at = loaded_at;
    }
    save(state, list, content.map(|content| (before.id.as_str(), content.calendar)))?;
    Ok(true)
}

fn tell(app: &AppHandle) {
    if let Err(error) = app.emit("calendars", list(app)) {
        log!("calendar: {error}");
    }
}

// Commands --------------------------------------------------------------------

/// All calendars in the order they were added.
pub fn list(app: &AppHandle) -> Vec<CalendarInfo> {
    let state = app.state::<AppState>();
    let calendars = lock(&state.calendars);
    calendars.stored.iter().map(|calendar| calendars.info(calendar)).collect()
}

fn refused(problem: CalendarProblem) -> Result<CalendarAdded> {
    Ok(CalendarAdded { calendar: None, problem })
}

/// Reads the calendar and stores it only when that works. Otherwise the answer says why. Takes the link
/// out of the clipboard history and sends `calendars`.
pub fn add(app: &AppHandle, draft: CalendarDraft) -> Result<CalendarAdded> {
    let state = app.state::<AppState>();
    let source = match CalendarSource::from_draft(&draft) {
        Ok(source) => source,
        Err(problem) => return refused(problem),
    };
    let check = || core::refusal(&lock(&state.calendars).stored, &source, None);
    let problem = check();
    if problem != CalendarProblem::None {
        return refused(problem);
    }
    let content = match fetch(&source, "", "") {
        Ok(Some(content)) => content,
        Ok(None) => return refused(CalendarProblem::Status),
        Err(problem) => return refused(problem),
    };
    let id = new_id();
    let info = {
        let _order = lock(&SAVING);
        // The same one may have been added meanwhile.
        let problem = check();
        if problem != CalendarProblem::None {
            return refused(problem);
        }
        let mut list = lock(&state.calendars).stored.clone();
        let mut calendar = StoredCalendar {
            id: id.clone(),
            name: core::name_for(&draft.name, Some(&content.calendar), &source),
            color: core::color_for(&draft.color, &list),
            enabled: true,
            remind: true,
            source,
            etag: content.etag,
            last_modified: content.last_modified,
            updated_at: 0,
            tried_at: 0,
            failures: 0,
            problem: CalendarProblem::None,
        };
        calendar.tried(now_ms(), CalendarProblem::None);
        let info = calendar.info(Some(&content.calendar));
        list.push(calendar);
        write_content(&state.paths.data, &id, &content.bytes)?;
        save(&state, list, Some((&id, content.calendar))).inspect_err(|_| remove_content(&state.paths.data, &id))?;
        info
    };
    forget_copied(app, &draft.link);
    tell(app);
    Ok(CalendarAdded {
        calendar: Some(info),
        problem: CalendarProblem::None,
    })
}

/// Changes what is set. A new link is read first, and when that fails nothing changes. Error for an
/// unknown id.
pub fn update(app: &AppHandle, id: &str, change: CalendarChange) -> Result<CalendarAdded> {
    let state = app.state::<AppState>();
    lock(&state.calendars).find(id)?;
    let mut replaced = None;
    if let Some(link) = &change.link {
        let source = match core::check_link(link).map(CalendarSource::Link) {
            Ok(source) => source,
            Err(problem) => return refused(problem),
        };
        let problem = core::refusal(&lock(&state.calendars).stored, &source, Some(id));
        if problem != CalendarProblem::None {
            return refused(problem);
        }
        match fetch(&source, "", "") {
            Ok(Some(content)) => replaced = Some((source, content)),
            Ok(None) => return refused(CalendarProblem::Status),
            Err(problem) => return refused(problem),
        }
    }
    let info = {
        let _order = lock(&SAVING);
        let mut list = lock(&state.calendars).stored.clone();
        let problem = replaced
            .as_ref()
            .map_or(CalendarProblem::None, |(source, _)| core::refusal(&list, source, Some(id)));
        if problem != CalendarProblem::None {
            return refused(problem);
        }
        // It may have been removed while its new link was read.
        let calendar = list.iter_mut().find(|calendar| calendar.id == id);
        let calendar = calendar.ok_or_else(|| CoreError::NotFound(id.to_owned()))?;
        if let Some((source, new)) = replaced {
            write_content(&state.paths.data, id, &new.bytes)?;
            (calendar.source, calendar.etag, calendar.last_modified) = (source, new.etag, new.last_modified);
            calendar.tried(now_ms(), CalendarProblem::None);
            calendar.change(&change, Some(&new.calendar));
            let info = calendar.info(Some(&new.calendar));
            // Else the next start would take the new answer for the one of the old link.
            save(&state, list, Some((id, new.calendar))).inspect_err(|_| remove_content(&state.paths.data, id))?;
            // The old link may be the reason for the new one.
            renew_backup(&state.paths.calendars_file());
            renew_backup(&content_file(&state.paths.data, id));
            info
        } else {
            let content = lock(&state.calendars).loaded.get(id).cloned();
            calendar.change(&change, content.as_deref());
            let info = calendar.info(content.as_deref());
            save(&state, list, None)?;
            info
        }
    };
    if let Some(link) = &change.link {
        forget_copied(app, link);
    }
    tell(app);
    Ok(CalendarAdded {
        calendar: Some(info),
        problem: CalendarProblem::None,
    })
}

/// Deletes the entry, its stored answer and the backup files of both. Sends `calendars`.
pub fn remove(app: &AppHandle, id: &str) -> Result<()> {
    let state = app.state::<AppState>();
    {
        let _order = lock(&SAVING);
        let mut list = lock(&state.calendars).stored.clone();
        let before = list.len();
        list.retain(|calendar| calendar.id != id);
        if list.len() == before {
            return Err(CoreError::NotFound(id.to_owned()).into());
        }
        save(&state, list, None)?;
        renew_backup(&state.paths.calendars_file());
        remove_content(&state.paths.data, id);
        let mut calendars = lock(&state.calendars);
        calendars.loaded.remove(id);
        calendars.asked.remove(id);
        // They will be looked up again for the calendars that are left.
        calendars.links.clear();
    }
    tell(app);
    Ok(())
}

/// Loads one calendar or all of them now. One request per calendar at a time and one in 10 seconds,
/// otherwise nothing is asked and the list comes back as it is.
pub fn refresh(app: &AppHandle, id: Option<&str>) -> Result<Vec<CalendarInfo>> {
    let state = app.state::<AppState>();
    if enabled(&state.settings(), ModuleId::Calendar) {
        let ids: Vec<String> = {
            let mut calendars = lock(&state.calendars);
            let wanted = match id {
                Some(id) => vec![calendars.find(id)?.id.clone()],
                None => calendars.stored.iter().map(|calendar| calendar.id.clone()).collect(),
            };
            wanted
                .into_iter()
                .filter(|id| may_ask(&mut calendars.asked, id, Instant::now()))
                .collect()
        };
        load_all(app, &ids);
    }
    Ok(list(app))
}

/// Notes that the user asks for a calendar. False when that was less than 10 seconds ago.
fn may_ask(asked: &mut HashMap<String, Instant>, id: &str, now: Instant) -> bool {
    let is_early = asked
        .get(id)
        .is_some_and(|last| now.saturating_duration_since(*last) < MANUAL_PAUSE);
    if !is_early {
        asked.insert(id.to_owned(), now);
    }
    !is_early
}

/// Loads several calendars at the same time and waits for all. What goes wrong with one of them does not
/// touch the others.
fn load_all(app: &AppHandle, ids: &[String]) {
    std::thread::scope(|scope| {
        let running: Vec<_> = ids.iter().map(|id| scope.spawn(|| reload(app, id))).collect();
        for one in running {
            if one.join().is_err() {
                log!("calendar: loading ended early");
            }
        }
    });
}

/// Appointments of the days `from` to `to` as `YYYY-MM-DD`, without the last one. Sorted by start,
/// whole days first. Error for more than `MAX_DAYS`. Empty while the module is off.
pub fn events(app: &AppHandle, from: &str, to: &str) -> Result<Vec<Appointment>> {
    let (from, to) = (core::day(from)?, core::day(to)?);
    if !enabled(&app.state::<AppState>().settings(), ModuleId::Calendar) {
        return Ok(Vec::new());
    }
    appointments(app, from, to, |_| true)
}

/// Keeps the links to the meetings for [`join`].
fn appointments(app: &AppHandle, from: Date, to: Date, is_wanted: impl Fn(&StoredCalendar) -> bool) -> Result<Vec<Appointment>> {
    let state = app.state::<AppState>();
    let calendars = lock(&state.calendars).with_content(is_wanted);
    let calendars: Vec<_> = calendars.iter().map(|(stored, content)| (stored, content.as_ref())).collect();
    let found = core::between(&calendars, from, to, &TimeZone::system())?;
    let mut calendars = lock(&state.calendars);
    if calendars.links.len() > MAX_LINKS {
        calendars.links.clear();
    }
    let found = found.into_iter().map(|(appointment, link)| {
        calendars.links.insert(appointment.id.clone(), link);
        appointment
    });
    Ok(found.collect())
}

/// Opens the link to the meeting. Error for an unknown appointment and for one without an allowed link.
pub fn join(app: &AppHandle, id: &str) -> Result<()> {
    let link = lock(&app.state::<AppState>().calendars).links.get(id).cloned();
    let link = link.ok_or_else(|| CoreError::NotFound(id.to_owned()))?;
    if link.is_empty() {
        return Err(AppError::msg("this appointment has no link to a meeting"));
    }
    Ok(noble_win::apps::open_url(&link)?)
}

/// Takes a link the user has pasted out of the clipboard history, because it is like a password.
fn forget_copied(app: &AppHandle, link: &str) {
    let link = link.trim();
    if link.is_empty() {
        return;
    }
    let state = app.state::<AppState>();
    let images = {
        let mut clips = lock(&state.clips);
        let ids: Vec<String> = clips
            .entries()
            .iter()
            .filter(|clip| clip.text.trim() == link)
            .map(|clip| clip.id.clone())
            .collect();
        if ids.is_empty() {
            return;
        }
        ids.iter().flat_map(|id| clips.delete(id)).collect::<Vec<_>>()
    };
    state.remove_clip_images(&images);
    if let Err(error) = state.save_clips_for_good() {
        log!("calendar: the clipboard history was not saved: {error}");
    }
    let _ = app.emit("clipboard", ());
}

// Service ---------------------------------------------------------------------

/// Starts the service, which looks every five seconds what is due.
pub fn start(app: &AppHandle) {
    let mut watch = Watch::default();
    every(app, "calendar", move |app| {
        watch.step(app);
        Duration::from_secs(5)
    });
}

#[derive(Default)]
struct Watch {
    /// When the stored answers were read.
    begun: Option<Instant>,
    /// What [`Watch::soon`] was made of.
    plan: Option<(u64, Date, TimeZone)>,
    /// Appointments of today and tomorrow that are to be announced.
    soon: Vec<Appointment>,
    /// Ids of those that were.
    told: HashSet<String>,
}

impl Watch {
    /// Every calendar with a link is asked again after 30 minutes, later after errors. Reminders go out as
    /// `appointment:due` and as a notification, neutral in discreet mode. Midnight sends `calendars`. Does
    /// nothing while the module is off.
    fn step(&mut self, app: &AppHandle) {
        let settings = app.state::<AppState>().settings();
        if !enabled(&settings, ModuleId::Calendar) {
            // So that everything is told again when it comes back.
            self.plan = None;
            return;
        }
        let begun = *self.begun.get_or_insert_with(|| {
            read_stored(app);
            Instant::now()
        });
        self.load_due(app, begun);
        self.make_plan(app);
        let due = core::due(&self.soon, &self.told, now_ms(), settings.calendar.remind_min);
        if !due.is_empty() {
            self.told.extend(due.iter().map(|appointment| appointment.id.clone()));
            announce(app, &due, tray::is_german(&settings));
        }
    }

    /// Each request has its own thread, so a slow server delays no reminder.
    fn load_due(&self, app: &AppHandle, begun: Instant) {
        let now = now_ms();
        let may_ask = begun.elapsed() >= FIRST_REQUEST;
        let due: Vec<String> = {
            let state = app.state::<AppState>();
            let calendars = lock(&state.calendars);
            let due = calendars.stored.iter().filter(|calendar| {
                let is_file = matches!(calendar.source, CalendarSource::File(_));
                (is_file || may_ask) && calendar.is_due(now) && !calendars.busy.contains(&calendar.id)
            });
            due.map(|calendar| calendar.id.clone()).collect()
        };
        for id in due {
            let app = app.clone();
            let spawned = std::thread::Builder::new()
                .name("calendar-load".into())
                .spawn(move || reload(&app, &id));
            if let Err(error) = spawned {
                log!("calendar: {error}");
            }
        }
    }

    /// Looks for the next appointments again when a calendar, the day or the time zone has changed. The day
    /// and the zone change all appointments, so the windows hear of it too.
    fn make_plan(&mut self, app: &AppHandle) {
        let (today, zone) = (now_local().date(), TimeZone::system());
        let version = lock(&app.state::<AppState>().calendars).version;
        let known = self.plan.as_ref().map(|(_, day, zone)| (day, zone));
        if known != Some((&today, &zone)) {
            tell(app);
        } else if self.plan.as_ref().is_some_and(|(known, ..)| *known == version) {
            return;
        }
        self.plan = Some((version, today, zone));
        let end = today.saturating_add(time::Duration::days(2));
        match appointments(app, today, end, |calendar| calendar.remind) {
            Ok(soon) => self.soon = soon,
            Err(error) => log!("calendar: {error}"),
        }
        self.told.retain(|id| self.soon.iter().any(|appointment| appointment.id == *id));
    }
}

/// Reads the last answers once, so that there is something to see without a network. The windows hear of it
/// with the first plan.
fn read_stored(app: &AppHandle) {
    let state = app.state::<AppState>();
    let ids: Vec<String> = lock(&state.calendars).stored.iter().map(|calendar| calendar.id.clone()).collect();
    for id in ids {
        let found = read_content(&state.paths.data, &id);
        let mut calendars = lock(&state.calendars);
        // A newer one may be here already.
        if let (Some(content), true, false) = (found, calendars.find(&id).is_ok(), calendars.loaded.contains_key(&id)) {
            calendars.loaded.insert(id, Arc::new(content));
            calendars.version += 1;
        }
    }
}

fn announce(app: &AppHandle, due: &[DueAppointment], is_german: bool) {
    let (title, body) = note(due, is_german);
    notify_private(app, &title, &body, ("Ein Termin beginnt bald", "An appointment starts soon"), true);
    for appointment in due.iter().take(MAX_ANNOUNCED) {
        if let Err(error) = app.emit_to(ISLAND, "appointment:due", appointment) {
            log!("calendar: {error}");
        }
    }
}

/// Title and text of the notification.
fn note(due: &[DueAppointment], is_german: bool) -> (String, String) {
    let title = |appointment: &DueAppointment| match (appointment.title.as_str(), is_german) {
        ("", true) => "Termin ohne Titel".to_owned(),
        ("", false) => "Appointment without a title".to_owned(),
        (title, _) => title.to_owned(),
    };
    // `YYYY-MM-DDTHH:MM`
    let clock = |appointment: &DueAppointment| appointment.start.get(11..).unwrap_or_default().to_owned();
    if let [one] = due {
        let text = match (one.minutes, is_german) {
            (1, true) => format!("Um {}, in 1 Minute", clock(one)),
            (1, false) => format!("At {}, in 1 minute", clock(one)),
            (minutes, true) => format!("Um {}, in {minutes} Minuten", clock(one)),
            (minutes, false) => format!("At {}, in {minutes} minutes", clock(one)),
        };
        return (title(one), text);
    }
    let lines = due.iter().take(MAX_ANNOUNCED).map(|one| format!("{} {}", clock(one), title(one)));
    let head = if is_german {
        format!("{} Termine beginnen bald", due.len())
    } else {
        format!("{} appointments start soon", due.len())
    };
    (head, lines.collect::<Vec<_>>().join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "BEGIN:VCALENDAR\r\nX-WR-CALNAME:Familie\r\nBEGIN:VEVENT\r\nUID:1\r\nSUMMARY:Geheimer Zahnarzt\r\nDTSTART:20270105T090000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    /// A folder that is deleted at the end of the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            let folder = std::env::temp_dir().join(format!("nobledesktop-calendar-{}", new_id()));
            std::fs::create_dir(&folder).unwrap();
            Self(folder)
        }

        fn names(&self) -> Vec<String> {
            let files = std::fs::read_dir(&self.0).unwrap().flatten();
            let mut names: Vec<_> = files.map(|file| file.file_name().into_string().unwrap()).collect();
            names.sort();
            names
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn stored(id: &str) -> StoredCalendar {
        StoredCalendar {
            id: id.into(),
            name: "Familie".into(),
            color: "#4f8ef7".into(),
            enabled: true,
            remind: true,
            source: CalendarSource::Link("https://a.example/geheim".into()),
            etag: String::new(),
            last_modified: String::new(),
            updated_at: 0,
            tried_at: 0,
            failures: 0,
            problem: CalendarProblem::None,
        }
    }

    fn due(title: &str, start: &str, minutes: u32) -> DueAppointment {
        DueAppointment {
            id: start.into(),
            title: title.into(),
            start: format!("2027-01-05T{start}"),
            start_at: 0,
            minutes,
            join_name: String::new(),
        }
    }

    #[test]
    fn what_a_status_means() {
        for (status, problem) in [
            (304, CalendarProblem::None),
            (401, CalendarProblem::Denied),
            (403, CalendarProblem::Denied),
            (407, CalendarProblem::Denied),
            (404, CalendarProblem::Missing),
            (410, CalendarProblem::Missing),
            (204, CalendarProblem::Status),
            (429, CalendarProblem::Status),
            (503, CalendarProblem::Status),
        ] {
            assert_eq!(problem_of(status), problem, "{status}");
        }
    }

    #[test]
    fn the_user_can_ask_every_ten_seconds() {
        let (mut asked, now) = (HashMap::new(), Instant::now());
        assert!(may_ask(&mut asked, "a", now));
        assert!(!may_ask(&mut asked, "a", now + Duration::from_secs(9)));
        assert!(may_ask(&mut asked, "b", now + Duration::from_secs(9)));
        assert!(
            may_ask(&mut asked, "a", now + Duration::from_secs(10)),
            "a refused question does not count"
        );
    }

    #[test]
    fn one_appointment_or_several_in_a_notification() {
        let text = |due: &[DueAppointment], is_german| note(due, is_german);
        let one = [due("Zahnarzt", "10:00", 10)];
        assert_eq!(text(&one, true), ("Zahnarzt".into(), "Um 10:00, in 10 Minuten".into()));
        assert_eq!(text(&one, false), ("Zahnarzt".into(), "At 10:00, in 10 minutes".into()));
        let soon = [due("", "00:05", 1)];
        assert_eq!(text(&soon, true), ("Termin ohne Titel".into(), "Um 00:05, in 1 Minute".into()));
        assert_eq!(
            text(&soon, false),
            ("Appointment without a title".into(), "At 00:05, in 1 minute".into())
        );
        let many: Vec<_> = (0..6).map(|n| due(&format!("Nummer {n}"), "10:00", 10)).collect();
        let (title, body) = text(&many, true);
        assert_eq!(title, "6 Termine beginnen bald");
        assert_eq!(body.lines().count(), MAX_ANNOUNCED);
        assert!(body.starts_with("10:00 Nummer 0\n"));
    }

    #[test]
    fn a_file_is_only_read_when_it_changed() {
        let folder = Folder::new();
        let path = folder.0.join("Termine.ics");
        let source = CalendarSource::File(path.clone());
        let problem = |etag: &str| fetch(&source, etag, "").map(|content| content.is_some());
        assert_eq!(problem(""), Err(CalendarProblem::File));
        std::fs::write(&path, TEXT).unwrap();
        let content = fetch(&source, "", "").unwrap().unwrap();
        assert_eq!((content.calendar.name.as_str(), content.calendar.events.len()), ("Familie", 1));
        assert_eq!(problem(&content.etag), Ok(false));
        std::fs::write(&path, "<html>").unwrap();
        assert_eq!(problem(&content.etag), Err(CalendarProblem::Format));
        std::fs::File::create(&path).unwrap().set_len(core::MAX_BYTES + 1).unwrap();
        assert_eq!(problem(&content.etag), Err(CalendarProblem::Large));
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert_eq!(problem(""), Err(CalendarProblem::File));
    }

    #[test]
    fn an_answer_is_kept_and_leaves_nothing_behind() {
        let folder = Folder::new();
        for text in ["BEGIN:VCALENDAR\nEND:VCALENDAR", TEXT] {
            write_content(&folder.0, "0011223344556677", text.as_bytes()).unwrap();
        }
        let content = read_content(&folder.0, "0011223344556677").unwrap();
        assert_eq!(content.events[0].title, "Geheimer Zahnarzt");
        // A damaged file leads to the one before.
        std::fs::write(content_file(&folder.0, "0011223344556677"), "nonsense").unwrap();
        assert!(read_content(&folder.0, "0011223344556677").unwrap().events.is_empty());
        assert!(read_content(&folder.0, "8899aabbccddeeff").is_none());

        write_content(&folder.0, "8899aabbccddeeff", TEXT.as_bytes()).unwrap();
        std::fs::write(folder.0.join("calendars.bin"), "the list").unwrap();
        std::fs::write(folder.0.join("calendar.txt"), "something else").unwrap();
        remove_orphans(&folder.0, &[stored("8899aabbccddeeff")]);
        assert_eq!(folder.names(), ["calendar-8899aabbccddeeff.bin", "calendar.txt", "calendars.bin"]);
        remove_orphans(&folder.0, &[]);
        assert_eq!(folder.names(), ["calendar.txt", "calendars.bin"]);
    }

    /// Like a server that knows what it has sent before.
    fn serve(requests: usize) -> (String, std::thread::JoinHandle<Vec<String>>) {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let link = format!("http://{}/geheim.ics", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let answer = |_| {
                let (mut stream, _) = listener.accept().unwrap();
                let lines = BufReader::new(stream.try_clone().unwrap()).lines().map(|line| line.unwrap());
                let head = lines.take_while(|line| !line.is_empty()).collect::<Vec<_>>().join("\n");
                let reply = if head.contains("\"v1\"") {
                    "HTTP/1.1 304 Not Modified\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned()
                } else {
                    format!(
                        "HTTP/1.1 200 OK\r\nETag: \"v1\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{TEXT}",
                        TEXT.len()
                    )
                };
                stream.write_all(reply.as_bytes()).unwrap();
                head
            };
            (0..requests).map(answer).collect()
        });
        (link, server)
    }

    #[test]
    #[ignore = "needs WinHTTP"]
    fn a_server_is_asked_for_changes_on_real_windows() {
        let (link, server) = serve(2);
        let source = CalendarSource::Link(core::check_link(&link).unwrap());
        let first = fetch(&source, "", "").unwrap().unwrap();
        assert_eq!(first.calendar.events.len(), 1);
        assert_eq!(first.etag, "\"v1\"");
        assert!(fetch(&source, &first.etag, &first.last_modified).unwrap().is_none());
        let heads = server.join().unwrap();
        assert!(!heads[0].contains("If-None-Match") && heads[1].contains("If-None-Match"));
    }

    #[test]
    #[ignore = "needs DPAPI"]
    fn the_largest_calendar_is_sealed_soon_on_real_windows() {
        let folder = Folder::new();
        let entry = "BEGIN:VEVENT\r\nUID:1\r\nSUMMARY:Geheimer Zahnarzt\r\nDTSTART:20270105T090000Z\r\nEND:VEVENT\r\n";
        let body = entry.repeat((core::MAX_BYTES as usize - 100) / entry.len());
        let text = format!("BEGIN:VCALENDAR\r\n{body}END:VCALENDAR\r\n");
        let started = Instant::now();
        write_content(&folder.0, "a", text.as_bytes()).unwrap();
        let sealed = std::fs::read(content_file(&folder.0, "a")).unwrap();
        assert!(secret::unprotect(&sealed).unwrap() == text.as_bytes());
        assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
        assert!(sealed.windows(8).all(|part| part != b"Zahnarzt"));
    }
}

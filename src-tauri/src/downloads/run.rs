//! Runs yt-dlp and ffmpeg for one download. Problems are codes the page has a sentence for, see
//! `noble_core::downloads::problem`.

use std::io::{BufRead, BufReader, Error, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use noble_core::downloads::{
    convert_args, download_args, file_name, inspect_args, is_media, parse_info, parse_line, probe_args, problem, Conversion, DownloadInfo,
    Found, Line, Media, Meter, Order, Speed, Tools, WORK_DIR,
};
use noble_core::store::new_id;
use noble_win::tools::{find, folders, Group};
use noble_win::WinError;

use crate::state::lock;

/// Folders with unfinished files, and the ones programs unpack themselves into.
const PREFIX: &str = ".nobledesktop-";
/// A virus scanner may look at yt-dlp first.
const VERSION_LIMIT: Duration = Duration::from_secs(30);
const PROBE_LIMIT: Duration = Duration::from_secs(90);
const INSPECT_LIMIT: Duration = Duration::from_secs(60);
/// The description of a video is a single line.
const MAX_LINE: u64 = 64 * 1024 * 1024;

/// The programs as they are installed right now.
#[derive(Clone)]
pub struct Programs {
    folders: Vec<PathBuf>,
    pub ytdlp: PathBuf,
    pub tools: Tools,
}

impl Programs {
    /// `None` without yt-dlp.
    pub fn find() -> Option<Self> {
        let folders = folders();
        let ytdlp = find("yt-dlp", &folders)?;
        Some(Self {
            tools: Tools {
                version: String::new(),
                ffmpeg: ffmpeg_folder(&folders),
            },
            folders,
            ytdlp,
        })
    }

    /// Like [`Programs::find`], and asks yt-dlp for its version, which can take seconds.
    pub fn ready() -> Result<Self, String> {
        let mut programs = Self::find().ok_or("tool")?;
        programs.tools.version = programs.version()?;
        Ok(programs)
    }

    fn version(&self) -> Result<String, String> {
        static KNOWN: Mutex<Option<(PathBuf, SystemTime, String)>> = Mutex::new(None);
        let changed_at = std::fs::metadata(&self.ytdlp).and_then(|m| m.modified()).map_err(|_| "tool")?;
        if let Some((path, at, version)) = lock(&KNOWN).as_ref() {
            if *path == self.ytdlp && *at == changed_at {
                return Ok(version.clone());
            }
        }
        let scratch = Folder::temporary()?;
        let group = Group::new().map_err(start_problem)?;
        let mut version = String::new();
        let mut command = self.command(&self.ytdlp, &scratch);
        command.arg("--version");
        let is_fine = run(&group, &mut command, Some(VERSION_LIMIT), |line| {
            if line.starts_with(|c: char| c.is_ascii_digit()) {
                version = line.trim().chars().take(20).collect();
            }
        });
        if !is_fine.unwrap_or(false) || version.is_empty() {
            return Err("broken".into());
        }
        *lock(&KNOWN) = Some((self.ytdlp.clone(), changed_at, version.clone()));
        Ok(version)
    }

    fn command(&self, program: &Path, scratch: &Folder) -> Command {
        let mut command = Command::new(program);
        // Windows looks for programs in the current folder first. This one holds no strange files.
        command.current_dir(program.parent().unwrap_or(program));
        // yt-dlp starts further programs, which may be newer than our own search path.
        if let Ok(path) = std::env::join_paths(&self.folders) {
            command.env("PATH", path);
        }
        // The official yt-dlp.exe unpacks itself there and could not tidy up after being stopped.
        command.env("TMP", &scratch.0).env("TEMP", &scratch.0);
        command.env("YTDLP_NO_PLUGINS", "1");
        command
    }

    fn ffmpeg(&self, name: &str) -> Option<PathBuf> {
        find(name, &[PathBuf::from(self.tools.ffmpeg.as_ref()?)])
    }
}

/// The folder has to hold ffprobe as well, because each file is inspected first.
fn ffmpeg_folder(folders: &[PathBuf]) -> Option<String> {
    let has_both = |folder: &&PathBuf| {
        let folder = std::slice::from_ref(*folder);
        find("ffmpeg", folder).is_some() && find("ffprobe", folder).is_some()
    };
    folders.iter().find(has_both)?.to_str().map(str::to_owned)
}

pub fn has_ffmpeg() -> bool {
    ffmpeg_folder(&folders()).is_some()
}

/// A folder of our own that disappears together with this value.
struct Folder(PathBuf);

impl Folder {
    fn temporary() -> Result<Self, String> {
        Self::create(&std::env::temp_dir(), &new_id())
    }

    fn create(parent: &Path, id: &str) -> Result<Self, String> {
        let path = parent.join(format!("{PREFIX}{id}"));
        std::fs::create_dir_all(&path).map_err(|e| file_problem(&e))?;
        Ok(Self(path))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // Windows holds the files of a stopped program a moment longer.
        for _ in 0..20 {
            match std::fs::remove_dir_all(&self.0) {
                Err(e) if e.kind() != ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(150)),
                _ => return,
            }
        }
    }
}

/// Removes what an earlier run of the app has left behind. `started_at` keeps the folders of this
/// run safe.
pub fn remove_leftovers(folder: &Path, started_at: SystemTime) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let is_ours = entry
            .file_name()
            .to_str()
            .and_then(|name| name.strip_prefix(PREFIX))
            .is_some_and(|id| id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()));
        // Links are no folders here.
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        let is_old = || entry.metadata().and_then(|m| m.modified()).is_ok_and(|at| at < started_at);
        if is_ours && is_folder && is_old() {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Title, length and qualities of a video.
pub fn probe(programs: &Programs, group: &Group, url: &str) -> Result<DownloadInfo, String> {
    let scratch = Folder::temporary()?;
    let mut target = url.to_owned();
    // A page may point to a video somewhere else, which is worth one more look.
    for flat in [true, false] {
        let (mut json, mut error) = (String::new(), None);
        let mut command = programs.command(&programs.ytdlp, &scratch);
        command.args(probe_args(&target, &programs.tools, flat));
        let is_fine = run(group, &mut command, Some(PROBE_LIMIT), |line| match parse_line(&line) {
            Some(Line::Error(text)) => error = error.take().or(Some(text)),
            _ if line.starts_with('{') => json = line,
            _ => {}
        })?;
        if !is_fine {
            return Err(problem(&error.unwrap_or_default()));
        }
        match parse_info(json.as_bytes(), &target)? {
            Found::Video(info) => return Ok(info),
            Found::Link(link) => target = link,
        }
    }
    Err("empty".into())
}

pub struct Task<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub order: &'a Order,
    pub folder: &'a Path,
    pub group: &'a Group,
}

pub enum Step {
    Load(Speed),
    Convert(Speed),
}

#[derive(Debug, PartialEq)]
pub struct Failure {
    pub problem: String,
    /// The file as it was before the step that failed.
    pub kept: Option<PathBuf>,
}

impl From<String> for Failure {
    fn from(problem: String) -> Self {
        Self { problem, kept: None }
    }
}

/// Downloads, converts if needed and returns the path of the finished file. Unfinished files are
/// gone when this returns.
pub fn fetch(programs: &Programs, task: &Task, mut report: impl FnMut(Step)) -> Result<PathBuf, Failure> {
    let scratch = Folder::temporary()?;
    // Next to the finished file, so that moving it there is only a new name.
    let work = Folder::create(task.folder, task.id)?;
    let files = load(programs, task, &scratch, &work, &mut report)?;
    match convert(programs, task, &scratch, &files, &mut report) {
        Ok(file) => Ok(store(&file, task)?),
        Err(problem) => Err(Failure {
            // Neither half of a video nor something that only looks like one is worth keeping.
            kept: match files.as_slice() {
                [file] if problem != "empty" => Some(store(file, task)?),
                _ => None,
            },
            problem,
        }),
    }
}

/// Returns one file, or two with picture and sound.
fn load(programs: &Programs, task: &Task, scratch: &Folder, work: &Folder, report: &mut impl FnMut(Step)) -> Result<Vec<PathBuf>, String> {
    let mut meter = Meter::default();
    let (mut files, mut error) = (None, None);
    let mut command = programs.command(&programs.ytdlp, scratch);
    command.env(WORK_DIR, &work.0).args(download_args(task.order, &programs.tools));
    let is_fine = run(task.group, &mut command, None, |line| match parse_line(&line) {
        Some(Line::Parts(parts)) => meter = Meter::new(parts),
        Some(Line::Load(load)) => report(Step::Load(meter.add(&load))),
        Some(Line::Files(paths)) => files = Some(paths),
        Some(Line::Error(text)) => error = error.take().or(Some(text)),
        None => {}
    })?;
    if !is_fine {
        return Err(problem(&error.unwrap_or_default()));
    }
    // yt-dlp skips running streams without calling that an error.
    let mut files = files.ok_or("live")?;
    for file in &mut files {
        *file = work.0.join(file.file_name().ok_or("empty")?);
        if !file.is_file() {
            return Err("empty".into());
        }
        if !is_media(file) {
            return Err("unsupported".into());
        }
    }
    Ok(files)
}

/// Makes the file the user wants out of the downloaded ones. Returns one of them when it is that
/// already, and without ffmpeg.
fn convert(
    programs: &Programs,
    task: &Task,
    scratch: &Folder,
    files: &[PathBuf],
    report: &mut impl FnMut(Step),
) -> Result<PathBuf, String> {
    let (Some(ffmpeg), Some(ffprobe)) = (programs.ffmpeg("ffmpeg"), programs.ffmpeg("ffprobe")) else {
        return match files {
            [file] => Ok(file.clone()),
            _ => Err("ffmpeg".into()),
        };
    };
    let mut parts = Vec::new();
    for file in files {
        let mut json = String::new();
        let mut command = programs.command(&ffprobe, scratch);
        command.args(inspect_args(file));
        run(task.group, &mut command, Some(INSPECT_LIMIT), |line| json += &line)?;
        parts.push(Media::parse(file, json.as_bytes())?);
    }
    let Some((target, args)) = convert_args(task.order, &parts) else {
        return Ok(parts.swap_remove(0).file);
    };

    report(Step::Convert(Speed::default()));
    let mut conversion = Conversion::new(&parts);
    let mut is_full = false;
    let mut command = programs.command(&ffmpeg, scratch);
    command.args(args);
    let is_fine = run(task.group, &mut command, None, |line| {
        is_full |= problem(&line) == "full";
        if let Some(speed) = conversion.read(&line) {
            report(Step::Convert(speed));
        }
    })?;
    match is_fine {
        true => Ok(target),
        false => Err(if is_full { "full" } else { "convert" }.into()),
    }
}

/// Gives the file its name. An existing file is never replaced.
fn store(file: &Path, task: &Task) -> Result<PathBuf, String> {
    static NAMING: Mutex<()> = Mutex::new(());
    let extension = file.extension().and_then(|e| e.to_str()).unwrap_or_default();
    let _one_at_a_time = lock(&NAMING);
    let name = file_name(task.title, extension, |name| task.folder.join(name).symlink_metadata().is_ok());
    let target = task.folder.join(name);
    std::fs::rename(file, &target).map_err(|e| file_problem(&e))?;
    Ok(target)
}

/// Runs a program and hands over each line of both outputs. True when it ended without an error.
fn run(group: &Group, command: &mut Command, limit: Option<Duration>, mut each: impl FnMut(String)) -> Result<bool, String> {
    let deadline = limit.map(|limit| Instant::now() + limit);
    let command = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = group.spawn(command).map_err(start_problem)?;
    let (sender, lines) = channel();
    if let Some(output) = child.stdout.take() {
        forward(output, sender.clone());
    }
    if let Some(output) = child.stderr.take() {
        forward(output, sender);
    }
    loop {
        let line = match deadline {
            Some(at) => lines.recv_timeout(at.saturating_duration_since(Instant::now())),
            None => lines.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match line {
            Ok(line) => each(line),
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                group.end();
                let _ = child.wait();
                return Err("timeout".into());
            }
        }
    }
    child.wait().map(|status| status.success()).map_err(|_| "broken".into())
}

fn forward(output: impl Read + Send + 'static, lines: Sender<String>) {
    std::thread::spawn(move || {
        let mut output = BufReader::new(output);
        loop {
            let mut line = Vec::new();
            match output.by_ref().take(MAX_LINE).read_until(b'\n', &mut line) {
                Ok(1..) if lines.send(String::from_utf8_lossy(&line).trim_end().to_owned()).is_ok() => {}
                _ => return,
            }
        }
    });
}

fn start_problem(error: WinError) -> String {
    match error {
        WinError::Cancelled => "cancelled",
        WinError::Io(e) if e.kind() == ErrorKind::NotFound => "tool",
        _ => "broken",
    }
    .into()
}

fn file_problem(error: &Error) -> String {
    match error.kind() {
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => "full",
        _ => "folder",
    }
    .into()
}

#[cfg(test)]
mod tests;

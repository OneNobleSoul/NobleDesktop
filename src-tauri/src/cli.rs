//! Command line. `nobledesktop --look nordlicht` also works while the app is running:
//! the second process hands its arguments over and ends.

use std::path::PathBuf;

use noble_core::model::FocusMode;

use crate::watchdog::WATCH_FLAG;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Start, or show the hub when already running.
    Open(Option<String>),
    /// Started by Windows at sign-in.
    Autostart,
    Look(String),
    NextLook,
    Focus(FocusMode),
    Turbo(bool),
    Discreet(bool),
    /// Select an area of the screen and copy the text in it.
    CopyText,
    /// Select an area of the screen and draw on its picture.
    Screenshot,
    /// Open or close the view for a second screen.
    Beside(bool),
    /// Id or name.
    Workspace(String),
    Flyout(&'static str),
    /// Write a backup to this absolute path.
    Backup(PathBuf),
    Quit,
    /// Put back all changes in Windows and exit. The uninstaller keeps the settings, so that the next
    /// installation finds them as they were.
    Restore {
        keep_settings: bool,
    },
    /// Internal: waits for the end of this process, see `watchdog`.
    Watch(u32),
    Help,
    Version,
}

pub const FLYOUTS: [&str; 7] = ["clipboard", "shelf", "mixer", "palette", "quick", "text", "desktop"];

pub const HELP: &str = "NobleDesktop

  nobledesktop [--hub <page>]        open the main window
  nobledesktop --look <id>           apply a look
  nobledesktop --next-look           apply the next look
  nobledesktop --focus [pomodoro|sprint|deep]
  nobledesktop --turbo <on|off>
  nobledesktop --discreet <on|off>   leave our windows out of screenshots and shared screens
  nobledesktop --copy-text           select an area of the screen and copy its text
  nobledesktop --screenshot          select an area of the screen and edit its picture
  nobledesktop --beside <on|off>     show clock, music and volume on a second screen
  nobledesktop --workspace <id|name> start a workspace
  nobledesktop --flyout <clipboard|shelf|mixer|palette|quick|text|desktop>
  nobledesktop --backup <file>       write a backup without pictures and videos, needs a full path
  nobledesktop --quit                end the running app
  nobledesktop --restore             put back everything changed in Windows, and switch off in the
                                     settings what would change it again
  nobledesktop --restore --keep-settings
                                     the same, but leave the settings as they are
  nobledesktop --version";

/// Parses the arguments without the program name.
pub fn parse<S: AsRef<str>>(args: &[S]) -> Result<Request, String> {
    let mut args = args.iter().map(AsRef::as_ref);
    let Some(first) = args.next() else { return Ok(Request::Open(None)) };
    let rest: Vec<&str> = args.collect();
    let one = |what: &str| match rest.as_slice() {
        [value] => Ok((*value).to_owned()),
        _ => Err(format!("{first} needs exactly one value: {what}")),
    };
    let none = |request: Request| {
        if rest.is_empty() {
            Ok(request)
        } else {
            Err(format!("{first} takes no value"))
        }
    };
    let switch = |request: fn(bool) -> Request| match rest.as_slice() {
        ["on"] => Ok(request(true)),
        ["off"] => Ok(request(false)),
        _ => Err(format!("{first} takes on or off")),
    };
    match first {
        "--hub" => match rest.as_slice() {
            [] => Ok(Request::Open(None)),
            [page] => Ok(Request::Open(Some((*page).to_owned()))),
            _ => Err("--hub takes one page".into()),
        },
        "--autostart" => none(Request::Autostart),
        "--look" => one("id of a look").map(Request::Look),
        "--next-look" => none(Request::NextLook),
        "--focus" => match rest.as_slice() {
            [] | ["pomodoro"] => Ok(Request::Focus(FocusMode::Pomodoro)),
            ["sprint"] => Ok(Request::Focus(FocusMode::Sprint)),
            ["deep"] => Ok(Request::Focus(FocusMode::Deep)),
            _ => Err("--focus takes pomodoro, sprint or deep".into()),
        },
        "--turbo" => switch(Request::Turbo),
        "--discreet" => switch(Request::Discreet),
        "--copy-text" => none(Request::CopyText),
        "--screenshot" => none(Request::Screenshot),
        "--beside" => switch(Request::Beside),
        "--workspace" => one("id or name of a workspace").map(Request::Workspace),
        "--backup" => {
            // The app that is running already has another working folder.
            let path = PathBuf::from(one("full path of the file")?);
            if path.is_absolute() {
                Ok(Request::Backup(path))
            } else {
                Err("--backup needs a full path".into())
            }
        }
        "--flyout" => {
            let id = one(&FLYOUTS.join(", "))?;
            FLYOUTS
                .into_iter()
                .find(|f| *f == id)
                .map(Request::Flyout)
                .ok_or(format!("unknown flyout: {id}"))
        }
        "--quit" => none(Request::Quit),
        "--restore" => match rest.as_slice() {
            [] => Ok(Request::Restore { keep_settings: false }),
            ["--keep-settings"] => Ok(Request::Restore { keep_settings: true }),
            _ => Err("--restore only takes --keep-settings".into()),
        },
        WATCH_FLAG => one("process id")?
            .parse()
            .map(Request::Watch)
            .map_err(|_| "--watch needs a process id".into()),
        "--help" | "-h" | "/?" => Ok(Request::Help),
        "--version" | "-V" => Ok(Request::Version),
        other => Err(format!("unknown argument: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_command() {
        assert_eq!(parse::<&str>(&[]), Ok(Request::Open(None)));
        assert_eq!(parse(&["--hub", "disk"]), Ok(Request::Open(Some("disk".into()))));
        assert_eq!(parse(&["--look", "nordlicht"]), Ok(Request::Look("nordlicht".into())));
        assert_eq!(parse(&["--focus"]), Ok(Request::Focus(FocusMode::Pomodoro)));
        assert_eq!(parse(&["--focus", "sprint"]), Ok(Request::Focus(FocusMode::Sprint)));
        assert_eq!(parse(&["--turbo", "off"]), Ok(Request::Turbo(false)));
        assert_eq!(parse(&["--flyout", "shelf"]), Ok(Request::Flyout("shelf")));
        assert_eq!(parse(&["--flyout", "desktop"]), Ok(Request::Flyout("desktop")));
        assert_eq!(parse(&["--flyout", "text"]), Ok(Request::Flyout("text")));
        assert_eq!(parse(&["--discreet", "on"]), Ok(Request::Discreet(true)));
        assert_eq!(parse(&["--discreet", "off"]), Ok(Request::Discreet(false)));
        assert_eq!(parse(&["--copy-text"]), Ok(Request::CopyText));
        assert_eq!(parse(&["--screenshot"]), Ok(Request::Screenshot));
        assert_eq!(parse(&["--beside", "on"]), Ok(Request::Beside(true)));
        assert_eq!(parse(&["--beside", "off"]), Ok(Request::Beside(false)));
        assert_eq!(parse(&["--workspace", "Zwei Worte"]), Ok(Request::Workspace("Zwei Worte".into())));
        assert_eq!(parse(&["--restore"]), Ok(Request::Restore { keep_settings: false }));
        assert_eq!(
            parse(&["--restore", "--keep-settings"]),
            Ok(Request::Restore { keep_settings: true })
        );
        let file = std::env::temp_dir().join("backup.zip");
        assert_eq!(parse(&["--backup", &file.to_string_lossy()]), Ok(Request::Backup(file)));
    }

    #[test]
    fn the_help_knows_every_option() {
        for option in [
            "--hub",
            "--look",
            "--next-look",
            "--focus",
            "--turbo",
            "--discreet",
            "--copy-text",
            "--screenshot",
            "--beside",
            "--workspace",
            "--flyout",
            "--backup",
            "--quit",
            "--restore",
            "--keep-settings",
            "--version",
        ] {
            assert!(HELP.contains(option), "{option}");
        }
        assert!(HELP.contains(&FLYOUTS.join("|")));
    }

    #[test]
    fn rejects_nonsense() {
        for args in [
            vec!["--look"],
            vec!["--look", "a", "b"],
            vec!["--turbo"],
            vec!["--turbo", "maybe"],
            vec!["--flyout", "x"],
            vec!["--quit", "x"],
            vec!["--discreet"],
            vec!["--discreet", "maybe"],
            vec!["--copy-text", "x"],
            vec!["--screenshot", "x"],
            vec!["--beside"],
            vec!["--beside", "maybe"],
            vec!["--workspace"],
            vec!["--workspace", "Zwei", "Worte"],
            vec!["--backup"],
            vec!["--backup", "backup.zip"],
            vec!["--restore", "x"],
            vec!["--restore", "--keep-settings", "x"],
            vec!["--keep-settings"],
            vec!["--write-hosts", "example.org"],
            vec!["--watch", "abc"],
            vec!["file.txt"],
        ] {
            assert!(parse(&args).is_err(), "{args:?}");
        }
    }
}

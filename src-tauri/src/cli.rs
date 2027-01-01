//! Command line. `nobledesktop --look nordlicht` also works while the app is running:
//! the second process hands its arguments over and ends.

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
    Flyout(&'static str),
    Quit,
    /// Put back all changes in Windows and exit. Used by the uninstaller.
    Restore,
    /// Internal: waits for the end of this process, see `watchdog`.
    Watch(u32),
    Help,
    Version,
}

pub const FLYOUTS: [&str; 6] = ["clipboard", "shelf", "mixer", "palette", "quick", "desktop"];

pub const HELP: &str = "NobleDesktop

  nobledesktop [--hub <page>]        open the main window
  nobledesktop --look <id>           apply a look
  nobledesktop --next-look           apply the next look
  nobledesktop --focus [pomodoro|sprint|deep]
  nobledesktop --turbo <on|off>
  nobledesktop --flyout <clipboard|shelf|mixer|palette|quick|desktop>
  nobledesktop --quit                end the running app
  nobledesktop --restore             put back everything changed in Windows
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
        "--turbo" => match rest.as_slice() {
            ["on"] => Ok(Request::Turbo(true)),
            ["off"] => Ok(Request::Turbo(false)),
            _ => Err("--turbo takes on or off".into()),
        },
        "--flyout" => {
            let id = one("clipboard, shelf, mixer, palette, quick or desktop")?;
            FLYOUTS
                .into_iter()
                .find(|f| *f == id)
                .map(Request::Flyout)
                .ok_or(format!("unknown flyout: {id}"))
        }
        "--quit" => none(Request::Quit),
        "--restore" => none(Request::Restore),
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
            vec!["--watch", "abc"],
            vec!["file.txt"],
        ] {
            assert!(parse(&args).is_err(), "{args:?}");
        }
    }
}

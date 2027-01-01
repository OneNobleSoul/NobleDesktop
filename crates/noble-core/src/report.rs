//! The problem report: a text the user reads, changes and passes on.
//!
//! It is built from a fixed list of facts, never from the settings as a whole, so a field somebody
//! adds to the settings later cannot end up in it.

/// GitHub accepts a little more in one text.
pub const MAX_CHARS: usize = 60_000;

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
        let _ = (log, secrets);
        String::new()
    }
}

/// Takes everything personal out of a line of the log, rather too much than too little. In this
/// order: control and direction characters, what stands in quotes or backticks, links, paths
/// except for the extension, mail and IP addresses, and the names in `secrets` without regard to
/// case. Version numbers, error codes and places in the source code stay.
pub fn redact(line: &str, secrets: &[String]) -> String {
    let _ = (line, secrets);
    String::new()
}

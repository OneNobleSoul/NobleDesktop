//! New versions of NobleDesktop: what GitHub says about them, where they are and whether a setup
//! was signed by us. Addresses are always built from the version number, never taken from the answer.

use crate::{CoreError, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Owner and name on GitHub.
pub const REPO: &str = "OneNobleSoul/NobleDesktop";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// Exactly three numbers with an optional `v` in front. `None` for anything else, also for
    /// `1.0.0-beta`.
    pub fn parse(text: &str) -> Option<Self> {
        let _ = text;
        None
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// What the answer of GitHub says about the newest version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    /// Bytes of the setup, 0 without one.
    pub setup_size: u64,
    /// There is a signature for the setup.
    pub signed: bool,
}

/// Reads the answer to [`api_url`]: `tag_name` and name and size of the `assets`. A draft, a
/// pre-release and a tag that is no version are errors.
pub fn read_release(json: &[u8]) -> Result<Release> {
    let _ = json;
    Err(CoreError::not_available())
}

/// Question for the newest release.
pub fn api_url() -> String {
    format!("https://api.github.com/repos/{REPO}/releases/latest")
}

/// Page of a release, for people.
pub fn page_url(version: Version) -> String {
    format!("https://github.com/{REPO}/releases/tag/v{version}")
}

pub fn setup_name(version: Version) -> String {
    format!("NobleDesktop_{version}_x64-setup.exe")
}

/// Address of the setup. Its signature has the same address with `.sig` at the end.
pub fn setup_url(version: Version) -> String {
    format!("https://github.com/{REPO}/releases/download/v{version}/{}", setup_name(version))
}

/// Whether a request may follow a redirect: `to` has to be https without user and port, on
/// github.com, api.github.com or below githubusercontent.com. `from` is the address that sent it.
pub fn may_follow(from: &str, to: &str) -> bool {
    let _ = (from, to);
    false
}

/// True when the app comes with a key. The file is empty until there is one.
pub fn has_key(key_file: &str) -> bool {
    !key_file.trim().is_empty()
}

/// Checks a setup against its signature. Both files are written by `tauri signer`: base64 of the
/// text minisign uses. The signed comment has to contain exactly one field `version:` with
/// `version`. Error `the update has no valid signature`.
pub fn verify(setup: &[u8], sig_file: &str, key_file: &str, version: Version) -> Result<()> {
    let _ = (setup, sig_file, key_file, version);
    Err(CoreError::Invalid("the update has no valid signature".into()))
}

/// What the app remembers between two starts, in `update.json`. Times are Unix milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Memory {
    /// Last question, also one without an answer.
    pub asked_at: i64,
    /// Last answer.
    pub checked_at: i64,
    /// Newest version when it is newer than the app, otherwise empty.
    pub version: String,
    /// Bytes of its setup.
    pub size: u64,
    pub signed: bool,
    /// Version the user was told about.
    pub announced: String,
}

/// What the UI shows. Mirrors `UpdateState` in `ui/src/lib/types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    /// Newest version when it is newer than the app, otherwise empty. Without the `v`.
    pub version: String,
    /// The app comes with a key, and the release has a setup with a signature.
    pub can_install: bool,
    /// [`page_url`] of that version, or empty.
    pub page: String,
    pub checked_at: i64,
    pub step: UpdateStep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum UpdateStep {
    #[default]
    Idle,
    Checking,
    Downloading,
    Starting,
}

/// True 24 hours after the last answer and at least one hour after the last question. A time in the
/// future comes from a changed clock and counts as long ago.
pub fn is_due(now_ms: i64, memory: &Memory) -> bool {
    let _ = (now_ms, memory);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_come_from_the_version() {
        let version = Version(0, 10, 2);
        assert_eq!(
            page_url(version),
            "https://github.com/OneNobleSoul/NobleDesktop/releases/tag/v0.10.2"
        );
        assert_eq!(
            setup_url(version),
            "https://github.com/OneNobleSoul/NobleDesktop/releases/download/v0.10.2/NobleDesktop_0.10.2_x64-setup.exe"
        );
    }
}

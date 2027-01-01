//! New versions of NobleDesktop: what GitHub says about them, where they are and whether a setup
//! was signed by us. Addresses are always built from the version number, never taken from the answer.

use crate::{CoreError, Result};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use minisign_verify::{PublicKey, Signature};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::Read;

/// Owner and name on GitHub.
pub const REPO: &str = "OneNobleSoul/NobleDesktop";

/// Limits in bytes for the answer of GitHub, a setup and its signature.
pub const MAX_ANSWER: u64 = 1024 * 1024;
pub const MAX_SETUP: u64 = 200 * 1024 * 1024;
pub const MAX_SIGNATURE: u64 = 4096;

const HOUR_MS: i64 = 60 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// Exactly three numbers with an optional `v` in front. `None` for anything else, also for
    /// `1.0.0-beta`.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.strip_prefix('v').unwrap_or(text);
        let mut numbers = text.split('.').map(|number| number.parse().ok());
        let version = Self(numbers.next()??, numbers.next()??, numbers.next()??);
        // The addresses are built from the version, so `1.02.3` or `+1.2.3` would lead to another one.
        (version.to_string() == text).then_some(version)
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

/// Reads the answer to [`api_url`]: `tag_name` and name and size of the `assets`. Errors: `GitHub cannot be
/// reached` when it is no answer of GitHub, `no release has been published yet` for a draft, a pre-release and
/// a tag that is no version.
pub fn read_release(json: &[u8]) -> Result<Release> {
    #[derive(Deserialize)]
    struct Answer {
        tag_name: String,
        #[serde(default)]
        draft: bool,
        #[serde(default)]
        prerelease: bool,
        #[serde(default)]
        assets: Vec<Asset>,
    }
    #[derive(Deserialize)]
    struct Asset {
        name: String,
        size: u64,
    }
    let Ok(answer) = serde_json::from_slice::<Answer>(json) else {
        return Err(CoreError::Invalid("GitHub cannot be reached".into()));
    };
    let version = Version::parse(&answer.tag_name).filter(|_| !answer.draft && !answer.prerelease);
    let Some(version) = version else {
        return Err(CoreError::Invalid("no release has been published yet".into()));
    };
    let setup = setup_name(version);
    let size_of = |name: &str| answer.assets.iter().find(|asset| asset.name == name).map_or(0, |asset| asset.size);
    Ok(Release {
        version,
        setup_size: size_of(&setup),
        signed: size_of(&format!("{setup}.sig")) > 0,
    })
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

/// Whether a request may follow a redirect `from` one address `to` another. Both have to be https without
/// user and port, on github.com, api.github.com or below githubusercontent.com.
pub fn may_follow(from: &str, to: &str) -> bool {
    [from, to].iter().all(|address| {
        address.strip_prefix("https://").is_some_and(|rest| {
            let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
            // With user or port it is not one of these.
            matches!(host, "github.com" | "api.github.com")
                || host
                    .strip_suffix(".githubusercontent.com")
                    .is_some_and(|name| !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.')))
        })
    })
}

/// True when the app comes with a key. The file is empty until there is one.
pub fn has_key(key_file: &str) -> bool {
    read_key(key_file).is_some()
}

fn read_key(key_file: &str) -> Option<PublicKey> {
    PublicKey::decode(&unpack(key_file)?).ok()
}

/// The text inside of a file of `tauri signer`.
fn unpack(file: &str) -> Option<String> {
    String::from_utf8(STANDARD.decode(file.trim()).ok()?).ok()
}

/// Reads a setup to its end and checks it against its signature. Both files are written by `tauri signer`:
/// base64 of the text minisign uses. The signed comment has to contain exactly one field `version:` with
/// `version`, otherwise an old setup could be offered as a new one. Errors: `the update has no valid
/// signature`, and `the update could not be started` when `setup` cannot be read.
pub fn verify(mut setup: impl Read, sig_file: &str, key_file: &str, version: Version) -> Result<()> {
    let unsigned = || CoreError::Invalid("the update has no valid signature".into());
    let key = read_key(key_file).ok_or_else(unsigned)?;
    let signature = unpack(sig_file)
        .and_then(|text| Signature::decode(&text).ok())
        .ok_or_else(unsigned)?;
    let mut verifier = key.verify_stream(&signature).map_err(|_| unsigned())?;
    let mut buffer = vec![0; 64 * 1024];
    loop {
        match setup.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => verifier.update(&buffer[..count]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(CoreError::Invalid("the update could not be started".into())),
        }
    }
    // Covers the comment as well.
    verifier.finalize().map_err(|_| unsigned())?;
    if signed_version(signature.trusted_comment()) != Some(&version.to_string()) {
        return Err(unsigned());
    }
    Ok(())
}

/// The only `version:` in a signed comment. Its fields are separated by tabs.
fn signed_version(comment: &str) -> Option<&str> {
    let mut versions = comment.split('\t').filter_map(|field| field.strip_prefix("version:"));
    let version = versions.next()?;
    versions.next().is_none().then_some(version)
}

/// What the app remembers between two starts, in `update.json`. Times are Unix milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Memory {
    /// Last question, also one without an answer.
    pub asked_at: i64,
    /// Last answer of any kind, also that there is no release.
    pub answered_at: i64,
    /// Last answer that named the newest version.
    pub checked_at: i64,
    /// Newest version when it is newer than the app, otherwise empty.
    pub version: String,
    /// Bytes of its setup.
    pub size: u64,
    pub signed: bool,
    /// Version the user was told about.
    pub announced: String,
}

impl Memory {
    /// The version that is known to be newer than `current`. The file may come from before an update, and
    /// everybody can change it.
    pub fn newer(&self, current: Version) -> Option<Version> {
        Version::parse(&self.version).filter(|version| *version > current)
    }

    /// Keeps what GitHub has said.
    pub fn learn(&mut self, release: Release, current: Version, now_ms: i64) {
        let is_newer = release.version > current;
        self.checked_at = now_ms;
        self.version = if is_newer { release.version.to_string() } else { String::new() };
        self.size = if is_newer { release.setup_size } else { 0 };
        self.signed = is_newer && release.signed;
    }

    /// What the UI shows, for an app of the version `current` with this key.
    pub fn state(&self, current: Version, key_file: &str, step: UpdateStep) -> UpdateState {
        let newer = self.newer(current);
        UpdateState {
            version: newer.map(|version| version.to_string()).unwrap_or_default(),
            can_install: newer.is_some() && self.signed && (1..=MAX_SETUP).contains(&self.size) && has_key(key_file),
            page: newer.map(page_url).unwrap_or_default(),
            checked_at: self.checked_at,
            step,
        }
    }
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
    let passed = |at: i64, hours: i64| at > now_ms || now_ms.saturating_sub(at) >= hours * HOUR_MS;
    passed(memory.answered_at, 24) && passed(memory.asked_at, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETUP: &[u8] = b"NobleDesktop test setup";
    /// Made for this test with `tauri signer generate`, like the two signatures of [`SETUP`].
    const KEY: &str = concat!(
        "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDhFOEY4MkRBMzkzREQyQTAKUldTZzBqMDUyb0tQam1QQ2hteXZvTC9UakxBbUpiUVd2",
        "aU1qaGZpOGt6dHhodFN4SWpXRCtEaEEK",
    );
    /// Another one.
    const OTHER_KEY: &str = concat!(
        "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEJBOEQzNDAwQkNBMTg0RjQKUldUMGhLRzhBRFNOdWxLSkxBVWt3b251aWY3TmwzVW1l",
        "REFpeFJaUTh3Y0VWVlJuVEh1cTdycncK",
    );
    /// With `--app-version 1.2.3`.
    const SIGNED: &str = concat!(
        "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTZzBqMDUyb0tQamd5R3ZLQTdEQ1RzYVE2K3oveGFnVXlNWnhI",
        "QWpGTHBHbjNWVGhzRFpSMmFlOFlzVWtqM0dIV1ZrSUduRW14R0llM0syV0hQVjJwWG10MzlHamc3akEwPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDox",
        "Nzk4NzY5MDc5CWZpbGU6c2V0dXAuZXhlCXZlcnNpb246MS4yLjMKaUwwYnVqOFc4aUgzNjNCdDZmVmhiZWFBV1NtKzdoSmJISjVEb3BHMVFndnVXb1V3bWVi",
        "Z2JkY2dFb0ZlREwyRmRBc0VsMUVObEkwMzVmWjdkNHdWQlE9PQo=",
    );
    /// Without a version.
    const WITHOUT_VERSION: &str = concat!(
        "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTZzBqMDUyb0tQanJTUjc4OEF0NlJ5Ymo1dnl3OGZKZWdDVW41",
        "eWpTU2MvZ3dMcWxtdUtwanFFRHNvcW5SeEZoZHJEc1UwZlJmVUQwT1I4cmRWa2lUNU5PQmx3OTArbXdVPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDox",
        "Nzk4NzY5MDc5CWZpbGU6c2V0dXAuZXhlCjR1WS9ubjFoNk9JcGliOHBGbnJHY3NiUlhGbVBwUS91ZkMzRzJGV2svQ1VWSVZlK2VSajJ0bXdSZDQ3Vmo4R0V4",
        "WUlWT0hzREVOV1hybUtjS1k1ekJBPT0K",
    );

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

    #[test]
    fn reads_versions() {
        assert_eq!(Version::parse("v0.2.0"), Some(Version(0, 2, 0)));
        assert_eq!(Version::parse("10.20.4294967295"), Some(Version(10, 20, u32::MAX)));
        for text in [
            "",
            "v",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.3-beta",
            "1.2.3+1",
            "1.2.x",
            "1..3",
            "+1.2.3",
            "01.2.3",
            "1.2.03",
            " 1.2.3",
            "V1.2.3",
            "vv1.2.3",
            "1.2.4294967296",
            "-1.2.3",
            "1.2.3/../..",
        ] {
            assert_eq!(Version::parse(text), None, "{text}");
        }
        assert!(Version(0, 10, 0) > Version(0, 9, 9) && Version(1, 0, 0) > Version(0, 99, 99) && Version(0, 1, 2) > Version(0, 1, 1));
    }

    #[test]
    fn reads_what_github_says() {
        let answer = |more: &str| {
            format!(
                r#"{{"url":"https://evil.example/","tag_name":"v0.2.0","name":"x","assets":[
                {{"name":"SHA256SUMS.txt","size":99}},
                {{"name":"NobleDesktop_0.2.0_x64-setup.exe","size":12345678,"browser_download_url":"https://evil.example/"}},
                {{"name":"NobleDesktop_0.1.9_x64-setup.exe.sig","size":412}}{more}]}}"#
            )
        };
        let release = Release {
            version: Version(0, 2, 0),
            setup_size: 12_345_678,
            signed: false,
        };
        assert_eq!(read_release(answer("").as_bytes()).unwrap(), release);
        let signature = r#",{"name":"NobleDesktop_0.2.0_x64-setup.exe.sig","size":412}"#;
        assert_eq!(
            read_release(answer(signature).as_bytes()).unwrap(),
            Release { signed: true, ..release }
        );
        let empty = read_release(br#"{"tag_name":"1.0.0"}"#).unwrap();
        assert_eq!((empty.version, empty.setup_size, empty.signed), (Version(1, 0, 0), 0, false));

        let error = |json: &str| read_release(json.as_bytes()).unwrap_err().to_string();
        for json in [
            r#"{"tag_name":"v0.2.0","draft":true}"#,
            r#"{"tag_name":"v0.2.0","prerelease":true}"#,
            r#"{"tag_name":"v0.2.0-beta"}"#,
            r#"{"tag_name":"nightly"}"#,
        ] {
            assert_eq!(error(json), "no release has been published yet", "{json}");
        }
        for json in [
            "",
            "<html>",
            "[]",
            "{}",
            r#"{"tag_name":"v0.2.0","assets":[{"name":"x","size":-1}]}"#,
        ] {
            assert_eq!(error(json), "GitHub cannot be reached", "{json}");
        }
    }

    #[test]
    fn redirects_stay_with_github() {
        let api = api_url();
        for to in [
            "https://github.com/OneNobleSoul/NobleDesktop/releases/download/v1.0.0/x.exe",
            "https://api.github.com/repositories/1/releases/latest",
            "https://release-assets.githubusercontent.com/github-production-release-asset/1?sp=r&sig=https://x@y",
            "https://github.com",
        ] {
            assert!(may_follow(&api, to), "{to}");
            assert!(!may_follow("https://example.com/", to), "{to}");
        }
        for to in [
            "http://github.com/",
            "https://github.com:8443/",
            "https://github.com.example.com/",
            "https://name@github.com/",
            "https://example.com/?https://github.com/",
            "https://github.com\\@example.com/",
            "https://example.com#.githubusercontent.com",
            "https://example.com\\.githubusercontent.com/",
            "https://notgithubusercontent.com/",
            "https://githubusercontent.com/",
            "https://.githubusercontent.com/",
            "https://x@y.githubusercontent.com/",
            "https://gist.github.com/",
            "",
        ] {
            assert!(!may_follow(&api, to), "{to}");
        }
    }

    #[test]
    fn only_our_signature_for_this_version_counts() {
        let version = Version(1, 2, 3);
        verify(SETUP, SIGNED, KEY, version).unwrap();
        // The files may end with a line break.
        verify(SETUP, &format!("{SIGNED}\n"), &format!("{KEY}\r\n"), version).unwrap();

        // The same signature with another comment.
        let text = unpack(SIGNED).unwrap();
        let renamed = STANDARD.encode(text.replace("version:1.2.3", "version:1.2.4"));
        let refused = [
            (&b"NobleDesktop test setuP"[..], SIGNED, KEY, version),
            (&SETUP[1..], SIGNED, KEY, version),
            (b"", SIGNED, KEY, version),
            (SETUP, SIGNED, KEY, Version(1, 2, 4)),
            (SETUP, &renamed, KEY, Version(1, 2, 4)),
            (SETUP, WITHOUT_VERSION, KEY, version),
            (SETUP, SIGNED, OTHER_KEY, version),
            (SETUP, SIGNED, "", version),
            (SETUP, "", KEY, version),
            (SETUP, "not base64", KEY, version),
            (SETUP, KEY, KEY, version),
        ];
        for (index, (setup, signature, key, version)) in refused.into_iter().enumerate() {
            let error = verify(setup, signature, key, version).unwrap_err().to_string();
            assert_eq!(error, "the update has no valid signature", "{index}");
        }
    }

    #[test]
    fn a_setup_that_cannot_be_read_is_no_forgery() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("gone"))
            }
        }
        let error = verify(Broken, SIGNED, KEY, Version(1, 2, 3)).unwrap_err().to_string();
        assert_eq!(error, "the update could not be started");
    }

    #[test]
    fn a_comment_names_one_version() {
        assert_eq!(signed_version("timestamp:1\tfile:a.exe\tversion:1.2.3"), Some("1.2.3"));
        assert_eq!(signed_version("version:1.2.3\tversion:1.2.3"), None);
        assert_eq!(signed_version("file:version:1.2.3"), None);
        assert_eq!(signed_version(""), None);
    }

    /// A wrong paste would otherwise only show when the first update fails.
    #[test]
    fn the_key_of_the_app_is_empty_or_valid() {
        let key = include_str!("../../../src-tauri/update-key.pub");
        assert!(key.trim().is_empty() || has_key(key));
        assert!(has_key(KEY) && !has_key("") && !has_key("\n") && !has_key(SIGNED) && !has_key("dGVzdA=="));
    }

    fn known(version: &str) -> Memory {
        Memory {
            version: version.into(),
            size: 1000,
            signed: true,
            checked_at: 7,
            ..Memory::default()
        }
    }

    #[test]
    fn an_older_version_is_never_offered() {
        let current = Version(0, 2, 0);
        let state = known("0.3.0").state(current, KEY, UpdateStep::Idle);
        assert!(state.can_install && state.version == "0.3.0" && state.page.ends_with("/v0.3.0"));
        // Also when the file says so, for example after an update by hand.
        for version in ["0.2.0", "0.1.9", "", "x", "0.3.0-beta", "https://example.com/"] {
            let state = known(version).state(current, KEY, UpdateStep::Idle);
            let nothing = UpdateState {
                checked_at: 7,
                ..UpdateState::default()
            };
            assert_eq!(state, nothing, "{version}");
        }
    }

    #[test]
    fn without_key_signature_or_setup_there_is_only_the_page() {
        let current = Version(0, 2, 0);
        let good = known("0.3.0");
        let cases = [
            (good.clone(), ""),
            (good.clone(), "broken"),
            (
                Memory {
                    signed: false,
                    ..good.clone()
                },
                KEY,
            ),
            (Memory { size: 0, ..good.clone() }, KEY),
            (
                Memory {
                    size: MAX_SETUP + 1,
                    ..good
                },
                KEY,
            ),
        ];
        for (memory, key) in cases {
            let state = memory.state(current, key, UpdateStep::Idle);
            assert!(
                !state.can_install && state.version == "0.3.0" && !state.page.is_empty(),
                "{memory:?}"
            );
        }
    }

    #[test]
    fn forgets_a_version_that_was_withdrawn() {
        let mut memory = known("0.3.0");
        let release = Release {
            version: Version(0, 2, 0),
            setup_size: 5,
            signed: true,
        };
        memory.learn(release, Version(0, 2, 0), 9);
        assert_eq!(
            (memory.version.as_str(), memory.size, memory.signed, memory.checked_at),
            ("", 0, false, 9)
        );
        let newer = Release {
            version: Version(0, 2, 1),
            ..release
        };
        memory.learn(newer, Version(0, 2, 0), 10);
        assert_eq!((memory.version.as_str(), memory.size, memory.signed), ("0.2.1", 5, true));
    }

    #[test]
    fn asks_once_a_day() {
        let now = 1_800_000_000_000;
        let asked = |answered: i64, asked: i64| Memory {
            answered_at: now - answered * HOUR_MS,
            asked_at: now - asked * HOUR_MS,
            ..Memory::default()
        };
        assert!(is_due(now, &Memory::default()));
        assert!(!is_due(now, &asked(23, 23)));
        assert!(is_due(now, &asked(24, 24)));
        // No network an hour ago.
        assert!(is_due(now, &asked(30, 1)) && !is_due(now, &asked(30, 0)));
        // The clock was set back.
        assert!(is_due(now, &asked(-5, -5)));
        let odd = Memory {
            answered_at: i64::MIN,
            asked_at: i64::MIN,
            ..Memory::default()
        };
        assert!(is_due(i64::MAX, &odd) && is_due(0, &odd));
    }
}

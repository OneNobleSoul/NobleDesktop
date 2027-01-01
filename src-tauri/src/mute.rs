//! The mute button for calls. A program can use any microphone, so all of them are muted. The
//! journal lists the ones muted here, because the user may have muted others in Windows.
//!
//! The mute ends with the button or some time after the call. Nobody shall be heard only because
//! the app ends or crashes: during a call the microphones stay muted, and the next start goes on.

use std::sync::Mutex;

use noble_core::journal::Journal;
#[cfg(not(test))]
use noble_win::audio;
use noble_win::audio::{CallState, Microphone};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::{AppError, Result};
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::lock;
#[cfg(test)]
use tests::audio;

/// What the journal keeps.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Mute {
    /// False once it is over. Microphones that were unplugged at that time still wait for their
    /// return then.
    on: bool,
    mics: Vec<String>,
}

/// Microphones at the last look. The lock keeps the button, the looks and the restore apart.
static SEEN: Mutex<Option<Vec<String>>> = Mutex::new(None);

fn ids<'a>(mics: impl IntoIterator<Item = &'a Microphone>) -> Vec<String> {
    mics.into_iter().map(|mic| mic.id.clone()).collect()
}

impl Mute {
    fn add(&mut self, new: &[String]) {
        self.mics
            .extend(new.iter().filter(|id| !self.mics.contains(id)).cloned().collect::<Vec<_>>());
    }

    /// Learns what happened since the last look and returns the microphones that were plugged in
    /// meanwhile and have to be muted as well.
    fn follow(&mut self, seen: Option<&[String]>, mics: &[Microphone]) -> Vec<String> {
        let is_new = |mic: &Microphone| seen.is_some_and(|seen| !seen.contains(&mic.id));
        // Somebody opened it in Windows or with a slider. That is not taken back.
        self.mics
            .retain(|id| !mics.iter().any(|mic| mic.id == *id && !mic.muted && !is_new(mic)));
        if self.mics.is_empty() {
            return Vec::new();
        }
        let new = ids(mics.iter().filter(|mic| !mic.muted && is_new(mic)));
        self.add(&new);
        new
    }

    /// Forgets the ones that are open. What is unplugged stays muted in Windows and on the list.
    fn forget_open(&mut self, mics: &[Microphone]) {
        self.mics.retain(|id| !mics.iter().any(|mic| mic.id == *id && !mic.muted));
    }
}

fn load(journal: &Mutex<Journal>) -> Option<Mute> {
    let value = lock(journal).original(Change::Microphones.id()).cloned()?;
    Some(serde_json::from_value(value).unwrap_or_default())
}

fn save(journal: &Mutex<Journal>, mute: &Mute) -> Result<()> {
    if mute.mics.is_empty() {
        return Ok(lock(journal).forget(Change::Microphones.id())?);
    }
    restore::remember_latest(journal, Change::Microphones, json!(mute))
}

/// Mutes every microphone, or opens the ones muted here.
pub fn set(journal: &Mutex<Journal>, on: bool) -> Result<()> {
    let mut seen = lock(&SEEN);
    let mics = audio::microphones()?;
    let mut mute = load(journal).unwrap_or_default();
    if on {
        let open = ids(mics.iter().filter(|mic| !mic.muted));
        mute.on = true;
        mute.add(&open);
        save(journal, &mute)?;
        *seen = Some(ids(&mics));
        return Ok(audio::mute_microphones(&open, true)?);
    }
    open(journal, mute, &mics)?;
    // Still muted means that the user did it in Windows. This button has to work there too, but
    // only for the microphones of the call.
    let mics = audio::microphones()?;
    let call = audio::call(&mics);
    let own = mics.iter().filter(|mic| call.muted && mic.listeners.contains(&call.exe));
    Ok(audio::mute_microphones(&ids(own), false)?)
}

/// Looks at all microphones and returns the call on them. During a mute it also takes care of
/// those that were plugged in, and after it of those that come back.
pub fn look(journal: &Mutex<Journal>) -> Result<CallState> {
    let mut seen = lock(&SEEN);
    let mut mics = audio::microphones()?;
    if let Some(mute) = load(journal) {
        let changed = catch_up(journal, mute, seen.as_deref(), &mics).unwrap_or_else(|error| {
            log!("microphones: {error}");
            true
        });
        if changed {
            mics = audio::microphones()?;
        }
    }
    *seen = Some(ids(&mics));
    Ok(audio::call(&mics))
}

/// Returns whether a microphone was changed.
fn catch_up(journal: &Mutex<Journal>, mut mute: Mute, seen: Option<&[String]>, mics: &[Microphone]) -> Result<bool> {
    if !mute.on {
        let is_back = mics.iter().any(|mic| mute.mics.contains(&mic.id));
        return if is_back {
            open(journal, mute, mics).map(|()| true)
        } else {
            Ok(false)
        };
    }
    let before = mute.clone();
    let new = mute.follow(seen, mics);
    if mute != before {
        save(journal, &mute)?;
    }
    audio::mute_microphones(&new, true)?;
    Ok(!new.is_empty())
}

fn open(journal: &Mutex<Journal>, mut mute: Mute, mics: &[Microphone]) -> Result<()> {
    let own = ids(mics.iter().filter(|mic| mic.muted && mute.mics.contains(&mic.id)));
    let result = audio::mute_microphones(&own, false);
    mute.on = false;
    mute.forget_open(&audio::microphones()?);
    save(journal, &mute)?;
    Ok(result?)
}

/// Opens everything that was muted here. Fails when a microphone is unplugged, because Windows
/// only changes those it can reach.
pub fn end(journal: &Mutex<Journal>) -> Result<()> {
    let _apart = lock(&SEEN);
    open(journal, load(journal).unwrap_or_default(), &audio::microphones()?)?;
    if restore::is_changed(journal, Change::Microphones) {
        return Err(AppError::msg("a muted microphone is not plugged in"));
    }
    Ok(())
}

/// Ends the mute unless a call is running. Without a call the button is gone.
pub fn settle(journal: &Mutex<Journal>) {
    if !restore::is_changed(journal, Change::Microphones) {
        return;
    }
    let result = look(journal).and_then(|call| match load(journal) {
        Some(mute) if mute.on && !call.active => end(journal),
        _ => Ok(()),
    });
    if let Err(error) = result {
        log!("microphones: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mics(list: &[(&str, bool)]) -> Vec<Microphone> {
        let mic = |(id, muted): &(&str, bool)| Microphone {
            id: (*id).into(),
            muted: *muted,
            ..Default::default()
        };
        list.iter().map(mic).collect()
    }

    fn mute(list: &[&str]) -> Mute {
        Mute {
            on: true,
            mics: list.iter().map(|id| (*id).to_owned()).collect(),
        }
    }

    fn seen(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn a_microphone_that_is_plugged_in_is_muted_too() {
        let mut now = mute(&["webcam"]);
        let known = seen(&["webcam", "line"]);
        assert!(now.follow(Some(&known), &mics(&[("webcam", true), ("line", true)])).is_empty());
        let found = mics(&[("webcam", true), ("line", true), ("headset", false), ("own", true)]);
        assert_eq!(now.follow(Some(&known), &found), ["headset"]);
        assert_eq!(now, mute(&["webcam", "headset"]), "`line` and `own` were muted by the user");
    }

    #[test]
    fn a_headset_that_comes_back_open_is_muted_again() {
        let mut now = mute(&["headset"]);
        assert!(now.follow(Some(&seen(&["headset"])), &[]).is_empty());
        assert_eq!(now.follow(Some(&[]), &mics(&[("headset", false)])), ["headset"]);
        assert_eq!(now, mute(&["headset"]));
    }

    #[test]
    fn what_the_user_opens_stays_open() {
        let mut now = mute(&["webcam", "headset"]);
        let known = seen(&["webcam", "headset"]);
        let opened = mics(&[("webcam", false), ("headset", true)]);
        assert!(now.follow(Some(&known), &opened).is_empty());
        assert_eq!(now, mute(&["headset"]));
        assert!(now.follow(Some(&known), &opened).is_empty(), "not on the next look either");
        // With the last one the mute is over, so a new microphone stays open.
        let all = mics(&[("webcam", false), ("headset", false), ("new", false)]);
        assert!(now.follow(Some(&known), &all).is_empty());
        assert_eq!(now, mute(&[]));
    }

    #[test]
    fn after_a_restart_nothing_counts_as_new() {
        let mut now = mute(&["webcam", "headset"]);
        assert!(now
            .follow(None, &mics(&[("webcam", false), ("headset", true), ("other", false)]))
            .is_empty());
        assert_eq!(now, mute(&["headset"]));
    }

    #[test]
    fn an_unplugged_microphone_waits_for_its_return() {
        let mut now = mute(&["webcam", "headset"]);
        now.forget_open(&mics(&[("webcam", false)]));
        assert_eq!(now, mute(&["headset"]));
    }

    /// A PC whose microphones the test plugs in.
    pub mod audio {
        use super::*;
        pub use noble_win::audio::call;

        pub static PC: Mutex<Vec<Microphone>> = Mutex::new(Vec::new());

        pub fn microphones() -> noble_win::Result<Vec<Microphone>> {
            Ok(lock(&PC).clone())
        }

        pub fn mute_microphones(ids: &[String], muted: bool) -> noble_win::Result<()> {
            for mic in lock(&PC).iter_mut().filter(|mic| ids.contains(&mic.id)) {
                mic.muted = muted;
            }
            Ok(())
        }
    }

    /// Plugs in a microphone, used by a call or not.
    fn plug(id: &str, muted: bool, in_call: bool) {
        lock(&audio::PC).push(Microphone {
            id: id.into(),
            muted,
            listeners: if in_call { vec![r"C:\Apps\Talk.exe".into()] } else { vec![] },
        });
    }

    fn unplug(id: &str) -> Microphone {
        let mut pc = lock(&audio::PC);
        let at = pc.iter().position(|mic| mic.id == id).unwrap();
        pc.remove(at)
    }

    fn muted() -> Vec<String> {
        ids(lock(&audio::PC).iter().filter(|mic| mic.muted))
    }

    #[test]
    fn a_whole_call() {
        let dir = std::env::temp_dir().join(format!("nobledesktop-mute-{}", std::process::id()));
        let journal = Mutex::new(Journal::open(&dir).unwrap());
        let hears = |journal| !look(journal).unwrap().muted;
        plug("line", true, false);
        plug("webcam", false, false);
        plug("headset", false, true);
        assert!(hears(&journal));

        set(&journal, true).unwrap();
        assert!(!hears(&journal));
        assert_eq!(muted(), ["line", "webcam", "headset"]);
        // The call goes on with a new microphone.
        plug("usb", false, true);
        assert!(!hears(&journal));
        assert_eq!(muted(), ["line", "webcam", "headset", "usb"]);

        // The app crashes and starts again. Nothing changes during the call.
        let journal = Mutex::new(Journal::open(&dir).unwrap());
        *lock(&SEEN) = None;
        settle(&journal);
        assert!(!hears(&journal));
        assert_eq!(load(&journal), Some(mute(&["webcam", "headset", "usb"])));

        // The headset is away when the user wants to be heard again, and is opened once it is back.
        let headset = unplug("headset");
        set(&journal, false).unwrap();
        assert!(hears(&journal));
        assert_eq!(muted(), ["line"]);
        assert!(end(&journal).is_err());
        lock(&audio::PC).push(headset);
        assert!(hears(&journal));
        assert_eq!((muted(), load(&journal)), (seen(&["line"]), None));

        // What was muted in Windows is only opened for the call itself.
        unplug("headset");
        audio::mute_microphones(&seen(&["usb", "webcam"]), true).unwrap();
        assert!(!hears(&journal));
        set(&journal, false).unwrap();
        assert!(hears(&journal));
        assert_eq!(muted(), ["line", "webcam"]);

        set(&journal, true).unwrap();
        end(&journal).unwrap();
        assert_eq!((muted(), load(&journal)), (seen(&["line", "webcam"]), None));
        std::fs::remove_dir_all(dir).unwrap();
    }
}

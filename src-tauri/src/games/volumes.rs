//! Volumes of other programs while a game runs. The journal has the ones from before.
//!
//! Every program is changed once per game, when its sound is there for the first time. What the user
//! changes afterwards stays, also after the game. Windows keeps the volume of a program that is closed,
//! so such a program waits in the journal until it is back.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use noble_core::journal::Journal;
use noble_core::model::GameVolume;
#[cfg(not(test))]
use noble_win::audio;
use noble_win::audio::ProgramVolumes;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::{AppError, Result};
use crate::log::log;
use crate::restore::{self, Change};
use crate::state::lock;
#[cfg(test)]
use tests::audio;

/// What the journal keeps about one program.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Level {
    /// Windows has a volume for every output device.
    device: String,
    program: String,
    /// From 0 to 1.
    before: f32,
    set: f32,
}

impl Level {
    fn is_for(&self, device: &str, program: &str) -> bool {
        self.device == device && self.program == program
    }
}

/// Device and program of everything changed in this game. The lock keeps game and restore apart.
static TOUCHED: Mutex<BTreeSet<(String, String)>> = Mutex::new(BTreeSet::new());

/// Sliders move by whole percents.
fn is_near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.005
}

fn load(journal: &Mutex<Journal>) -> Vec<Level> {
    let value = lock(journal).original(Change::Volumes.id()).cloned();
    value.and_then(|value| serde_json::from_value(value).ok()).unwrap_or_default()
}

fn save(journal: &Mutex<Journal>, levels: &[Level]) -> Result<()> {
    if levels.is_empty() {
        return Ok(lock(journal).forget(Change::Volumes.id())?);
    }
    restore::remember_latest(journal, Change::Volumes, json!(levels))
}

/// A new game: every program may be changed again.
pub fn begin() {
    lock(&TOUCHED).clear();
}

/// Called every few seconds, and the same error comes back each time.
fn report(result: Result<()>) {
    static FAILED: AtomicBool = AtomicBool::new(false);
    let is_known = FAILED.swap(result.is_err(), Ordering::Relaxed);
    if let (Err(error), false) = (result, is_known) {
        log!("volumes for a game: {error}");
    }
}

/// Sets the programs that have sound for the first time in this game.
pub fn follow(journal: &Mutex<Journal>, wanted: &[GameVolume]) {
    report(change(journal, wanted));
}

fn change(journal: &Mutex<Journal>, wanted: &[GameVolume]) -> Result<()> {
    let mut touched = lock(&TOUCHED);
    let Some(now) = audio::program_volumes()? else {
        return Ok(());
    };
    let mut levels = load(journal);
    let mut new = Vec::new();
    for GameVolume { program, volume } in wanted {
        let Some(&before) = now.programs.get(program) else { continue };
        if !touched.insert((now.device.clone(), program.clone())) {
            continue;
        }
        let set = *volume as f32 / 100.0;
        // One that still has the volume of an earlier game keeps the one from before that game.
        levels.retain(|level| !level.is_for(&now.device, program) || is_near(level.set, before));
        match levels.iter_mut().find(|level| level.is_for(&now.device, program)) {
            Some(waiting) => waiting.set = set,
            None if is_near(before, set) => continue,
            None => levels.push(Level {
                device: now.device.clone(),
                program: program.clone(),
                before,
                set,
            }),
        }
        new.push((program, set));
    }
    if new.is_empty() {
        return Ok(());
    }
    save(journal, &levels)?;
    let results = new
        .iter()
        .map(|(program, set)| audio::set_program_volume(&now.device, program, *set));
    let result: noble_win::Result<()> = results.fold(Ok(()), noble_win::Result::and);
    Ok(result?)
}

/// Gives back what is there and still as the game got it. The others stay in the journal.
fn give_back(journal: &Mutex<Journal>) -> Result<()> {
    let _apart = lock(&TOUCHED);
    let Some(ProgramVolumes { device, programs }) = audio::program_volumes()? else {
        return Ok(());
    };
    let mut result = Ok(());
    let mut levels = load(journal);
    let count = levels.len();
    levels.retain(|level| {
        let now = programs.get(&level.program).filter(|_| level.device == device);
        let Some(now) = now else { return true };
        // Otherwise the user has moved it, or the app has crashed before it was set.
        if is_near(*now, level.set) {
            if let Err(error) = audio::set_program_volume(&device, &level.program, level.before) {
                result = Err(error.into());
                return true;
            }
        }
        false
    });
    // A damaged entry holds nothing and goes too.
    if levels.len() != count || levels.is_empty() {
        save(journal, &levels)?;
    }
    result
}

/// Gives back what waits from a game that is over, also at the start and at the end of the app.
pub fn settle(journal: &Mutex<Journal>) {
    if restore::is_changed(journal, Change::Volumes) {
        report(give_back(journal));
    }
}

/// For `restore`. What cannot be reached stays in the journal.
/// Errors: `a program with a changed volume is not running`.
pub fn undo(journal: &Mutex<Journal>) -> Result<()> {
    give_back(journal)?;
    if restore::is_changed(journal, Change::Volumes) {
        return Err(AppError::msg("a program with a changed volume is not running"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::MutexGuard;

    use super::*;

    /// A PC whose programs and headphones the test chooses.
    pub mod audio {
        use super::*;
        use noble_win::WinError;

        /// Of every program that runs, by device and name.
        type Volumes = BTreeMap<(String, String), f32>;

        /// The device in use and the volumes on all of them.
        pub static PC: Mutex<(&str, Volumes)> = Mutex::new(("", Volumes::new()));

        pub fn program_volumes() -> noble_win::Result<Option<ProgramVolumes>> {
            let (device, programs) = &*lock(&PC);
            let here = programs.iter().filter(|((at, _), _)| at == device);
            Ok((!device.is_empty()).then(|| ProgramVolumes {
                device: (*device).into(),
                programs: here.map(|((_, program), volume)| (program.clone(), *volume)).collect(),
            }))
        }

        pub fn set_program_volume(device: &str, program: &str, volume: f32) -> noble_win::Result<()> {
            let missing = || WinError::Invalid("not running".into());
            let mut pc = lock(&PC);
            *pc.1.get_mut(&(device.to_owned(), program.to_owned())).ok_or_else(missing)? = volume;
            Ok(())
        }
    }

    /// One test at a time has the PC, with a journal of its own.
    struct Pc {
        dir: PathBuf,
        journal: Mutex<Journal>,
        _alone: MutexGuard<'static, ()>,
    }

    impl Pc {
        fn new(name: &str) -> Self {
            static ONE: Mutex<()> = Mutex::new(());
            let alone = lock(&ONE);
            let dir = std::env::temp_dir().join(format!("nobledesktop-volumes-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            *lock(&audio::PC) = ("speakers", BTreeMap::new());
            begin();
            Self {
                journal: Mutex::new(Journal::open(&dir).unwrap()),
                dir,
                _alone: alone,
            }
        }

        /// The app is gone and starts again, or the watchdog looks.
        fn crash(&mut self) {
            begin();
            self.journal = Mutex::new(Journal::open(&self.dir).unwrap());
        }

        /// One step of the game.
        fn play(&self, wanted: &[(&str, u32)]) {
            let wanted = wanted.iter().map(|(program, volume)| GameVolume {
                program: (*program).into(),
                volume: *volume,
            });
            change(&self.journal, &wanted.collect::<Vec<_>>()).unwrap();
        }

        /// A step without a game.
        fn end(&self) {
            settle(&self.journal);
        }

        fn is_clean(&self) -> bool {
            !restore::is_changed(&self.journal, Change::Volumes)
        }
    }

    impl Drop for Pc {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn use_device(name: &'static str) {
        lock(&audio::PC).0 = name;
    }

    /// Starts a program with this volume, or moves its slider.
    fn slide(program: &str, volume: f32) {
        let mut pc = lock(&audio::PC);
        let key = (pc.0.to_owned(), program.to_owned());
        pc.1.insert(key, volume);
    }

    fn close(program: &str) -> f32 {
        let mut pc = lock(&audio::PC);
        let key = (pc.0.to_owned(), program.to_owned());
        pc.1.remove(&key).unwrap()
    }

    fn volume(program: &str) -> f32 {
        audio::program_volumes().unwrap().unwrap().programs[program]
    }

    const TALK: &str = "talk.exe";
    const MUSIC: &str = "music.exe";

    #[test]
    fn a_whole_game() {
        let pc = Pc::new("game");
        slide(TALK, 1.0);
        slide("browser.exe", 0.8);
        slide("system", 0.5);
        let wanted = [(TALK, 40), (MUSIC, 20), ("system", 50)];
        pc.play(&wanted);
        assert_eq!((volume(TALK), volume("browser.exe"), volume("system")), (0.4, 0.8, 0.5));
        assert_eq!(load(&pc.journal).len(), 1, "the sounds of Windows had this volume already");

        // Started later.
        slide(MUSIC, 0.9);
        pc.play(&wanted);
        assert_eq!(volume(MUSIC), 0.2);

        pc.end();
        assert_eq!((volume(TALK), volume(MUSIC), volume("system")), (1.0, 0.9, 0.5));
        assert!(pc.is_clean());
    }

    #[test]
    fn what_the_user_moves_stays() {
        let pc = Pc::new("user");
        slide(TALK, 1.0);
        slide(MUSIC, 0.9);
        let wanted = [(TALK, 40), (MUSIC, 20)];
        pc.play(&wanted);
        slide(TALK, 0.41);
        pc.play(&wanted);
        pc.end();
        assert_eq!((volume(TALK), volume(MUSIC)), (0.41, 0.9));
        assert!(pc.is_clean());
    }

    #[test]
    fn a_closed_program_waits_for_its_return() {
        let pc = Pc::new("closed");
        slide(TALK, 1.0);
        pc.play(&[(TALK, 40)]);
        let left = close(TALK);
        pc.end();
        assert!(!pc.is_clean());
        assert_eq!(
            undo(&pc.journal).unwrap_err().to_string(),
            "a program with a changed volume is not running"
        );

        // The next game keeps the volume from before the first one.
        begin();
        slide(TALK, left);
        pc.play(&[(TALK, 10)]);
        assert_eq!((volume(TALK), load(&pc.journal)[0].before), (0.1, 1.0));
        let left = close(TALK);
        pc.end();
        slide(TALK, left);
        pc.end();
        assert_eq!(volume(TALK), 1.0);
        assert!(pc.is_clean());
    }

    #[test]
    fn a_waiting_program_that_was_moved_counts_anew() {
        let pc = Pc::new("moved");
        slide(TALK, 1.0);
        pc.play(&[(TALK, 40)]);
        close(TALK);
        pc.end();
        begin();
        slide(TALK, 0.7);
        pc.play(&[(TALK, 40)]);
        pc.end();
        assert_eq!(volume(TALK), 0.7);
        assert!(pc.is_clean());
    }

    #[test]
    fn a_crash_loses_nothing() {
        let mut pc = Pc::new("crash");
        slide(TALK, 1.0);
        slide(MUSIC, 0.9);
        pc.play(&[(TALK, 40), (MUSIC, 20)]);
        // Written down, but not set any more.
        slide(MUSIC, 0.9);
        pc.crash();
        undo(&pc.journal).unwrap();
        assert_eq!((volume(TALK), volume(MUSIC)), (1.0, 0.9));
        // The game still runs.
        pc.crash();
        pc.play(&[(TALK, 40)]);
        pc.end();
        assert_eq!(volume(TALK), 1.0);
    }

    #[test]
    fn every_device_has_its_own_volumes() {
        let pc = Pc::new("device");
        slide(TALK, 1.0);
        pc.play(&[(TALK, 40)]);
        use_device("headset");
        slide(TALK, 0.6);
        pc.play(&[(TALK, 40)]);
        pc.end();
        assert_eq!(volume(TALK), 0.6);
        assert!(!pc.is_clean(), "the speakers wait");
        use_device("");
        pc.end();
        assert!(!pc.is_clean(), "nothing is plugged in");
        use_device("speakers");
        pc.end();
        assert_eq!(volume(TALK), 1.0);
        assert!(pc.is_clean());
    }

    #[test]
    fn restoring_everything_is_not_overruled() {
        let pc = Pc::new("restore");
        slide(TALK, 1.0);
        pc.play(&[(TALK, 40)]);
        undo(&pc.journal).unwrap();
        pc.play(&[(TALK, 40)]);
        assert_eq!(volume(TALK), 1.0);
        assert!(pc.is_clean());
    }

    #[test]
    fn a_damaged_entry_goes() {
        let pc = Pc::new("damaged");
        restore::remember_latest(&pc.journal, Change::Volumes, json!({ "on": true })).unwrap();
        undo(&pc.journal).unwrap();
        assert!(pc.is_clean());
    }
}

//! Volume of the default output device and of every program that plays sound.

use crate::{Result, WinError};
use serde::Serialize;
use std::collections::BTreeMap;

/// Mirror of `AudioState` in `types.ts`. Volumes are 0..=1.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioState {
    /// False when the PC has no output device.
    pub available: bool,
    pub device: String,
    pub volume: f32,
    pub muted: bool,
    pub sessions: Vec<AudioSession>,
    pub mic: MicState,
}

/// The microphone Windows uses for calls.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MicState {
    pub available: bool,
    pub device: String,
    pub volume: f32,
    pub muted: bool,
}

/// A program is listening to a microphone, which usually means a call.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CallState {
    pub active: bool,
    pub name: String,
    pub exe: String,
    /// Unix milliseconds of the first time it was noticed.
    pub since: i64,
}

pub fn set_mic(_volume: Option<f32>, _muted: Option<bool>) -> Result<()> {
    Err(WinError::Unsupported)
}

pub fn call() -> Result<CallState> {
    Err(WinError::Unsupported)
}

/// All sound of one program. Programs often open several sessions, they are shown as one.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSession {
    /// Stays the same while the program runs and when it restarts.
    pub id: String,
    pub name: String,
    pub process: String,
    pub exe: String,
    pub volume: f32,
    pub muted: bool,
    pub active: bool,
}

/// Id of the Windows notification sounds.
const SYSTEM_SOUNDS: &str = "system";

/// Current volumes. A PC without output device gives an empty state, not an error.
pub fn state() -> Result<AudioState> {
    let mut state = imp::state()?;
    state.sessions = group(state.sessions);
    Ok(state)
}

/// Changes the default output device. `None` leaves a value as it is.
pub fn set_master(volume: Option<f32>, muted: Option<bool>) -> Result<()> {
    imp::set_master(check_volume(volume)?, muted)
}

/// Changes every session of a program. `id` comes from [`AudioSession::id`].
pub fn set_session(id: &str, volume: Option<f32>, muted: Option<bool>) -> Result<()> {
    imp::set_session(id, check_volume(volume)?, muted)
}

/// Limits a volume to the range Windows accepts.
fn check_volume(volume: Option<f32>) -> Result<Option<f32>> {
    match volume {
        Some(value) if !value.is_finite() => Err(WinError::Invalid("the volume is not a number".into())),
        value => Ok(value.map(|v| v.clamp(0.0, 1.0))),
    }
}

/// Merges sessions with the same id. A program counts as muted only when all of it is.
/// Sorted by name so the list does not jump around, system sounds come last.
fn group(sessions: Vec<AudioSession>) -> Vec<AudioSession> {
    let mut programs: BTreeMap<String, AudioSession> = BTreeMap::new();
    for session in sessions {
        match programs.get_mut(&session.id) {
            Some(known) => {
                known.volume = known.volume.max(session.volume);
                known.muted &= session.muted;
                known.active |= session.active;
            }
            None => {
                programs.insert(session.id.clone(), session);
            }
        }
    }
    let mut programs: Vec<_> = programs.into_values().collect();
    programs.sort_by_cached_key(|s| (s.id == SYSTEM_SOUNDS, s.name.to_lowercase()));
    programs
}

#[cfg(windows)]
pub(crate) use imp::ComGuard;

#[cfg(windows)]
mod imp {
    use super::{AudioSession, AudioState, SYSTEM_SOUNDS};
    use crate::folders::take_task_string;
    use crate::processes::{display_text, exe_path, friendly_name};
    use crate::{Result, WinError};
    use std::marker::PhantomData;
    use windows::core::{Interface, HSTRING, PCWSTR};
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Foundation::{ERROR_NOT_FOUND, RPC_E_CHANGED_MODE, S_OK};
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, AudioSessionStateActive, AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, IMMDevice,
        IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT, COINIT_DISABLE_OLE1DDE, COINIT_MULTITHREADED, STGM_READ,
    };
    use windows::Win32::UI::Shell::SHLoadIndirectString;

    /// Keeps COM initialised on the current thread. Declare it before any COM object,
    /// so that it is dropped last.
    pub(crate) struct ComGuard {
        initialised: bool,
        /// COM belongs to a thread, so the guard must stay on it.
        _not_send: PhantomData<*const ()>,
    }

    impl ComGuard {
        pub(crate) fn new(model: COINIT) -> Result<Self> {
            // SAFETY: balanced by CoUninitialize in `drop`.
            let result = unsafe { CoInitializeEx(None, model | COINIT_DISABLE_OLE1DDE) };
            // Somebody else already initialised the thread with another model. COM works then too.
            if result == RPC_E_CHANGED_MODE {
                return Ok(Self {
                    initialised: false,
                    _not_send: PhantomData,
                });
            }
            result.ok().map_err(WinError::api("CoInitializeEx"))?;
            Ok(Self {
                initialised: true,
                _not_send: PhantomData,
            })
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.initialised {
                // SAFETY: matches the successful call in `new` on the same thread.
                unsafe { CoUninitialize() };
            }
        }
    }

    pub fn state() -> Result<AudioState> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let Some(device) = default_device()? else {
            return Ok(AudioState::default());
        };
        let master = endpoint_volume(&device)?;
        // The device can be controlled even if the mixer is missing or a program just ended.
        let sessions = sessions(&device).unwrap_or_default();
        // SAFETY: plain getters of a live COM object.
        let (volume, muted) = unsafe { (master.GetMasterVolumeLevelScalar(), master.GetMute()) };
        Ok(AudioState {
            available: true,
            device: device_name(&device),
            volume: volume.map_err(WinError::api("reading the volume"))?,
            muted: muted.map_err(WinError::api("reading the volume"))?.as_bool(),
            sessions: sessions.iter().filter_map(|session| session.describe().ok()).collect(),
        })
    }

    pub fn set_master(volume: Option<f32>, muted: Option<bool>) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let device = default_device()?.ok_or_else(|| not_found("output device"))?;
        let master = endpoint_volume(&device)?;
        // SAFETY: a null event context is allowed.
        unsafe {
            if let Some(volume) = volume {
                master
                    .SetMasterVolumeLevelScalar(volume, std::ptr::null())
                    .map_err(WinError::api("setting the volume"))?;
            }
            if let Some(muted) = muted {
                master
                    .SetMute(muted, std::ptr::null())
                    .map_err(WinError::api("setting the volume"))?;
            }
        }
        Ok(())
    }

    pub fn set_session(id: &str, volume: Option<f32>, muted: Option<bool>) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let device = default_device()?.ok_or_else(|| not_found("output device"))?;
        let sessions = sessions(&device)?;
        let matching: Vec<_> = sessions.iter().filter(|session| session.id() == id).collect();
        if matching.is_empty() {
            return Err(not_found(id));
        }
        for session in matching {
            session.set(volume, muted).map_err(WinError::api("setting the volume"))?;
        }
        Ok(())
    }

    fn not_found(what: &str) -> WinError {
        WinError::Core(noble_core::CoreError::NotFound(what.to_owned()))
    }

    fn default_device() -> Result<Option<IMMDevice>> {
        // SAFETY: COM is initialised by the caller's guard.
        let device = unsafe {
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .and_then(|devices| devices.GetDefaultAudioEndpoint(eRender, eMultimedia))
        };
        match device {
            Ok(device) => Ok(Some(device)),
            Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => Ok(None),
            Err(e) => Err(WinError::api("finding the output device")(e)),
        }
    }

    fn device_name(device: &IMMDevice) -> String {
        // SAFETY: the property store and its value are owned by the wrappers, the text is ours.
        let name = unsafe {
            device
                .OpenPropertyStore(STGM_READ)
                .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName))
                .and_then(|value| PropVariantToStringAlloc(&value))
                .map(|raw| take_task_string(raw))
        };
        name.map(|name| display_text(&name.to_string_lossy())).unwrap_or_default()
    }

    fn endpoint_volume(device: &IMMDevice) -> Result<IAudioEndpointVolume> {
        // SAFETY: COM is initialised by the caller's guard.
        unsafe { device.Activate(CLSCTX_ALL, None) }.map_err(WinError::api("opening the output device"))
    }

    /// One audio session of a process.
    struct Session {
        control: IAudioSessionControl2,
        volume: ISimpleAudioVolume,
        exe: String,
        pid: u32,
        is_system: bool,
    }

    /// All sessions that can still play. Sessions that end while they are read are skipped.
    fn sessions(device: &IMMDevice) -> Result<Vec<Session>> {
        // SAFETY: COM is initialised by the caller's guard, the index stays below the count.
        unsafe {
            let list = device
                .Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
                .and_then(|manager| manager.GetSessionEnumerator())
                .map_err(WinError::api("opening the volume mixer"))?;
            let count = list.GetCount().map_err(WinError::api("opening the volume mixer"))?;
            Ok((0..count)
                .filter_map(|index| Session::open(list.GetSession(index).ok()?.cast().ok()?))
                .collect())
        }
    }

    impl Session {
        fn open(control: IAudioSessionControl2) -> Option<Self> {
            // SAFETY: plain getters of a live COM object.
            let (state, pid, is_system) = unsafe {
                (
                    control.GetState().ok()?,
                    control.GetProcessId().unwrap_or(0),
                    control.IsSystemSoundsSession() == S_OK,
                )
            };
            if state == AudioSessionStateExpired {
                return None;
            }
            let exe = if is_system || pid == 0 { None } else { exe_path(pid) };
            let exe = exe.map(|path| path.to_string_lossy().into_owned()).unwrap_or_default();
            Some(Self {
                volume: control.cast().ok()?,
                control,
                exe,
                pid,
                is_system,
            })
        }

        /// The path instead of the process id, so the id survives a restart of the program.
        fn id(&self) -> String {
            if self.is_system {
                SYSTEM_SOUNDS.into()
            } else if self.exe.is_empty() {
                format!("pid:{}", self.pid)
            } else {
                self.exe.to_lowercase()
            }
        }

        fn describe(&self) -> windows::core::Result<AudioSession> {
            let process = self.exe.rsplit('\\').next().unwrap_or_default().to_owned();
            // SAFETY: plain getters of a live COM object.
            let (volume, muted, state) = unsafe { (self.volume.GetMasterVolume()?, self.volume.GetMute()?, self.control.GetState()?) };
            Ok(AudioSession {
                id: self.id(),
                name: self.name(&process),
                process,
                exe: self.exe.clone(),
                volume,
                muted: muted.as_bool(),
                active: state == AudioSessionStateActive,
            })
        }

        fn name(&self, process: &str) -> String {
            if let Some(name) = friendly_name(self.exe.as_ref()) {
                return name;
            }
            // SAFETY: the returned string is owned by us.
            let given = unsafe { self.control.GetDisplayName().map(|raw| take_task_string(raw)) };
            let given = given.map(|text| resolve_resource(&text.to_string_lossy())).unwrap_or_default();
            if given.is_empty() {
                process.trim_end_matches(".exe").to_owned()
            } else {
                given
            }
        }

        fn set(&self, volume: Option<f32>, muted: Option<bool>) -> windows::core::Result<()> {
            // SAFETY: a null event context is allowed.
            unsafe {
                if let Some(volume) = volume {
                    self.volume.SetMasterVolume(volume, std::ptr::null())?;
                }
                if let Some(muted) = muted {
                    self.volume.SetMute(muted, std::ptr::null())?;
                }
            }
            Ok(())
        }
    }

    /// Names can be references like `@%SystemRoot%\System32\AudioSrv.Dll,-202`.
    fn resolve_resource(name: &str) -> String {
        if !name.starts_with('@') {
            return display_text(name);
        }
        let source = HSTRING::from(name);
        let mut buffer = [0; 256];
        // SAFETY: the source outlives the call and the buffer is passed with its length.
        match unsafe { SHLoadIndirectString(PCWSTR(source.as_ptr()), &mut buffer, None) } {
            Ok(()) => display_text(String::from_utf16_lossy(&buffer).trim_end_matches('\0')),
            Err(_) => String::new(),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use windows::Win32::Media::Audio::{IAudioClient, AUDCLNT_SHAREMODE_SHARED};
        use windows::Win32::System::Com::{CoTaskMemFree, COINIT_APARTMENTTHREADED};

        #[test]
        fn com_guards_can_be_nested() {
            let _outer = ComGuard::new(COINIT_APARTMENTTHREADED).unwrap();
            let same = ComGuard::new(COINIT_APARTMENTTHREADED).unwrap();
            let other = ComGuard::new(COINIT_MULTITHREADED).unwrap();
            assert!(same.initialised);
            assert!(!other.initialised);
        }

        #[test]
        #[ignore = "changes the volume for a moment, which Wine does not support"]
        fn controls_the_output_device() {
            let before = super::super::state().unwrap();
            assert!(before.available && !before.device.is_empty());
            super::super::set_master(Some(0.5), Some(!before.muted)).unwrap();
            let changed = super::super::state().unwrap();
            assert!((changed.volume - 0.5).abs() < 0.01);
            assert_eq!(changed.muted, !before.muted);
            super::super::set_master(Some(before.volume), Some(before.muted)).unwrap();
            assert!((super::super::state().unwrap().volume - before.volume).abs() < 0.01);
        }

        /// Plays silence, finds itself in the mixer and turns itself down.
        #[test]
        #[ignore = "needs an output device and the volume mixer, which Wine does not have"]
        fn controls_its_own_session() {
            let _com = ComGuard::new(COINIT_MULTITHREADED).unwrap();
            let device = default_device().unwrap().expect("no output device");
            // SAFETY: the format is allocated by Windows and freed after its last use.
            let client = unsafe {
                let client: IAudioClient = device.Activate(CLSCTX_ALL, None).unwrap();
                let format = client.GetMixFormat().unwrap();
                client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 10_000_000, 0, format, None).unwrap();
                CoTaskMemFree(Some(format.cast()));
                client.Start().unwrap();
                client
            };

            let exe = std::env::current_exe().unwrap().to_str().unwrap().to_owned();
            let own = || {
                super::super::state()
                    .unwrap()
                    .sessions
                    .into_iter()
                    .find(|session| session.exe == exe)
                    .unwrap()
            };
            let id = own().id;
            super::super::set_session(&id, Some(0.25), Some(true)).unwrap();
            assert_eq!((own().volume, own().muted, own().active), (0.25, true, true));
            super::super::set_session(&id, Some(1.0), Some(false)).unwrap();
            assert_eq!((own().volume, own().muted), (1.0, false));
            // SAFETY: plain call on a live COM object.
            unsafe { client.Stop() }.unwrap();
        }

        #[test]
        fn plain_names_are_kept() {
            assert_eq!(resolve_resource("My Game"), "My Game");
            assert_eq!(resolve_resource("@missing.dll,-1"), "");
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::AudioState;
    use crate::{Result, WinError};

    pub fn state() -> Result<AudioState> {
        Ok(AudioState::default())
    }

    pub fn set_master(_volume: Option<f32>, _muted: Option<bool>) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn set_session(_id: &str, _volume: Option<f32>, _muted: Option<bool>) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, name: &str, volume: f32, muted: bool, active: bool) -> AudioSession {
        AudioSession {
            id: id.into(),
            name: name.into(),
            volume,
            muted,
            active,
            ..Default::default()
        }
    }

    #[test]
    fn sessions_of_a_program_are_merged() {
        let grouped = group(vec![
            session(SYSTEM_SOUNDS, "A system sound", 0.3, true, false),
            session("b", "browser", 0.2, true, false),
            session("a", "Zither", 1.0, false, true),
            session("b", "browser", 0.6, false, true),
        ]);
        assert_eq!(
            grouped,
            [
                session("b", "browser", 0.6, false, true),
                session("a", "Zither", 1.0, false, true),
                session(SYSTEM_SOUNDS, "A system sound", 0.3, true, false),
            ]
        );
    }

    #[test]
    fn volumes_are_checked() {
        assert_eq!(check_volume(None).unwrap(), None);
        assert_eq!(check_volume(Some(1.5)).unwrap(), Some(1.0));
        assert_eq!(check_volume(Some(-1.0)).unwrap(), Some(0.0));
        assert!(check_volume(Some(f32::NAN)).is_err());
        assert!(set_master(Some(f32::INFINITY), None).is_err());
    }

    #[test]
    fn json_matches_the_ui() {
        let state = AudioState {
            sessions: vec![session("a", "A", 1.0, false, true)],
            ..Default::default()
        };
        let json = serde_json::to_value(state).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "available": false, "device": "", "volume": 0.0, "muted": false,
                "sessions": [{ "id": "a", "name": "A", "process": "", "exe": "", "volume": 1.0, "muted": false, "active": true }],
            })
        );
    }

    #[cfg(windows)]
    #[test]
    fn state_works_without_a_sound_card() {
        let state = state().unwrap();
        assert!(state.available || state.sessions.is_empty());
        assert!((0.0..=1.0).contains(&state.volume));
    }

    #[cfg(windows)]
    #[test]
    fn unknown_sessions_are_reported() {
        assert!(set_session(r"c:\missing.exe", Some(0.5), None).is_err());
    }
}

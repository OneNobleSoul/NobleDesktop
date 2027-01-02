//! Volume of the default output device and of every program that plays sound.

use crate::processes::by_id;
use crate::{Result, WinError};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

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

/// The microphone Windows uses for calls. A program can still use another one.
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
    /// Every microphone in use is muted.
    pub muted: bool,
}

/// A microphone that is plugged in and switched on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Microphone {
    pub id: String,
    pub muted: bool,
    /// Paths of the programs that listen to it, apart from our own.
    pub listeners: Vec<String>,
}

/// Programs that hold the microphone all the time to pass it on or to record it. Windows itself
/// listens for its voice activation.
const NO_CALLS: &[&str] = &[
    "audiodg.exe",
    "krisp.exe",
    "nvidia broadcast.exe",
    "obs64.exe",
    "steelseriessonar.exe",
    "svchost.exe",
    "voicemeeter.exe",
    "voicemeeter8.exe",
    "voicemeeter8x64.exe",
    "voicemeeterpro.exe",
    "wavelink.exe",
];

/// A call survives gaps this long, for example while the program changes the microphone.
const CALL_GAP_MS: i64 = 5000;

struct LastCall {
    state: CallState,
    /// Last time the program was listening, in Unix milliseconds.
    seen: i64,
}

impl LastCall {
    const fn none() -> Self {
        Self {
            state: CallState {
                active: false,
                name: String::new(),
                exe: String::new(),
                since: 0,
                muted: false,
            },
            seen: 0,
        }
    }

    /// `listeners` are the paths of all programs with an open microphone.
    fn update(&mut self, mut listeners: Vec<String>, now: i64, name: impl FnOnce(&str) -> String) -> CallState {
        listeners.retain(|exe| !NO_CALLS.contains(&file_name(exe).to_lowercase().as_str()));
        if self.state.active && listeners.contains(&self.state.exe) {
            self.seen = now;
        } else if !listeners.is_empty() {
            let exe = listeners.swap_remove(0);
            self.seen = now;
            self.state = CallState {
                active: true,
                name: name(&exe),
                exe,
                since: now,
                muted: false,
            };
        } else if (now - self.seen).abs() > CALL_GAP_MS {
            // The absolute value, because the clock of the PC can be set back.
            self.state = CallState::default();
        }
        self.state.clone()
    }
}

fn file_name(exe: &str) -> &str {
    exe.rsplit('\\').next().unwrap_or_default()
}

/// Name of a program for people: what it says about itself, otherwise its file name.
fn program_name(exe: &str) -> String {
    crate::processes::friendly_name(exe.as_ref()).unwrap_or_else(|| file_name(exe).trim_end_matches(".exe").to_owned())
}

/// Changes the microphone Windows uses for calls. `None` leaves a value as it is.
pub fn set_mic(volume: Option<f32>, muted: Option<bool>) -> Result<()> {
    imp::set_mic(check_volume(volume)?, muted)
}

/// Every microphone a program could use right now.
pub fn microphones() -> Result<Vec<Microphone>> {
    imp::microphones()
}

/// Changes these microphones for all programs. Goes on after an error and returns the first one.
pub fn mute_microphones(ids: &[String], muted: bool) -> Result<()> {
    imp::mute_microphones(ids, muted)
}

/// The program that listens to one of these microphones.
pub fn call(mics: &[Microphone]) -> CallState {
    static LAST: Mutex<LastCall> = Mutex::new(LastCall::none());
    let listeners = mics.iter().flat_map(|mic| mic.listeners.iter().cloned()).collect();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    CallState {
        muted: is_silent(mics),
        ..last.update(listeners, now, program_name)
    }
}

/// True when no program hears anything. While none is listening every microphone counts.
fn is_silent(mics: &[Microphone]) -> bool {
    let in_use = mics.iter().any(|mic| !mic.listeners.is_empty());
    !mics.is_empty() && mics.iter().all(|mic| mic.muted || (in_use && mic.listeners.is_empty()))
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
pub const SYSTEM_SOUNDS: &str = "system";

/// Current volumes. A PC without output device or microphone gives an empty state, not an error.
pub fn state() -> Result<AudioState> {
    read(&|_| true)
}

/// The same without the programs whose file name in lower case is left out, and without those nobody knows
/// the name of. Windows is not asked about them either, so a game beside them is never opened.
pub fn state_without(is_left_out: impl Fn(&str) -> bool) -> Result<AudioState> {
    // First of all. A game that starts right now has no name here and is missing then.
    let names = by_id();
    read(&|pid| pid != 0 && names.get(&pid).is_some_and(|name| !name.is_empty() && !is_left_out(name)))
}

/// `shows` gets the id of every process with sound, before it is opened.
fn read(shows: &dyn Fn(u32) -> bool) -> Result<AudioState> {
    let mut state = imp::state(shows)?;
    state.sessions = group(state.sessions);
    Ok(state)
}

/// Volumes on one output device, by file name in lower case or [`SYSTEM_SOUNDS`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProgramVolumes {
    /// Id of the device. Windows keeps a volume per device.
    pub device: String,
    /// 0..=1, the loudest session of a program counts.
    pub programs: BTreeMap<String, f32>,
}

/// Volumes on the default output device, `None` without one. Opens no program, the names come from the list
/// of running ones.
pub fn program_volumes() -> Result<Option<ProgramVolumes>> {
    imp::program_volumes(&by_id())
}

/// Changes every session of a program, so that the loudest one gets this volume and the others stay as much
/// below it as they were. Names and device as in [`ProgramVolumes`], opens no program.
pub fn set_program_volume(device: &str, program: &str, volume: f32) -> Result<()> {
    imp::set_program_volume(&by_id(), device, program, check_volume(Some(volume))?.unwrap_or_default())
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

/// The sessions of a program have these volumes. Returns the ones that make the loudest of them `volume`.
#[cfg(any(windows, test))]
fn scaled(now: &[f32], volume: f32) -> Vec<f32> {
    let loudest = now.iter().copied().fold(0.0, f32::max);
    let scale = |now: &f32| if loudest > 0.0 { now / loudest * volume } else { volume };
    now.iter().map(scale).collect()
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
    use super::{file_name, program_name, scaled, AudioSession, AudioState, MicState, Microphone, ProgramVolumes, SYSTEM_SOUNDS};
    use crate::folders::take_task_string;
    use crate::processes::{by_id, display_text, exe_path, friendly_name};
    use crate::{Result, WinError};
    use std::collections::{BTreeMap, HashMap};
    use std::marker::PhantomData;
    use windows::core::{Interface, Owned, HSTRING, PCWSTR};
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Foundation::{ERROR_NOT_FOUND, RPC_E_CHANGED_MODE, S_OK};
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eCapture, eCommunications, eMultimedia, eRender, AudioSessionStateActive, AudioSessionStateExpired, EDataFlow, ERole,
        IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
        DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT, COINIT_DISABLE_OLE1DDE, COINIT_MULTITHREADED, STGM_READ,
    };
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::UI::Shell::SHLoadIndirectString;

    /// Programs with a web view record through this helper of the web view.
    const WEB_VIEW: &str = "msedgewebview2.exe";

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

    pub fn state(shows: &dyn Fn(u32) -> bool) -> Result<AudioState> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        // The speakers can be controlled even if the microphone makes trouble.
        let mic = microphone().unwrap_or_default();
        let Some(device) = output()? else {
            return Ok(AudioState { mic, ..Default::default() });
        };
        let (volume, muted) = read_volume(&device)?;
        // The device can be controlled even if the mixer is missing or a program just ended.
        let sessions = sessions(&device).unwrap_or_default().into_iter();
        let sessions = sessions.filter(|session| session.is_system || shows(session.pid));
        Ok(AudioState {
            available: true,
            device: device_name(&device),
            volume,
            muted,
            sessions: sessions.filter_map(|session| session.with_exe().describe().ok()).collect(),
            mic,
        })
    }

    fn microphone() -> Result<MicState> {
        let Some(device) = input()? else {
            return Ok(MicState::default());
        };
        let (volume, muted) = read_volume(&device)?;
        Ok(MicState {
            available: true,
            device: device_name(&device),
            volume,
            muted,
        })
    }

    pub fn set_master(volume: Option<f32>, muted: Option<bool>) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        set_volume(&output()?.ok_or_else(|| not_found("output device"))?, volume, muted)
    }

    pub fn set_mic(volume: Option<f32>, muted: Option<bool>) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        set_volume(&input()?.ok_or_else(|| not_found("microphone"))?, volume, muted)
    }

    fn read_volume(device: &IMMDevice) -> Result<(f32, bool)> {
        let endpoint = endpoint_volume(device)?;
        // SAFETY: plain getters of a live COM object.
        let (volume, muted) = unsafe { (endpoint.GetMasterVolumeLevelScalar(), endpoint.GetMute()) };
        let volume = volume.map_err(WinError::api("reading the volume"))?;
        Ok((volume, muted.map_err(WinError::api("reading the volume"))?.as_bool()))
    }

    fn set_volume(device: &IMMDevice, volume: Option<f32>, muted: Option<bool>) -> Result<()> {
        let endpoint = endpoint_volume(device)?;
        // SAFETY: a null event context is allowed.
        unsafe {
            if let Some(volume) = volume {
                endpoint
                    .SetMasterVolumeLevelScalar(volume, std::ptr::null())
                    .map_err(WinError::api("setting the volume"))?;
            }
            if let Some(muted) = muted {
                endpoint
                    .SetMute(muted, std::ptr::null())
                    .map_err(WinError::api("setting the volume"))?;
            }
        }
        Ok(())
    }

    pub fn microphones() -> Result<Vec<Microphone>> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        // SAFETY: COM is initialised, the index stays below the count.
        let devices: Vec<IMMDevice> = unsafe {
            let list = device_list()
                .and_then(|devices| devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE))
                .map_err(WinError::api("finding the microphones"))?;
            let count = list.GetCount().map_err(WinError::api("finding the microphones"))?;
            (0..count).filter_map(|index| list.Item(index).ok()).collect()
        };
        let mut parents = None;
        Ok(devices
            .iter()
            .filter_map(|device| describe_microphone(device, &mut parents))
            .collect())
    }

    fn describe_microphone(device: &IMMDevice, parents: &mut Option<HashMap<u32, u32>>) -> Option<Microphone> {
        let id = device_id(device).ok()?;
        let listeners: Vec<String> = sessions(device)
            .unwrap_or_default()
            .into_iter()
            .filter(|session| !session.is_system && session.is_active())
            .map(Session::with_exe)
            .filter_map(|session| program_of(session.pid, session.exe, parents))
            .collect();
        let muted = match read_volume(device) {
            Ok((_, muted)) => muted,
            // Nobody knows, so somebody may be heard.
            Err(_) if !listeners.is_empty() => false,
            Err(_) => return None,
        };
        Some(Microphone { id, muted, listeners })
    }

    pub fn mute_microphones(ids: &[String], muted: bool) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let devices = device_list().map_err(WinError::api("finding the microphones"))?;
        ids.iter()
            .map(|id| {
                // SAFETY: COM is initialised, the text outlives the call.
                let device = unsafe { devices.GetDevice(&HSTRING::from(id)) }.map_err(WinError::api("finding the microphones"))?;
                set_volume(&device, None, Some(muted))
            })
            .fold(Ok(()), Result::and)
    }

    /// The program behind a session, `None` for our own. The helper of a web view belongs to the
    /// program that started it.
    fn program_of(mut pid: u32, mut exe: String, parents: &mut Option<HashMap<u32, u32>>) -> Option<String> {
        const DEPTH: usize = 6;
        let own = std::process::id();
        for _ in 0..DEPTH {
            if pid == own || exe.is_empty() {
                return None;
            }
            if !file_name(&exe).eq_ignore_ascii_case(WEB_VIEW) {
                return Some(exe);
            }
            pid = *parents.get_or_insert_with(parent_processes).get(&pid)?;
            exe = exe_path(pid)?.to_string_lossy().into_owned();
        }
        None
    }

    /// Every running process with the one that started it.
    fn parent_processes() -> HashMap<u32, u32> {
        let mut parents = HashMap::new();
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        // SAFETY: `dwSize` is set, the guard closes the snapshot after its last use.
        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return parents;
            };
            let snapshot = Owned::new(snapshot);
            let mut next = Process32FirstW(*snapshot, &mut entry);
            while next.is_ok() {
                parents.insert(entry.th32ProcessID, entry.th32ParentProcessID);
                next = Process32NextW(*snapshot, &mut entry);
            }
        }
        parents
    }

    pub fn set_session(id: &str, volume: Option<f32>, muted: Option<bool>) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let device = output()?.ok_or_else(|| not_found("output device"))?;
        let names = by_id();
        let wanted = Some(file_name(id));
        let sessions = sessions(&device)?.into_iter().map(|session| {
            // Only programs with this name are opened, not a game beside them.
            if names.get(&session.pid).map(String::as_str) == wanted {
                session.with_exe()
            } else {
                session
            }
        });
        let matching: Vec<_> = sessions.filter(|session| session.id() == id).collect();
        if matching.is_empty() {
            return Err(not_found(id));
        }
        for session in matching {
            session.set(volume, muted).map_err(WinError::api("setting the volume"))?;
        }
        Ok(())
    }

    pub fn program_volumes(names: &HashMap<u32, String>) -> Result<Option<ProgramVolumes>> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let Some(device) = output()? else { return Ok(None) };
        let mut programs: BTreeMap<String, f32> = BTreeMap::new();
        for session in sessions(&device)? {
            // SAFETY: plain getter of a live COM object.
            let volume = unsafe { session.volume.GetMasterVolume() };
            if let (Some(program), Ok(volume)) = (session.program(names), volume) {
                let loudest = programs.entry(program.to_owned()).or_default();
                *loudest = loudest.max(volume);
            }
        }
        Ok(Some(ProgramVolumes {
            device: device_id(&device)?,
            programs,
        }))
    }

    pub fn set_program_volume(names: &HashMap<u32, String>, device: &str, program: &str, volume: f32) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        // SAFETY: COM is initialised, the text outlives the call.
        let device = unsafe { device_list().and_then(|devices| devices.GetDevice(&HSTRING::from(device))) };
        let device = device.map_err(WinError::api("finding the audio device"))?;
        let sessions = sessions(&device)?;
        let matching = sessions.iter().filter(|session| session.program(names) == Some(program));
        // SAFETY: plain getter of a live COM object.
        let (matching, now): (Vec<_>, Vec<_>) = matching
            .filter_map(|session| Some((session, unsafe { session.volume.GetMasterVolume() }.ok()?)))
            .unzip();
        let results = std::iter::zip(matching, scaled(&now, volume))
            .map(|(session, volume)| session.set(Some(volume), None).map_err(WinError::api("setting the volume")));
        results.reduce(Result::and).unwrap_or_else(|| Err(not_found(program)))
    }

    fn not_found(what: &str) -> WinError {
        WinError::Core(noble_core::CoreError::NotFound(what.to_owned()))
    }

    fn output() -> Result<Option<IMMDevice>> {
        default_device(eRender, eMultimedia)
    }

    fn input() -> Result<Option<IMMDevice>> {
        default_device(eCapture, eCommunications)
    }

    fn default_device(flow: EDataFlow, role: ERole) -> Result<Option<IMMDevice>> {
        // SAFETY: COM is initialised by the caller's guard.
        match device_list().and_then(|devices| unsafe { devices.GetDefaultAudioEndpoint(flow, role) }) {
            Ok(device) => Ok(Some(device)),
            Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => Ok(None),
            Err(e) => Err(WinError::api("finding the audio device")(e)),
        }
    }

    fn device_list() -> windows::core::Result<IMMDeviceEnumerator> {
        // SAFETY: COM is initialised by the caller's guard.
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
    }

    fn device_id(device: &IMMDevice) -> Result<String> {
        // SAFETY: COM is initialised by the caller's guard, the returned string is owned by us.
        let id = unsafe { device.GetId().map(|raw| take_task_string(raw)) };
        let id = id.map_err(WinError::api("finding the audio device"))?;
        Ok(id.to_string_lossy().into_owned())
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
        unsafe { device.Activate(CLSCTX_ALL, None) }.map_err(WinError::api("opening the audio device"))
    }

    /// One audio session of a process.
    struct Session {
        control: IAudioSessionControl2,
        volume: ISimpleAudioVolume,
        /// Empty until [`Session::with_exe`], and for a program that is protected.
        exe: String,
        pid: u32,
        is_system: bool,
    }

    /// All sessions that can still play. Opens none of their programs. Sessions that end while they are read
    /// are skipped.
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
            Some(Self {
                volume: control.cast().ok()?,
                control,
                exe: String::new(),
                pid,
                is_system,
            })
        }

        /// Opens the program to ask for its path.
        fn with_exe(mut self) -> Self {
            let exe = if self.is_system || self.pid == 0 {
                None
            } else {
                exe_path(self.pid)
            };
            self.exe = exe.map(|path| path.to_string_lossy().into_owned()).unwrap_or_default();
            self
        }

        /// The name without opening the program.
        fn program<'a>(&self, names: &'a HashMap<u32, String>) -> Option<&'a str> {
            if self.is_system {
                return Some(SYSTEM_SOUNDS);
            }
            names
                .get(&self.pid)
                .map(String::as_str)
                .filter(|name| self.pid != 0 && !name.is_empty())
        }

        /// False for programs that opened the device but do not use it at the moment.
        fn is_active(&self) -> bool {
            // SAFETY: plain getter of a live COM object.
            unsafe { self.control.GetState() }.is_ok_and(|state| state == AudioSessionStateActive)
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
            // SAFETY: plain getters of a live COM object.
            let (volume, muted) = unsafe { (self.volume.GetMasterVolume()?, self.volume.GetMute()?) };
            Ok(AudioSession {
                id: self.id(),
                name: self.name(),
                process: file_name(&self.exe).to_owned(),
                exe: self.exe.clone(),
                volume,
                muted: muted.as_bool(),
                active: self.is_active(),
            })
        }

        fn name(&self) -> String {
            if let Some(name) = friendly_name(self.exe.as_ref()) {
                return name;
            }
            // SAFETY: the returned string is owned by us.
            let given = unsafe { self.control.GetDisplayName().map(|raw| take_task_string(raw)) };
            let given = given.map(|text| resolve_resource(&text.to_string_lossy())).unwrap_or_default();
            if given.is_empty() {
                program_name(&self.exe)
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
        fn a_web_view_belongs_to_its_program() {
            let own = std::process::id();
            let web_view = format!(r"C:\Edge\{WEB_VIEW}");
            let ours = &mut Some(HashMap::from([(1, 2), (2, own)]));
            assert_eq!(program_of(1, web_view.clone(), ours), None, "our own recorder is no call");
            assert_eq!(program_of(own, r"C:\app.exe".into(), &mut None), None);
            assert_eq!(program_of(9, r"C:\talk.exe".into(), &mut None).as_deref(), Some(r"C:\talk.exe"));
            assert_eq!(program_of(1, web_view, &mut Some(HashMap::new())), None, "its program is gone");
        }

        #[test]
        fn knows_who_started_a_process() {
            let mut child = std::process::Command::new("cmd")
                .args(["/c", "pause"])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            let parent = parent_processes().get(&child.id()).copied();
            let _ = child.kill();
            let _ = child.wait();
            assert_eq!(parent, Some(std::process::id()));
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
            let device = output().unwrap().expect("no output device");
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
            let name = file_name(&id);
            assert!(super::super::state_without(|program| program == name)
                .unwrap()
                .sessions
                .iter()
                .all(|session| session.id != id));
            let volumes = super::super::program_volumes().unwrap().unwrap();
            super::super::set_program_volume(&volumes.device, name, 0.5).unwrap();
            assert_eq!(own().volume, 0.5);
            assert_eq!(super::super::program_volumes().unwrap().unwrap().programs[name], 0.5);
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
    use super::{AudioState, Microphone, ProgramVolumes};
    use crate::{Result, WinError};
    use std::collections::HashMap;

    pub fn state(_shows: &dyn Fn(u32) -> bool) -> Result<AudioState> {
        Ok(AudioState::default())
    }

    pub fn program_volumes(_names: &HashMap<u32, String>) -> Result<Option<ProgramVolumes>> {
        Ok(None)
    }

    pub fn set_program_volume(_names: &HashMap<u32, String>, _device: &str, _program: &str, _volume: f32) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn set_master(_volume: Option<f32>, _muted: Option<bool>) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn set_session(_id: &str, _volume: Option<f32>, _muted: Option<bool>) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn set_mic(_volume: Option<f32>, _muted: Option<bool>) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn microphones() -> Result<Vec<Microphone>> {
        Ok(Vec::new())
    }

    pub fn mute_microphones(_ids: &[String], _muted: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_of_a_program_keep_their_proportion() {
        let quieter = scaled(&[1.0, 0.5, 0.0], 0.4);
        assert_eq!(quieter, [0.4, 0.2, 0.0]);
        assert_eq!(scaled(&quieter, 1.0), [1.0, 0.5, 0.0]);
        assert_eq!(scaled(&[0.0, 0.0], 0.7), [0.7, 0.7], "nobody knows a proportion any more");
        assert!(scaled(&[], 0.7).is_empty());
    }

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
        assert!(set_program_volume("", "a.exe", f32::NAN).is_err());
        assert!(set_master(Some(f32::INFINITY), None).is_err());
        assert!(set_mic(Some(f32::NAN), None).is_err());
    }

    #[test]
    fn a_call_keeps_its_start() {
        const TALK: &str = r"C:\Apps\Talk.exe";
        let mut last = LastCall::none();
        let mut at = |now: i64, listeners: &[&str]| {
            let state = last.update(listeners.iter().map(|exe| (*exe).to_owned()).collect(), now, program_name);
            (state.active, state.name, state.since)
        };
        let talk = |since| (true, "Talk".to_owned(), since);
        assert_eq!(at(1000, &[]), (false, String::new(), 0));
        assert_eq!(at(2000, &[TALK]), talk(2000));
        assert_eq!(at(4000, &[r"C:\Apps\other.exe", TALK]), talk(2000), "somebody else joins in");
        assert_eq!(at(6000, &[]), talk(2000), "a short gap");
        assert_eq!(at(8000, &[TALK]), talk(2000));
        assert_eq!(at(14_000, &[]), (false, String::new(), 0));
        assert_eq!(at(15_000, &[TALK]), talk(15_000));
        assert!(!at(3000, &[]).0, "the clock was set back");
    }

    #[test]
    fn a_program_that_always_listens_is_no_call() {
        let listeners = vec![r"C:\Windows\System32\svchost.exe".into(), r"C:\OBS\OBS64.exe".into()];
        assert!(!LastCall::none().update(listeners, 9000, program_name).active);
        assert!(NO_CALLS.iter().all(|name| *name == name.to_lowercase()));
    }

    #[test]
    fn a_call_is_muted_when_every_microphone_in_use_is() {
        let mic = |muted, used: bool| Microphone {
            id: "m".into(),
            muted,
            listeners: if used { vec![r"C:\Apps\Talk.exe".into()] } else { vec![] },
        };
        assert!(!is_silent(&[mic(true, false), mic(false, true)]), "the call uses the other one");
        assert!(!is_silent(&[mic(true, true), mic(false, true)]));
        assert!(is_silent(&[mic(true, true), mic(false, false)]), "nobody listens to the open one");
        assert!(is_silent(&[mic(true, false), mic(true, false)]), "a short gap in the call");
        assert!(!is_silent(&[mic(true, false), mic(false, false)]));
        assert!(!is_silent(&[]));
        assert_eq!(
            serde_json::to_value(CallState::default()).unwrap(),
            serde_json::json!({ "active": false, "name": "", "exe": "", "since": 0, "muted": false })
        );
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
                "mic": { "available": false, "device": "", "volume": 0.0, "muted": false },
            })
        );
    }

    #[cfg(windows)]
    #[test]
    fn state_works_without_a_sound_card() {
        let state = state().unwrap();
        assert!(state.available || state.sessions.is_empty());
        assert!((0.0..=1.0).contains(&state.volume));
        let quiet = state_without(|_| true).unwrap();
        assert!(quiet.sessions.iter().all(|session| session.id == SYSTEM_SOUNDS));
        let volumes = program_volumes().unwrap();
        assert_eq!(volumes.is_some(), state.available);
        assert!(volumes
            .iter()
            .flat_map(|found| found.programs.values())
            .all(|volume| (0.0..=1.0).contains(volume)));
        assert!(set_program_volume("{0.0.0.00000000}.{missing}", SYSTEM_SOUNDS, 0.5).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn calls_are_found_without_a_microphone() {
        let mics = microphones().unwrap();
        assert!(call(&mics).active || mics.iter().all(|mic| mic.listeners.is_empty()));
        assert!(mute_microphones(&[], true).is_ok());
        assert!(mute_microphones(&["{0.0.1.00000000}.{missing}".into()], true).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn unknown_sessions_are_reported() {
        assert!(set_session(r"c:\missing.exe", Some(0.5), None).is_err());
    }
}

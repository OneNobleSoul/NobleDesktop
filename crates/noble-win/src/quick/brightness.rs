//! Brightness of the screens. Built-in panels are set through WMI, external monitors through
//! DDC/CI, a slow line in the monitor cable.

use super::Brightness;
use crate::Result;

/// The first screen that tells its brightness. A screen that takes long is asked in the
/// background, and its answer is there the next time.
pub fn state() -> Brightness {
    imp::state()
}

/// Sets the built-in panel, or all external monitors on a PC without one. `level` is 0..=1.
pub fn set(level: f32) -> Result<()> {
    imp::set(level)
}

#[cfg(not(windows))]
mod imp {
    use super::{Brightness, Result};
    use crate::WinError;

    pub fn state() -> Brightness {
        Brightness::default()
    }

    pub fn set(_level: f32) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(windows)]
mod imp {
    use super::{Brightness, Result};
    use crate::{monitors, WinError};
    use std::sync::mpsc::channel;
    use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONEAREST};

    const PATIENCE: Duration = Duration::from_millis(400);
    /// Monitors that did not answer may have been asleep, so they are asked again after this time.
    const RETRY: Duration = Duration::from_secs(60);

    static KNOWN: Mutex<Brightness> = Mutex::new(Brightness {
        available: false,
        level: 0.0,
    });
    /// Held by the thread that talks to the screens.
    static SCREENS: Mutex<Screens> = Mutex::new(Screens {
        monitors: Vec::new(),
        way: Way::Unknown,
        asked: None,
    });
    /// The level a slider asked for last. Slow screens skip the steps in between.
    static WANTED: Mutex<Option<f32>> = Mutex::new(None);

    fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
        mutex.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn state() -> Brightness {
        let (done, answer) = channel();
        let ask = move || {
            let mut screens = match SCREENS.try_lock() {
                Ok(screens) => screens,
                Err(TryLockError::Poisoned(broken)) => broken.into_inner(),
                // Another thread is asking already.
                Err(TryLockError::WouldBlock) => return,
            };
            let level = screens.read();
            *lock(&KNOWN) = Brightness {
                available: level.is_some(),
                level: level.unwrap_or(0.0),
            };
            let _ = done.send(());
        };
        if std::thread::Builder::new().name("brightness".into()).spawn(ask).is_ok() {
            let _ = answer.recv_timeout(PATIENCE);
        }
        lock(&KNOWN).clone()
    }

    pub fn set(level: f32) -> Result<()> {
        *lock(&WANTED) = Some(level);
        let mut screens = lock(&SCREENS);
        // Another thread may have set this level while we waited.
        let Some(level) = lock(&WANTED).take() else {
            return Ok(());
        };
        screens.write(level)?;
        *lock(&KNOWN) = Brightness { available: true, level };
        Ok(())
    }

    /// How the brightness is changed on this PC.
    enum Way {
        Unknown,
        Panel,
        /// Highest value of each external monitor, 0 for those without an answer.
        External(Vec<u32>),
        None,
    }

    struct Screens {
        /// Handles of the monitors for which `way` was found.
        monitors: Vec<isize>,
        way: Way,
        asked: Option<Instant>,
    }

    impl Screens {
        fn read(&mut self) -> Option<f32> {
            self.forget_old_way();
            if matches!(self.way, Way::Unknown | Way::Panel) {
                match panel::level() {
                    Ok(Some(level)) => {
                        self.way = Way::Panel;
                        return Some(level);
                    }
                    // A hiccup, the panel is still there.
                    Err(_) if matches!(self.way, Way::Panel) => return Some(lock(&KNOWN).level),
                    _ => {}
                }
            }
            let known = match &self.way {
                Way::None => return None,
                Way::External(highest) => Some(highest.clone()),
                Way::Unknown | Way::Panel => None,
            };
            let silent = |index: usize| known.as_ref().is_some_and(|k| k.get(index).is_none_or(|highest| *highest == 0));
            let answers: Vec<Option<(u32, u32)>> = external::monitors(&self.monitors)
                .iter()
                .enumerate()
                .map(|(index, monitor)| if silent(index) { None } else { monitor.brightness() })
                .collect();
            if known.is_none() {
                self.asked = Some(Instant::now());
                self.way = if answers.iter().any(Option::is_some) {
                    Way::External(answers.iter().map(|answer| answer.map_or(0, |(_, highest)| highest)).collect())
                } else {
                    Way::None
                };
            }
            answers.into_iter().flatten().next().map(|(value, highest)| share(value, highest))
        }

        fn write(&mut self, level: f32) -> Result<()> {
            self.forget_old_way();
            if matches!(self.way, Way::Unknown) {
                self.read();
            }
            let done = match &self.way {
                Way::Panel => return panel::set((level * 100.0).round() as u8).map_err(WinError::api("setting the brightness")),
                Way::External(highest) => external::monitors(&self.monitors)
                    .iter()
                    .zip(highest)
                    .filter(|(_, highest)| **highest > 0)
                    // Every monitor gets its turn, also after one that accepted the value.
                    .fold(false, |done, (monitor, highest)| {
                        monitor.set((level * *highest as f32).round() as u32) || done
                    }),
                Way::Unknown | Way::None => false,
            };
            if done {
                Ok(())
            } else {
                Err(WinError::Invalid("no screen lets apps change its brightness".into()))
            }
        }

        fn forget_old_way(&mut self) {
            let monitors = handles();
            let retry = matches!(self.way, Way::None) && self.asked.is_none_or(|at| at.elapsed() > RETRY);
            if monitors != self.monitors || retry {
                self.monitors = monitors;
                self.way = Way::Unknown;
            }
        }
    }

    fn share(value: u32, highest: u32) -> f32 {
        value.min(highest) as f32 / highest as f32
    }

    /// The main monitor comes first.
    fn handles() -> Vec<isize> {
        monitors::list()
            .iter()
            .map(|m| {
                let middle = POINT {
                    x: m.x + m.width / 2,
                    y: m.y + m.height / 2,
                };
                // SAFETY: takes plain numbers.
                unsafe { MonitorFromPoint(middle, MONITOR_DEFAULTTONEAREST) }.0 as isize
            })
            .collect()
    }

    /// The panel of a notebook or tablet.
    mod panel {
        use crate::audio::ComGuard;
        use windows::core::{w, Result, BSTR, PCWSTR};
        use windows::Win32::System::Com::{
            CoCreateInstance, CoSetProxyBlanket, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
        };
        use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
        use windows::Win32::System::Variant::VARIANT;
        use windows::Win32::System::Wmi::{
            IWbemClassObject, IWbemLocator, IWbemServices, WbemLocator, WBEM_FLAG_CONNECT_USE_MAX_WAIT, WBEM_FLAG_FORWARD_ONLY,
            WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_FLAG_RETURN_WBEM_COMPLETE,
        };

        const TIMEOUT_MS: i32 = 2000;

        /// `None` on PCs without a built-in panel, or while its lid is closed.
        pub fn level() -> Result<Option<f32>> {
            let _com = guard()?;
            let services = connect()?;
            let panels = query(&services, "SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=TRUE")?;
            let Some(panel) = panels.first() else { return Ok(None) };
            let percent = i32::try_from(&property(panel, w!("CurrentBrightness"))?)?;
            Ok(Some(percent.clamp(0, 100) as f32 / 100.0))
        }

        pub fn set(percent: u8) -> Result<()> {
            let _com = guard()?;
            let services = connect()?;
            let class = BSTR::from("WmiMonitorBrightnessMethods");
            let method = BSTR::from("WmiSetBrightness");
            let (mut definition, mut signature) = (None, None);
            // SAFETY: all pointers refer to local variables, texts and objects live for the whole call.
            let arguments = unsafe {
                services.GetObject(&class, WBEM_FLAG_RETURN_WBEM_COMPLETE, None, Some(&mut definition), None)?;
                let definition: IWbemClassObject = definition.ok_or_else(missing)?;
                definition.GetMethod(&method, 0, &mut signature, std::ptr::null_mut())?;
                let arguments = signature.ok_or_else(missing)?.SpawnInstance(0)?;
                // WMI wants 32 bit numbers signed, whatever the method says.
                arguments.Put(w!("Timeout"), 0, &VARIANT::from(0_i32), 0)?;
                arguments.Put(w!("Brightness"), 0, &VARIANT::from(percent.min(100)), 0)?;
                arguments
            };
            let panels = query(&services, "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE")?;
            if panels.is_empty() {
                return Err(missing());
            }
            for panel in panels {
                let path = BSTR::try_from(&property(&panel, w!("__PATH"))?)?;
                // SAFETY: as above.
                unsafe { services.ExecMethod(&path, &method, Default::default(), None, &arguments, None, None) }?;
            }
            Ok(())
        }

        fn missing() -> windows::core::Error {
            windows::Win32::Foundation::ERROR_NOT_FOUND.into()
        }

        fn guard() -> Result<ComGuard> {
            ComGuard::new(COINIT_MULTITHREADED).map_err(|_| missing())
        }

        fn connect() -> Result<IWbemServices> {
            let none = BSTR::new();
            // SAFETY: COM is initialised by the caller, texts live for the whole call.
            unsafe {
                let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
                let wait = WBEM_FLAG_CONNECT_USE_MAX_WAIT.0;
                let services = locator.ConnectServer(&BSTR::from(r"ROOT\WMI"), &none, &none, &none, wait, &none, None)?;
                CoSetProxyBlanket(
                    &services,
                    RPC_C_AUTHN_WINNT,
                    RPC_C_AUTHZ_NONE,
                    None,
                    RPC_C_AUTHN_LEVEL_CALL,
                    RPC_C_IMP_LEVEL_IMPERSONATE,
                    None,
                    EOAC_NONE,
                )?;
                Ok(services)
            }
        }

        fn query(services: &IWbemServices, text: &str) -> Result<Vec<IWbemClassObject>> {
            let flags = WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY;
            // SAFETY: the texts live for the whole call.
            let list = unsafe { services.ExecQuery(&BSTR::from("WQL"), &BSTR::from(text), flags, None) }?;
            let mut found = Vec::new();
            loop {
                let mut next = [None];
                let mut count = 0;
                // SAFETY: the array has room for the one object that is asked for.
                unsafe { list.Next(TIMEOUT_MS, &mut next, &mut count) }.ok()?;
                match next {
                    [Some(object)] => found.push(object),
                    [None] => return Ok(found),
                }
            }
        }

        fn property(object: &IWbemClassObject, name: PCWSTR) -> Result<VARIANT> {
            let mut value = VARIANT::default();
            // SAFETY: `name` is a static text, `value` an empty variant that frees its content.
            unsafe { object.Get(name, 0, &mut value, None, None) }?;
            Ok(value)
        }
    }

    /// Monitors that understand DDC/CI.
    mod external {
        use std::mem::transmute;
        use std::sync::LazyLock;
        use windows::core::{s, w, BOOL};
        use windows::Win32::Devices::Display::{MC_VCP_CODE_TYPE, PHYSICAL_MONITOR};
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::Graphics::Gdi::HMONITOR;
        use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

        /// Number of the brightness in the standard for monitor commands.
        const LUMINANCE: u8 = 0x10;

        type Count = unsafe extern "system" fn(HMONITOR, *mut u32) -> BOOL;
        type Open = unsafe extern "system" fn(HMONITOR, u32, *mut PHYSICAL_MONITOR) -> BOOL;
        type Close = unsafe extern "system" fn(HANDLE) -> BOOL;
        type Get = unsafe extern "system" fn(HANDLE, u8, *mut MC_VCP_CODE_TYPE, *mut u32, *mut u32) -> i32;
        type Set = unsafe extern "system" fn(HANDLE, u8, u32) -> i32;

        struct Library {
            count: Count,
            open: Open,
            close: Close,
            get: Get,
            set: Set,
        }

        /// Not linked, because some editions of Windows come without this library and would then
        /// refuse to start the app.
        static LIBRARY: LazyLock<Option<Library>> = LazyLock::new(|| {
            type Any = unsafe extern "system" fn() -> isize;
            // SAFETY: loaded only from System32 and never unloaded. The types follow the
            // declarations in `physicalmonitorenumerationapi.h` and `lowlevelmonitorconfigurationapi.h`.
            unsafe {
                let library = LoadLibraryExW(w!("dxva2.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
                let find = |name| GetProcAddress(library, name);
                Some(Library {
                    count: transmute::<Any, Count>(find(s!("GetNumberOfPhysicalMonitorsFromHMONITOR"))?),
                    open: transmute::<Any, Open>(find(s!("GetPhysicalMonitorsFromHMONITOR"))?),
                    close: transmute::<Any, Close>(find(s!("DestroyPhysicalMonitor"))?),
                    get: transmute::<Any, Get>(find(s!("GetVCPFeatureAndVCPFeatureReply"))?),
                    set: transmute::<Any, Set>(find(s!("SetVCPFeature"))?),
                })
            }
        });

        pub struct Monitor {
            handle: HANDLE,
            library: &'static Library,
        }

        /// Opens the devices behind these HMONITORs, in the same order every time.
        pub fn monitors(handles: &[isize]) -> Vec<Monitor> {
            let Some(library) = &*LIBRARY else { return Vec::new() };
            let mut list = Vec::new();
            for handle in handles {
                let handle = HMONITOR(*handle as *mut _);
                let mut count = 0;
                // SAFETY: the pointer is valid, the function accepts any handle.
                if !unsafe { (library.count)(handle, &mut count) }.as_bool() {
                    continue;
                }
                let mut devices = vec![PHYSICAL_MONITOR::default(); count.min(16) as usize];
                // SAFETY: the count is the length of the buffer.
                if unsafe { (library.open)(handle, devices.len() as u32, devices.as_mut_ptr()) }.as_bool() {
                    list.extend(devices.iter().map(|device| Monitor {
                        // The structure is packed, so the handle is copied.
                        handle: { device.hPhysicalMonitor },
                        library,
                    }));
                }
            }
            list
        }

        impl Monitor {
            /// Current and highest value. The line is not reliable, so it gets a second chance.
            pub fn brightness(&self) -> Option<(u32, u32)> {
                (0..2).find_map(|_| {
                    let (mut kind, mut value, mut highest) = (MC_VCP_CODE_TYPE::default(), 0, 0);
                    // SAFETY: the handle is open until `drop`, the pointers are valid.
                    let ok = unsafe { (self.library.get)(self.handle, LUMINANCE, &mut kind, &mut value, &mut highest) };
                    (ok != 0 && highest > 0).then_some((value, highest))
                })
            }

            pub fn set(&self, value: u32) -> bool {
                // SAFETY: the handle is open until `drop`.
                (0..2).any(|_| unsafe { (self.library.set)(self.handle, LUMINANCE, value) } != 0)
            }
        }

        impl Drop for Monitor {
            fn drop(&mut self) {
                // SAFETY: opened in `monitors` and not used afterwards.
                let _ = unsafe { (self.library.close)(self.handle) };
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn values_become_a_share() {
            assert_eq!(share(50, 100), 0.5);
            assert_eq!(share(255, 200), 1.0, "a value above the maximum");
            assert_eq!(share(0, 100), 0.0);
        }

        #[test]
        fn asking_again_does_not_pile_up() {
            let busy = lock(&SCREENS);
            let started = Instant::now();
            state();
            assert!(
                started.elapsed() < PATIENCE,
                "somebody else is asking, so the known value is returned at once"
            );
            drop(busy);
        }
    }
}

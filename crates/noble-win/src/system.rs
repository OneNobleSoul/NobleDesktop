//! Facts about Windows and other processes the shell needs.

/// Build number of Windows, for example 26100 for Windows 11 24H2. 0 on other systems.
pub fn os_build() -> u32 {
    imp::os_build().unwrap_or(0)
}

/// A graphics card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Gpu {
    pub name: String,
    /// Version of its driver, empty when Windows does not tell.
    pub driver: String,
}

/// The graphics cards, also those without a monitor. Several of the same kind count once.
pub fn gpus() -> Vec<Gpu> {
    imp::gpus()
}

/// Name the current user signs in with, or empty.
pub fn user_name() -> String {
    imp::user_name().unwrap_or_default()
}

/// Name of this PC, or empty.
pub fn computer_name() -> String {
    imp::computer_name().unwrap_or_default()
}

/// Blocks until the process has ended. Returns at once when there is no such process.
pub fn wait_for_exit(pid: u32) {
    imp::wait_for_exit(pid);
}

/// Runs long work on this thread without getting in the way of other programs, neither on the
/// processor nor on the disk.
pub fn quietly<T>(work: impl FnOnce() -> T) -> T {
    imp::set_quiet(true);
    let result = work();
    imp::set_quiet(false);
    result
}

#[cfg(windows)]
mod imp {
    use super::Gpu;
    use windows::core::{Owned, PWSTR};
    use windows::Win32::Graphics::Gdi::{EnumDisplayDevicesW, DISPLAY_DEVICEW};
    use windows::Win32::System::SystemInformation::{ComputerNamePhysicalDnsHostname, GetComputerNameExW};
    use windows::Win32::System::Threading::{
        GetCurrentThread, OpenProcess, SetThreadPriority, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE, THREAD_MODE_BACKGROUND_BEGIN,
        THREAD_MODE_BACKGROUND_END,
    };
    use windows::Win32::System::WindowsProgramming::GetUserNameW;

    /// Longest name of a user, with the zero at the end.
    const MAX_USER_NAME: usize = 257;

    pub fn set_quiet(on: bool) {
        let mode = if on {
            THREAD_MODE_BACKGROUND_BEGIN
        } else {
            THREAD_MODE_BACKGROUND_END
        };
        // SAFETY: the handle of the own thread is always valid. If it fails the work runs as usual.
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), mode) };
    }

    /// `GetVersionEx` lies to programs without a matching manifest, the registry does not.
    pub fn os_build() -> Option<u32> {
        let key = windows_registry::LOCAL_MACHINE
            .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
            .ok()?;
        key.get_string("CurrentBuildNumber").ok()?.parse().ok()
    }

    pub fn gpus() -> Vec<Gpu> {
        let drivers = drivers();
        let mut gpus: Vec<Gpu> = Vec::new();
        for index in 0.. {
            let mut device = DISPLAY_DEVICEW {
                cb: size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // SAFETY: `device` is valid for the call and `cb` holds its size.
            if !unsafe { EnumDisplayDevicesW(None, index, &mut device, 0) }.as_bool() {
                break;
            }
            let name = text(&device.DeviceString);
            // Each output of a card comes as a device of its own.
            if !name.is_empty() && gpus.iter().all(|gpu| gpu.name != name) {
                let driver = drivers.iter().find(|driver| driver.name == name);
                let driver = driver.map(|driver| driver.driver.clone()).unwrap_or_default();
                gpus.push(Gpu { name, driver });
            }
        }
        gpus
    }

    /// Everything the device manager lists as a graphics card, also those that are gone.
    fn drivers() -> Vec<Gpu> {
        const CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
        let Ok(class) = windows_registry::LOCAL_MACHINE.open(CLASS) else {
            return Vec::new();
        };
        let Ok(names) = class.keys() else { return Vec::new() };
        let read = |name: String| {
            let key = class.open(name).ok()?;
            Some(Gpu {
                name: key.get_string("DriverDesc").ok()?,
                driver: key.get_string("DriverVersion").ok()?,
            })
        };
        names.filter_map(read).collect()
    }

    pub fn user_name() -> Option<String> {
        let mut buffer = [0u16; MAX_USER_NAME];
        let mut length = buffer.len() as u32;
        // SAFETY: the buffer is valid for the call and `length` holds its size.
        unsafe { GetUserNameW(Some(PWSTR(buffer.as_mut_ptr())), &mut length) }.ok()?;
        Some(text(&buffer))
    }

    /// The whole name. The one for old networks ends after 15 characters.
    pub fn computer_name() -> Option<String> {
        let mut buffer = [0u16; 256];
        let mut length = buffer.len() as u32;
        // SAFETY: the buffer is valid for the call and `length` holds its size.
        unsafe { GetComputerNameExW(ComputerNamePhysicalDnsHostname, Some(PWSTR(buffer.as_mut_ptr())), &mut length) }.ok()?;
        Some(text(&buffer))
    }

    fn text(wide: &[u16]) -> String {
        let end = wide.iter().position(|unit| *unit == 0).unwrap_or(wide.len());
        String::from_utf16_lossy(&wide[..end])
    }

    pub fn wait_for_exit(pid: u32) {
        // SAFETY: the handle is valid until `Owned` closes it at the end of the function.
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                let process = Owned::new(process);
                WaitForSingleObject(*process, INFINITE);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Gpu;

    pub fn os_build() -> Option<u32> {
        None
    }

    pub fn gpus() -> Vec<Gpu> {
        Vec::new()
    }

    pub fn user_name() -> Option<String> {
        std::env::var("USER").ok()
    }

    pub fn computer_name() -> Option<String> {
        None
    }

    pub fn wait_for_exit(_pid: u32) {}

    pub fn set_quiet(_on: bool) {}
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn knows_the_build() {
        assert!(os_build() > 7000);
    }

    #[test]
    fn knows_who_is_there() {
        // A program may set the variables to anything, but the test was started by Windows.
        assert_eq!(user_name().to_lowercase(), std::env::var("USERNAME").unwrap().to_lowercase());
        let short = std::env::var("COMPUTERNAME").unwrap().to_lowercase();
        assert!(computer_name().to_lowercase().starts_with(&short), "{short}");
    }

    #[test]
    #[ignore = "depends on the graphics card of the PC"]
    fn reads_the_real_graphics_cards() {
        let gpus = gpus();
        println!("{gpus:?}");
        assert!(!gpus.is_empty());
        for (at, gpu) in gpus.iter().enumerate() {
            assert!(!gpu.name.contains('\0') && gpus[..at].iter().all(|other| other.name != gpu.name));
            // Numbers with dots, or nothing.
            assert!(gpu.driver.bytes().all(|b| b.is_ascii_digit() || b == b'.'), "{gpu:?}");
        }
    }

    #[test]
    fn waits_for_a_process() {
        let mut child = std::process::Command::new("cmd").args(["/c", "exit"]).spawn().unwrap();
        let pid = child.id();
        wait_for_exit(pid);
        assert!(child.try_wait().unwrap().is_some());
        wait_for_exit(u32::MAX - 3);
    }
}

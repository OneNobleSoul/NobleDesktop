//! Other processes: their names, starting them, and asking them to close.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Programs the desktop or the session depends on. They are never asked to close.
const CRITICAL: &[&str] = &[
    "applicationframehost.exe",
    "conhost.exe",
    "csrss.exe",
    "ctfmon.exe",
    "dwm.exe",
    "explorer.exe",
    "fontdrvhost.exe",
    "lockapp.exe",
    "logonui.exe",
    "lsass.exe",
    "msmpeng.exe",
    "nobledesktop.exe",
    "registry",
    "runtimebroker.exe",
    "searchhost.exe",
    "securityhealthsystray.exe",
    "services.exe",
    "shellexperiencehost.exe",
    "shellhost.exe",
    "sihost.exe",
    "smss.exe",
    "startmenuexperiencehost.exe",
    "svchost.exe",
    "system",
    "taskhostw.exe",
    "taskmgr.exe",
    "textinputhost.exe",
    "userinit.exe",
    "wininit.exe",
    "winlogon.exe",
];

/// Asks the programs in `names` to close, like a click on the X of each window. They can
/// still ask to save or refuse. `names` are file names with or without `.exe`.
/// Returns how many processes were asked.
pub fn close_politely(names: &[String]) -> usize {
    let names: Vec<String> = names.iter().filter_map(|name| closable_name(name)).collect();
    if names.is_empty() {
        return 0;
    }
    imp::close_politely(&names)
}

/// File names of all running programs in lower case, see [`by_id`].
pub fn running() -> HashSet<String> {
    by_id().into_values().collect()
}

/// The same by process id. Reads only the list of Windows and opens none of them, so a program with a
/// protection against cheats has nothing to object to.
pub fn by_id() -> HashMap<u32, String> {
    imp::by_id()
}

/// Full path of a running program. `None` when it is gone or protected.
pub fn exe_path(pid: u32) -> Option<PathBuf> {
    imp::exe_path(pid)
}

/// Id of an app from the store, as the start menu has it behind `shell:AppsFolder\\`.
/// `None` for classic programs.
pub fn app_id(pid: u32) -> Option<String> {
    imp::app_id(pid)
}

/// Product name a program states about itself, for example `Google Chrome` for `chrome.exe`.
pub fn friendly_name(exe: &Path) -> Option<String> {
    imp::friendly_name(exe)
}

/// Lower case file name with extension. `None` for paths, wildcards and critical programs.
fn closable_name(name: &str) -> Option<String> {
    let mut name = name.trim().to_lowercase();
    if name.is_empty() || name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|', '\0']) {
        return None;
    }
    if CRITICAL.contains(&name.as_str()) {
        return None;
    }
    if !name.ends_with(".exe") {
        name.push_str(".exe");
    }
    (!CRITICAL.contains(&name.as_str())).then_some(name)
}

/// Quotes an argument so that the started program reads back exactly the same text.
/// Backslashes are only special in front of a quote, which is why they are counted.
#[cfg(any(windows, test))]
pub(crate) fn quote_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '\n', '\x0b', '"']) {
        return arg.to_owned();
    }
    let mut quoted = String::from('"');
    let mut backslashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                quoted.push_str(&"\\".repeat(backslashes + 1));
                backslashes = 0;
            }
            _ => backslashes = 0,
        }
        quoted.push(c);
    }
    quoted.push_str(&"\\".repeat(backslashes));
    quoted.push('"');
    quoted
}

/// Makes text from files of other vendors safe to show: one line, no control characters.
#[cfg(any(windows, test))]
pub(crate) fn display_text(text: &str) -> String {
    const MAX_CHARS: usize = 200;
    let text: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_CHARS).collect();
    text.trim().to_owned()
}

#[cfg(windows)]
pub(crate) use imp::shell_start;

#[cfg(windows)]
mod imp {
    use super::display_text;
    use crate::audio::ComGuard;
    use crate::folders::system_dir;
    use crate::{Result, WinError};
    use std::collections::{HashMap, HashSet};
    use std::ffi::{c_void, OsString};
    use std::os::windows::ffi::OsStringExt;
    use std::path::{Path, PathBuf};
    use windows::core::{w, Owned, BOOL, HSTRING, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{ERROR_CANCELLED, HANDLE, HWND, LPARAM, WPARAM};
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    use windows::Win32::Storage::Packaging::Appx::{GetApplicationUserModelId, APPLICATION_USER_MODEL_ID_MAX_LENGTH};
    use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindow, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, GW_OWNER, SHOW_WINDOW_CMD, WM_CLOSE,
    };

    pub fn close_politely(names: &[String]) -> usize {
        let own = std::process::id();
        let running = by_id();
        let mut asked = HashSet::new();
        for window in top_level_windows() {
            let pid = process_of(window);
            let is_named = running.get(&pid).is_some_and(|name| names.contains(name));
            if pid == 0 || pid == own || !is_named || !is_main_window(window) {
                continue;
            }
            // Posted, not sent: a hung program must not block us.
            // SAFETY: a window that is gone by now only makes the call fail.
            if unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok() {
                asked.insert(pid);
            }
        }
        asked.len()
    }

    pub fn by_id() -> HashMap<u32, String> {
        let mut names = HashMap::new();
        // SAFETY: the handle is closed by the guard, the entry carries its size and outlives the calls.
        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return names;
            };
            let snapshot = Owned::new(snapshot);
            let mut entry = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut next = Process32FirstW(*snapshot, &mut entry);
            while next.is_ok() {
                let name = &entry.szExeFile;
                let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
                names.insert(entry.th32ProcessID, String::from_utf16_lossy(&name[..end]).to_lowercase());
                next = Process32NextW(*snapshot, &mut entry);
            }
        }
        names
    }

    /// Hidden helper windows and dialogs are left alone. The main window closes them.
    fn is_main_window(window: HWND) -> bool {
        // SAFETY: both functions accept any handle value.
        unsafe { IsWindowVisible(window).as_bool() && GetWindow(window, GW_OWNER).is_err() }
    }

    fn process_of(window: HWND) -> u32 {
        let mut pid = 0;
        // SAFETY: accepts any handle value and leaves 0 for a window that is gone.
        unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
        pid
    }

    fn top_level_windows() -> Vec<HWND> {
        unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
            // SAFETY: `list` is the vector below, which outlives EnumWindows.
            unsafe { &mut *(list.0 as *mut Vec<HWND>) }.push(window);
            true.into()
        }
        let mut windows: Vec<HWND> = Vec::new();
        // SAFETY: the callback runs only during this call. If it fails the list is shorter.
        let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut windows as isize)) };
        windows
    }

    pub fn exe_path(pid: u32) -> Option<PathBuf> {
        let mut buffer = vec![0; 32_768];
        let mut length = buffer.len() as u32;
        // SAFETY: the handle is closed by the guard, `length` is the size of the buffer.
        unsafe {
            let process = Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
            QueryFullProcessImageNameW(*process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length).ok()?;
        }
        Some(OsString::from_wide(&buffer[..length as usize]).into())
    }

    pub fn app_id(pid: u32) -> Option<String> {
        let mut buffer = [0; APPLICATION_USER_MODEL_ID_MAX_LENGTH as usize + 1];
        let mut length = buffer.len() as u32;
        // SAFETY: the handle is closed by the guard, `length` is the size of the buffer.
        unsafe {
            let process = Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
            GetApplicationUserModelId(*process, &mut length, Some(PWSTR(buffer.as_mut_ptr())))
                .ok()
                .ok()?;
        }
        // The length includes the final zero.
        String::from_utf16(&buffer[..(length as usize).checked_sub(1)?]).ok()
    }

    pub fn friendly_name(exe: &Path) -> Option<String> {
        let block = version_block(exe)?;
        // Language and code page of the first translation.
        let translation = query(&block, r"\VarFileInfo\Translation")?;
        let [a, b, c, d] = *translation.first_chunk::<4>()?;
        let (language, code_page) = (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]));
        let description = query(&block, &format!(r"\StringFileInfo\{language:04x}{code_page:04x}\FileDescription"))?;
        let wide: Vec<u16> = description
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .take_while(|c| *c != 0)
            .collect();
        Some(display_text(&String::from_utf16_lossy(&wide))).filter(|name| !name.is_empty())
    }

    fn version_block(exe: &Path) -> Option<Vec<u8>> {
        let exe = HSTRING::from(exe.as_os_str());
        // SAFETY: the buffer has exactly the size that is passed.
        unsafe {
            let size = GetFileVersionInfoSizeW(&exe, None);
            let mut block = vec![0; size as usize];
            GetFileVersionInfoW(&exe, None, size, block.as_mut_ptr().cast()).ok()?;
            Some(block)
        }
    }

    /// Bytes of one entry of a version block. The file comes from another vendor, so the
    /// returned range is checked against the block.
    fn query<'a>(block: &'a [u8], entry: &str) -> Option<&'a [u8]> {
        let mut data: *mut c_void = std::ptr::null_mut();
        let mut length = 0;
        // SAFETY: `block` came from GetFileVersionInfoW and outlives the returned pointer.
        let found = unsafe { VerQueryValueW(block.as_ptr().cast(), &HSTRING::from(entry), &mut data, &mut length) };
        if !found.as_bool() || data.is_null() {
            return None;
        }
        let start = (data as usize).checked_sub(block.as_ptr() as usize)?;
        // Strings count characters, binary entries count bytes.
        let bytes = if entry.starts_with(r"\StringFileInfo") {
            length as usize * 2
        } else {
            length as usize
        };
        block.get(start..start.checked_add(bytes)?)
    }

    /// Starts a program the way the Explorer does, including the prompt for administrator rights
    /// when the program needs them. `args` is passed on unchanged. The returned handle is
    /// empty when Windows handed the start over to a running process.
    pub(crate) fn shell_start(program: &Path, args: &str, as_admin: bool, show: SHOW_WINDOW_CMD) -> Result<Owned<HANDLE>> {
        let _com = ComGuard::new(COINIT_APARTMENTTHREADED)?;
        let file = HSTRING::from(program.as_os_str());
        let parameters = HSTRING::from(args);
        // Never our own working directory, a DLL there could be picked up. The user can write to most
        // folders of programs, so one with administrator rights starts in System32.
        let directory = if as_admin {
            system_dir()?
        } else {
            program.parent().unwrap_or(program).to_owned()
        };
        let directory = HSTRING::from(directory.as_os_str());
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            lpVerb: if as_admin { w!("runas") } else { PCWSTR::null() },
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(parameters.as_ptr()),
            lpDirectory: PCWSTR(directory.as_ptr()),
            nShow: show.0,
            ..Default::default()
        };
        // SAFETY: cbSize is set and all strings outlive the call.
        unsafe { ShellExecuteExW(&mut info) }.map_err(|e| {
            if e.code() == ERROR_CANCELLED.to_hresult() {
                WinError::Cancelled
            } else {
                WinError::api("starting the program")(e)
            }
        })?;
        // SAFETY: SEE_MASK_NOCLOSEPROCESS hands the process handle over to us.
        Ok(unsafe { Owned::new(info.hProcess) })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::process::Command;
        use std::time::{Duration, Instant};
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DispatchMessageW, IsWindow, PeekMessageW, MSG, PM_REMOVE, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
        };

        /// Set for the helper program, so that it does not wait in a run of all ignored tests.
        const HELPER: &str = "NOBLE_HELPER_WINDOW";

        #[test]
        fn classic_programs_have_no_app_id() {
            assert_eq!(app_id(std::process::id()), None);
            assert_eq!(app_id(0), None);
        }

        #[test]
        fn knows_its_own_path() {
            assert_eq!(exe_path(std::process::id()).unwrap(), std::env::current_exe().unwrap());
            assert_eq!(exe_path(u32::MAX - 3), None);
        }

        #[test]
        fn reads_the_product_name() {
            let name = friendly_name(&crate::folders::system_dir().unwrap().join("kernel32.dll")).unwrap();
            assert!(name.contains("DLL"), "{name}");
            assert_eq!(friendly_name(&std::env::current_exe().unwrap()), None);
            assert_eq!(friendly_name(Path::new(r"C:\missing.exe")), None);
        }

        /// Program for the test below. Shows a window until it is asked to close.
        #[test]
        #[ignore = "started by closes_a_program_by_name"]
        fn helper_window() {
            if std::env::var_os(HELPER).is_none() {
                return;
            }
            // SAFETY: plain window of a system class, used only on this thread.
            unsafe {
                let style = WS_OVERLAPPEDWINDOW | WS_VISIBLE;
                let window = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("STATIC"),
                    w!("noble"),
                    style,
                    0,
                    0,
                    200,
                    100,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap();
                let start = Instant::now();
                while IsWindow(Some(window)).as_bool() {
                    assert!(start.elapsed() < Duration::from_secs(30), "nobody closed the window");
                    let mut message = MSG::default();
                    while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&message);
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        }

        #[test]
        fn closes_a_program_by_name() {
            let name = format!("noble-close-test-{}", std::process::id());
            let copy = std::env::temp_dir().join(format!("{name}.exe"));
            std::fs::copy(std::env::current_exe().unwrap(), &copy).unwrap();
            let mut child = Command::new(&copy)
                .args(["--ignored", "--exact", "processes::imp::tests::helper_window"])
                .env(HELPER, "1")
                .spawn()
                .unwrap();

            let start = Instant::now();
            let mut asked = 0;
            while asked == 0 && start.elapsed() < Duration::from_secs(20) {
                asked = super::super::close_politely(&[name.to_uppercase()]);
                std::thread::sleep(Duration::from_millis(50));
            }
            let status = child.wait().unwrap();
            let _ = std::fs::remove_file(&copy);
            assert_eq!(asked, 1);
            assert!(status.success());
        }

        #[test]
        fn starting_a_missing_program_fails() {
            let missing = crate::folders::temp().join("noble-missing.exe");
            assert!(shell_start(&missing, "", false, SHOW_WINDOW_CMD(0)).is_err());
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};

    pub fn by_id() -> HashMap<u32, String> {
        HashMap::new()
    }

    pub fn close_politely(_names: &[String]) -> usize {
        0
    }

    pub fn exe_path(_pid: u32) -> Option<PathBuf> {
        None
    }

    pub fn app_id(_pid: u32) -> Option<String> {
        None
    }

    pub fn friendly_name(_exe: &Path) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_programs_are_never_closed() {
        for name in CRITICAL {
            assert_eq!(closable_name(name), None);
            assert_eq!(closable_name(&format!(" {} ", name.to_uppercase())), None);
            assert_eq!(closable_name(name.trim_end_matches(".exe")), None);
        }
        assert_eq!(close_politely(&["explorer".into(), "csrss.exe".into()]), 0);
    }

    #[test]
    #[cfg(windows)]
    fn the_running_programs_include_this_one() {
        let own = std::env::current_exe().unwrap();
        let own = own.file_name().unwrap().to_str().unwrap().to_lowercase();
        let running = running();
        assert!(running.contains(&own), "{own} in {running:?}");
        assert_eq!(by_id().get(&std::process::id()), Some(&own));
    }

    #[test]
    fn names_are_normalised() {
        assert_eq!(closable_name("Discord").as_deref(), Some("discord.exe"));
        assert_eq!(closable_name(" Steam.EXE ").as_deref(), Some("steam.exe"));
        for bad in ["", "  ", "*", r"C:\Windows\notepad.exe", "a/b", "a?b"] {
            assert_eq!(closable_name(bad), None, "{bad}");
        }
    }

    #[test]
    fn arguments_are_quoted_only_when_needed() {
        assert_eq!(quote_arg("--hidden"), "--hidden");
        assert_eq!(quote_arg(r"C:\a\"), r"C:\a\");
        assert_eq!(quote_arg(""), r#""""#);
        assert_eq!(quote_arg("a b"), r#""a b""#);
        assert_eq!(quote_arg(r"C:\a b\"), r#""C:\a b\\""#);
        assert_eq!(quote_arg(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(quote_arg(r#"a\"b"#), r#""a\\\"b""#);
    }

    /// The parser of Windows is the reference for the quoting rules.
    #[cfg(windows)]
    #[test]
    fn windows_reads_quoted_arguments_back() {
        use windows::core::{Owned, HSTRING};
        use windows::Win32::{Foundation::HLOCAL, UI::Shell::CommandLineToArgvW};
        let args = ["", "a", "a b", r"C:\a b\", r#"say "hi""#, r#"a\\"b\"#, "tab\there", "ä ö"];
        let line = std::iter::once("app.exe".to_owned())
            .chain(args.iter().map(|arg| quote_arg(arg)))
            .collect::<Vec<_>>()
            .join(" ");
        let mut count = 0;
        // SAFETY: the array has `count` valid strings and lives until the guard frees it.
        let parsed: Vec<String> = unsafe {
            let list = CommandLineToArgvW(&HSTRING::from(line), &mut count);
            let _free = Owned::new(HLOCAL(list.cast()));
            std::slice::from_raw_parts(list, count as usize)
                .iter()
                .map(|arg| arg.to_string().unwrap())
                .collect()
        };
        assert_eq!(parsed[1..], args);
    }

    #[test]
    fn foreign_text_is_cleaned() {
        assert_eq!(display_text(" Name\r\nVersion\0 "), "Name  Version");
        assert_eq!(display_text(&"x".repeat(1000)).len(), 200);
    }
}

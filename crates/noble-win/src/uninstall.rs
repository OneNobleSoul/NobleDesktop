//! Installed desktop programs, and starting their own uninstallers.
//!
//! The UI only ever sees ids. The command is read from the registry at the moment it runs,
//! so nothing that reaches the UI can be turned into a command.

use crate::Result;
use serde::Serialize;

/// Mirror of `InstalledApp` in `types.ts`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    /// Size the installer reported, 0 when unknown.
    pub bytes: u64,
    /// `YYYY-MM-DD`, empty when unknown.
    pub installed_at: String,
    /// Program with the icon, empty when unknown.
    pub exe: String,
    /// Runtimes and drivers other programs need. Removing them is rarely a good idea.
    pub system: bool,
}

/// Programs that can be removed, sorted by name. Updates and hidden parts are left out.
pub fn installed_apps() -> Vec<InstalledApp> {
    let mut apps = imp::installed_apps();
    apps.sort_by_cached_key(|app| (app.name.to_lowercase(), app.id.clone()));
    apps
}

/// Starts the uninstaller of an app from [`installed_apps`]. It shows its own window and may
/// ask for administrator rights. This returns as soon as it runs.
pub fn uninstall(id: &str) -> Result<()> {
    imp::uninstall(id)
}

/// Installers write `YYYYMMDD`. Some write the date in the format of their country, which
/// nobody can read reliably.
#[cfg(any(windows, test))]
fn iso_date(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.len() != 8 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (year, month, day) = (&raw[..4], &raw[4..6], &raw[6..]);
    let plausible = ("1990".."2200").contains(&year) && ("01"..="12").contains(&month) && ("01"..="31").contains(&day);
    plausible.then(|| format!("{year}-{month}-{day}"))
}

/// Shared parts of other programs. Windows has no flag for them, so this goes by the name.
#[cfg(any(windows, test))]
fn is_system_part(name: &str, publisher: &str) -> bool {
    const PARTS: [&str; 9] = [
        "redistributable",
        "runtime",
        ".net framework",
        ".net host",
        "windows sdk",
        "windows software development kit",
        "update health tools",
        "driver",
        "chipset",
    ];
    const VENDORS: [&str; 7] = [
        "microsoft",
        "nvidia",
        "advanced micro devices",
        "amd",
        "intel",
        "realtek",
        "qualcomm",
    ];
    let (name, publisher) = (name.to_lowercase(), publisher.to_lowercase());
    VENDORS.iter().any(|vendor| publisher.starts_with(vendor)) && PARTS.iter().any(|part| name.contains(part))
}

/// Path of the program from a `DisplayIcon` value like `"C:\App\app.exe",0`.
#[cfg(any(windows, test))]
fn icon_exe(icon: &str) -> Option<&str> {
    let icon = icon.trim();
    let path = match icon.rsplit_once(',') {
        Some((path, index)) if index.trim().parse::<i32>().is_ok() => path,
        _ => icon,
    };
    let path = path.trim().trim_matches('"');
    (is_full_path(path) && has_extension(path, &["exe"])).then_some(path)
}

/// `C:\...` or `\\server\...`. Everything else depends on the working directory.
#[cfg(any(windows, test))]
fn is_full_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    let drive = bytes.len() > 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/');
    drive || path.starts_with(r"\\")
}

#[cfg(any(windows, test))]
fn has_extension(path: &str, extensions: &[&str]) -> bool {
    let name = path.rsplit(['\\', '/']).next().unwrap_or_default();
    name.rsplit_once('.')
        .is_some_and(|(stem, found)| !stem.is_empty() && extensions.iter().any(|ext| found.eq_ignore_ascii_case(ext)))
}

/// `{8-4-4-4-12}` with hexadecimal digits, the id of a Windows Installer package.
#[cfg(any(windows, test))]
fn is_product_code(text: &str) -> bool {
    let Some(inner) = text.strip_prefix('{').and_then(|rest| rest.strip_suffix('}')) else {
        return false;
    };
    let groups: Vec<&str> = inner.split('-').collect();
    groups.iter().map(|group| group.len()).eq([8, 4, 4, 4, 12]) && groups.concat().bytes().all(|b| b.is_ascii_hexdigit())
}

/// A program with full path and its arguments. The arguments stay one untouched text,
/// because uninstallers and `rundll32` parse their command line in their own ways.
#[cfg(any(windows, test))]
#[derive(Debug, PartialEq)]
struct Launch {
    program: String,
    args: String,
}

/// What the parser needs to know about the disk. Handed in, so it can be tested without Windows.
#[cfg(any(windows, test))]
struct Lookup<'a> {
    /// `C:\Windows\System32` and `C:\Windows`, for commands without a path.
    system_dirs: &'a [String],
    is_file: &'a dyn Fn(&str) -> bool,
}

#[cfg(any(windows, test))]
impl Lookup<'_> {
    /// Full path of the program `name` stands for. Names without a path are only searched in
    /// the folders of Windows, never in `PATH` or the working directory.
    fn program(&self, name: &str) -> Option<String> {
        const PROGRAMS: [&str; 4] = ["exe", "com", "bat", "cmd"];
        let name = name.trim();
        if is_full_path(name) {
            let path = name.replace('/', "\\");
            return (has_extension(&path, &PROGRAMS) && (self.is_file)(&path)).then_some(path);
        }
        if name.is_empty() || name.contains(['\\', '/', ':', '"']) {
            return None;
        }
        let name = if name.contains('.') {
            name.to_owned()
        } else {
            format!("{name}.exe")
        };
        if !has_extension(&name, &PROGRAMS) {
            return None;
        }
        self.system_dirs
            .iter()
            .map(|dir| format!("{dir}\\{name}"))
            .find(|path| (self.is_file)(path))
    }
}

/// Splits an `UninstallString` into program and arguments.
///
/// Many installers forget the quotes around `C:\Program Files\...`. Windows would then try
/// `C:\Program.exe` first, which is a known way to smuggle in a program. Here a path counts only
/// when it is written with its extension and the file exists.
#[cfg(any(windows, test))]
fn split_command(command: &str, lookup: &Lookup) -> Option<Launch> {
    let command = command.trim();
    if command.contains('\0') {
        return None;
    }
    let quoted = command.strip_prefix('"').and_then(|rest| rest.split_once('"'));
    let (program, args) = match quoted {
        Some((program, args)) => (lookup.program(program)?, args),
        None => {
            let command = command.trim_start_matches('"');
            let ends = command
                .match_indices([' ', '\t', '"', '/'])
                .map(|(index, _)| index)
                .chain([command.len()]);
            ends.map(|end| command.split_at(end))
                .find_map(|(name, args)| Some((lookup.program(name)?, args.trim_start_matches('"'))))?
        }
    };
    let args = msi_removal(&program, args).unwrap_or_else(|| args.trim().to_owned());
    Some(Launch { program, args })
}

/// Many packages register `msiexec /I{code}`, which opens the maintenance dialog.
/// `/x` with the same code removes the package.
#[cfg(any(windows, test))]
fn msi_removal(program: &str, args: &str) -> Option<String> {
    if !program.to_lowercase().ends_with(r"\msiexec.exe") {
        return None;
    }
    let start = args.find('{')?;
    let code = args.get(start..start + 38).filter(|code| is_product_code(code))?;
    let switch = args[..start].trim_end().trim_end_matches('"').trim_end().to_lowercase();
    ["/i", "-i", "/x", "-x", "/uninstall", "-uninstall"]
        .iter()
        .any(|known| switch.ends_with(known))
        .then(|| format!("/x {code}"))
}

#[cfg(windows)]
pub(crate) use imp::expand;

#[cfg(windows)]
mod imp {
    use super::{icon_exe, is_product_code, is_system_part, iso_date, split_command, InstalledApp, Launch, Lookup};
    use crate::folders::{system_dir, windows_dir};
    use crate::processes::{display_text, shell_start};
    use crate::{Result, WinError};
    use noble_core::CoreError;
    use std::path::Path;
    use windows::core::HSTRING;
    use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows_registry::{Key, CURRENT_USER, LOCAL_MACHINE};

    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    const KEY_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
    /// Longest name of a registry key.
    const MAX_KEY_NAME: usize = 255;

    /// One list of installed programs. The prefix makes ids unique across the lists.
    struct Source {
        prefix: &'static str,
        root: &'static Key,
        path: &'static str,
    }

    const SOURCES: [Source; 3] = [
        Source {
            prefix: "machine",
            root: LOCAL_MACHINE,
            path: KEY,
        },
        Source {
            prefix: "machine32",
            root: LOCAL_MACHINE,
            path: KEY_32,
        },
        Source {
            prefix: "user",
            root: CURRENT_USER,
            path: KEY,
        },
    ];

    impl Source {
        fn apps(&self) -> Vec<InstalledApp> {
            let Ok(list) = self.root.open(self.path) else { return Vec::new() };
            let Ok(names) = list.keys() else { return Vec::new() };
            names
                .filter_map(|name| describe(&list.open(&name).ok()?, format!("{}:{name}", self.prefix)))
                .collect()
        }
    }

    pub fn installed_apps() -> Vec<InstalledApp> {
        SOURCES.iter().flat_map(Source::apps).collect()
    }

    pub fn uninstall(id: &str) -> Result<()> {
        let launch = launch_for(id)?;
        shell_start(Path::new(&launch.program), &launch.args, false, SW_SHOWNORMAL)?;
        Ok(())
    }

    /// Reads the command of an app again. Only apps that are in the list can be removed.
    fn launch_for(id: &str) -> Result<Launch> {
        let not_found = || WinError::Core(CoreError::NotFound(id.to_owned()));
        let (prefix, name) = id.split_once(':').ok_or_else(not_found)?;
        // A backslash would open a key somewhere below the list.
        if name.is_empty() || name.len() > MAX_KEY_NAME * 3 || name.contains(['\\', '\0']) {
            return Err(not_found());
        }
        let source = SOURCES.iter().find(|source| source.prefix == prefix).ok_or_else(not_found)?;
        let key = source
            .root
            .open(source.path)
            .and_then(|list| list.open(name))
            .map_err(|_| not_found())?;
        describe(&key, id.to_owned()).ok_or_else(not_found)?;
        launch(&key, name).ok_or_else(|| WinError::Invalid("the uninstaller of this program is missing".into()))
    }

    fn launch(key: &Key, name: &str) -> Option<Launch> {
        let system = system_dir().ok()?.to_str()?.to_owned();
        if is_msi(key, name) {
            return Some(Launch {
                program: format!(r"{system}\msiexec.exe"),
                args: format!("/x {name}"),
            });
        }
        let windows = windows_dir().ok()?.to_str()?.to_owned();
        let lookup = Lookup {
            system_dirs: &[system, windows],
            is_file: &|path| Path::new(path).is_file(),
        };
        split_command(&expand(&text(key, "UninstallString")), &lookup)
    }

    fn is_msi(key: &Key, name: &str) -> bool {
        is_flag_set(key, "WindowsInstaller") && is_product_code(name)
    }

    /// `None` for entries Windows hides as well: parts of a program, updates, broken ones.
    fn describe(key: &Key, id: String) -> Option<InstalledApp> {
        let name = display_text(&text(key, "DisplayName"));
        let is_update = !text(key, "ParentKeyName").is_empty()
            || !text(key, "ParentDisplayName").is_empty()
            || ["update", "hotfix", "security update", "service pack"].contains(&text(key, "ReleaseType").to_lowercase().as_str());
        let has_command = !text(key, "UninstallString").trim().is_empty() || is_flag_set(key, "WindowsInstaller");
        if name.is_empty() || is_update || !has_command || is_flag_set(key, "SystemComponent") || is_flag_set(key, "NoRemove") {
            return None;
        }
        let publisher = display_text(&text(key, "Publisher"));
        let icon = expand(&text(key, "DisplayIcon"));
        Some(InstalledApp {
            system: is_system_part(&name, &publisher),
            version: display_text(&text(key, "DisplayVersion")),
            bytes: key.get_u64("EstimatedSize").unwrap_or(0).saturating_mul(1024),
            installed_at: iso_date(&text(key, "InstallDate")).unwrap_or_default(),
            exe: icon_exe(&icon).map(str::to_owned).unwrap_or_default(),
            id,
            name,
            publisher,
        })
    }

    fn text(key: &Key, name: &str) -> String {
        key.get_string(name).unwrap_or_default()
    }

    fn is_flag_set(key: &Key, name: &str) -> bool {
        key.get_u32(name).is_ok_and(|value| value != 0)
    }

    /// Replaces variables like `%ProgramFiles%`. Unknown ones stay as they are.
    pub(crate) fn expand(text: &str) -> String {
        const MAX_COMMAND: usize = 32_768;
        if !text.contains('%') {
            return text.to_owned();
        }
        let mut buffer = vec![0; MAX_COMMAND];
        // SAFETY: the source outlives the call and the buffer is passed with its length.
        let length = unsafe { ExpandEnvironmentStringsW(&HSTRING::from(text), Some(&mut buffer)) } as usize;
        // The length includes the terminating NUL. 0 is an error, more than the buffer is too long.
        if length == 0 || length > MAX_COMMAND {
            return text.to_owned();
        }
        String::from_utf16_lossy(&buffer[..length - 1])
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::time::{Duration, Instant};

        /// Entry in the list of the current user, removed afterwards.
        struct Entry {
            name: String,
            key: Key,
        }

        impl Entry {
            fn new(name: &str) -> Self {
                let name = format!("NobleDesktopTest-{name}-{}", std::process::id());
                let key = CURRENT_USER.create(format!("{KEY}\\{name}")).unwrap();
                key.set_string("DisplayName", &name).unwrap();
                Self { name, key }
            }

            fn id(&self) -> String {
                format!("user:{}", self.name)
            }

            fn listed(&self) -> Option<InstalledApp> {
                super::super::installed_apps().into_iter().find(|app| app.id == self.id())
            }
        }

        impl Drop for Entry {
            fn drop(&mut self) {
                let _ = CURRENT_USER.remove_tree(format!("{KEY}\\{}", self.name));
            }
        }

        #[test]
        fn lists_the_details_of_an_app() {
            let entry = Entry::new("details");
            assert_eq!(entry.listed(), None, "without a command it cannot be removed");
            entry.key.set_string("UninstallString", r"C:\App\unins.exe").unwrap();
            entry.key.set_string("Publisher", "Noble\r\nSoul").unwrap();
            entry.key.set_string("DisplayVersion", "1.2.3").unwrap();
            entry.key.set_u32("EstimatedSize", 2048).unwrap();
            entry.key.set_string("InstallDate", "20260214").unwrap();
            entry.key.set_expand_string("DisplayIcon", r#""%SystemRoot%\app.exe",0"#).unwrap();
            assert_eq!(
                entry.listed().unwrap(),
                InstalledApp {
                    id: entry.id(),
                    name: entry.name.clone(),
                    publisher: "Noble  Soul".into(),
                    version: "1.2.3".into(),
                    bytes: 2 * 1024 * 1024,
                    installed_at: "2026-02-14".into(),
                    exe: windows_dir().unwrap().join("app.exe").to_str().unwrap().into(),
                    system: false,
                }
            );
        }

        #[test]
        fn hidden_entries_can_neither_be_seen_nor_removed() {
            for (name, value) in [("SystemComponent", 1), ("NoRemove", 1)] {
                let entry = Entry::new(name);
                entry.key.set_string("UninstallString", "cmd.exe /c exit").unwrap();
                assert!(entry.listed().is_some());
                entry.key.set_u32(name, value).unwrap();
                assert_eq!(entry.listed(), None);
                assert!(uninstall(&entry.id()).is_err());
            }
            for (name, value) in [("ParentKeyName", "Office"), ("ReleaseType", "Security Update")] {
                let entry = Entry::new(name);
                entry.key.set_string("UninstallString", "cmd.exe /c exit").unwrap();
                entry.key.set_string(name, value).unwrap();
                assert_eq!(entry.listed(), None);
            }
        }

        #[test]
        fn windows_installer_packages_are_removed_by_code() {
            let entry = Entry::new("msi");
            entry.key.set_u32("WindowsInstaller", 1).unwrap();
            entry
                .key
                .set_string("UninstallString", "MsiExec.exe /I{AC76BA86-7AD7-1031-7B44-AC0F074E4100}")
                .unwrap();
            for launch in [
                launch_for(&entry.id()),
                launch(&entry.key, "{AC76BA86-7AD7-1031-7B44-AC0F074E4100}").ok_or(WinError::Unsupported),
            ] {
                let launch = launch.unwrap();
                assert!(
                    launch.program.to_lowercase().ends_with(r"\system32\msiexec.exe"),
                    "{}",
                    launch.program
                );
                assert_eq!(launch.args, "/x {AC76BA86-7AD7-1031-7B44-AC0F074E4100}");
            }
        }

        #[test]
        fn runs_the_command_from_the_registry() {
            let marker = crate::folders::temp().join(format!("noble uninstalled {}", std::process::id()));
            let entry = Entry::new("run");
            let command = format!(r#""%SystemRoot%\System32\cmd.exe" /c mkdir "{}""#, marker.display());
            entry.key.set_expand_string("UninstallString", command).unwrap();
            uninstall(&entry.id()).unwrap();
            let start = Instant::now();
            while !marker.exists() && start.elapsed() < Duration::from_secs(20) {
                std::thread::sleep(Duration::from_millis(50));
            }
            std::fs::remove_dir(&marker).expect("the command did not run");
        }

        #[test]
        fn ids_cannot_leave_the_list() {
            let entry = Entry::new("ids");
            entry.key.set_string("UninstallString", "cmd.exe /c exit").unwrap();
            assert!(launch_for(&entry.id()).is_ok());
            let deeper = format!(r"user:..\Uninstall\{}", entry.name);
            for bad in [
                "",
                "user:",
                "cmd.exe /c calc",
                "user:missing",
                "other:x",
                deeper.as_str(),
                "machine:a\0b",
                &"user:a".repeat(500),
            ] {
                assert!(matches!(uninstall(bad), Err(WinError::Core(CoreError::NotFound(_)))), "{bad}");
            }
        }

        #[test]
        fn a_missing_uninstaller_is_reported() {
            let entry = Entry::new("gone");
            entry
                .key
                .set_string("UninstallString", r"C:\Program Files\Gone\unins000.exe /SILENT")
                .unwrap();
            assert!(matches!(uninstall(&entry.id()), Err(WinError::Invalid(_))));
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::InstalledApp;
    use crate::{Result, WinError};

    pub fn installed_apps() -> Vec<InstalledApp> {
        Vec::new()
    }

    pub fn uninstall(_id: &str) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: [&str; 8] = [
        r"C:\Windows\System32\msiexec.exe",
        r"C:\Windows\System32\rundll32.exe",
        r"C:\Windows\unwise.exe",
        r"C:\Program.exe",
        r"C:\Program Files\My App\unins000.exe",
        r"C:\Program Files (x86)\InstallShield Installation Information\{AB}\setup.exe",
        r"C:\Tools\remove.cmd",
        r"\\server\share\setup.exe",
    ];

    fn split(command: &str) -> Option<(String, String)> {
        let system_dirs = [r"C:\Windows\System32".to_owned(), r"C:\Windows".to_owned()];
        let is_file = |path: &str| FILES.iter().any(|file| file.eq_ignore_ascii_case(path));
        split_command(
            command,
            &Lookup {
                system_dirs: &system_dirs,
                is_file: &is_file,
            },
        )
        .map(|launch| (launch.program, launch.args))
    }

    fn assert_split(command: &str, program: &str, args: &str) {
        assert_eq!(split(command), Some((program.to_owned(), args.to_owned())), "{command}");
    }

    #[test]
    fn quoted_programs() {
        assert_split(r#""C:\Program Files\My App\unins000.exe""#, FILES[4], "");
        assert_split(
            r#" "C:\Program Files\My App\unins000.exe"  /SILENT "/DIR=C:\a b" "#,
            FILES[4],
            r#"/SILENT "/DIR=C:\a b""#,
        );
        assert_split(r#""C:\Program Files\My App\unins000.exe"/S"#, FILES[4], "/S");
        assert_split(r#""C:/Program Files/My App/unins000.exe" /S"#, FILES[4], "/S");
        assert_split(r#""\\server\share\setup.exe" /u"#, FILES[7], "/u");
    }

    #[test]
    fn unquoted_programs_with_spaces() {
        assert_split(r"C:\Program Files\My App\unins000.exe", FILES[4], "");
        assert_split(
            r#"C:\Program Files\My App\unins000.exe /DIR="C:\a b""#,
            FILES[4],
            r#"/DIR="C:\a b""#,
        );
        assert_split(
            r"C:\Program Files (x86)\InstallShield Installation Information\{AB}\setup.exe -runfromtemp -l0x0407",
            FILES[5],
            "-runfromtemp -l0x0407",
        );
        assert_split(r"C:/Program Files/My App/unins000.exe /S", FILES[4], "/S");
        assert_split(r"C:\Tools\remove.cmd all", FILES[6], "all");
        // One quote is missing.
        assert_split(r#""C:\Program Files\My App\unins000.exe /S"#, FILES[4], "/S");
        assert_split(r#"C:\Program Files\My App\unins000.exe" /S"#, FILES[4], "/S");
    }

    /// `C:\Program.exe` exists in this test, but nobody wrote its name.
    #[test]
    fn a_planted_program_is_not_started() {
        assert_eq!(split(r"C:\Program Files\Gone\unins000.exe /S"), None);
        assert_eq!(split(r#""C:\Program" Files\Gone\unins000.exe"#), None);
    }

    #[test]
    fn commands_without_a_path_come_from_windows() {
        assert_split(
            r"rundll32.exe C:\Program Files\X\un.dll,Uninstall now",
            FILES[1],
            r"C:\Program Files\X\un.dll,Uninstall now",
        );
        assert_split(
            "RunDll32 dfshim.dll,ShArpMaintain app, Version=1",
            r"C:\Windows\System32\RunDll32.exe",
            "dfshim.dll,ShArpMaintain app, Version=1",
        );
        assert_split(r#""unwise.exe" /a"#, FILES[2], "/a");
        for unknown in [
            "setup.exe /u",
            r"App\setup.exe",
            "steam://uninstall/440",
            "readme.txt",
            "C:setup.exe",
        ] {
            assert_eq!(split(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn msi_commands_remove_the_package() {
        const CODE: &str = "{AC76BA86-7AD7-1031-7B44-AC0F074E4100}";
        let msiexec = r"C:\Windows\System32\MsiExec.exe";
        for command in [
            "MsiExec.exe /I{C}",
            "MsiExec.exe /X{C}",
            "MsiExec.exe /x {C}",
            "MsiExec.exe -i \"{C}\"",
            "MsiExec.exe/X{C}",
            "MsiExec /uninstall {C} /qn",
        ] {
            assert_split(&command.replace("{C}", CODE), msiexec, &format!("/x {CODE}"));
        }
        // Without a valid code the command stays as the installer wrote it.
        assert_split(r#"MsiExec.exe /x "C:\Setup\app.msi""#, msiexec, r#"/x "C:\Setup\app.msi""#);
        assert_split("MsiExec.exe /X{AC76}", msiexec, "/X{AC76}");
        assert_split("MsiExec.exe /X{ä", msiexec, "/X{ä");
        // Other programs may use the same letters for something else.
        assert_split(&format!("unwise.exe /I{CODE}"), FILES[2], &format!("/I{CODE}"));
    }

    #[test]
    fn broken_commands_are_refused() {
        for bad in [
            "",
            "   ",
            "\"",
            "\"\"",
            "\"\" /S",
            r"C:\",
            r"C:\Program Files\My App",
            "msiexec.exe /x\0",
        ] {
            assert_eq!(split(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn product_codes() {
        assert!(is_product_code("{AC76BA86-7AD7-1031-7B44-AC0F074E4100}"));
        for bad in [
            "",
            "{}",
            "AC76BA86-7AD7-1031-7B44-AC0F074E4100",
            "{AC76BA86-7AD7-1031-7B44-AC0F074E410}",
            "{AC76BA86-7AD7-1031-7B44-AC0F074E410G}",
            "{AC76BA867AD7-1031-7B44-AC0F-074E4100}",
        ] {
            assert!(!is_product_code(bad), "{bad}");
        }
    }

    #[test]
    fn icons_name_the_program() {
        assert_eq!(icon_exe(r"C:\App\app.exe"), Some(r"C:\App\app.exe"));
        assert_eq!(icon_exe(r#""C:\App\app.exe",0"#), Some(r"C:\App\app.exe"));
        assert_eq!(icon_exe(r"C:\App, Inc\app.EXE, -101"), Some(r"C:\App, Inc\app.EXE"));
        for other in ["", r"C:\App\app.ico", "app.exe", r"%Unknown%\app.exe", r"C:\Installer\{AB}\icon"] {
            assert_eq!(icon_exe(other), None, "{other}");
        }
    }

    #[test]
    fn dates_are_checked() {
        assert_eq!(iso_date("20260214").as_deref(), Some("2026-02-14"));
        for bad in ["", "2/14/2026", "20261314", "20260200", "00000000", "2026-2-1", "２０２６"] {
            assert_eq!(iso_date(bad), None, "{bad}");
        }
    }

    #[test]
    fn runtimes_are_marked() {
        assert!(is_system_part(
            "Microsoft Visual C++ 2022 Redistributable (x64)",
            "Microsoft Corporation"
        ));
        assert!(is_system_part("Microsoft Edge WebView2 Runtime", "Microsoft Corporation"));
        assert!(is_system_part("NVIDIA Graphics Driver 580.10", "NVIDIA Corporation"));
        assert!(!is_system_part("Microsoft Visual Studio Code", "Microsoft Corporation"));
        assert!(!is_system_part("Driver San Francisco", "Ubisoft"));
        assert!(!is_system_part("7-Zip", "Igor Pavlov"));
    }
}

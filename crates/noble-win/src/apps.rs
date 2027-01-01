//! Installed apps: the list for the dock, their icons, and opening apps, files and links.
//!
//! Targets come from the UI and from settings files, so everything is checked before Windows
//! gets to see it. A target is either the path of an `.exe` or `.lnk` file or the id of a
//! start menu entry behind the prefix `shell:AppsFolder\`. Only [`launch_with`] takes start
//! parameters, for the workspaces, whose targets the user has seen.
//!
//! Explorer extensions and virus scanners take part in these calls. They can take seconds, so
//! do not call them from the UI thread.

use crate::{Result, WinError};
use serde::Serialize;
use std::ffi::OsStr;
use std::path::Path;

const APPS_FOLDER: &str = r"shell:AppsFolder\";
const MAX_LEN: usize = 2048;

/// What [`launch`] starts.
const PROGRAMS: &[&str] = &["exe", "lnk"];
/// Other file types that run code or install something when they are opened.
#[rustfmt::skip]
const SCRIPTS: &[&str] = &[
    "ade", "adp", "appref-ms", "application", "bat", "chm", "cmd", "com", "cpl", "diagcab", "gadget", "hta", "inf", "jar", "jnlp",
    "js", "jse", "library-ms", "msc", "msi", "msix", "msp", "mst", "pif", "ps1", "ps1xml", "psc1", "psm1", "py", "pyw", "reg",
    "scf", "scr", "sct", "search-ms", "settingcontent-ms", "url", "vb", "vbe", "vbs", "ws", "wsc", "wsf", "wsh", "xll",
];

/// An entry of the start menu. Mirrors `StartApp` in `ui/src/lib/types.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartApp {
    /// Application user model id, or the path of a classic program.
    pub id: String,
    pub name: String,
    /// What [`launch`] and [`icon_png`] accept.
    pub target: String,
}

/// All apps of the start menu, sorted by name. Includes store apps.
pub fn start_apps() -> Result<Vec<StartApp>> {
    imp::start_apps().map(tidy)
}

/// Starts an app. Returns [`WinError::Cancelled`] when the user declines the administrator
/// prompt.
pub fn launch(target: &str) -> Result<()> {
    match app_id(target) {
        Some(id) => imp::open(&format!("{APPS_FOLDER}{}", id?), None),
        None => launch_file(target, ""),
    }
}

/// Starts an app with parameters. Only an `.exe` takes them: a link has its own, and an app from the
/// store does not read any.
pub fn launch_with(target: &str, args: &str) -> Result<()> {
    if args.is_empty() {
        return launch(target);
    }
    if app_id(target).is_some() || extension(target) != "exe" || args.contains(char::is_control) {
        return Err(WinError::Invalid("these start parameters do not work".into()));
    }
    launch_file(target, args)
}

/// Opens a folder on a drive in Explorer, and nothing else.
pub fn open_folder(path: &str) -> Result<()> {
    let path = existing(path, Network::Refused)?;
    if !Path::new(&path).is_dir() {
        return Err(WinError::Invalid("this is not a folder".into()));
    }
    // Without the backslash Windows would prefer a program with the same name beside the folder.
    imp::open(&format!(r"{}\", path.trim_end_matches('\\')), None)
}

/// The program behind a target: the file itself, or what a link or an entry of the start menu points to.
/// `None` for store apps and for links Windows knows nothing about.
pub fn program_behind(target: &str) -> Option<String> {
    let program = match app_id(target) {
        Some(id) => imp::link_target(&format!("{APPS_FOLDER}{}", id.ok()?)),
        None if extension(target) == "lnk" => imp::link_target(&existing(target, Network::Refused).ok()?),
        None => Some(target.to_owned()),
    };
    program.filter(|path| extension(path) == "exe")
}

/// Some programs move into a new folder with every update, for example from `app-1.0.9` to
/// `app-1.0.10`. Returns where the program is now, or the path as it is.
pub fn newest_version(path: &str) -> String {
    let is_lost = checked_path(path, Network::Refused).is_ok_and(|path| !Path::new(&path).exists());
    let found = if is_lost { find_version(Path::new(path)) } else { None };
    found.unwrap_or_else(|| path.to_owned())
}

/// The same file in a folder beside its own that only differs in its version.
fn find_version(path: &Path) -> Option<String> {
    let (file, folder) = (path.file_name()?, path.parent()?);
    let name = without_version(folder.file_name()?.to_str()?)?;
    let is_version = |other: &OsStr| other.to_str().and_then(without_version).as_ref() == Some(&name);
    let folders = std::fs::read_dir(folder.parent()?).ok()?.flatten();
    folders
        .filter(|entry| is_version(&entry.file_name()) && entry.path().join(file).is_file())
        // The one that was written last. To compare the numbers would need the scheme of every program.
        .max_by_key(|entry| entry.metadata().and_then(|meta| meta.modified()).ok())
        .and_then(|entry| entry.path().join(file).to_str().map(str::to_owned))
}

/// Name of a folder without the version at its end. `None` when there is none.
fn without_version(name: &str) -> Option<String> {
    let plain = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    (plain.len() < name.len()).then(|| plain.to_lowercase())
}

/// The icon of an app, a file or a folder as PNG. `size` is limited to 16..=256 pixels.
pub fn icon_png(target: &str, size: u32) -> Result<Vec<u8>> {
    let size = size.clamp(16, 256);
    match app_id(target) {
        Some(id) => imp::icon_png(&format!("{APPS_FOLDER}{}", id?), size),
        None => imp::icon_png(&existing(target, Network::Allowed)?, size),
    }
}

/// Opens the folder of a file in Explorer and selects the file.
pub fn reveal(path: &str) -> Result<()> {
    imp::reveal(&existing(path, Network::Allowed)?)
}

/// Opens a file with its default app, or a folder in Explorer. Programs have to pass the
/// checks of [`launch`], scripts and installers are refused.
pub fn open_path(path: &str) -> Result<()> {
    let path = existing(path, Network::Allowed)?;
    if Path::new(&path).is_dir() {
        return imp::open(&path, None);
    }
    let extension = extension(&path);
    if PROGRAMS.contains(&extension.as_str()) {
        launch_file(&path, "")
    } else if SCRIPTS.contains(&extension.as_str()) {
        Err(WinError::Invalid(format!(
            ".{extension} files can run code and are not opened from here"
        )))
    } else {
        imp::open(&path, None)
    }
}

/// Opens a file or folder the way Explorer does, programs and scripts included. Only for files
/// the user picked by name.
pub fn open_file(path: &str) -> Result<()> {
    const NO_ASSOCIATION: i32 = 0x8007_0483_u32 as i32;
    let path = existing(path, Network::Allowed)?;
    // Programs look for their files in the current folder.
    let folder = path.rfind('\\').filter(|_| !Path::new(&path).is_dir()).map(|end| &path[..=end]);
    match imp::open(&path, folder) {
        Err(WinError::Api { code, .. }) if code == NO_ASSOCIATION => imp::open_with(&path),
        result => result,
    }
}

pub fn open_recycle_bin() -> Result<()> {
    imp::open("shell:RecycleBinFolder", None)
}

/// Opens a web page in the default browser.
pub fn open_url(url: &str) -> Result<()> {
    imp::open(checked_url(url)?, None)
}

/// Opens a page of the Windows settings, for example `bluetooth`.
pub fn open_settings(page: &str) -> Result<()> {
    if page.is_empty() || !page.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
        return Err(WinError::Invalid("this is no page of the Windows settings".into()));
    }
    imp::open(&format!("ms-settings:{page}"), None)
}

fn launch_file(path: &str, args: &str) -> Result<()> {
    let path = existing(path, Network::Refused)?;
    if !PROGRAMS.contains(&extension(&path).as_str()) || !Path::new(&path).is_file() {
        return Err(WinError::Invalid("only .exe and .lnk files can be started".into()));
    }
    // Older programs look for their files in the current folder.
    let folder = path.rfind('\\').map(|end| &path[..=end]);
    imp::open_with_args(&path, args, folder)
}

/// Whether a file may live on another computer. Programs may not: a share on the internet
/// would be enough to run foreign code.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Network {
    Allowed,
    Refused,
}

/// Checks a path and makes sure that something exists there.
fn existing(path: &str, network: Network) -> Result<String> {
    let path = checked_path(path, network)?;
    if Path::new(&path).exists() {
        Ok(path)
    } else {
        Err(WinError::Invalid(format!("{path} does not exist")))
    }
}

/// Accepts absolute paths on a drive or a network share. Refuses device paths, alternate data
/// streams, and names that Windows silently changes into something else.
fn checked_path(path: &str, network: Network) -> Result<String> {
    let path = path.replace('/', r"\");
    let on_drive = path.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && path.get(1..3) == Some(r":\");
    let on_share = path.starts_with(r"\\") && path.chars().nth(2).is_some_and(char::is_alphanumeric);
    let rest = if on_drive { &path[2..] } else { &path };
    let clean = !rest.contains([':', '*', '?', '"', '<', '>', '|']) && !rest.contains(char::is_control);
    let allowed = on_drive || (on_share && network == Network::Allowed);
    if allowed && clean && path.len() <= MAX_LEN && !path.ends_with(['.', ' ']) {
        Ok(path)
    } else {
        Err(WinError::Invalid("this is not a path of a file on this computer".into()))
    }
}

/// `None` when the target is no start menu entry.
fn app_id(target: &str) -> Option<Result<&str>> {
    let prefix = target.get(..APPS_FOLDER.len())?;
    if !prefix.eq_ignore_ascii_case(APPS_FOLDER) {
        return None;
    }
    let id = &target[APPS_FOLDER.len()..];
    let valid = !id.trim().is_empty() && id.len() <= MAX_LEN && !id.contains(['"', '<', '>', '|', '*']) && !id.contains(char::is_control);
    Some(if valid {
        Ok(id)
    } else {
        Err(WinError::Invalid("this is not a start menu entry".into()))
    })
}

fn checked_url(url: &str) -> Result<&str> {
    let lower = url.to_ascii_lowercase();
    let host = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://"));
    let has_host = host.is_some_and(|rest| rest.starts_with(|c: char| c.is_alphanumeric() || c == '['));
    // Browsers never put these into a link, but quotes and spaces could add arguments to a command line.
    let clean = !url.contains(|c: char| c.is_whitespace() || c.is_control() || matches!(c, '"' | '<' | '>' | '\\'));
    if has_host && clean && url.len() <= MAX_LEN {
        Ok(url)
    } else {
        Err(WinError::Invalid("only http and https links can be opened".into()))
    }
}

/// What [`launch`] accepts, by the ending of the name.
pub(crate) fn is_program(name: &str) -> bool {
    PROGRAMS.contains(&extension(name).as_str())
}

fn extension(path: &str) -> String {
    let name = path.rsplit('\\').next().unwrap_or_default();
    name.rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .unwrap_or_default()
}

/// Sorts by name and drops what is no app: links to web pages and double entries.
fn tidy(mut apps: Vec<StartApp>) -> Vec<StartApp> {
    let is_web_page = |id: &str| id.starts_with("http://") || id.starts_with("https://");
    apps.retain(|app| !app.name.trim().is_empty() && !app.id.is_empty() && !is_web_page(&app.id));
    apps.sort_by_cached_key(|app| (app.name.to_lowercase(), app.id.clone()));
    apps.dedup_by(|a, b| a.id == b.id);
    apps
}

/// Windows returns BGRA with colours already multiplied by the opacity. PNG wants neither.
#[cfg(any(windows, test))]
fn to_straight_rgba(pixels: &mut [u8]) {
    crate::clipboard::make_visible(pixels);
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let [blue, green, red, alpha] = *pixel;
        let straight = |channel: u8| match alpha {
            0 => 0,
            _ => (u32::from(channel) * 255 / u32::from(alpha)).min(255) as u8,
        };
        *pixel = [straight(red), straight(green), straight(blue), alpha];
    }
}

#[cfg(windows)]
pub(crate) use imp::{shown_name, Com};

#[cfg(not(windows))]
mod imp {
    use super::{Result, StartApp};
    use crate::WinError;

    pub fn start_apps() -> Result<Vec<StartApp>> {
        Err(WinError::Unsupported)
    }

    pub fn open(_: &str, _: Option<&str>) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn open_with(_: &str) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn open_with_args(_: &str, _: &str, _: Option<&str>) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn link_target(_: &str) -> Option<String> {
        None
    }

    pub fn icon_png(_: &str, _: u32) -> Result<Vec<u8>> {
        Err(WinError::Unsupported)
    }

    pub fn reveal(_: &str) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(windows)]
mod imp {
    use super::{to_straight_rgba, Result, StartApp, APPS_FOLDER};
    use crate::clipboard::{encode_png, Image};
    use crate::WinError;
    use windows::core::{w, Owned, GUID, HRESULT, HSTRING, PCWSTR};
    use windows::Win32::Foundation::{ERROR_CANCELLED, PROPERTYKEY, SIZE};
    use windows::Win32::Graphics::Gdi::{
        GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC,
    };
    use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, ILCreateFromPathW, ILFree, IShellItem, IShellItem2, IShellItemImageFactory,
        SHCreateItemFromParsingName, SHGetKnownFolderItem, SHOpenFolderAndSelectItems, ShellExecuteExW, KF_FLAG_DEFAULT,
        SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, SIIGBF_ICONONLY,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    /// COM for the current thread. Does nothing when the thread already uses another mode,
    /// because the shell interfaces work there as well.
    pub(crate) struct Com(HRESULT);

    impl Com {
        pub(crate) fn init() -> Self {
            // SAFETY: every successful call is balanced in `drop`.
            Self(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) })
        }
    }

    impl Drop for Com {
        fn drop(&mut self) {
            if self.0.is_ok() {
                // SAFETY: belongs to the successful call in `init`.
                unsafe { CoUninitialize() };
            }
        }
    }

    pub fn start_apps() -> Result<Vec<StartApp>> {
        let _com = Com::init();
        // SAFETY: the id is a static value, COM is initialised.
        let folder: IShellItem =
            unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) }.map_err(WinError::api("SHGetKnownFolderItem"))?;
        // SAFETY: as above.
        let items: IEnumShellItems = unsafe { folder.BindToHandler(None, &BHID_EnumItems) }.map_err(WinError::api("BindToHandler"))?;
        let next = || {
            let mut item = [None];
            // SAFETY: the array has room for the one item that is requested.
            unsafe { items.Next(&mut item, None) }.ok()?;
            let [item] = item;
            item
        };
        Ok(std::iter::from_fn(next).filter_map(|item| describe(&item)).collect())
    }

    fn describe(item: &IShellItem) -> Option<StartApp> {
        let id = display_name(item, SIGDN_PARENTRELATIVEPARSING)?;
        Some(StartApp {
            name: display_name(item, SIGDN_NORMALDISPLAY)?,
            target: format!("{APPS_FOLDER}{id}"),
            id,
        })
    }

    /// Name of a file or folder as Explorer shows it. COM has to be initialised.
    pub(crate) fn shown_name(path: &str) -> Option<String> {
        // SAFETY: the string is NUL terminated and outlives the call.
        let item: IShellItem = unsafe { SHCreateItemFromParsingName(&HSTRING::from(path), None) }.ok()?;
        display_name(&item, SIGDN_NORMALDISPLAY)
    }

    fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
        // SAFETY: returns a NUL terminated string that belongs to us.
        let text = unsafe { item.GetDisplayName(kind) }.ok()?;
        // SAFETY: as above.
        let name = unsafe { text.to_string() }.ok();
        // SAFETY: the string is not used after this.
        unsafe { CoTaskMemFree(Some(text.0.cast())) };
        name
    }

    /// What a link, or an entry of the start menu that is one, points to.
    pub fn link_target(item: &str) -> Option<String> {
        /// `PKEY_Link_TargetParsingPath`
        const TARGET: PROPERTYKEY = PROPERTYKEY {
            fmtid: GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25),
            pid: 2,
        };
        let _com = Com::init();
        // SAFETY: the string is NUL terminated and outlives the call, COM is initialised.
        let item: IShellItem2 = unsafe { SHCreateItemFromParsingName(&HSTRING::from(item), None) }.ok()?;
        // SAFETY: returns a NUL terminated string that belongs to us.
        let text = unsafe { item.GetString(&TARGET) }.ok()?;
        // SAFETY: as above.
        let path = unsafe { text.to_string() }.ok();
        // SAFETY: the string is not used after this.
        unsafe { CoTaskMemFree(Some(text.0.cast())) };
        path
    }

    /// Opens whatever Windows associates with `file`. Callers have checked it.
    pub fn open(file: &str, folder: Option<&str>) -> Result<()> {
        execute(PCWSTR::null(), file, "", folder)
    }

    pub fn open_with_args(file: &str, args: &str, folder: Option<&str>) -> Result<()> {
        execute(PCWSTR::null(), file, args, folder)
    }

    /// Lets the user choose a program for the file.
    pub fn open_with(file: &str) -> Result<()> {
        execute(w!("openas"), file, "", None)
    }

    /// A verb of null means the default action.
    fn execute(verb: PCWSTR, file: &str, args: &str, folder: Option<&str>) -> Result<()> {
        let _com = Com::init();
        let (file, args, folder) = (HSTRING::from(file), HSTRING::from(args), folder.map(HSTRING::from));
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            // We report errors ourselves, and the calling thread may end right after this.
            fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
            lpVerb: verb,
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(args.as_ptr()),
            lpDirectory: folder.as_ref().map_or(PCWSTR::null(), |f| PCWSTR(f.as_ptr())),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        // SAFETY: the strings outlive the call, `cbSize` announces the size of the structure.
        unsafe { ShellExecuteExW(&mut info) }.map_err(|e| {
            if e.code() == ERROR_CANCELLED.to_hresult() {
                WinError::Cancelled
            } else {
                WinError::api("ShellExecuteExW")(e)
            }
        })
    }

    pub fn reveal(path: &str) -> Result<()> {
        struct ItemId(*mut ITEMIDLIST);
        impl Drop for ItemId {
            fn drop(&mut self) {
                // SAFETY: the list was created below and accepts null.
                unsafe { ILFree(Some(self.0)) };
            }
        }

        let _com = Com::init();
        // SAFETY: the string is NUL terminated and outlives the call.
        let item = ItemId(unsafe { ILCreateFromPathW(&HSTRING::from(path)) });
        if item.0.is_null() {
            return Err(WinError::Invalid(format!("{path} does not exist")));
        }
        // SAFETY: the list is valid until `item` is dropped.
        unsafe { SHOpenFolderAndSelectItems(item.0, None, 0) }.map_err(WinError::api("SHOpenFolderAndSelectItems"))
    }

    pub fn icon_png(target: &str, size: u32) -> Result<Vec<u8>> {
        let _com = Com::init();
        // SAFETY: the string is NUL terminated and outlives the call, COM is initialised.
        let factory: IShellItemImageFactory =
            unsafe { SHCreateItemFromParsingName(&HSTRING::from(target), None) }.map_err(WinError::api("SHCreateItemFromParsingName"))?;
        let side = SIZE {
            cx: size as i32,
            cy: size as i32,
        };
        // SAFETY: the bitmap belongs to us, `Owned` deletes it.
        let bitmap = unsafe { Owned::new(factory.GetImage(side, SIIGBF_ICONONLY).map_err(WinError::api("GetImage"))?) };
        encode_png(&pixels(*bitmap)?)
    }

    pub(super) fn pixels(bitmap: HBITMAP) -> Result<Image> {
        struct ScreenDc(HDC);
        impl Drop for ScreenDc {
            fn drop(&mut self) {
                // SAFETY: matches the `GetDC` below.
                unsafe { ReleaseDC(None, self.0) };
            }
        }

        let mut size = BITMAP::default();
        // SAFETY: the buffer has the announced size.
        unsafe { GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some((&raw mut size).cast())) };
        let (width, height) = (size.bmWidth, size.bmHeight.abs());
        if !(1..=1024).contains(&width) || !(1..=1024).contains(&height) {
            return Err(WinError::Invalid("the icon has no usable size".into()));
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Negative means from top to bottom.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut rgba = vec![0u8; width as usize * height as usize * 4];
        // SAFETY: `None` means the whole screen.
        let screen = ScreenDc(unsafe { GetDC(None) });
        // SAFETY: the buffer holds `height` rows of `width` pixels with 4 bytes, as the header says.
        let rows = unsafe {
            GetDIBits(
                screen.0,
                bitmap,
                0,
                height as u32,
                Some(rgba.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            )
        };
        if rows != height {
            return Err(WinError::Invalid("the icon could not be read".into()));
        }
        to_straight_rgba(&mut rgba);
        Ok(Image {
            width: width as u32,
            height: height as u32,
            rgba,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::super::{
            extension, icon_png, launch, launch_with, open_file, open_folder, open_path, program_behind, reveal, start_apps, Network, Path,
        };
        use super::*;
        use crate::appwindows;
        use crate::appwindows::testing::{desktop_lock, wait_until, wait_until_or};
        use crate::clipboard::decode_png;
        use std::ffi::c_void;
        use std::path::PathBuf;
        use std::time::{Duration, Instant};
        use windows::Win32::Graphics::Gdi::CreateDIBSection;

        fn system_file(name: &str) -> String {
            let root = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
            root.join("System32").join(name).to_string_lossy().into_owned()
        }

        #[test]
        fn missing_and_wrong_files_are_refused() {
            let folder = std::env::temp_dir().join("noble-win-apps");
            std::fs::create_dir_all(folder.join("folder.exe")).unwrap();
            let file = |name: &str| {
                let path = folder.join(name);
                std::fs::write(&path, "echo").unwrap();
                path.to_string_lossy().into_owned()
            };
            for name in ["run.bat", "run.PS1", "run.vbs", "run.msi"] {
                let path = file(name);
                assert!(matches!(launch(&path), Err(WinError::Invalid(_))), "{name}");
                assert!(matches!(open_path(&path), Err(WinError::Invalid(_))), "{name}");
            }
            assert!(matches!(
                launch(&folder.join("folder.exe").to_string_lossy()),
                Err(WinError::Invalid(_))
            ));
            for missing in [system_file("does-not-exist.exe"), "does-not-exist.exe".into()] {
                assert!(launch(&missing).is_err());
                assert!(open_path(&missing).is_err());
                assert!(open_file(&missing).is_err());
                assert!(reveal(&missing).is_err());
                assert!(icon_png(&missing, 32).is_err());
            }
            assert!(super::super::existing(&folder.to_string_lossy(), Network::Refused).is_ok());
            std::fs::remove_dir_all(folder).unwrap();
        }

        #[test]
        #[ignore = "opens Notepad on the desktop"]
        fn launches_a_program() {
            let _desktop = desktop_lock();
            let before = appwindows::list();
            launch(&system_file("notepad.exe")).unwrap();
            let is_new = |w: &appwindows::AppWindow| w.process.eq_ignore_ascii_case("notepad.exe") && !before.contains(w);
            let find = || appwindows::list().into_iter().find(is_new);
            assert!(wait_until(|| find().is_some()));
            let hwnd = find().unwrap().hwnd;
            appwindows::close(hwnd).unwrap();
            assert!(wait_until(|| !appwindows::list().iter().any(|w| w.hwnd == hwnd)));
        }

        #[test]
        #[ignore = "opens Notepad on the desktop"]
        fn parameters_reach_the_program_on_real_windows() {
            let _desktop = desktop_lock();
            let folder = std::env::temp_dir().join("noble win workspaces");
            std::fs::create_dir_all(&folder).unwrap();
            let file = folder.join("Übung 1.txt");
            std::fs::write(&file, "text").unwrap();
            launch_with(&system_file("notepad.exe"), &format!("\"{}\"", file.display())).unwrap();
            let find = || appwindows::list().into_iter().find(|w| w.title.contains("Übung 1"));
            assert!(wait_until(|| find().is_some()));
            appwindows::close(find().unwrap().hwnd).unwrap();
            assert!(wait_until(|| find().is_none()));
            std::fs::remove_dir_all(folder).unwrap();
        }

        #[test]
        #[ignore = "needs the start menu of Windows"]
        fn reads_the_real_programs_behind_the_start_menu() {
            let apps = start_apps().unwrap();
            let programs: Vec<_> = apps.iter().filter_map(|app| program_behind(&app.target)).collect();
            assert!(!programs.is_empty(), "{} entries", apps.len());
            assert!(
                programs
                    .iter()
                    .all(|path| path.get(1..3) == Some(r":\") && extension(path) == "exe"),
                "{programs:?}"
            );
        }

        #[test]
        #[ignore = "opens Explorer on the desktop"]
        fn explorer_tells_its_folder_on_real_windows() {
            let _desktop = desktop_lock();
            let folder = std::env::temp_dir().join("noble Übung 100%25");
            std::fs::create_dir_all(&folder).unwrap();
            // `TEMP` may be written in the short form with a tilde.
            let end = r"\noble Übung 100%25";
            let find = || {
                let folders = appwindows::shown_folders().unwrap_or_default();
                folders.into_iter().find(|(_, shown)| shown.ends_with(end))
            };
            assert!(find().is_none());
            open_folder(&folder.to_string_lossy()).unwrap();
            // The first window of Explorer takes long on a fresh system.
            let opened = Instant::now();
            let in_time = wait_until_or(Duration::from_secs(60), || find().is_some());
            println!("after {:?}", opened.elapsed());
            assert!(in_time, "{:?} {:?}", appwindows::explorer_windows(), appwindows::list());
            let (hwnd, shown) = find().unwrap();
            assert!(Path::new(&shown).is_dir(), "{shown}");
            assert!(appwindows::list()
                .iter()
                .any(|w| w.hwnd == hwnd && w.process.eq_ignore_ascii_case("explorer.exe")));
            appwindows::close(hwnd).unwrap();
            assert!(wait_until(|| find().is_none()));
            std::fs::remove_dir_all(folder).unwrap();
        }

        #[test]
        #[ignore = "Wine has no AppsFolder"]
        fn lists_the_start_menu() {
            let apps = start_apps().unwrap();
            assert!(apps.len() > 5);
            assert!(apps.iter().all(|a| a.target == format!("{APPS_FOLDER}{}", a.id)));
            assert!(icon_png(&apps[0].target, 48).unwrap().starts_with(b"\x89PNG"));
        }

        #[test]
        fn icon_of_a_program_is_a_square_png() {
            let icon = decode_png(&icon_png(&system_file("notepad.exe"), 48).unwrap()).unwrap();
            assert_eq!(icon.width, icon.height);
        }

        #[test]
        #[ignore = "Wine returns a placeholder of one pixel"]
        fn icon_has_the_requested_size() {
            let width = |size| decode_png(&icon_png(&system_file("notepad.exe"), size).unwrap()).unwrap().width;
            assert_eq!([48, 1, 9999].map(width), [48, 16, 256]);
        }

        #[test]
        fn reads_the_pixels_of_a_bitmap_from_top_to_bottom() {
            let header = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 1,
                biHeight: 2,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            };
            let info = BITMAPINFO {
                bmiHeader: header,
                ..Default::default()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            // SAFETY: the header describes the bitmap, `Owned` deletes it.
            let bitmap = unsafe { Owned::new(CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap()) };
            // Half transparent red at the bottom, blue at the top, colours multiplied by the opacity.
            let source = [0u8, 0, 128, 128, 255, 0, 0, 255];
            // SAFETY: two rows with one pixel of four bytes.
            unsafe { std::ptr::copy_nonoverlapping(source.as_ptr(), bits.cast(), source.len()) };
            let image = pixels(*bitmap).unwrap();
            assert_eq!(
                image,
                Image {
                    width: 1,
                    height: 2,
                    rgba: vec![0, 0, 255, 255, 255, 0, 0, 128]
                }
            );
            assert!(pixels(HBITMAP::default()).is_err());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(path: &str) -> Result<String> {
        checked_path(path, Network::Refused)
    }

    #[test]
    fn accepts_paths_on_a_drive() {
        assert_eq!(local(r"C:\Program Files\App\app.exe").unwrap(), r"C:\Program Files\App\app.exe");
        assert_eq!(local("d:/Spiele/Größe.lnk").unwrap(), r"d:\Spiele\Größe.lnk");
    }

    #[test]
    fn refuses_paths_with_a_hidden_meaning() {
        for path in [
            "",
            "app.exe",
            r"\app.exe",
            "C:app.exe",
            r"1:\app.exe",
            r"\\?\C:\app.exe",
            r"\\.\PhysicalDrive0",
            r"C:\readme.txt:app.exe",
            r"C:\script.bat.",
            r"C:\script.bat ",
            "C:\\app.exe\0.txt",
            "C:\\app.exe\" --flag",
            r"C:\*.exe",
            "Ü:\\app.exe",
        ] {
            assert!(checked_path(path, Network::Allowed).is_err(), "{path:?}");
        }
        assert!(local(&format!(r"C:\{}", "x".repeat(MAX_LEN))).is_err());
    }

    #[test]
    fn programs_do_not_start_from_the_network() {
        let path = r"\\server\share\app.exe";
        assert!(checked_path(path, Network::Allowed).is_ok());
        assert!(local(path).is_err());
        assert!(local("//server/share/app.exe").is_err());
    }

    #[test]
    fn only_programs_on_a_drive_take_parameters() {
        for (target, args) in [
            (r"shell:AppsFolder\a.exe", "-v"),
            (r"C:\App\app.lnk", "-v"),
            (r"C:\App\app.bat", "-v"),
            (r"C:\App\app.exe", "-v\0"),
            (r"C:\App\app.exe", "-v\n"),
            (r"\\server\share\app.exe", "-v"),
            (r"C:\App\missing.exe", "-v"),
        ] {
            assert!(matches!(launch_with(target, args), Err(WinError::Invalid(_))), "{target} {args:?}");
        }
    }

    #[test]
    fn the_program_behind_a_path_is_the_path() {
        assert_eq!(program_behind(r"C:\App\App.EXE").as_deref(), Some(r"C:\App\App.EXE"));
        for none in ["", r"C:\App\missing.lnk", r"C:\App", r"shell:AppsFolder\"] {
            assert_eq!(program_behind(none), None, "{none}");
        }
    }

    #[test]
    fn an_updated_program_is_found_again() {
        let root = std::env::temp_dir().join(format!("noble-win-versions-{}", std::process::id()));
        let make = |folder: &str| {
            let path = root.join(folder).join("chat.exe");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "").unwrap();
            // The time of a folder is not exact enough everywhere.
            std::thread::sleep(std::time::Duration::from_millis(20));
            path.to_str().unwrap().to_owned()
        };
        let old = root.join("app-1.0.9").join("chat.exe");
        assert_eq!(find_version(&old), None, "not even the folder is there");
        make("app-1.0.11");
        let newest = make("App-1.0.10");
        make("other-1.0.12");
        make("app-x");
        std::fs::create_dir_all(root.join("app-1.0.13")).unwrap();
        assert_eq!(find_version(&old).as_deref(), Some(newest.as_str()));
        assert_eq!(
            find_version(&root.join("packages").join("chat.exe")),
            None,
            "no version in the name"
        );
        std::fs::remove_dir_all(&root).unwrap();
        for path in ["", "chat.exe", r"\\server\app-1\chat.exe", r"C:\missing\app-1\chat.exe"] {
            assert_eq!(newest_version(path), path);
        }
    }

    #[test]
    fn recognises_start_menu_entries() {
        let id = |target| app_id(target).map(|id| id.ok());
        assert_eq!(
            id(r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            Some(Some("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"))
        );
        assert_eq!(
            id(r"SHELL:appsfolder\{6D809377-6AF0-444B-8957-A3773F02200E}\Git\git-bash.exe")
                .flatten()
                .map(str::len),
            Some(55)
        );
        assert_eq!(id(r"shell:AppsFolder\"), Some(None));
        assert_eq!(id("shell:AppsFolder\\a\" b"), Some(None));
        assert_eq!(id(r"shell:Startup"), None);
        assert_eq!(id(r"C:\app.exe"), None);
        assert_eq!(id("ÄÄÄÄÄÄÄÄÄÄÄÄÄÄÄÄÄÄ"), None);
    }

    #[test]
    fn only_web_links_are_opened() {
        for url in [
            "https://example.com/a?b=c|d#e",
            "http://localhost:8080",
            "HTTPS://Example.com",
            "https://[::1]/",
            "https://bücher.example",
        ] {
            assert!(checked_url(url).is_ok(), "{url}");
        }
        for url in [
            "",
            "example.com",
            "https://",
            "https:///etc",
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            "ms-settings:display",
            "https://example.com/a b",
            "https://example.com/\" --flag",
            "https://example.com\n",
        ] {
            assert!(checked_url(url).is_err(), "{url:?}");
        }
        assert!(checked_url(&format!("https://example.com/{}", "x".repeat(MAX_LEN))).is_err());
    }

    #[test]
    fn extension_uses_the_last_part_only() {
        assert_eq!(extension(r"C:\a.b\Setup.EXE"), "exe");
        assert_eq!(extension(r"C:\a.b\readme"), "");
        assert_eq!(extension(r"C:\photo.jpg.bat"), "bat");
    }

    #[test]
    fn start_menu_is_sorted_and_without_web_pages() {
        let app = |name: &str, id: &str| StartApp {
            id: id.into(),
            name: name.into(),
            target: format!("{APPS_FOLDER}{id}"),
        };
        let apps = tidy(vec![
            app("zoom", "z"),
            app("Help", "https://example.com"),
            app("Älteres", "ae"),
            app("App", "a"),
            app("App", "a"),
            app(" ", "blank"),
            app("Game", "steam://rungameid/570"),
        ]);
        let names: Vec<_> = apps.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["App", "Game", "zoom", "Älteres"]);
    }

    #[test]
    fn premultiplied_colours_become_straight() {
        let mut pixels = [0, 0, 128, 128, 10, 20, 30, 255, 200, 200, 200, 0, 255, 255, 255, 100];
        to_straight_rgba(&mut pixels);
        assert_eq!(pixels, [255, 0, 0, 128, 30, 20, 10, 255, 0, 0, 0, 0, 255, 255, 255, 100]);
    }

    #[test]
    fn icons_without_alpha_channel_are_opaque() {
        let mut pixels = [10, 20, 30, 0, 0, 0, 0, 0];
        to_straight_rgba(&mut pixels);
        assert_eq!(pixels, [30, 20, 10, 255, 0, 0, 0, 255]);
    }

    #[cfg(not(windows))]
    #[test]
    fn stubs_report_unsupported() {
        assert!(matches!(open_url("https://example.com"), Err(WinError::Unsupported)));
        assert!(matches!(launch(r"shell:AppsFolder\app"), Err(WinError::Unsupported)));
    }
}

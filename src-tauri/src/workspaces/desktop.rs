//! What is on the desktop now, in the form the workspaces need.

use std::collections::HashMap;
use std::path::Path;

use noble_core::workspaces::{
    admitted, place_of, screens as order, Area, EntryKind, Screen, Seen, WorkspaceDraftEntry, WorkspaceEntry, MAX_ENTRIES,
};
use noble_win::appwindows::{self, AppWindow, Placement};
use noble_win::monitors::{self, Rect};
use noble_win::{apps, processes};

use crate::log::log;

pub fn screens() -> Vec<Screen> {
    let monitors = monitors::list().into_iter();
    order(monitors.map(|monitor| {
        let (bounds, work) = (monitor.bounds(), monitor.work_area());
        (monitor.name, monitor.primary, area(bounds), area(work))
    }))
}

/// All windows of other programs, front to back. Explorer is only asked for its folders when somebody
/// needs them, because that takes longer than everything else.
pub fn windows(with_folders: bool) -> Vec<(AppWindow, Placement, Vec<String>)> {
    let windows = appwindows::list();
    let has_explorer = windows.iter().any(|window| is_explorer(&window.process));
    let mut folders: HashMap<isize, Vec<String>> = HashMap::new();
    if with_folders && has_explorer {
        match appwindows::shown_folders() {
            Ok(shown) => {
                for (hwnd, folder) in shown {
                    folders.entry(hwnd).or_default().push(folder);
                }
            }
            Err(error) => log!("workspace: no folders from Explorer: {error}"),
        }
    }
    // A window without a place was closed in the meantime.
    let complete = |window: AppWindow| {
        let placement = appwindows::placement(window.hwnd).ok()?;
        let folders = folders.remove(&window.hwnd).unwrap_or_default();
        Some((window, placement, folders))
    };
    windows.into_iter().filter_map(complete).collect()
}

fn is_explorer(process: &str) -> bool {
    process.eq_ignore_ascii_case("explorer.exe")
}

pub fn seen((window, placement, folders): (AppWindow, Placement, Vec<String>)) -> Seen {
    Seen {
        hwnd: window.hwnd,
        pid: placement.pid,
        app_id: window.app_id,
        exe: window.exe,
        title: window.title,
        folders,
        focused: window.focused,
        state: placement.state,
        area: area(placement.rect),
        shown: area(placement.shown),
        resizable: placement.resizable,
        bare: placement.bare,
    }
}

pub fn area(rect: Rect) -> Area {
    Area::new(rect.x, rect.y, rect.w, rect.h)
}

pub fn rect(area: Area) -> Rect {
    Rect::new(area.x, area.y, area.w, area.h)
}

/// The windows as entries of a new workspace, front to back.
pub fn draft() -> Vec<WorkspaceDraftEntry> {
    let screens = screens();
    let mut entries: Vec<WorkspaceDraftEntry> = windows(true)
        .iter()
        .filter_map(|(window, placement, folders)| entry(window, placement, folders, &screens))
        .take(MAX_ENTRIES)
        .collect();
    // Only the start menu knows the names of store apps, and reading it takes a moment.
    let has_store_app = entries.iter().any(|draft| draft.entry.target.starts_with(APPS_FOLDER));
    let menu = if has_store_app {
        apps::start_apps().unwrap_or_default()
    } else {
        Vec::new()
    };
    for (index, draft) in entries.iter_mut().enumerate() {
        let entry = &mut draft.entry;
        entry.id = format!("e{}", index + 1);
        let name = match menu.iter().find(|app| app.target.eq_ignore_ascii_case(&entry.target)) {
            Some(app) => Some(app.name.clone()),
            None if entry.kind == EntryKind::App => processes::friendly_name(Path::new(&entry.target)),
            None => None,
        };
        // Empty names are replaced by the one of the file.
        entry.name = name.unwrap_or_default();
        if let Some(named) = admitted(entry.clone()) {
            *entry = named;
        }
    }
    entries
}

const APPS_FOLDER: &str = r"shell:AppsFolder\";

/// `None` for a window whose program cannot be started again, for example from the network.
fn entry(window: &AppWindow, placement: &Placement, folders: &[String], screens: &[Screen]) -> Option<WorkspaceDraftEntry> {
    // The title is the folder of the tab in front.
    let in_front = |folder: &&String| {
        let name = folder.trim_end_matches('\\').rsplit('\\').next().unwrap_or_default();
        !name.is_empty() && window.title.starts_with(name)
    };
    let folder = folders.iter().find(in_front).or_else(|| folders.first());
    let (kind, target) = match folder {
        Some(folder) if is_explorer(&window.process) => (EntryKind::Folder, folder.clone()),
        _ if !window.app_id.is_empty() => (EntryKind::App, format!("{APPS_FOLDER}{}", window.app_id)),
        _ => (EntryKind::App, window.exe.clone()),
    };
    let entry = admitted(WorkspaceEntry {
        kind,
        target,
        window: place_of(placement.state, &area(placement.rect), &area(placement.shown), screens),
        ..WorkspaceEntry::default()
    })?;
    Some(WorkspaceDraftEntry {
        entry,
        title: window.title.clone(),
        minimized: window.minimized,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use noble_core::workspaces::WindowState;

    fn window(exe: &str, app_id: &str, title: &str) -> AppWindow {
        AppWindow {
            hwnd: 1,
            title: title.into(),
            process: exe.rsplit('\\').next().unwrap_or_default().into(),
            exe: exe.into(),
            app_id: app_id.into(),
            minimized: false,
            focused: false,
            monitor: 0,
        }
    }

    fn drafted(window: &AppWindow, folders: &[&str]) -> Option<WorkspaceDraftEntry> {
        let whole = Area::new(0, 0, 2000, 1000);
        let screens = order([("A".to_owned(), true, whole, whole)]);
        let left = Rect::new(0, 0, 1000, 1000);
        let placement = Placement {
            state: WindowState::Normal,
            rect: left,
            shown: left,
            resizable: true,
            bare: false,
            pid: 4,
        };
        let folders: Vec<_> = folders.iter().map(|folder| (*folder).to_owned()).collect();
        entry(window, &placement, &folders, &screens)
    }

    #[test]
    fn windows_become_entries_that_can_be_started() {
        let code = drafted(&window(r"C:\Code\Code.exe", "", "main.rs - noble"), &[]).unwrap();
        assert_eq!((code.entry.kind, code.entry.target.as_str()), (EntryKind::App, r"C:\Code\Code.exe"));
        assert_eq!((code.entry.name.as_str(), code.title.as_str()), ("Code", "main.rs - noble"));
        assert_eq!(code.entry.window.unwrap().w, 0.5);
        let id = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
        let store = drafted(&window(r"C:\Program Files\WindowsApps\Calc\Calc.exe", id, "Rechner"), &[]).unwrap();
        assert_eq!(store.entry.target, format!("{APPS_FOLDER}{id}"));
        for exe in ["", r"\\server\share\tool.exe", r"C:\tool.scr"] {
            assert!(drafted(&window(exe, "", "Tool"), &[]).is_none(), "{exe}");
        }
    }

    #[test]
    fn explorer_is_remembered_with_the_folder_in_front() {
        let explorer = window(r"C:\Windows\explorer.exe", "", "Projekte – Explorer");
        let folder = |folders: &[&str]| {
            let entry = drafted(&explorer, folders).unwrap().entry;
            (entry.kind, entry.target, entry.name)
        };
        let all = [r"C:\Work", r"D:\Projekte", r"C:\"];
        assert_eq!(folder(&all), (EntryKind::Folder, r"D:\Projekte".into(), "Projekte".into()));
        assert_eq!(folder(&all[..1]).1, r"C:\Work", "the title is no folder name");
        // The start page and folders in the network have no path to come back to.
        assert_eq!(folder(&[]).0, EntryKind::App);
        // Another program with a folder would be a mistake of Windows.
        let other = drafted(&window(r"C:\Code\Code.exe", "", "Work"), &all).unwrap();
        assert_eq!(other.entry.kind, EntryKind::App);
    }
}

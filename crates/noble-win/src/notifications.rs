//! Reads the notifications of other apps, once the user allowed it in Windows. They are only
//! passed on to the windows of the app, never to a file or the log.

use serde::Serialize;

use crate::Result;

/// Mirror of `NotificationState` in `types.ts`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Access {
    #[default]
    Unknown,
    Allowed,
    Denied,
    Unsupported,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AppNotification {
    pub id: u32,
    pub app: String,
    pub title: String,
    pub text: String,
    /// Unix milliseconds.
    pub at: i64,
    /// Picture as data URL, or empty.
    pub icon: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NotificationState {
    pub access: Access,
    /// Newest first.
    pub items: Vec<AppNotification>,
}

/// Editions of Windows that do not offer this report [`Access::Unsupported`], not an error.
/// Windows only tells apps with a package when something changed, so the caller has to ask again.
pub fn state() -> Result<NotificationState> {
    imp::state()
}

/// Whether Windows lets us read, without reading anything.
pub fn access() -> Result<Access> {
    imp::access()
}

/// Shows the question of Windows when it was not answered yet.
pub fn request() -> Result<Access> {
    imp::request()
}

/// Removes notifications from Windows as well. `None` removes all.
pub fn clear(ids: Option<&[u32]>) -> Result<()> {
    imp::clear(ids)
}

/// Splits the lines of a notification into its title and the rest.
#[cfg(any(windows, test))]
fn title_and_text(lines: impl IntoIterator<Item = String>) -> (String, String) {
    const MAX_CHARS: usize = 600;
    let mut lines = lines
        .into_iter()
        .flat_map(|line| line.lines().map(str::to_owned).collect::<Vec<_>>())
        .map(|line| line.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_owned())
        .filter(|line| !line.is_empty());
    let title = lines.next().unwrap_or_default().chars().take(MAX_CHARS).collect();
    let text = lines.collect::<Vec<_>>().join("\n").chars().take(MAX_CHARS).collect();
    (title, text)
}

/// Windows counts in steps of 100 ns since 1601.
#[cfg(any(windows, test))]
fn unix_ms(ticks: i64) -> i64 {
    const FROM_1601_TO_1970: i64 = 116_444_736_000_000_000;
    ticks.saturating_sub(FROM_1601_TO_1970) / 10_000
}

#[cfg(windows)]
mod imp {
    use super::{title_and_text, unix_ms, Access, AppNotification, NotificationState};
    use crate::audio::ComGuard;
    use crate::media::{read_image, wait};
    use crate::processes::display_text;
    use crate::{Result, WinError};
    use std::cmp::Reverse;
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex, PoisonError};
    use windows::core::Interface;
    use windows::ApplicationModel::AppInfo;
    use windows::Foundation::Size;
    use windows::Storage::Streams::IRandomAccessStreamReference;
    use windows::Win32::Foundation::ERROR_NOT_FOUND;
    use windows::Win32::System::Com::COINIT_MULTITHREADED;
    use windows::UI::Notifications::Management::{UserNotificationListener as Listener, UserNotificationListenerAccessStatus as Status};
    use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};

    const MAX_ITEMS: usize = 100;
    const ICON_SIZE: Size = Size { Width: 48.0, Height: 48.0 };

    /// Icons by the id of their app, empty for an app without one. Reading one takes a while.
    static ICONS: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Mutex::default);

    pub fn state() -> Result<NotificationState> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let Some(listener) = listener() else {
            return Ok(NotificationState {
                access: Access::Unsupported,
                items: Vec::new(),
            });
        };
        let access = status(&listener);
        let items = if access == Access::Allowed { read(&listener)? } else { Vec::new() };
        Ok(NotificationState { access, items })
    }

    pub fn access() -> Result<Access> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        Ok(listener().map_or(Access::Unsupported, |listener| status(&listener)))
    }

    pub fn request() -> Result<Access> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let Some(listener) = listener() else {
            return Ok(Access::Unsupported);
        };
        // The answer may take longer than we wait. The next look at the state notices it.
        let _ = listener.RequestAccessAsync().and_then(wait);
        Ok(status(&listener))
    }

    pub fn clear(ids: Option<&[u32]>) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let listener = listener().ok_or(WinError::Unsupported)?;
        let failed = || WinError::api("removing the notification");
        let Some(ids) = ids else {
            return listener.ClearNotifications().map_err(failed());
        };
        for id in ids {
            match listener.RemoveNotification(*id) {
                // The user was faster in Windows itself.
                Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => {}
                result => result.map_err(failed())?,
            }
        }
        Ok(())
    }

    /// `None` on Windows editions without a notification centre.
    fn listener() -> Option<Listener> {
        Listener::Current().ok()
    }

    fn status(listener: &Listener) -> Access {
        match listener.GetAccessStatus() {
            Ok(Status::Allowed) => Access::Allowed,
            Ok(Status::Denied) => Access::Denied,
            Ok(_) => Access::Unknown,
            Err(_) => Access::Unsupported,
        }
    }

    fn read(listener: &Listener) -> Result<Vec<AppNotification>> {
        let list = listener
            .GetNotificationsAsync(NotificationKinds::Toast)
            .and_then(wait)
            .map_err(WinError::api("reading the notifications"))?;
        // One that disappears while it is read is left out.
        let mut items: Vec<AppNotification> = list.into_iter().filter_map(|item| describe(&item).ok()).collect();
        items.retain(|item| !item.title.is_empty());
        items.sort_by_key(|item| Reverse((item.at, item.id)));
        items.truncate(MAX_ITEMS);
        Ok(items)
    }

    fn describe(item: &UserNotification) -> windows::core::Result<AppNotification> {
        let visual = item.Notification()?.Visual()?;
        let binding = KnownNotificationBindings::ToastGeneric()
            .and_then(|name| visual.GetBinding(&name))
            .or_else(|_| visual.Bindings()?.GetAt(0))?;
        let lines = binding.GetTextElements()?;
        let (title, text) = title_and_text(lines.into_iter().filter_map(|line| line.Text().ok()).map(|line| line.to_string()));
        // Some classic programs have no entry Windows could describe.
        let app = item.AppInfo().ok();
        let name = app.as_ref().and_then(|app| app.DisplayInfo().ok()?.DisplayName().ok());
        Ok(AppNotification {
            id: item.Id()?,
            app: name.map(|name| display_text(&name.to_string())).unwrap_or_default(),
            title,
            text,
            at: unix_ms(item.CreationTime()?.UniversalTime),
            icon: app.map(|app| icon(&app)).unwrap_or_default(),
        })
    }

    fn icon(app: &AppInfo) -> String {
        let Ok(id) = app.AppUserModelId().map(|id| id.to_string()) else {
            return String::new();
        };
        if let Some(known) = ICONS.lock().unwrap_or_else(PoisonError::into_inner).get(&id) {
            return known.clone();
        }
        let icon = load_icon(app).unwrap_or_default();
        ICONS.lock().unwrap_or_else(PoisonError::into_inner).insert(id, icon.clone());
        icon
    }

    fn load_icon(app: &AppInfo) -> Option<String> {
        let logo = app.DisplayInfo().ok()?.GetLogo(ICON_SIZE).ok()?;
        read_image(&logo.cast::<IRandomAccessStreamReference>().ok()?)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Access, NotificationState};
    use crate::{Result, WinError};

    pub fn state() -> Result<NotificationState> {
        Ok(NotificationState {
            access: Access::Unsupported,
            items: Vec::new(),
        })
    }

    pub fn access() -> Result<Access> {
        Ok(Access::Unsupported)
    }

    pub fn request() -> Result<Access> {
        Ok(Access::Unsupported)
    }

    pub fn clear(_ids: Option<&[u32]>) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Reverse;

    fn split(lines: &[&str]) -> (String, String) {
        title_and_text(lines.iter().map(|line| (*line).to_owned()))
    }

    #[test]
    fn the_first_line_is_the_title() {
        let expect = |title: &str, text: &str| (title.to_owned(), text.to_owned());
        assert_eq!(split(&["Jona", "Kommst du?", "Discord"]), expect("Jona", "Kommst du?\nDiscord"));
        assert_eq!(split(&["", "  ", "Nur Text"]), expect("Nur Text", ""));
        assert_eq!(split(&["Titel\r\nZeile\t2", ""]), expect("Titel", "Zeile2"));
        assert_eq!(split(&[]), expect("", ""));
    }

    #[test]
    fn long_texts_are_cut_between_characters() {
        let long = "ä".repeat(5000);
        let (title, text) = split(&[&long, &long]);
        assert_eq!((title.chars().count(), text.chars().count()), (600, 600));
    }

    #[test]
    fn times_are_converted() {
        assert_eq!(unix_ms(116_444_736_000_000_000), 0);
        assert_eq!(unix_ms(134_116_128_000_000_000), 1_767_139_200_000);
        assert!(unix_ms(i64::MIN) < 0);
    }

    #[test]
    fn json_matches_the_ui() {
        let state = NotificationState {
            access: Access::Allowed,
            items: vec![AppNotification {
                id: 7,
                app: "Mail".into(),
                ..Default::default()
            }],
        };
        assert_eq!(
            serde_json::to_value(state).unwrap(),
            serde_json::json!({
                "access": "allowed",
                "items": [{ "id": 7, "app": "Mail", "title": "", "text": "", "at": 0, "icon": "" }],
            })
        );
    }

    #[test]
    #[ignore = "reads the notifications of this PC"]
    fn reads_the_real_notifications() {
        let state = state().unwrap();
        println!("{:?}, {} notifications", state.access, state.items.len());
        assert!(state.access == Access::Allowed || state.items.is_empty());
        assert!(state.items.is_sorted_by_key(|item| Reverse(item.at)));
        assert!(state
            .items
            .iter()
            .all(|item| item.icon.is_empty() || item.icon.starts_with("data:image/")));
    }
}

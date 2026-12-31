//! Reads the notifications of other apps, once the user allowed it in Windows.

use serde::Serialize;

use crate::{Result, WinError};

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
    /// PNG as data URL, or empty.
    pub icon: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NotificationState {
    pub access: Access,
    pub items: Vec<AppNotification>,
}

pub fn state() -> Result<NotificationState> {
    Err(WinError::Unsupported)
}

/// Shows the question of Windows when it was not answered yet.
pub fn request() -> Result<Access> {
    Err(WinError::Unsupported)
}

/// `None` removes all.
pub fn clear(_ids: Option<&[u32]>) -> Result<()> {
    Err(WinError::Unsupported)
}

//! Quick settings: Wi-Fi, Bluetooth, brightness, and locking or switching off the PC.

use serde::{Deserialize, Serialize};

use crate::{Result, WinError};

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickState {
    pub wifi: Wifi,
    pub bluetooth: Radio,
    pub brightness: Brightness,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Wifi {
    pub available: bool,
    pub on: bool,
    /// Name of the network, empty without a connection.
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Radio {
    pub available: bool,
    pub on: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Brightness {
    pub available: bool,
    /// 0..=1
    pub level: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RadioKind {
    Wifi,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PowerAction {
    Lock,
    Sleep,
    SignOut,
    Restart,
    Shutdown,
}

pub fn state() -> Result<QuickState> {
    Err(WinError::Unsupported)
}

pub fn set_radio(_kind: RadioKind, _on: bool) -> Result<()> {
    Err(WinError::Unsupported)
}

pub fn set_brightness(_level: f32) -> Result<()> {
    Err(WinError::Unsupported)
}

pub fn power(_action: PowerAction) -> Result<()> {
    Err(WinError::Unsupported)
}

//! Win32 and WinRT integration of NobleDesktop. Every function exists on all platforms;
//! outside of Windows it reports `WinError::Unsupported` or a neutral value.

pub mod alert;
pub mod apps;
pub mod appwindows;
pub mod audio;
pub mod autostart;
pub mod clipboard;
pub mod cursors;
pub mod desktop;
pub mod desktop_items;
pub mod display;
pub mod elevated;
pub mod error;
pub mod folders;
pub mod http;
pub mod input;
pub mod instance;
pub mod label;
pub mod media;
pub mod monitors;
pub mod notifications;
pub mod ocr;
pub mod power;
pub mod processes;
pub mod quick;
pub mod recycle;
pub mod screen;
pub mod secret;
pub mod setup;
pub mod shell_events;
pub mod stats;
pub mod system;
pub mod taskbar;
pub mod tools;
pub mod uninstall;

pub use error::{Result, WinError};

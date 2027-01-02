//! Platform independent logic of NobleDesktop. No Windows APIs, no hidden clock,
//! no I/O beyond the paths handed in, so everything can be tested on any system.

pub mod boards;
pub mod calendar;
pub mod cleanup;
pub mod clipboard;
pub mod cursor;
pub mod disk;
pub mod downloads;
pub mod error;
pub mod files;
pub mod focus;
pub mod games;
pub mod guard;
pub mod guests;
pub mod hosts;
pub mod journal;
pub mod looks;
pub mod merge;
pub mod model;
pub mod night;
pub mod ocr;
pub mod reminders;
pub mod report;
pub mod rewards;
pub mod sanitize;
pub mod schedule;
pub mod snippets;
pub mod store;
pub mod update;
pub mod workspaces;

pub use error::{CoreError, Result};

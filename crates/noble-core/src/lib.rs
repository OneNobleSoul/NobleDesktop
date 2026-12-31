//! Platform independent logic of NobleDesktop. No Windows APIs, no hidden clock,
//! no I/O beyond the paths handed in, so everything can be tested on any system.

pub mod boards;
pub mod cleanup;
pub mod clipboard;
pub mod cursor;
pub mod disk;
pub mod downloads;
pub mod error;
pub mod files;
pub mod focus;
pub mod guard;
pub mod hosts;
pub mod journal;
pub mod looks;
pub mod merge;
pub mod model;
pub mod night;
pub mod reminders;
pub mod sanitize;
pub mod schedule;
pub mod store;

pub use error::{CoreError, Result};

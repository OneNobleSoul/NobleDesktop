//! Where recordings and screenshots of the user go, and their names.

use std::path::PathBuf;

use noble_win::folders::{self, Folder};
use time::macros::format_description;

use crate::error::{AppError, Result};
use crate::state::now_wall;

/// The folder from the settings, or `NobleDesktop` in this one. Makes it when it is missing.
pub fn folder(chosen: &str, known: Folder) -> Result<PathBuf> {
    let folder = if chosen.is_empty() {
        folders::path(known)?.join("NobleDesktop")
    } else {
        chosen.into()
    };
    std::fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// The time now, as it stands in a file name.
pub fn stamp() -> Result<String> {
    now_wall()
        .format(format_description!("[year]-[month]-[day] [hour].[minute].[second]"))
        .map_err(|e| AppError::msg(e.to_string()))
}

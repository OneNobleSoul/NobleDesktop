//! Turns the words that text recognition finds in a picture into text: lines, or a table when the
//! words stand in columns.

use serde::{Deserialize, Serialize};

/// A recognised word with its place in pixels of the picture.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrWord {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// A language of Windows that can be recognised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OcrLanguage {
    /// Such as `de-DE`.
    pub tag: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ScreenTextForm {
    #[default]
    Lines,
    Table,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ScreenText {
    /// The form that suits the picture better.
    pub form: ScreenTextForm,
    pub lines: String,
    /// Cells separated by tabs, empty without columns.
    pub table: String,
}

/// The text that was copied last, for the panel where it can be edited.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScreenTextResult {
    #[serde(flatten)]
    pub text: ScreenText,
    /// Looks like a password, so it is not in the history.
    pub secret: bool,
    /// Unix milliseconds.
    pub at: i64,
}

/// Puts the words in reading order. Words share a row when they overlap by more than half of the
/// lower one. Columns are spans that at least two cells of different rows have in common, an empty
/// cell keeps its tab and tabs at the end of a row go. Chinese and Japanese (`tag` `zh*`, `ja*`) have
/// no spaces between words.
pub fn layout(lines: &[Vec<OcrWord>], tag: &str) -> ScreenText {
    let _ = (lines, tag);
    ScreenText::default()
}

/// How much to enlarge a picture before it is read. Small text on a screen with a low scale needs
/// it most. No side of the result may be longer than `max_side`, so it can be below 1.
pub fn factor(width: u32, height: u32, monitor_scale: f64, max_side: u32) -> f64 {
    let _ = (width, height, monitor_scale, max_side);
    1.0
}

//! Mood boards: one JSON file per board and a shared folder for the pictures.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum BoardPaper {
    #[default]
    Glass,
    Dark,
    White,
    Blueprint,
    Dots,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardInfo {
    pub id: String,
    pub name: String,
    pub paper: BoardPaper,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoardView {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for BoardView {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, zoom: 1.0 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardDoc {
    #[serde(flatten)]
    pub info: BoardInfo,
    pub view: BoardView,
    /// Back to front. The UI owns their meaning, see `BoardItem` in `types.ts`.
    pub items: Vec<Value>,
}

/// A picture in the folder of the boards. `file` is only a name, never a path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardImage {
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub source: String,
}

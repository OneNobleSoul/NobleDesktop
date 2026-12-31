//! Arguments for yt-dlp and what its output means. Starting it is up to the app.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DownloadTools {
    /// Version, or empty when it is not installed.
    pub ytdlp: String,
    pub ffmpeg: bool,
    pub winget: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DownloadInfo {
    pub url: String,
    pub title: String,
    pub uploader: String,
    pub site: String,
    pub duration_sec: f64,
    pub heights: Vec<u32>,
    pub live: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DownloadQuality {
    #[default]
    #[serde(rename = "best")]
    Best,
    #[serde(rename = "2160")]
    P2160,
    #[serde(rename = "1440")]
    P1440,
    #[serde(rename = "1080")]
    P1080,
    #[serde(rename = "720")]
    P720,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum DownloadStatus {
    #[default]
    Waiting,
    Running,
    Converting,
    Done,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub id: String,
    pub url: String,
    pub title: String,
    pub quality: DownloadQuality,
    pub state: DownloadStatus,
    /// 0..=1
    pub progress: f64,
    pub bytes_per_sec: f64,
    pub eta_sec: f64,
    pub path: String,
    pub error: String,
    pub started_at: i64,
}

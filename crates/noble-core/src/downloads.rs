//! Downloads with yt-dlp: its arguments, what its output means, conversion for editing programs,
//! file names and the list of downloads. Starting programs is up to the app.

mod args;
mod convert;
mod name;
mod output;
mod problem;
mod queue;

pub use args::{check_url, download_args, probe_args, Order, Tools, WORK_DIR};
pub use convert::{convert_args, inspect_args, Conversion, Media};
pub use name::{clean_title, file_name, is_media};
pub use output::{parse_info, parse_line, Found, Line, Load, Meter, Part, Speed};
pub use problem::problem;
pub use queue::{Queue, Unfinished};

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
    pub live: bool,
    pub audio_only: bool,
    /// Descending, empty when unknown. For upright videos this is the width.
    pub heights: Vec<u32>,
    /// Those of `heights` that need no conversion for editing programs.
    pub h264_heights: Vec<u32>,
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

impl DownloadStatus {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Running | Self::Converting)
    }

    pub fn is_over(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Cancelled)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub id: String,
    pub url: String,
    pub title: String,
    pub quality: DownloadQuality,
    pub state: DownloadStatus,
    /// 0..=1, stays 0 while converting without known progress.
    pub progress: f64,
    pub bytes_per_sec: f64,
    /// 0 when unknown.
    pub eta_sec: f64,
    pub path: String,
    /// Code from [`problem`] or a message of yt-dlp.
    pub error: String,
    pub started_at: i64,
}

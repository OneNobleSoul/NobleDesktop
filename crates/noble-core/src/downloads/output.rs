use std::path::PathBuf;

use serde_json::Value;

use super::{check_url, clean_title, DownloadInfo};

/// Part of the work if the sizes are unknown. Pictures need far more room than sound.
const PICTURE_SHARE: f64 = 0.9;
const MAX_HEIGHTS: usize = 40;

#[derive(Debug, PartialEq)]
pub enum Found {
    Video(DownloadInfo),
    /// The page only points to a video somewhere else.
    Link(String),
}

/// Reads the output of [`super::probe_args`]. The error is a code like those of
/// [`super::problem`].
pub fn parse_info(json: &[u8], url: &str) -> Result<Found, String> {
    let root: Value = serde_json::from_slice(json).map_err(|_| "outdated")?;
    let mut video = &root;
    if let Some(entries) = root["entries"].as_array() {
        video = match entries.as_slice() {
            [] => return Err("empty".into()),
            [only] => only,
            _ => return Err("playlist".into()),
        };
    }
    let address = video["url"].as_str().and_then(check_url);
    if matches!(video["_type"].as_str(), Some("url" | "url_transparent")) {
        let target = address.filter(|target| *target != url);
        return target.map(|target| Found::Link(target.into())).ok_or_else(|| "empty".into());
    }
    // A link straight to a file has no list, the file itself is the only format.
    let formats = match (video["formats"].as_array(), address) {
        (Some(formats), _) => formats.as_slice(),
        (None, Some(_)) => std::slice::from_ref(video),
        (None, None) => return Err("empty".into()),
    };

    let codec = |format: &Value, key: &str| format[key].as_str().unwrap_or_default().to_ascii_lowercase();
    let has_sound = |f: &Value| {
        ["acodec", "audio_ext"]
            .iter()
            .any(|key| !matches!(codec(f, key).as_str(), "" | "none"))
    };
    // The codec of a single file is often unknown, its extension is not.
    let has_picture = |f: &Value| match codec(f, "vcodec").as_str() {
        "" => codec(f, "video_ext") != "none",
        codec => codec != "none",
    };
    let mut info = DownloadInfo {
        url: url.into(),
        title: text(video, &["title", "fulltitle"]),
        uploader: text(video, &["channel", "uploader", "artist", "creator"]),
        site: text(video, &["webpage_url_domain"]).trim_start_matches("www.").into(),
        duration_sec: number(&video["duration"]),
        live: video["is_live"] == true || matches!(video["live_status"].as_str(), Some("is_live" | "is_upcoming")),
        audio_only: formats.iter().any(has_sound) && !formats.iter().any(has_picture),
        ..Default::default()
    };
    for format in formats.iter().filter(|format| has_picture(format)) {
        // The shorter side is what `1080p` means and what the choice of formats goes by.
        let sides = [&format["width"], &format["height"]].map(|side| number(side) as u32);
        let Some(height) = sides.into_iter().filter(|side| *side > 0).min() else {
            continue;
        };
        info.heights.push(height);
        if ["avc", "h264"].iter().any(|h264| codec(format, "vcodec").starts_with(h264)) {
            info.h264_heights.push(height);
        }
    }
    for heights in [&mut info.heights, &mut info.h264_heights] {
        heights.sort_unstable_by(|a, b| b.cmp(a));
        heights.dedup();
        heights.truncate(MAX_HEIGHTS);
    }
    Ok(Found::Video(info))
}

/// The first of `keys` that has a value.
fn text(value: &Value, keys: &[&str]) -> String {
    let texts = keys.iter().filter_map(|key| value[key].as_str()).map(clean_title);
    texts.into_iter().find(|text| !text.is_empty()).unwrap_or_default()
}

/// 0 for everything that is no positive number.
fn number(value: &Value) -> f64 {
    value.as_f64().filter(|number| number.is_finite() && *number > 0.0).unwrap_or(0.0)
}

/// A line of [`super::download_args`]. They arrive on both outputs, which ones depends on the
/// version of yt-dlp.
#[derive(Debug, PartialEq)]
pub enum Line {
    /// The files this download consists of.
    Parts(Vec<Part>),
    Load(Load),
    /// What has been downloaded, picture and sound may be two files.
    Files(Vec<PathBuf>),
    /// Text of an error message.
    Error(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub id: String,
    /// 0 when unknown.
    pub bytes: f64,
    pub is_sound: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Load {
    /// Which part, see [`Part::id`].
    pub part: String,
    pub done: f64,
    /// 0 when unknown.
    pub total: f64,
    pub bytes_per_sec: f64,
    pub eta_sec: f64,
}

pub fn parse_line(line: &str) -> Option<Line> {
    let line = line.trim();
    if let Some(error) = line.strip_prefix("ERROR:") {
        return Some(Line::Error(error.trim().into()));
    }
    let (kind, rest) = line.strip_prefix("noble:")?.split_once(':')?;
    let value: Value = serde_json::from_str(rest).ok()?;
    match kind {
        "parts" => {
            let parts = value.as_array()?.iter().map(|part| Part {
                id: part["format_id"].as_str().unwrap_or_default().into(),
                bytes: number(&part["filesize"]).max(number(&part["filesize_approx"])),
                is_sound: part["vcodec"] == "none",
            });
            Some(Line::Parts(parts.collect()))
        }
        "load" => {
            let progress = &value[1];
            Some(Line::Load(Load {
                part: value[0].as_str().unwrap_or_default().into(),
                done: number(&progress["downloaded_bytes"]),
                total: number(&progress["total_bytes"]).max(number(&progress["total_bytes_estimate"])),
                bytes_per_sec: number(&progress["speed"]),
                eta_sec: number(&progress["eta"]),
            }))
        }
        "files" => {
            // The first path is the one of the whole, which does not exist when there are two parts.
            let parts = value[1].as_array().filter(|parts| !parts.is_empty());
            let paths = parts.map_or(std::slice::from_ref(&value[0]), Vec::as_slice);
            let files: Option<Vec<PathBuf>> = paths.iter().map(|path| path.as_str().map(PathBuf::from)).collect();
            files.map(Line::Files)
        }
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Speed {
    /// 0..=1
    pub progress: f64,
    pub bytes_per_sec: f64,
    /// 0 when unknown.
    pub eta_sec: f64,
}

/// Turns the progress of the single parts into one that never goes back.
#[derive(Debug, Default)]
pub struct Meter {
    parts: Vec<Part>,
    progress: f64,
}

impl Meter {
    pub fn new(parts: Vec<Part>) -> Self {
        Self { parts, progress: 0.0 }
    }

    pub fn add(&mut self, load: &Load) -> Speed {
        let own = if load.total > 0.0 { (load.done / load.total).min(1.0) } else { 0.0 };
        let shares = self.shares();
        let at = self.parts.iter().position(|part| part.id == load.part);
        let now = at.map_or(own, |at| shares[..at].iter().sum::<f64>() + shares[at] * own);
        self.progress = self.progress.max(now).min(1.0);
        // The rest of the other parts comes on top at the same speed.
        let rest = at.map_or(0.0, |at| self.parts[at + 1..].iter().map(|part| part.bytes).sum());
        let eta_rest = if load.bytes_per_sec > 0.0 { rest / load.bytes_per_sec } else { 0.0 };
        Speed {
            progress: self.progress,
            bytes_per_sec: load.bytes_per_sec,
            eta_sec: if load.eta_sec > 0.0 { load.eta_sec + eta_rest } else { eta_rest },
        }
    }

    /// Share of each part in the whole, together 1.
    fn shares(&self) -> Vec<f64> {
        let total: f64 = self.parts.iter().map(|part| part.bytes).sum();
        if total > 0.0 && self.parts.iter().all(|part| part.bytes > 0.0) {
            return self.parts.iter().map(|part| part.bytes / total).collect();
        }
        let sounds = self.parts.iter().filter(|part| part.is_sound).count();
        let pictures = self.parts.len() - sounds;
        let share = |is_sound: bool| match (pictures, sounds) {
            (0, count) | (count, 0) => 1.0 / count as f64,
            _ if is_sound => (1.0 - PICTURE_SHARE) / sounds as f64,
            _ => PICTURE_SHARE / pictures as f64,
        };
        self.parts.iter().map(|part| share(part.is_sound)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn video(json: Value) -> DownloadInfo {
        match parse_info(json.to_string().as_bytes(), "https://example.org/v") {
            Ok(Found::Video(info)) => info,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn reads_title_and_heights() {
        let info = video(json!({
            "_type": "video", "title": " Ein\nFilm ", "uploader": "Kino", "duration": 61.5, "webpage_url_domain": "www.example.org",
            "is_live": null, "live_status": "not_live",
            "formats": [
                { "format_id": "sb0", "vcodec": "none", "acodec": "none", "width": 48, "height": 27 },
                { "format_id": "140", "vcodec": "none", "acodec": "mp4a.40.2", "height": null },
                { "format_id": "22", "vcodec": "avc1.64001F", "acodec": "mp4a.40.2", "width": 1280, "height": 720 },
                { "format_id": "136", "vcodec": "avc1.4d401f", "acodec": "none", "width": 1280, "height": 720 },
                { "format_id": "315", "vcodec": "vp9", "acodec": "none", "width": 3840, "height": 2160 },
            ],
        }));
        assert_eq!(
            info,
            DownloadInfo {
                url: "https://example.org/v".into(),
                title: "Ein Film".into(),
                uploader: "Kino".into(),
                site: "example.org".into(),
                duration_sec: 61.5,
                live: false,
                audio_only: false,
                heights: vec![2160, 720],
                h264_heights: vec![720],
            }
        );
    }

    #[test]
    fn upright_videos_go_by_their_width() {
        let info = video(
            json!({ "formats": [{ "vcodec": "h264", "width": 1080, "height": 1920 }, { "vcodec": "vp9", "width": null, "height": 480 }] }),
        );
        assert_eq!((info.heights, info.h264_heights), (vec![1080, 480], vec![1080]));
    }

    #[test]
    fn tells_sound_from_files_nothing_is_known_about() {
        assert!(video(json!({ "formats": [{ "vcodec": "none", "acodec": "mp3" }] })).audio_only);
        let direct = video(json!({ "formats": [{ "vcodec": null, "acodec": null, "ext": "mp4" }] }));
        assert!(!direct.audio_only && direct.heights.is_empty());
        let file =
            |video_ext: &str, audio_ext: &str| video(json!({ "url": "https://a/b", "video_ext": video_ext, "audio_ext": audio_ext }));
        assert!(!file("mp4", "none").audio_only);
        assert!(file("none", "mp3").audio_only);
    }

    #[test]
    fn running_and_announced_streams_are_live() {
        assert!(video(json!({ "is_live": true, "formats": [] })).live);
        assert!(video(json!({ "live_status": "is_upcoming", "formats": [] })).live);
        assert!(!video(json!({ "live_status": "was_live", "formats": [] })).live);
    }

    #[test]
    fn a_list_is_refused_unless_it_has_one_entry() {
        let parse = |json: Value| parse_info(json.to_string().as_bytes(), "https://a/list");
        let entry = json!({ "title": "Eins", "formats": [] });
        assert_eq!(
            parse(json!({ "_type": "playlist", "entries": [entry, entry] })),
            Err("playlist".into())
        );
        assert_eq!(parse(json!({ "_type": "playlist", "entries": [] })), Err("empty".into()));
        assert!(matches!(parse(json!({ "entries": [entry] })), Ok(Found::Video(info)) if info.title == "Eins"));
        assert_eq!(
            parse(json!({ "entries": [{ "_type": "url", "url": "https://b/v" }] })),
            Ok(Found::Link("https://b/v".into()))
        );
        for useless in ["https://a/list", "file:///x", "abc123"] {
            assert_eq!(
                parse(json!({ "entries": [{ "_type": "url", "url": useless }] })),
                Err("empty".into()),
                "{useless}"
            );
        }
    }

    #[test]
    fn strange_output_is_no_crash() {
        for json in ["", "null", "[]", "{\"formats\":7}", "{\"entries\":[null]}"] {
            assert!(parse_info(json.as_bytes(), "https://a/b").is_err(), "{json}");
        }
        let info =
            video(json!({ "title": 7, "duration": -3, "formats": [{ "vcodec": 1, "height": "x" }, { "vcodec": "vp9", "height": -5 }, 4] }));
        assert_eq!((info.title.as_str(), info.duration_sec, info.heights.len()), ("", 0.0, 0));
    }

    #[test]
    fn reads_the_lines_of_a_download() {
        let parts = parse_line(
            r#"noble:parts:[{"format_id": "2", "filesize_approx": 900, "vcodec": "avc1.64001f"}, {"format_id": "3", "vcodec": "none"}]"#,
        );
        let part = |id: &str, bytes, is_sound| Part {
            id: id.into(),
            bytes,
            is_sound,
        };
        assert_eq!(parts, Some(Line::Parts(vec![part("2", 900.0, false), part("3", 0.0, true)])));
        assert_eq!(parse_line("noble:parts:[]"), Some(Line::Parts(vec![])));
        let load =
            parse_line(r#"noble:load:["mp4",{"downloaded_bytes": 1024, "total_bytes_estimate": 4096.0, "speed": 2048.5, "eta": 8}]"#);
        assert_eq!(
            load,
            Some(Line::Load(Load {
                part: "mp4".into(),
                done: 1024.0,
                total: 4096.0,
                bytes_per_sec: 2048.5,
                eta_sec: 8.0,
            }))
        );
        for none in ["[]", "null"] {
            assert_eq!(
                parse_line(&format!(r#"noble:files:["C:\\Videos\\K\u00e4se.mp4",{none}]"#)),
                Some(Line::Files(vec![r"C:\Videos\Käse.mp4".into()]))
            );
        }
        assert_eq!(
            parse_line(r#"noble:files:["m.mp4",["m.f1.mp4", "m.f2.m4a"]]"#),
            Some(Line::Files(vec!["m.f1.mp4".into(), "m.f2.m4a".into()]))
        );
        assert_eq!(
            parse_line("ERROR: [generic] x: gone"),
            Some(Line::Error("[generic] x: gone".into()))
        );
        for other in [
            "",
            "[download] 5%",
            "noble:",
            "noble:load:{",
            "noble:files:7",
            "noble:files:[7]",
            "noble:new:1",
        ] {
            assert_eq!(parse_line(other), None, "{other}");
        }
    }

    fn load(part: &str, done: f64, total: f64) -> Load {
        Load {
            part: part.into(),
            done,
            total,
            bytes_per_sec: 10.0,
            eta_sec: (total - done) / 10.0,
        }
    }

    #[test]
    fn two_files_become_one_progress() {
        let part = |id: &str, bytes, is_sound| Part {
            id: id.into(),
            bytes,
            is_sound,
        };
        let mut meter = Meter::new(vec![part("v", 300.0, false), part("a", 100.0, true)]);
        let half = meter.add(&load("v", 150.0, 300.0));
        assert_eq!((half.progress, half.eta_sec), (0.375, 25.0));
        assert_eq!(meter.add(&load("a", 50.0, 100.0)).progress, 0.875);
        // Without sizes the picture counts most.
        let mut meter = Meter::new(vec![part("v", 0.0, false), part("a", 100.0, true)]);
        assert!((meter.add(&load("v", 9.0, 9.0)).progress - 0.9).abs() < 1e-9);
        assert!((meter.add(&load("a", 9.0, 9.0)).progress - 1.0).abs() < 1e-9);
    }

    #[test]
    fn progress_never_goes_back() {
        let mut meter = Meter::default();
        assert_eq!(meter.add(&load("", 50.0, 100.0)).progress, 0.5);
        assert_eq!(meter.add(&load("", 60.0, 200.0)).progress, 0.5, "the estimate has grown");
        assert_eq!(meter.add(&load("", 60.0, 0.0)).progress, 0.5, "the size is unknown");
        assert_eq!(meter.add(&load("", 900.0, 200.0)).progress, 1.0);
    }
}

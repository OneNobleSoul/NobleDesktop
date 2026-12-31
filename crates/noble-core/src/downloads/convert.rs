use std::path::Path;

use serde_json::Value;

use super::Speed;

/// What is inside a finished file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Media {
    pub duration_sec: f64,
    is_mp4: bool,
    /// `None` without picture.
    picture: Option<Fits>,
    sound: Option<Fits>,
}

/// Editing programs can open it as it is.
type Fits = bool;

/// Arguments for ffprobe.
pub fn inspect_args(file: &Path) -> Vec<String> {
    let entries = "format=duration,format_name:stream=codec_type,codec_name,pix_fmt:stream_disposition=attached_pic";
    let file = file.display().to_string();
    ["-v", "error", "-show_entries", entries, "-of", "json", &file]
        .map(String::from)
        .into()
}

impl Media {
    /// Reads the output of ffprobe.
    pub fn parse(json: &[u8]) -> Option<Self> {
        let root: Value = serde_json::from_slice(json).ok()?;
        let mut media = Self {
            is_mp4: root["format"]["format_name"].as_str()?.split(',').any(|name| name == "mp4"),
            duration_sec: root["format"]["duration"]
                .as_str()
                .and_then(|text| text.parse().ok())
                .filter(|seconds: &f64| seconds.is_finite() && *seconds > 0.0)
                .unwrap_or(0.0),
            ..Default::default()
        };
        for stream in root["streams"].as_array()? {
            let codec = stream["codec_name"].as_str().unwrap_or_default();
            match stream["codec_type"].as_str()? {
                // A cover is stored as a video with one picture.
                "video" if stream["disposition"]["attached_pic"] == 1 => {}
                "video" => {
                    let is_common = matches!(stream["pix_fmt"].as_str(), Some("yuv420p" | "yuvj420p"));
                    media.picture.get_or_insert(codec == "h264" && is_common);
                }
                "audio" => {
                    media.sound.get_or_insert(codec == "aac");
                }
                _ => {}
            }
        }
        Some(media)
    }
}

/// Arguments for ffmpeg that make a file fit for editing programs. What fits already is copied.
/// `None` when there is nothing to do.
pub fn convert_args(media: &Media, from: &Path, to: &Path) -> Option<Vec<String>> {
    let picture = media.picture?;
    if media.is_mp4 && picture && media.sound != Some(false) {
        return None;
    }
    let (from, to) = (from.display().to_string(), to.display().to_string());
    let mut args = Vec::new();
    let mut add = |more: &[&str]| args.extend(more.iter().map(ToString::to_string));
    add(&["-hide_banner", "-nostdin", "-v", "error", "-progress", "pipe:1", "-i", &from]);
    add(&["-map", "0:v:0", "-map", "0:a:0?"]);
    if picture {
        add(&["-c:v", "copy"]);
    } else {
        // The encoder needs even sides.
        let filter = "crop=trunc(iw/2)*2:trunc(ih/2)*2,format=yuv420p";
        add(&["-c:v", "libx264", "-preset", "veryfast", "-crf", "19", "-vf", filter]);
    }
    if media.sound == Some(true) {
        add(&["-c:a", "copy"]);
    } else {
        add(&["-c:a", "aac", "-b:a", "192k"]);
    }
    add(&["-movflags", "+faststart", "-y", &to]);
    Some(args)
}

/// Reads the progress ffmpeg prints, a block of `key=value` lines at a time.
#[derive(Debug)]
pub struct Conversion {
    duration_sec: f64,
    done_sec: f64,
}

impl Conversion {
    pub fn new(media: &Media) -> Self {
        Self {
            duration_sec: media.duration_sec,
            done_sec: 0.0,
        }
    }

    /// Returns something once per block, if the length of the video is known.
    pub fn read(&mut self, line: &str) -> Option<Speed> {
        let (key, value) = line.trim().split_once('=')?;
        match key {
            // `N/A` before the first picture.
            "out_time_us" => self.done_sec = value.parse().map_or(self.done_sec, |micros: f64| micros.max(0.0) / 1e6),
            "speed" if self.duration_sec > 0.0 => {
                let speed: f64 = value.trim_end_matches('x').trim().parse().unwrap_or(0.0);
                let rest = (self.duration_sec - self.done_sec).max(0.0);
                return Some(Speed {
                    progress: (self.done_sec / self.duration_sec).min(1.0),
                    bytes_per_sec: 0.0,
                    eta_sec: if speed > 0.0 { rest / speed } else { 0.0 },
                });
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn media(format: &str, streams: &str) -> Media {
        Media::parse(format!(r#"{{"streams":[{streams}],"format":{{"format_name":"{format}","duration":"6.0"}}}}"#).as_bytes()).unwrap()
    }

    const MP4: &str = "mov,mp4,m4a,3gp,3g2,mj2";
    const H264: &str = r#"{"codec_type":"video","codec_name":"h264","pix_fmt":"yuv420p","disposition":{"attached_pic":0}}"#;
    const VP9: &str = r#"{"codec_type":"video","codec_name":"vp9","pix_fmt":"yuv420p"}"#;
    const AAC: &str = r#"{"codec_type":"audio","codec_name":"aac"}"#;
    const OPUS: &str = r#"{"codec_type":"audio","codec_name":"opus"}"#;

    fn args(media: &Media) -> Option<String> {
        convert_args(media, Path::new("in.webm"), Path::new("out.mp4")).map(|args| args.join(" "))
    }

    #[test]
    fn a_fitting_file_stays_untouched() {
        assert_eq!(args(&media(MP4, &format!("{H264},{AAC}"))), None);
        assert_eq!(args(&media(MP4, H264)), None, "without sound");
        assert_eq!(args(&media("mp3", AAC)), None, "without picture");
        let cover = r#"{"codec_type":"video","codec_name":"mjpeg","disposition":{"attached_pic":1}}"#;
        assert_eq!(args(&media("mp3", &format!("{AAC},{cover}"))), None, "a cover is no video");
    }

    #[test]
    fn only_what_does_not_fit_is_converted() {
        let all = args(&media("matroska,webm", &format!("{VP9},{OPUS}"))).unwrap();
        assert!(all.contains("-c:v libx264") && all.contains("-c:a aac"), "{all}");
        let sound = args(&media(MP4, &format!("{H264},{OPUS}"))).unwrap();
        assert!(sound.contains("-c:v copy") && sound.contains("-c:a aac"), "{sound}");
        let container = args(&media("matroska,webm", &format!("{H264},{AAC}"))).unwrap();
        assert!(container.contains("-c:v copy") && container.contains("-c:a copy"), "{container}");
        let deep = H264.replace("yuv420p", "yuv420p10le");
        assert!(args(&media(MP4, &deep)).unwrap().contains("libx264"), "ten bits per colour");
    }

    #[test]
    fn unreadable_facts_are_no_media() {
        for json in [
            "",
            "{}",
            r#"{"format":{"format_name":"mp4"}}"#,
            r#"{"streams":[{}],"format":{"format_name":"mp4"}}"#,
        ] {
            assert_eq!(Media::parse(json.as_bytes()), None, "{json}");
        }
    }

    #[test]
    fn progress_comes_from_the_position_in_the_video() {
        let mut conversion = Conversion::new(&media(MP4, H264));
        assert_eq!(conversion.read("out_time_us=N/A"), None);
        assert_eq!(conversion.read("speed=N/A").unwrap().progress, 0.0);
        assert_eq!(conversion.read("out_time_us=1500000"), None);
        let speed = conversion.read("speed= 1.5x").unwrap();
        assert_eq!((speed.progress, speed.eta_sec), (0.25, 3.0));
        conversion.read("out_time_us=9000000");
        assert_eq!(conversion.read("speed=2x").unwrap().progress, 1.0);
        assert_eq!(Conversion::new(&Media::default()).read("speed=2x"), None);
    }
}

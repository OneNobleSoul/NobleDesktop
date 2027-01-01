use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{DownloadQuality, Order, Speed};

/// Kinds of files ffmpeg may open, all of them hold their content themselves. It goes by the content
/// and not by the name, so a hostile server could otherwise send a playlist that makes ffmpeg open a
/// network share.
const FORMATS: &str = "mov,mp4,m4a,3gp,3g2,mj2,matroska,webm,mpegts,mpeg,flv,avi,asf,ogg,mp3,aac,ac3,eac3,wav,flac";
/// Extensions of the family that an mp4 can take in.
const MP4: [&str; 5] = ["mp4", "m4a", "m4v", "m4b", "mov"];

/// A downloaded file and what is inside.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Media {
    pub file: PathBuf,
    pub duration_sec: f64,
    /// Name of ffprobe for the kind of file, such as `mov,mp4,m4a,3gp,3g2,mj2`.
    format: String,
    /// An mp4 that every program can open, and not one made of pieces for a player on a page.
    is_mp4: bool,
    /// `None` without picture.
    picture: Option<Fits>,
    /// Name of the codec, `None` without sound.
    sound: Option<String>,
}

/// Editing programs can open it as it is.
type Fits = bool;

/// Arguments for ffprobe. It stays silent, because its messages would get between the facts.
pub fn inspect_args(file: &Path) -> Vec<String> {
    let entries =
        "format=duration,format_name:format_tags=major_brand:stream=codec_type,codec_name,pix_fmt:stream_disposition=attached_pic";
    let file = file.display().to_string();
    #[rustfmt::skip]
    let args = ["-v", "quiet", "-format_whitelist", FORMATS, "-show_entries", entries, "-of", "json", &file];
    args.map(String::from).into()
}

impl Media {
    /// Reads the output of ffprobe. The error is a code like those of [`super::problem`]: `empty`
    /// when the file is no video and no sound.
    pub fn parse(file: &Path, json: &[u8]) -> Result<Self, &'static str> {
        let root: Value = serde_json::from_slice(json).map_err(|_| "convert")?;
        let format = root["format"]["format_name"].as_str().ok_or("empty")?;
        let mut media = Self {
            file: file.into(),
            is_mp4: format.split(',').any(|name| name == "mp4") && root["format"]["tags"]["major_brand"] != "dash",
            format: format.into(),
            duration_sec: root["format"]["duration"]
                .as_str()
                .and_then(|text| text.parse().ok())
                .filter(|seconds: &f64| seconds.is_finite() && *seconds > 0.0)
                .unwrap_or(0.0),
            ..Default::default()
        };
        let streams = root["streams"].as_array().ok_or("convert")?;
        // ffprobe says nothing at all about a track it does not know, such as the ad markers of some
        // broadcasters. That is no reason to give up on picture and sound beside it.
        if !streams.is_empty() && streams.iter().all(|stream| stream["codec_type"].as_str().is_none()) {
            return Err("convert");
        }
        for stream in streams {
            let codec = stream["codec_name"].as_str().unwrap_or_default();
            match stream["codec_type"].as_str().unwrap_or_default() {
                // A cover is stored as a video with one picture.
                "video" if stream["disposition"]["attached_pic"] == 1 => {}
                "video" => {
                    let is_common = matches!(stream["pix_fmt"].as_str(), Some("yuv420p" | "yuvj420p"));
                    media.picture.get_or_insert(codec == "h264" && is_common);
                }
                "audio" => {
                    media.sound.get_or_insert_with(|| codec.into());
                }
                _ => {}
            }
        }
        Ok(media)
    }

    fn has_extension(&self, known: &[&str]) -> bool {
        let extension = self.file.extension().and_then(|e| e.to_str()).unwrap_or_default();
        known.iter().any(|known| extension.eq_ignore_ascii_case(known))
    }

    /// The pieces of a stream one after the other. Their name promises more than that.
    fn is_loose(&self) -> bool {
        matches!(self.format.as_str(), "mpegts" | "aac") && self.has_extension(&MP4)
    }
}

/// Arguments for ffmpeg that turn the downloaded parts into the file the user wants, and the path of
/// that file. What fits already is copied. `None` when the only part can stay as it is.
pub fn convert_args(order: &Order, parts: &[Media]) -> Option<(PathBuf, Vec<String>)> {
    let first = parts.first()?;
    let is_single = parts.len() == 1;
    let wants_picture = order.quality != DownloadQuality::Audio;
    let picture = parts.iter().position(|part| part.picture.is_some()).filter(|_| wants_picture);
    // Whoever brings the sound separately means that one.
    let sound = parts.iter().rposition(|part| part.sound.is_some());
    let codec = sound.and_then(|at| parts[at].sound.as_deref());

    // Empty where nothing has to be converted.
    let (mut picture_args, mut sound_args) = (vec![], vec![]);
    let extension = if !wants_picture {
        let is_mp3 = first.format == "mp3" && first.has_extension(&["mp3"]);
        let is_m4a = first.is_mp4 && first.has_extension(&["m4a"]) && first.picture.is_none() && codec == Some("aac");
        if is_mp3 || is_m4a {
            return None;
        }
        if codec == Some("mp3") {
            "mp3"
        } else {
            sound_args = to_aac(codec);
            "m4a"
        }
    } else if let Some(at) = picture.filter(|_| order.compatible) {
        if parts[at].picture == Some(false) {
            // The encoder needs even sides.
            let filter = "crop=trunc(iw/2)*2:trunc(ih/2)*2,format=yuv420p";
            picture_args = vec!["-c:v", "libx264", "-preset", "veryfast", "-crf", "19", "-vf", filter];
        }
        sound_args = to_aac(codec);
        if is_single && first.is_mp4 && picture_args.is_empty() && sound_args.is_empty() {
            return None;
        }
        "mp4"
    } else if is_single && !first.is_loose() {
        return None;
    } else if parts.iter().all(|part| part.has_extension(&MP4)) {
        "mp4"
    } else if parts.iter().all(|part| part.has_extension(&["webm"])) {
        "webm"
    } else {
        "mkv"
    };

    let to = first.file.with_file_name(format!("finished.{extension}"));
    let mut args: Vec<String> = ["-hide_banner", "-nostdin", "-v", "error", "-progress", "pipe:1"]
        .map(String::from)
        .into();
    let mut add = |more: &[&str]| args.extend(more.iter().map(ToString::to_string));
    for part in parts {
        add(&["-format_whitelist", FORMATS, "-i", &part.file.display().to_string()]);
    }
    if let Some(at) = picture {
        add(&["-map", &format!("{at}:v:0")]);
    }
    add(&[
        "-map",
        &format!("{}:a:0{}", sound.unwrap_or(0), if picture.is_some() { "?" } else { "" }),
    ]);
    // Later options win.
    add(&["-c", "copy"]);
    add(&picture_args);
    add(&sound_args);
    if MP4.contains(&extension) {
        add(&["-movflags", "+faststart"]);
    }
    add(&["-y", &to.display().to_string()]);
    Some((to, args))
}

/// Empty when it is AAC already, or when there is no sound.
fn to_aac(codec: Option<&str>) -> Vec<&'static str> {
    match codec {
        None | Some("aac") => vec![],
        Some(_) => vec!["-c:a", "aac", "-b:a", "192k"],
    }
}

/// Reads the progress ffmpeg prints, a block of `key=value` lines at a time.
#[derive(Debug)]
pub struct Conversion {
    duration_sec: f64,
    done_sec: f64,
}

impl Conversion {
    pub fn new(parts: &[Media]) -> Self {
        Self {
            duration_sec: parts.iter().map(|part| part.duration_sec).fold(0.0, f64::max),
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

    fn media(file: &str, format: &str, streams: &str) -> Media {
        let json = format!(r#"{{"streams":[{streams}],"format":{{"format_name":"{format}","duration":"6.0"}}}}"#);
        Media::parse(Path::new(file), json.as_bytes()).unwrap()
    }

    const MP4: &str = "mov,mp4,m4a,3gp,3g2,mj2";
    const WEBM: &str = "matroska,webm";
    const H264: &str = r#"{"codec_type":"video","codec_name":"h264","pix_fmt":"yuv420p","disposition":{"attached_pic":0}}"#;
    const VP9: &str = r#"{"codec_type":"video","codec_name":"vp9","pix_fmt":"yuv420p"}"#;
    const AAC: &str = r#"{"codec_type":"audio","codec_name":"aac"}"#;
    const OPUS: &str = r#"{"codec_type":"audio","codec_name":"opus"}"#;
    const MP3: &str = r#"{"codec_type":"audio","codec_name":"mp3"}"#;

    fn order(quality: DownloadQuality, compatible: bool) -> Order {
        Order {
            quality,
            compatible,
            ..Default::default()
        }
    }

    /// Everything ffmpeg gets for a video that has to be compatible.
    fn args(parts: &[Media]) -> Option<String> {
        convert_args(&order(DownloadQuality::Best, true), parts).map(|(_, args)| args.join(" "))
    }

    fn result(order: &Order, parts: &[Media]) -> Option<String> {
        convert_args(order, parts).map(|(file, _)| file.display().to_string().replace('\\', "/"))
    }

    #[test]
    fn a_fitting_file_stays_untouched() {
        assert_eq!(args(&[media("a.mp4", MP4, &format!("{H264},{AAC}"))]), None);
        assert_eq!(args(&[media("a.mp4", MP4, H264)]), None, "without sound");
        assert_eq!(args(&[media("a.mp3", "mp3", AAC)]), None, "without picture");
        let cover = r#"{"codec_type":"video","codec_name":"mjpeg","disposition":{"attached_pic":1}}"#;
        assert_eq!(
            args(&[media("a.mp3", "mp3", &format!("{AAC},{cover}"))]),
            None,
            "a cover is no video"
        );
    }

    #[test]
    fn only_what_does_not_fit_is_converted() {
        let all = args(&[media("a.webm", WEBM, &format!("{VP9},{OPUS}"))]).unwrap();
        assert!(all.contains("-c:v libx264") && all.contains("-c:a aac"), "{all}");
        let sound = args(&[media("a.mp4", MP4, &format!("{H264},{OPUS}"))]).unwrap();
        assert!(!sound.contains("-c:v") && sound.contains("-c copy -c:a aac"), "{sound}");
        let container = args(&[media("a.mkv", WEBM, &format!("{H264},{AAC}"))]).unwrap();
        assert!(container.contains("-c copy -movflags"), "{container}");
        let deep = H264.replace("yuv420p", "yuv420p10le");
        assert!(
            args(&[media("a.mp4", MP4, &deep)]).unwrap().contains("libx264"),
            "ten bits per colour"
        );
        let pieces = format!(r#"{{"streams":[{H264}],"format":{{"format_name":"{MP4}","tags":{{"major_brand":"dash"}}}}}}"#);
        let pieces = Media::parse(Path::new("a.mp4"), pieces.as_bytes()).unwrap();
        assert!(args(&[pieces]).unwrap().contains("-c copy -movflags"), "pieces for a player");
    }

    #[test]
    fn two_parts_become_one_file() {
        let (picture, sound) = (media("d/m.f1.webm", WEBM, VP9), media("d/m.f2.m4a", MP4, AAC));
        let as_it_is = order(DownloadQuality::P1080, false);
        assert_eq!(result(&as_it_is, &[picture.clone(), sound.clone()]).unwrap(), "d/finished.mkv");
        let webm = media("d/m.f2.webm", WEBM, OPUS);
        assert_eq!(result(&as_it_is, &[picture.clone(), webm]).unwrap(), "d/finished.webm");
        let mp4 = media("d/m.f1.mp4", "mpegts", &format!("{H264},{OPUS}"));
        assert_eq!(result(&as_it_is, &[mp4.clone(), sound.clone()]).unwrap(), "d/finished.mp4");
        let both = args(&[mp4, sound.clone()]).unwrap();
        assert!(both.contains("-map 0:v:0 -map 1:a:0? -c copy -movflags"), "{both}");
        let converted = args(&[picture, sound]).unwrap();
        assert!(converted.contains("-c:v libx264") && !converted.contains("-c:a"), "{converted}");
    }

    #[test]
    fn pieces_of_a_stream_get_a_real_container() {
        let stream = media("a.mp4", "mpegts", &format!("{H264},{AAC}"));
        let as_it_is = order(DownloadQuality::Best, false);
        assert_eq!(result(&as_it_is, &[stream]).unwrap(), "finished.mp4");
        for fine in [
            media("a.ts", "mpegts", &format!("{H264},{AAC}")),
            media("a.webm", WEBM, VP9),
            media("a.mp4", MP4, VP9),
        ] {
            assert_eq!(result(&as_it_is, std::slice::from_ref(&fine)), None, "{fine:?}");
        }
    }

    #[test]
    fn sound_becomes_mp3_or_m4a() {
        let audio = order(DownloadQuality::Audio, true);
        assert_eq!(result(&audio, &[media("a.mp3", "mp3", MP3)]), None);
        assert_eq!(result(&audio, &[media("a.m4a", MP4, AAC)]), None);
        for (from, to, options) in [
            (media("a.mp4", MP4, &format!("{H264},{AAC}")), "m4a", "-map 0:a:0 -c copy -movflags"),
            (media("a.webm", WEBM, OPUS), "m4a", "-map 0:a:0 -c copy -c:a aac"),
            (media("a.mp4", MP4, &format!("{H264},{MP3}")), "mp3", "-map 0:a:0 -c copy -y"),
        ] {
            let (file, args) = convert_args(&audio, &[from]).unwrap();
            assert_eq!(file.extension().unwrap(), to);
            assert!(args.join(" ").contains(options), "{args:?}");
        }
    }

    #[test]
    fn only_files_without_references_are_opened() {
        let limits = |args: &[String], file: &str| {
            let at = args.iter().position(|arg| arg == "-format_whitelist").unwrap();
            let formats: Vec<&str> = args[at + 1].split(',').collect();
            for bad in ["dash", "hls", "concat", "sdp", "image2", "webm_dash_manifest"] {
                assert!(!formats.contains(&bad), "{bad}");
            }
            assert!(at < args.iter().position(|arg| arg == file).unwrap(), "it has to come first");
        };
        limits(&inspect_args(Path::new("a.mp4")), "a.mp4");
        let parts = [media("a.webm", WEBM, VP9), media("b.webm", WEBM, OPUS)];
        let (_, args) = convert_args(&Order::default(), &parts).unwrap();
        limits(&args, "a.webm");
        limits(&args[args.iter().position(|arg| arg == "a.webm").unwrap()..], "b.webm");
    }

    #[test]
    fn unreadable_facts_are_no_media() {
        for (json, problem) in [
            ("", "convert"),
            ("{}", "empty"),
            (r#"{"format":{"format_name":"mp4"}}"#, "convert"),
            (r#"{"streams":[{}],"format":{"format_name":"mp4"}}"#, "convert"),
        ] {
            assert_eq!(Media::parse(Path::new("a.mp4"), json.as_bytes()), Err(problem), "{json}");
        }
    }

    #[test]
    fn an_unknown_track_does_not_matter() {
        let json = r#"{"streams":[{"codec_type":"video","codec_name":"h264","pix_fmt":"yuv420p"},
            {"codec_type":"audio","codec_name":"aac"},{}],"format":{"format_name":"mpegts"}}"#;
        let media = Media::parse(Path::new("a.mp4"), json.as_bytes()).unwrap();
        assert_eq!((media.picture, media.sound.as_deref()), (Some(true), Some("aac")));
    }

    #[test]
    fn progress_comes_from_the_position_in_the_video() {
        let mut conversion = Conversion::new(&[media("a.mp4", MP4, H264), Media::default()]);
        assert_eq!(conversion.read("out_time_us=N/A"), None);
        assert_eq!(conversion.read("speed=N/A").unwrap().progress, 0.0);
        assert_eq!(conversion.read("out_time_us=1500000"), None);
        let speed = conversion.read("speed= 1.5x").unwrap();
        assert_eq!((speed.progress, speed.eta_sec), (0.25, 3.0));
        conversion.read("out_time_us=9000000");
        assert_eq!(conversion.read("speed=2x").unwrap().progress, 1.0);
        assert_eq!(Conversion::new(&[Media::default()]).read("speed=2x"), None);
    }
}

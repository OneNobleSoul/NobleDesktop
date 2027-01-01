use super::DownloadQuality;

/// Variable with the folder yt-dlp works in. yt-dlp replaces variables in paths, so characters
/// like `%` in the name of a folder would change it if the path were an argument itself.
pub const WORK_DIR: &str = "NOBLE_WORK";

const MAX_URL: usize = 4096;
/// No folder on Windows can have this name.
const NO_FOLDER: &str = "<none>";
/// First version that knows `--js-runtimes`.
const JS_RUNTIMES: &str = "2025.11.12";

/// What the user wants to have.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Order {
    pub url: String,
    pub quality: DownloadQuality,
    /// H.264 and AAC, so editing programs can open the file.
    pub compatible: bool,
}

/// What is installed on this PC.
#[derive(Debug, Clone, Default)]
pub struct Tools {
    /// Version of yt-dlp, `2026.12.12`.
    pub version: String,
    /// Folder with ffmpeg and ffprobe.
    pub ffmpeg: Option<String>,
}

/// The link without outer spaces, if it is one of a web page.
pub fn check_url(text: &str) -> Option<&str> {
    let url = text.trim();
    let rest = ["https://", "http://"]
        .iter()
        .find(|scheme| url.get(..scheme.len()).is_some_and(|start| start.eq_ignore_ascii_case(scheme)))
        .map(|scheme| &url[scheme.len()..])?;
    let has_host = rest.starts_with(|c: char| c.is_alphanumeric() || c == '[');
    let is_clean = !url.contains(|c: char| c.is_whitespace() || c.is_control());
    (has_host && is_clean && url.len() <= MAX_URL).then_some(url)
}

/// Asks for title and formats. `flat` does not look into the entries of a playlist.
pub fn probe_args(url: &str, tools: &Tools, flat: bool) -> Vec<String> {
    let mut args = common(tools);
    // Two entries are enough to tell a playlist from a page with one video.
    args.extend(["--dump-single-json", "--playlist-items", "1:2"].map(String::from));
    if flat {
        args.push("--flat-playlist".into());
    }
    finish(args, url)
}

/// Downloads into [`WORK_DIR`]. [`super::parse_line`] reads what this prints.
pub fn download_args(order: &Order, tools: &Tools) -> Vec<String> {
    // Only the app itself uses it, see [`common`]. This decides which files it can work with.
    let has_ffmpeg = tools.ffmpeg.is_some();
    let mut args = common(tools);
    let mut add = |more: &[&str]| args.extend(more.iter().map(ToString::to_string));
    #[rustfmt::skip]
    add(&[
        "--playlist-items", "1",
        "--match-filters", "!is_live",
        "--abort-on-unavailable-fragments",
        "--concurrent-fragments", "4",
        "--no-mtime",
        // Some sites ask for ffmpeg here, but most streams load without it.
        "--downloader", "m3u8:native",
        "--paths", concat!("home:$", "NOBLE_WORK"),
        "--output", "media.%(ext)s",
        "--newline",
        "--progress",
        "--print", "before_dl:noble:parts:%(requested_formats.:.{format_id,filesize,filesize_approx,vcodec})j",
        "--progress-template", "download:noble:load:[%(info.format_id)j,%(progress.{downloaded_bytes,total_bytes,total_bytes_estimate,speed,eta})j]",
        "--print", "after_move:noble:files:[%(filepath)j,%(requested_formats.:.filepath)j]",
    ]);

    if order.quality == DownloadQuality::Audio {
        add(&["--format-sort", "lang,quality,acodec:aac"]);
        // Without ffmpeg the sound cannot be taken out of a video.
        add(&["--format", if has_ffmpeg { "ba/b" } else { "ba" }]);
        return finish(args, &order.url);
    }

    // `res` is the shorter side. Other than a filter, it also finds something above the limit
    // when there is nothing below. It comes first, because other fields may prefer small formats.
    let limit = match order.quality {
        DownloadQuality::P2160 => "res:2160",
        DownloadQuality::P1440 => "res:1440",
        DownloadQuality::P1080 => "res:1080",
        DownloadQuality::P720 => "res:720",
        DownloadQuality::Best | DownloadQuality::Audio => "res",
    };
    if order.compatible {
        // The language counts more than the format of the sound, which is quick to convert.
        let sort = format!("{limit},vcodec:h264,hdr:SDR,lang,quality,fps,acodec:aac");
        add(&["--format-sort", &sort]);
    } else {
        add(&["--format-sort", limit]);
    }
    // Picture and sound may come in two files, which need ffmpeg to become one.
    add(&["--format", if has_ffmpeg { "bv*+ba/b" } else { "b" }]);
    finish(args, &order.url)
}

/// Settings, plugins and commands of the user stay out: they could change what is downloaded and
/// where it goes. Plugins are switched off with a variable, see the caller.
///
/// yt-dlp gets no ffmpeg either. It would open whatever the server has sent with it, and a playlist
/// disguised as a video can point to a network share, where Windows signs in by itself.
fn common(tools: &Tools) -> Vec<String> {
    #[rustfmt::skip]
    let mut args: Vec<String> = [
        "--no-config", "--no-warnings", "--no-playlist",
        "--socket-timeout", "20",
        "--ffmpeg-location", NO_FOLDER,
    ].map(String::from).into();
    if tools.version.as_str() >= JS_RUNTIMES {
        args.extend(["--js-runtimes", "deno", "--js-runtimes", "node"].map(String::from));
    }
    args
}

/// Nothing behind `--` is read as an option.
fn finish(mut args: Vec<String>, url: &str) -> Vec<String> {
    args.extend(["--".into(), url.into()]);
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tools() -> Tools {
        Tools {
            version: "2026.12.12".into(),
            ffmpeg: Some(r"C:\Tools".into()),
        }
    }

    fn order(quality: DownloadQuality, compatible: bool) -> Order {
        Order {
            url: "https://example.org/v".into(),
            quality,
            compatible,
        }
    }

    fn value<'a>(args: &'a [String], option: &str) -> &'a str {
        let at = args
            .iter()
            .position(|arg| arg == option)
            .unwrap_or_else(|| panic!("{option} is missing"));
        &args[at + 1]
    }

    #[test]
    fn only_links_to_web_pages_are_accepted() {
        assert_eq!(
            check_url("  https://example.org/a?b=1&c=ü \n"),
            Some("https://example.org/a?b=1&c=ü")
        );
        assert!(check_url("HTTP://[::1]:80/").is_some());
        for text in [
            "",
            "example.org",
            "file:///C:/Windows/win.ini",
            "ytsearch:cats",
            "--exec calc",
            "https://",
            "https:///etc",
            "https://a b",
            "https://a\u{0}b",
            "javascript:alert(1)//https://example.org",
            "ürl",
        ] {
            assert_eq!(check_url(text), None, "{text:?}");
        }
        assert_eq!(check_url(&format!("https://a/{}", "x".repeat(MAX_URL))), None);
    }

    #[test]
    fn the_link_is_never_an_option() {
        let evil = "--exec=calc";
        let order = Order {
            url: evil.into(),
            ..Default::default()
        };
        for args in [
            download_args(&order, &tools()),
            probe_args(evil, &tools(), true),
            probe_args(evil, &tools(), false),
        ] {
            assert_eq!(args[args.len() - 2..], ["--", evil]);
            assert_eq!(args.iter().filter(|arg| *arg == evil).count(), 1);
            for needed in ["--no-config", "--no-playlist"] {
                assert!(args.iter().any(|arg| arg == needed), "{needed}");
            }
        }
    }

    #[test]
    fn the_folder_is_passed_as_the_variable_with_that_name() {
        let args = download_args(&Order::default(), &tools());
        assert_eq!(value(&args, "--paths"), format!("home:${WORK_DIR}"));
    }

    /// yt-dlp opens files with ffmpeg in more ways than its options can limit.
    #[test]
    fn yt_dlp_never_gets_ffmpeg() {
        let audio = order(DownloadQuality::Audio, true);
        for args in [
            download_args(&order(DownloadQuality::Best, true), &tools()),
            download_args(&audio, &tools()),
            probe_args("x", &tools(), true),
        ] {
            assert_eq!(value(&args, "--ffmpeg-location"), NO_FOLDER);
            assert!(!args.contains(&r"C:\Tools".to_string()));
        }
    }

    #[test]
    fn quality_and_compatibility_choose_the_formats() {
        let args = download_args(&order(DownloadQuality::P1080, true), &tools());
        assert!(value(&args, "--format-sort").starts_with("res:1080,vcodec:h264,"));
        assert_eq!(value(&args, "--format"), "bv*+ba/b");
        let args = download_args(&order(DownloadQuality::Best, false), &tools());
        assert_eq!(value(&args, "--format-sort"), "res");
        let args = download_args(&order(DownloadQuality::Audio, true), &tools());
        assert_eq!(value(&args, "--format"), "ba/b");
    }

    #[test]
    fn without_ffmpeg_only_finished_files_are_chosen() {
        let none = Tools::default();
        let args = download_args(&order(DownloadQuality::Best, true), &none);
        assert_eq!(value(&args, "--format"), "b");
        let args = download_args(&order(DownloadQuality::Audio, true), &none);
        assert_eq!(value(&args, "--format"), "ba");
    }

    #[test]
    fn old_versions_do_not_get_options_they_reject() {
        let version = |version: &str| {
            let tools = Tools {
                version: version.into(),
                ffmpeg: None,
            };
            probe_args("x", &tools, true).contains(&"--js-runtimes".to_string())
        };
        assert!(!version(""));
        assert!(!version("2025.10.22"));
        assert!(version("2025.11.12"));
        assert!(version("2026.01.02.232900"));
    }
}

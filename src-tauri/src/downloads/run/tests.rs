//! The ignored tests need yt-dlp and ffmpeg. They check that both still understand our arguments
//! and that we understand their output: `cargo test -p nobledesktop downloads -- --ignored`

use std::io::Write;
use std::net::TcpListener;
use std::sync::Arc;

use noble_core::downloads::DownloadQuality;

use super::*;

struct Site {
    dir: Folder,
    address: String,
}

/// A small web server for one folder. Files below `/slow/` take a few seconds.
fn site() -> Site {
    let dir = Folder::temporary().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let root = dir.0.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let root = root.clone();
            std::thread::spawn(move || {
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
                let request = lines.next().unwrap_or_default();
                lines.find(String::is_empty);
                let path = request.split(' ').nth(1).unwrap_or_default();
                let (path, is_slow) = path.strip_prefix("/slow").map_or((path, false), |path| (path, true));
                let Ok(body) = std::fs::read(root.join(path.trim_start_matches('/'))) else {
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    return;
                };
                let kind = match path.rsplit('.').next() {
                    Some("html") => "text/html",
                    Some("mp4") => "video/mp4",
                    _ => "application/octet-stream",
                };
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                for chunk in body.chunks(if is_slow { 2048 } else { body.len().max(1) }) {
                    if stream.write_all(chunk).is_err() {
                        return;
                    }
                    if is_slow {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                }
            });
        }
    });
    Site { dir, address }
}

impl Site {
    fn with(self, name: &str, args: &str) -> Self {
        let sources = "-v error -f lavfi -i testsrc2=s=320x180:r=10:d=3 -f lavfi -i sine=440:d=3";
        let status = Command::new("ffmpeg")
            .args(sources.split(' '))
            .args(args.split(' '))
            .arg(self.dir.0.join(name))
            .status();
        assert!(status.unwrap().success(), "{name}");
        self
    }

    fn text(self, name: &str, text: &str) -> Self {
        std::fs::write(self.dir.0.join(name), text).unwrap();
        self
    }

    fn page(self, name: &str, videos: &str) -> Self {
        self.text(name, &format!("<html><title>Seite</title>{videos}</html>"))
    }

    fn url(&self, name: &str) -> String {
        format!("{}/{name}", self.address)
    }
}

const H264: &str = "-c:v libx264 -pix_fmt yuv420p -c:a aac";
const VP9: &str = "-c:v libvpx-vp9 -deadline realtime -c:a libopus";

#[derive(Debug, PartialEq)]
struct Report {
    outcome: Result<String, Failure>,
    converted: bool,
    /// What is in the folder afterwards.
    files: Vec<String>,
}

fn download(site: &Site, name: &str, quality: DownloadQuality, compatible: bool) -> Report {
    let target = Folder::temporary().unwrap();
    download_to(&target, site, name, quality, compatible)
}

fn download_to(target: &Folder, site: &Site, name: &str, quality: DownloadQuality, compatible: bool) -> Report {
    let programs = Programs::ready().expect("yt-dlp in the search path");
    let order = Order {
        url: site.url(name),
        quality,
        compatible,
    };
    // The folder has characters that mean something in arguments, variables and templates.
    let folder = target.0.join("100% $HOME %(title)s ü");
    let task = Task {
        id: &new_id(),
        title: "Käse: 50%?",
        order: &order,
        folder: &folder,
        group: &Group::new().unwrap(),
    };
    let (mut converted, mut last) = (false, 0.0);
    let outcome = fetch(&programs, &task, |step| match step {
        Step::Load(speed) => {
            assert!((last..=1.0).contains(&speed.progress));
            last = speed.progress;
        }
        Step::Convert(speed) => converted |= speed.progress > 0.0,
    });
    let mut files: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    Report {
        outcome: outcome.map(|path| {
            assert_eq!(path.parent(), Some(folder.as_path()));
            path.file_name().unwrap().to_str().unwrap().to_owned()
        }),
        converted,
        files,
    }
}

fn done(name: &str, converted: bool) -> Report {
    Report {
        outcome: Ok(name.into()),
        converted,
        files: vec![name.into()],
    }
}

fn failed(problem: &str) -> Report {
    Report {
        outcome: Err(problem.to_owned().into()),
        converted: false,
        files: vec![],
    }
}

#[test]
#[ignore = "needs yt-dlp and ffmpeg"]
fn files_arrive_with_their_name_and_format() {
    use DownloadQuality::{Audio, Best};
    let site = site().with("a.mp4", H264).with("b.webm", VP9).with("c.mp3", "-map 1:a");
    assert_eq!(download(&site, "a.mp4", Best, true), done("Käse- 50%.mp4", false));
    assert_eq!(download(&site, "b.webm", Best, false), done("Käse- 50%.webm", false));
    assert_eq!(download(&site, "b.webm", Best, true), done("Käse- 50%.mp4", true));
    assert_eq!(download(&site, "a.mp4", Audio, true), done("Käse- 50%.m4a", true));
    assert_eq!(download(&site, "b.webm", Audio, true), done("Käse- 50%.m4a", true));
    assert_eq!(download(&site, "c.mp3", Audio, true), done("Käse- 50%.mp3", false));

    let target = Folder::temporary().unwrap();
    for name in ["Käse- 50%.mp4", "Käse- 50% (2).mp4"] {
        assert_eq!(download_to(&target, &site, "a.mp4", Best, true).outcome, Ok(name.into()));
    }
}

#[test]
#[ignore = "needs yt-dlp and ffmpeg"]
fn separate_streams_become_one_file() {
    let streams = "-map 0:v -map 0:v -map 1:a -c:v:0 libx264 -s:v:0 160x90 -c:v:1 libx264 -pix_fmt yuv420p -c:a aac";
    let site = site().with("v.mpd", &format!("{streams} -f dash"));
    let programs = Programs::ready().unwrap();
    let info = probe(&programs, &Group::new().unwrap(), &site.url("v.mpd")).unwrap();
    assert_eq!((&info.heights, &info.h264_heights), (&vec![180, 90], &vec![180, 90]));
    assert_eq!(download(&site, "v.mpd", DownloadQuality::P1080, true), done("Käse- 50%.mp4", true));
}

fn playlist(segment: &str) -> String {
    format!("#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:3\n#EXTINF:3,\n{segment}\n#EXT-X-ENDLIST\n")
}

/// A stream with the sound in a playlist of its own.
fn playlists(picture: &str, sound: &str) -> String {
    [
        "#EXTM3U",
        &format!(r#"#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="a",NAME="de",DEFAULT=YES,URI="{sound}""#),
        r#"#EXT-X-STREAM-INF:BANDWIDTH=900000,RESOLUTION=320x180,CODECS="avc1.64001f,mp4a.40.2",AUDIO="a""#,
        picture,
    ]
    .join("\n")
}

#[test]
#[ignore = "needs yt-dlp and ffmpeg"]
fn streams_become_real_files() {
    use DownloadQuality::{Audio, Best};
    let site = site()
        .with("v.ts", "-map 0:v -c:v libx264 -pix_fmt yuv420p -f mpegts")
        .with("a.ts", "-map 1:a -c:a aac -f mpegts")
        .text("v.m3u8", &playlist("v.ts"))
        .text("a.m3u8", &playlist("a.ts"))
        .text("both.m3u8", &playlists("v.m3u8", "a.m3u8"));
    for (name, quality, compatible, extension) in [
        ("v.m3u8", Best, true, "mp4"),
        ("v.m3u8", Best, false, "mp4"),
        ("both.m3u8", Best, true, "mp4"),
        ("both.m3u8", Best, false, "mp4"),
        ("both.m3u8", Audio, true, "m4a"),
    ] {
        let report = download(&site, name, quality, compatible);
        assert_eq!(
            report,
            done(&format!("Käse- 50%.{extension}"), true),
            "{name} {quality:?} {compatible}"
        );
    }
}

/// ffmpeg follows the reference in such a file, on Windows also to a network share.
#[test]
#[ignore = "needs yt-dlp and ffmpeg"]
fn a_playlist_that_calls_itself_a_video_leads_nowhere() {
    use DownloadQuality::{Audio, Best};
    let site = site().with("local.mp4", H264).with("v.ts", "-map 0:v -c:v libx264 -f mpegts");
    let local = site.dir.0.join("local.mp4").display().to_string();
    let manifest = format!(
        r#"<MPD xmlns="urn:mpeg:dash:schema:mpd:2011" type="static" mediaPresentationDuration="PT3S" profiles="urn:mpeg:dash:profile:isoff-on-demand:2011">
        <Period><AdaptationSet contentType="video"><Representation id="1" bandwidth="1000" mimeType="video/mp4" codecs="avc1.64001f">
        <BaseURL>{local}</BaseURL></Representation></AdaptationSet></Period></MPD>"#
    );
    let site = site
        .text("evil.mp4", &manifest)
        .text("evil.ts", &manifest)
        .text("evil.m3u8", &playlist("evil.ts"))
        .text("v.m3u8", &playlist("v.ts"))
        .text("sound.m3u8", &playlists("v.m3u8", "evil.m3u8"));
    let follows = Command::new("ffprobe")
        .args(["-v", "quiet"])
        .arg(site.dir.0.join("evil.mp4"))
        .status();
    assert!(follows.unwrap().success(), "without a limit it opens the other file");
    for name in ["evil.mp4", "evil.m3u8", "sound.m3u8"] {
        for (quality, compatible) in [(Best, true), (Best, false), (Audio, true)] {
            assert_eq!(download(&site, name, quality, compatible), failed("empty"), "{name} {quality:?}");
        }
    }
}

#[test]
#[ignore = "needs yt-dlp and ffmpeg"]
fn files_that_are_no_media_are_not_kept() {
    let site = site().text("Film.asx", "<asx></asx>");
    let site = site.page("asx.html", r#"<video><source src="Film.asx" type="video/mp4"></video>"#);
    for name in ["Film.asx", "asx.html"] {
        let report = download(&site, name, DownloadQuality::Best, true);
        assert_eq!(report.files, [""; 0], "{name}: {:?}", report.outcome);
    }
}

#[test]
#[ignore = "needs yt-dlp and ffmpeg"]
fn problems_get_a_name() {
    let video = r#"<video src="a.mp4"></video>"#;
    let site = site()
        .with("a.mp4", H264)
        .page("none.html", "")
        .page("one.html", video)
        .page("two.html", &format!(r#"{video}<video src="b.mp4"></video>"#));
    let programs = Programs::ready().unwrap();
    let look = |name: &str| probe(&programs, &Group::new().unwrap(), &site.url(name)).map(|info| info.title);
    assert_eq!(look("a.mp4"), Ok("a".into()));
    assert!(look("one.html").unwrap().starts_with("Seite"));
    assert_eq!(look("two.html"), Err("playlist".into()));
    assert_eq!(look("none.html"), Err("unsupported".into()));
    assert_eq!(look("missing.mp4"), Err("gone".into()));
    let nobody = "http://127.0.0.1:9/a.mp4";
    assert_eq!(probe(&programs, &Group::new().unwrap(), nobody).unwrap_err(), "offline");
    assert_eq!(download(&site, "missing.mp4", DownloadQuality::Best, true), failed("gone"));
}

#[test]
#[ignore = "needs yt-dlp and ffmpeg"]
fn cancelling_leaves_nothing_behind() {
    let site = site().with("a.mp4", H264);
    let programs = Programs::ready().unwrap();
    let target = Folder::temporary().unwrap();
    let group = Arc::new(Group::new().unwrap());
    let order = Order {
        url: site.url("slow/a.mp4"),
        ..Default::default()
    };
    let task = Task {
        id: &new_id(),
        title: "x",
        order: &order,
        folder: &target.0,
        group: &group,
    };
    let mut stopped = None;
    let outcome = fetch(&programs, &task, |_| {
        let end = || {
            assert_eq!(
                std::fs::read_dir(&target.0).unwrap().count(),
                1,
                "the folder with the unfinished file"
            );
            group.end();
            Instant::now()
        };
        stopped.get_or_insert_with(end);
    });
    assert!(outcome.is_err());
    assert!(stopped.unwrap().elapsed() < Duration::from_secs(2));
    assert_eq!(std::fs::read_dir(&target.0).unwrap().count(), 0);
}

#[test]
fn only_old_folders_of_ours_are_leftovers() {
    let parent = Folder::temporary().unwrap();
    let make = |name: &str| std::fs::create_dir(parent.0.join(name)).unwrap();
    make(".nobledesktop-0123456789abcdef");
    make(".nobledesktop-photos");
    make("Urlaub");
    std::fs::write(parent.0.join(".nobledesktop-fedcba9876543210"), "a file").unwrap();
    let names = || std::fs::read_dir(&parent.0).unwrap().count();
    remove_leftovers(&parent.0, SystemTime::now() - Duration::from_secs(60));
    assert_eq!(names(), 4, "this run still needs it");
    remove_leftovers(&parent.0, SystemTime::now() + Duration::from_secs(60));
    assert_eq!(names(), 3);
    assert!(!parent.0.join(".nobledesktop-0123456789abcdef").exists());
}

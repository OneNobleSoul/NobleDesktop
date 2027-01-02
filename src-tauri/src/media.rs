//! Serves pictures and videos of the user to our own windows, under random names.
//!
//! The asset protocol of Tauri takes paths and is reachable from every window, also from the ones
//! that show remote pages. Such a page could then make Windows contact a server of its choice.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tauri::http::header::{ACCEPT_RANGES, ACCESS_CONTROL_ALLOW_ORIGIN, CACHE_CONTROL, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use tauri::http::{Request, Response, StatusCode};
use tauri::{Manager, Runtime, UriSchemeContext, UriSchemeResponder};

use crate::log::log;
use crate::messages;
use crate::screenshot::Shot;
use crate::state::{lock, AppState};

pub const SCHEME: &str = "media";

/// Most bytes of a video sent at once.
const CHUNK: u64 = 1024 * 1024;

/// Kind of file by its extension, `None` for everything that is neither picture nor video.
fn mime(path: &Path) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        // Only ever shown as a picture, and no script runs in there.
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        _ => return None,
    })
}

pub fn is_supported(path: &Path) -> bool {
    mime(path).is_some()
}

/// Address of a file for our windows. The same file keeps its address until the app ends.
pub fn publish(state: &AppState, path: PathBuf) -> String {
    let mut files = lock(&state.files);
    let known = files.iter().find(|(_, p)| **p == path).map(|(id, _)| id.clone());
    let id = known.unwrap_or_else(|| {
        let id = noble_core::store::new_id();
        files.insert(id.clone(), path);
        id
    });
    address(&id)
}

pub fn address(id: &str) -> String {
    if cfg!(windows) {
        format!("http://{SCHEME}.localhost/{id}")
    } else {
        format!("{SCHEME}://localhost/{id}")
    }
}

pub fn serve<R: Runtime>(context: UriSchemeContext<'_, R>, request: Request<Vec<u8>>, responder: UriSchemeResponder) {
    let id = request.uri().path().trim_start_matches('/').to_owned();
    let label = context.webview_label();
    let state = context.app_handle().state::<AppState>();
    if let Some(bmp) = screenshot(&lock(&state.shots), label, &id) {
        // Far too much to copy on the thread of our windows.
        tauri::async_runtime::spawn_blocking(move || responder.respond(from_memory(&bmp)));
        return;
    }
    let path = if messages::is_remote_window(label) {
        None
    } else {
        let files = lock(&state.files);
        files.get(&id).cloned()
    };
    let Some(path) = path else {
        return responder.respond(failure(StatusCode::FORBIDDEN));
    };
    let range = request.headers().get(RANGE).and_then(|r| r.to_str().ok()).map(str::to_owned);
    tauri::async_runtime::spawn_blocking(move || {
        let response = read(&path, range.as_deref()).unwrap_or_else(|error| {
            log!("a picture or video: {error}");
            failure(StatusCode::NOT_FOUND)
        });
        responder.respond(response);
    });
}

/// The picture of an editor, for the window of that editor alone.
fn screenshot(shots: &HashMap<String, Shot>, label: &str, id: &str) -> Option<Arc<Vec<u8>>> {
    shots.get(label).filter(|shot| shot.id == id).map(|shot| shot.bmp.clone())
}

/// A picture that is on no disk, and the browser may not put it there either.
fn from_memory(bmp: &[u8]) -> Response<Vec<u8>> {
    let response = Response::builder()
        .header(CONTENT_TYPE, "image/bmp")
        .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(CACHE_CONTROL, "no-store")
        .body(bmp.to_vec());
    response.unwrap_or_else(|_| failure(StatusCode::INTERNAL_SERVER_ERROR))
}

/// An empty answer.
pub fn failure(status: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = status;
    response
}

/// The whole file, or the part a video player asks for.
fn read(path: &Path, range: Option<&str>) -> std::io::Result<Response<Vec<u8>>> {
    let mut file = std::fs::File::open(path)?;
    let length = file.metadata()?.len();
    let response = Response::builder()
        .header(CONTENT_TYPE, mime(path).unwrap_or("application/octet-stream"))
        .header(ACCEPT_RANGES, "bytes")
        // Without it a canvas could not read the colours of a picture.
        .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        // The user may save another picture under the same name.
        .header(CACHE_CONTROL, "no-cache");
    let mut body = Vec::new();
    let response = match range.map(|range| parse_range(range, length)) {
        None => {
            file.read_to_end(&mut body)?;
            response
        }
        Some(Some((start, end))) => {
            file.seek(SeekFrom::Start(start))?;
            file.take(end - start + 1).read_to_end(&mut body)?;
            response
                .status(StatusCode::PARTIAL_CONTENT)
                .header(CONTENT_RANGE, format!("bytes {start}-{end}/{length}"))
        }
        Some(None) => response
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(CONTENT_RANGE, format!("bytes */{length}")),
    };
    response.body(body).map_err(std::io::Error::other)
}

/// First and last byte of `bytes=0-`, `bytes=5-9` or `bytes=-100`, at most one chunk long.
fn parse_range(range: &str, length: u64) -> Option<(u64, u64)> {
    let (first, last) = range.strip_prefix("bytes=")?.split_once('-')?;
    let (start, end) = match (first.trim(), last.trim()) {
        ("", last) => (length.saturating_sub(last.parse().ok()?), length.checked_sub(1)?),
        (first, "") => (first.parse().ok()?, length.checked_sub(1)?),
        (first, last) => (first.parse().ok()?, last.parse::<u64>().ok()?.min(length.checked_sub(1)?)),
    };
    (start <= end).then(|| (start, end.min(start.saturating_add(CHUNK - 1))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_stay_inside_the_file() {
        assert_eq!(parse_range("bytes=0-", 10), Some((0, 9)));
        assert_eq!(parse_range("bytes=2-5", 10), Some((2, 5)));
        assert_eq!(parse_range("bytes=2-500", 10), Some((2, 9)));
        assert_eq!(parse_range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(parse_range("bytes=-30", 10), Some((0, 9)));
        assert_eq!(parse_range("bytes=0-", 5 * CHUNK), Some((0, CHUNK - 1)));
        for bad in ["bytes=10-", "bytes=5-2", "bytes=a-b", "bytes=-0", "bytes=1-2,4-5", "items=0-1", ""] {
            assert_eq!(parse_range(bad, 10), None, "{bad}");
        }
        assert_eq!(parse_range("bytes=0-", 0), None);
    }

    #[test]
    fn answers_whole_files_and_parts() {
        let path = std::env::temp_dir().join(format!("noble-media-{}.png", std::process::id()));
        std::fs::write(&path, b"0123456789").unwrap();
        let whole = read(&path, None).unwrap();
        assert_eq!(
            (whole.status(), whole.body().as_slice()),
            (StatusCode::OK, b"0123456789".as_slice())
        );
        assert_eq!(whole.headers()[CONTENT_TYPE], "image/png");
        let part = read(&path, Some("bytes=3-4")).unwrap();
        assert_eq!(
            (part.status(), part.body().as_slice()),
            (StatusCode::PARTIAL_CONTENT, b"34".as_slice())
        );
        assert_eq!(part.headers()[CONTENT_RANGE], "bytes 3-4/10");
        let nothing = read(&path, Some("bytes=99-")).unwrap();
        assert_eq!(nothing.status(), StatusCode::RANGE_NOT_SATISFIABLE);
        std::fs::remove_file(&path).unwrap();
        assert!(read(&path, None).is_err());
    }

    #[test]
    fn a_screenshot_only_goes_to_its_own_window() {
        let shot = |id: &str| Shot {
            id: id.into(),
            bmp: Arc::new(id.as_bytes().to_vec()),
            width: 1,
            height: 1,
            scale: 1.0,
            file: None,
            unsaved: false,
            asked: None,
        };
        let shots = HashMap::from([("shot-1".to_owned(), shot("a")), ("shot-2".to_owned(), shot("b"))]);
        let served = |label: &str, id: &str| screenshot(&shots, label, id).map(|bmp| bmp.to_vec());
        assert_eq!(served("shot-1", "a").as_deref(), Some(b"a".as_slice()));
        for (label, id) in [("shot-2", "a"), ("hub", "a"), ("message-own-1", "a"), ("shot-1", ""), ("", "a")] {
            assert_eq!(served(label, id), None, "{label} asks for {id}");
        }
        let response = from_memory(b"BM");
        assert_eq!(response.headers()[CACHE_CONTROL], "no-store");
        assert_eq!(response.headers()[ACCESS_CONTROL_ALLOW_ORIGIN], "*");
        assert_eq!(response.body(), b"BM");
    }

    #[test]
    fn only_pictures_and_videos() {
        assert!(is_supported(Path::new("C:/Bilder/Sommer.JPG")));
        assert!(!is_supported(Path::new("C:/Users/x/.ssh/id_rsa")));
        assert!(!is_supported(Path::new("notes.html")));
    }
}

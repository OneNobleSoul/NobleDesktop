use super::clean_title;

const MAX_TEXT: usize = 240;

/// The first match counts. Everything is lower case.
#[rustfmt::skip]
const KNOWN: [(&str, &[&str]); 17] = [
    ("full", &["no space left", "[errno 28]", "winerror 112", "disk full"]),
    ("folder", &["permission denied", "[errno 13]", "winerror 5]", "winerror 5 ", "read-only file system", "winerror 3]"]),
    // Encrypted in a way yt-dlp cannot handle, so it would leave the work to ffmpeg.
    ("drm", &["drm protect", "drm-protect", "m3u8 download detected"]),
    ("live", &["live event will begin", "premieres in", "live event is scheduled", "is not currently live", "stream is offline", "has not started"]),
    ("region", &["geo restrict", "geo-restrict", "in your country", "from your location", "in your region"]),
    ("blocked", &["not a bot", "http error 403", "http error 429", "too many requests", "rate-limit", "rate limit", "captcha", "cloudflare", "ip address is blocked"]),
    ("login", &["private", "sign in", "log in", "login", "logged-in", "logged in", "registered users", "members", "premium", "purchase", "payment", "subscri", "password", "confirm your age", "age-restricted", "http error 401"]),
    ("gone", &["http error 404", "http error 410", "unavailable", "removed", "deleted", "does not exist", "doesn't exist", "no longer available", "not found (404)", "terminated", "video is not available"]),
    ("offline", &["getaddrinfo", "name or service not known", "timed out", "timeout", "connection refused", "connection reset", "connection aborted", "remote end closed", "unreachable", "network error", "temporary failure in name resolution", "failed to resolve", "winerror 100", "unable to continue", "incompleteread", "ssl:", "http error 5"]),
    ("unsupported", &["unsupported url", "is not a valid url"]),
    ("ffmpeg", &["ffmpeg is not installed", "ffmpeg not found", "ffprobe and ffmpeg not found", "ffprobe not found"]),
    ("convert", &["postprocessing", "conversion failed"]),
    ("format", &["requested format is not available"]),
    ("empty", &["no video could be found", "there is no video", "no media found", "no video in", "contains no video"]),
    ("outdated", &["please report this issue", "unable to extract", "no video formats found", "failed to extract", "unsupported version"]),
    ("blocked", &["http error 4"]),
    ("offline", &["unable to download"]),
];

/// What went wrong as a code for `problems.ts`. An unknown message is returned itself, without
/// the parts that say nothing to the user.
pub fn problem(message: &str) -> String {
    let text = clean_title(message);
    // `[site] id: message (caused by ...)`. The id could contain any of the words above.
    let site = text.strip_prefix('[').and_then(|rest| rest.split_once("] "));
    let text = site
        .and_then(|(_, rest)| rest.split_once(": "))
        .map_or(text.as_str(), |(_, rest)| rest);
    let text = text.split(" (caused by ").next().unwrap_or_default();
    let lower = text.to_lowercase();
    if let Some((code, _)) = KNOWN.iter().find(|(_, texts)| texts.iter().any(|text| lower.contains(text))) {
        return (*code).into();
    }
    if text.is_empty() {
        return "empty".into();
    }
    text.chars().take(MAX_TEXT).collect()
}

#[cfg(test)]
mod tests {
    use super::problem;

    #[test]
    fn real_messages_become_codes() {
        for (message, code) in [
            ("Unsupported URL: http://127.0.0.1:8765/none.html", "unsupported"),
            ("[generic] missing: Unable to download webpage: HTTP Error 404: File not found (caused by <HTTPError 404: File not found>)", "gone"),
            ("[generic] x: Unable to download webpage: HTTPConnectionPool(host='x', port=80): Failed to resolve 'x' ([Errno -2] Name or service not known)", "offline"),
            ("[youtube] x: Video unavailable. This video is private", "login"),
            ("[youtube] x: Private video. Sign in if you've been granted access to this video", "login"),
            ("[youtube] x: Sign in to confirm you’re not a bot. Use --cookies-from-browser", "blocked"),
            ("[youtube] x: Sign in to confirm your age. This video may be inappropriate for some users.", "login"),
            ("[youtube] x: The uploader has not made this video available in your country", "region"),
            ("[youtube] x: This live event will begin in 3 hours.", "live"),
            ("[youtube] x: Requested format is not available. Use --list-formats for a list of available formats", "format"),
            ("[site] x: This video is DRM protected", "drm"),
            ("[site] x: Unable to extract title; please report this issue on  https://github.com/yt-dlp/yt-dlp/issues?q= , filling out", "outdated"),
            ("m3u8 download detected but ffmpeg could not be found. Please install", "drm"),
            ("unable to write data: [Errno 28] No space left on device", "full"),
            ("unable to open for writing: [Errno 13] Permission denied: 'x'", "folder"),
            ("Postprocessing: Conversion failed!", "convert"),
            ("Postprocessing: ffprobe and ffmpeg not found. Please install or provide the path using --ffmpeg-location", "ffmpeg"),
            ("fragment 3 not found, unable to continue", "offline"),
            ("[site] x: Unable to download webpage: HTTP Error 418: I'm a teapot", "blocked"),
        ] {
            assert_eq!(problem(message), code, "{message}");
        }
    }

    #[test]
    fn unknown_messages_stay_readable() {
        assert_eq!(problem("[vimeo] 123: Vimeo says: Something\nodd"), "Vimeo says: Something odd");
        assert_eq!(problem("Something: odd"), "Something: odd");
        assert_eq!(problem("[site] a404-login: Odd (caused by <X>)"), "Odd", "the id says nothing");
        assert_eq!(problem(""), "empty");
        assert_eq!(problem(&"x".repeat(900)).len(), 240);
    }
}

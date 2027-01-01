//! Requests of the backend, for calendars and new versions. The only place outside of the web views
//! that talks to the network.
//!
//! WinHTTP brings the certificates and the proxy of Windows. Cookies, logins and redirects by itself
//! are switched off, and no error and no line in the log contains an address: some are secret.

use std::fmt;
use std::io::Write;
use std::net::Ipv6Addr;
use std::time::{Duration, Instant};

/// Redirects that are followed before the request fails.
pub const MAX_REDIRECTS: u32 = 5;

/// Longest address in characters. Servers rarely take more.
const MAX_ADDRESS: usize = 8000;
/// For a single step, such as connecting or waiting for the next bytes.
#[cfg(windows)]
const STEP: Duration = Duration::from_secs(10);

/// A `GET` request. Empty headers are not sent.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub url: &'a str,
    pub accept: &'a str,
    /// `ETag` of the last answer, for a 304 when nothing has changed.
    pub etag: &'a str,
    /// `Last-Modified` of the last answer, for the same.
    pub last_modified: &'a str,
    /// Limit for the body, counted after decompression.
    pub max_bytes: u64,
    /// For everything together. Windows only looks at single steps of at most 10 seconds, so a server that says
    /// nothing at all can take a few of them longer.
    pub timeout: Duration,
    /// Allows `http`.
    pub allow_plain: bool,
    /// Decides about each redirect, called with the address that sent it and the new one. Both are complete,
    /// with scheme and host in lower case, no fragment and a port only when it is not the usual one.
    pub may_follow: &'a dyn Fn(&str, &str) -> bool,
}

/// An answer, whatever its status is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reply {
    pub status: u16,
    pub etag: String,
    pub last_modified: String,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum HttpError {
    /// Also an address with a user name, and a host name in other letters than ASCII.
    #[error("this is not a web address")]
    Address,
    /// `http` without `allow_plain`.
    #[error("the connection would not be encrypted")]
    Insecure,
    /// No network, no such host or no answer from it.
    #[error("no connection")]
    Offline,
    #[error("the server took too long")]
    Timeout,
    /// Windows does not trust the certificate. There is no way around it.
    #[error("the certificate of the server is not valid")]
    Certificate,
    /// Refused by `may_follow`, or more than [`MAX_REDIRECTS`].
    #[error("the server leads to another address")]
    Redirect,
    #[error("the answer is too large")]
    TooLarge,
    /// Error code of Windows.
    #[error("the request failed ({0})")]
    Other(u32),
}

/// Asks for an address and waits for the whole answer. TLS 1.2 and 1.3, gzip and deflate, the proxy of
/// Windows, `User-Agent: NobleDesktop` without a version. Only the body of a 200 is read.
pub fn get(request: &Request) -> Result<Reply, HttpError> {
    let mut body = Vec::new();
    let reply = send(request, &mut body)?;
    Ok(Reply { body, ..reply })
}

/// Like [`get`] for large files: the body goes to `out` while it arrives, and `Reply::body` stays empty.
/// After an error `out` may hold a part of it. An error of `out` comes back as [`HttpError::Other`].
pub fn download(request: &Request, out: &mut dyn Write) -> Result<Reply, HttpError> {
    send(request, out)
}

fn send(request: &Request, out: &mut dyn Write) -> Result<Reply, HttpError> {
    let end = Instant::now() + request.timeout;
    follow(request, |address| imp::ask(address, request, end, out))
}

/// Answer to one question. `location` is empty without a redirect.
#[derive(Default)]
struct Answer {
    reply: Reply,
    location: String,
}

/// Asks, and asks again wherever the server leads and `may_follow` agrees.
fn follow(request: &Request, mut ask: impl FnMut(&Address) -> Result<Answer, HttpError>) -> Result<Reply, HttpError> {
    let mut address = Address::parse(request.url).ok_or(HttpError::Address)?;
    let mut redirects = 0;
    loop {
        if !address.is_secure && !request.allow_plain {
            return Err(HttpError::Insecure);
        }
        let answer = ask(&address)?;
        if !matches!(answer.reply.status, 301 | 302 | 303 | 307 | 308) || answer.location.is_empty() {
            return Ok(answer.reply);
        }
        let next = address.join(&answer.location).ok_or(HttpError::Redirect)?;
        if redirects == MAX_REDIRECTS || !(request.may_follow)(&address.to_string(), &next.to_string()) {
            return Err(HttpError::Redirect);
        }
        redirects += 1;
        address = next;
    }
}

/// A web address in parts. Written by hand, so that the rules for redirects see exactly the host that is
/// asked afterwards, and the path is sent as the user has entered it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Address {
    is_secure: bool,
    /// Lower case. An IPv6 address keeps its brackets.
    host: String,
    port: u16,
    /// With the query, starts with `/`. Only printable ASCII.
    path: String,
}

impl Address {
    fn parse(url: &str) -> Option<Self> {
        let url = url.trim();
        if url.len() > MAX_ADDRESS || url.contains(char::is_control) {
            return None;
        }
        let (scheme, rest) = url.split_once("://")?;
        let is_secure = match scheme.to_ascii_lowercase().as_str() {
            "https" => true,
            "http" => false,
            _ => return None,
        };
        let rest = rest.split('#').next().unwrap_or_default();
        let (authority, path) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) if !port.ends_with(']') => (host, port),
            _ => (authority, ""),
        };
        let host = match host.strip_prefix('[').and_then(|host| host.strip_suffix(']')) {
            Some(ip) => format!("[{}]", ip.parse::<Ipv6Addr>().ok()?),
            None if is_host(host) => host.to_ascii_lowercase(),
            None => return None,
        };
        let port = match port {
            "" => usual_port(is_secure),
            _ if port.bytes().all(|b| b.is_ascii_digit()) => port.parse().ok().filter(|port| *port > 0)?,
            _ => return None,
        };
        let slash = if path.starts_with('/') { "" } else { "/" };
        Some(Self {
            is_secure,
            host,
            port,
            path: format!("{slash}{}", encode(path)),
        })
    }

    /// The address a `Location` header means, which may leave out everything that stays the same.
    fn join(&self, location: &str) -> Option<Self> {
        let location = location.trim();
        // A colon before the path belongs to a scheme.
        if location.split(['/', '?', '#']).next()?.contains(':') {
            return Self::parse(location);
        }
        let scheme = if self.is_secure { "https" } else { "http" };
        if location.starts_with("//") {
            return Self::parse(&format!("{scheme}:{location}"));
        }
        let place = self.path.split('?').next().unwrap_or_default();
        let path = match location.chars().next()? {
            '/' => location.to_owned(),
            '#' => self.path.clone(),
            '?' => format!("{place}{location}"),
            _ => format!("{}/{location}", place.rsplit_once('/')?.0),
        };
        Self::parse(&format!("{scheme}://{}:{}{}", self.host, self.port, without_dots(&path)))
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}://{}", if self.is_secure { "https" } else { "http" }, self.host)?;
        if self.port != usual_port(self.is_secure) {
            write!(f, ":{}", self.port)?;
        }
        f.write_str(&self.path)
    }
}

fn usual_port(is_secure: bool) -> u16 {
    if is_secure {
        443
    } else {
        80
    }
}

/// Only ASCII, because Windows would turn letters that look alike into others after the host was checked.
fn is_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && !host.starts_with('.')
        && host.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
}

/// Writes what may not stand in a request line as `%XX`. An existing `%` stays.
fn encode(path: &str) -> String {
    let mut encoded = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_graphic() && !matches!(byte, b'"' | b'<' | b'>' | b'\\' | b'^' | b'`' | b'{' | b'|' | b'}') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// Resolves `.` and `..` in front of the query.
fn without_dots(path: &str) -> String {
    let (place, query) = path.split_at(path.find(['?', '#']).unwrap_or(path.len()));
    let mut parts: Vec<&str> = Vec::new();
    for part in place.split('/').skip(1) {
        match part {
            "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    if matches!(place.rsplit('/').next(), Some("." | "..")) {
        parts.push("");
    }
    format!("/{}{query}", parts.join("/"))
}

/// The headers of a request. A value from an earlier answer that would start another line is left out.
fn headers(request: &Request) -> String {
    [
        ("Accept", request.accept),
        ("If-None-Match", request.etag),
        ("If-Modified-Since", request.last_modified),
    ]
    .iter()
    .filter(|(_, value)| !value.is_empty() && value.bytes().all(|b| b == b' ' || b.is_ascii_graphic()))
    .map(|(name, value)| format!("{name}: {value}\r\n"))
    .collect()
}

#[cfg(windows)]
mod imp {
    use super::{headers, Address, Answer, HttpError, Reply, Request, MAX_ADDRESS, STEP};
    use std::ffi::c_void;
    use std::io::Write;
    use std::ptr::null_mut;
    use std::time::Instant;
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::Networking::WinHttp::*;

    /// Opens and closes one handle of WinHTTP. Options go to the same handle.
    struct Handle(*mut c_void);

    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: created by WinHTTP and closed only here.
            let _ = unsafe { WinHttpCloseHandle(self.0) };
        }
    }

    impl Handle {
        fn new(handle: *mut c_void) -> Result<Self, HttpError> {
            if handle.is_null() {
                return Err(windows::core::Error::from_thread().into());
            }
            Ok(Self(handle))
        }

        fn set(&self, option: u32, value: u32) -> Result<(), HttpError> {
            // SAFETY: the handle is open and the option takes a DWORD.
            Ok(unsafe { WinHttpSetOption(Some(self.0), option, Some(&value.to_ne_bytes())) }?)
        }

        /// A header of the answer, empty when there is none.
        fn header(&self, name: u32) -> String {
            let mut text = vec![0u16; MAX_ADDRESS];
            let mut bytes = size_of_val(text.as_slice()) as u32;
            // SAFETY: `bytes` is the size of the buffer, and WinHTTP writes at most that much.
            let found =
                unsafe { WinHttpQueryHeaders(self.0, name, PCWSTR::null(), Some(text.as_mut_ptr().cast()), &mut bytes, null_mut()) };
            if found.is_err() {
                return String::new();
            }
            String::from_utf16_lossy(&text[..bytes as usize / 2])
        }

        fn status(&self) -> Result<u16, HttpError> {
            let mut status = 0u32;
            let mut bytes = size_of_val(&status) as u32;
            let level = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
            // SAFETY: the flag asks for a DWORD, and `bytes` is its size.
            unsafe {
                WinHttpQueryHeaders(
                    self.0,
                    level,
                    PCWSTR::null(),
                    Some((&raw mut status).cast()),
                    &mut bytes,
                    null_mut(),
                )
            }?;
            Ok(status as u16)
        }

        /// Writes the body to `out` and returns its length.
        fn read(&self, limit: u64, end: Instant, out: &mut dyn Write) -> Result<u64, HttpError> {
            let mut buffer = vec![0u8; 64 * 1024];
            let mut total = 0;
            loop {
                if Instant::now() >= end {
                    return Err(HttpError::Timeout);
                }
                let (mut ready, mut count) = (0, 0);
                // Asked first, because reading waits until the buffer is full. A server that sends a byte
                // every few seconds could take as long as it likes then.
                // SAFETY: the handle is open and `ready` lives across the call.
                unsafe { WinHttpQueryDataAvailable(self.0, &mut ready) }?;
                let wanted = ready.min(buffer.len() as u32);
                // SAFETY: `wanted` is never larger than the buffer.
                unsafe { WinHttpReadData(self.0, buffer.as_mut_ptr().cast(), wanted, &mut count) }?;
                if count == 0 {
                    return Ok(total);
                }
                total += u64::from(count);
                if total > limit {
                    return Err(HttpError::TooLarge);
                }
                out.write_all(&buffer[..count as usize])
                    .map_err(|error| HttpError::Other(error.raw_os_error().unwrap_or_default() as u32))?;
            }
        }
    }

    impl From<windows::core::Error> for HttpError {
        fn from(error: windows::core::Error) -> Self {
            // The code of Windows is in the lower half.
            match error.code().0 as u32 & 0xFFFF {
                ERROR_WINHTTP_TIMEOUT => Self::Timeout,
                ERROR_WINHTTP_NAME_NOT_RESOLVED | ERROR_WINHTTP_CANNOT_CONNECT | ERROR_WINHTTP_CONNECTION_ERROR => Self::Offline,
                ERROR_WINHTTP_SECURE_FAILURE
                | ERROR_WINHTTP_SECURE_CERT_DATE_INVALID
                | ERROR_WINHTTP_SECURE_CERT_CN_INVALID
                | ERROR_WINHTTP_SECURE_CERT_REVOKED
                | ERROR_WINHTTP_SECURE_CERT_WRONG_USAGE
                | ERROR_WINHTTP_SECURE_INVALID_CA
                | ERROR_WINHTTP_SECURE_INVALID_CERT => Self::Certificate,
                ERROR_WINHTTP_INVALID_URL | ERROR_WINHTTP_UNRECOGNIZED_SCHEME => Self::Address,
                code => Self::Other(code),
            }
        }
    }

    /// One question without following a redirect. Writes the body of a 200 to `out`.
    pub fn ask(address: &Address, request: &Request, end: Instant, out: &mut dyn Write) -> Result<Answer, HttpError> {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(HttpError::Timeout);
        }
        // 0 would mean to wait forever.
        let step = left.min(STEP).as_millis().max(1) as i32;
        // SAFETY: all texts are constants that end with zero.
        let session = unsafe {
            WinHttpOpen(
                w!("NobleDesktop"),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            )
        };
        let session = Handle::new(session)?;
        // SAFETY: the handle is open.
        unsafe { WinHttpSetTimeouts(session.0, step, step, step, step) }?;
        // Before Windows 11 the newest version may be unknown.
        session
            .set(
                WINHTTP_OPTION_SECURE_PROTOCOLS,
                WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3,
            )
            .or_else(|_| session.set(WINHTTP_OPTION_SECURE_PROTOCOLS, WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2))?;

        // SAFETY: the session is open and stays so until the end of the function, like the connection below.
        let connection = Handle::new(unsafe { WinHttpConnect(session.0, &HSTRING::from(&address.host), address.port, 0) })?;
        // The path is encoded already. Windows would change it in places.
        let mut flags = WINHTTP_FLAG_ESCAPE_DISABLE | WINHTTP_FLAG_ESCAPE_DISABLE_QUERY;
        if address.is_secure {
            flags |= WINHTTP_FLAG_SECURE;
        }
        let path = HSTRING::from(&address.path);
        // SAFETY: the texts live across the call, and a null list of types is allowed.
        let question = unsafe {
            WinHttpOpenRequest(
                connection.0,
                w!("GET"),
                &path,
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                flags,
            )
        };
        let question = Handle::new(question)?;
        question.set(
            WINHTTP_OPTION_DISABLE_FEATURE,
            WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_AUTHENTICATION,
        )?;
        // These two only help. Without the first one a slow head of an answer may take 90 seconds, without the
        // second one the server is not told that it may pack the answer.
        let _ = question.set(WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT, step as u32);
        let _ = question.set(
            WINHTTP_OPTION_DECOMPRESSION,
            WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE,
        );
        // Says that there is none. Otherwise a server that only offers to read one would end the request.
        // SAFETY: the handle is open and this option takes no value.
        let _ = unsafe { WinHttpSetOption(Some(question.0), WINHTTP_OPTION_CLIENT_CERT_CONTEXT, None) };

        let lines: Vec<u16> = headers(request).encode_utf16().collect();
        // SAFETY: the length of the headers comes with the slice, and there is no body.
        unsafe { WinHttpSendRequest(question.0, (!lines.is_empty()).then_some(&lines), None, 0, 0, 0) }?;
        // SAFETY: the request was sent.
        unsafe { WinHttpReceiveResponse(question.0, null_mut()) }?;

        let reply = Reply {
            status: question.status()?,
            etag: question.header(WINHTTP_QUERY_ETAG),
            last_modified: question.header(WINHTTP_QUERY_LAST_MODIFIED),
            body: Vec::new(),
        };
        if reply.status == 200 {
            let length = question.header(WINHTTP_QUERY_CONTENT_LENGTH).parse().unwrap_or(0);
            let is_packed = !question.header(WINHTTP_QUERY_CONTENT_ENCODING).is_empty();
            // A connection that ends too early does not always count as an error for Windows.
            if question.read(request.max_bytes, end, out)? < length && !is_packed {
                return Err(HttpError::Offline);
            }
        }
        Ok(Answer {
            reply,
            location: question.header(WINHTTP_QUERY_LOCATION),
        })
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{headers, Address, Answer, HttpError, Request};
    use std::io::Write;
    use std::time::Instant;

    pub fn ask(_address: &Address, request: &Request, _end: Instant, _out: &mut dyn Write) -> Result<Answer, HttpError> {
        let _ = headers(request);
        Err(HttpError::Offline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn request<'a>(url: &'a str, may_follow: &'a dyn Fn(&str, &str) -> bool) -> Request<'a> {
        Request {
            url,
            accept: "",
            etag: "",
            last_modified: "",
            max_bytes: 1000,
            timeout: Duration::from_secs(5),
            allow_plain: true,
            may_follow,
        }
    }

    fn whole(url: &str) -> Option<String> {
        Address::parse(url).map(|address| address.to_string())
    }

    #[test]
    fn reads_addresses() {
        for (url, expected) in [
            ("https://example.com", "https://example.com/"),
            (" HTTPS://Example.COM:443/A/b?c=D#e ", "https://example.com/A/b?c=D"),
            ("http://example.com:443", "http://example.com:443/"),
            ("http://localhost:8080?x", "http://localhost:8080/?x"),
            ("https://[::1]:8443/x", "https://[::1]:8443/x"),
            ("https://[2001:DB8::1]", "https://[2001:db8::1]/"),
            ("https://example.com:/", "https://example.com/"),
            (
                "https://example.com/a%20b/ä ö?q=\"1\"",
                "https://example.com/a%20b/%C3%A4%20%C3%B6?q=%221%22",
            ),
            (
                "https://example.com/?next=https://other.example/",
                "https://example.com/?next=https://other.example/",
            ),
        ] {
            assert_eq!(whole(url).as_deref(), Some(expected), "{url}");
        }
    }

    #[test]
    fn refuses_what_is_no_plain_address() {
        for url in [
            "",
            "example.com",
            "https://",
            "https:///path",
            "ftp://example.com",
            "file:///C:/x",
            "https://name@example.com/",
            "https://name:secret@example.com/",
            "https://github.com\\@example.com/",
            "https://.example.com/",
            "https://exa mple.com/",
            "https://example.com:0/",
            "https://example.com:65536/",
            "https://example.com:+80/",
            "https://::1/",
            "https://[example.com]/",
            "https://[::1/",
            // Full width digits would become 127.0.0.1 in Windows.
            "https://１２７.0.0.1/",
            "https://example.com/\r\nHost: other.example",
        ] {
            assert_eq!(whole(url), None, "{url}");
        }
        assert_eq!(whole(&format!("https://example.com/{}", "x".repeat(MAX_ADDRESS))), None);
    }

    #[test]
    fn resolves_redirects() {
        let from = Address::parse("https://example.com:8443/a/b/c?d=/e").unwrap();
        for (location, expected) in [
            ("https://other.example/x", "https://other.example/x"),
            ("http://other.example", "http://other.example/"),
            ("//other.example/x", "https://other.example/x"),
            ("/x?y", "https://example.com:8443/x?y"),
            ("x", "https://example.com:8443/a/b/x"),
            ("?y", "https://example.com:8443/a/b/c?y"),
            ("../x/./y", "https://example.com:8443/a/x/y"),
            ("../../../../x/..", "https://example.com:8443/"),
            ("..", "https://example.com:8443/a/"),
            ("/a/../b?c/../d", "https://example.com:8443/b?c/../d"),
            ("/\\other.example/", "https://example.com:8443/%5Cother.example/"),
            (
                "x?u=https://other.example/",
                "https://example.com:8443/a/b/x?u=https://other.example/",
            ),
        ] {
            let next = from.join(location).map(|address| address.to_string());
            assert_eq!(next.as_deref(), Some(expected), "{location}");
        }
        for location in ["", "javascript:alert(1)", "file:///C:/x", "https://name@other.example/", "//"] {
            assert_eq!(from.join(location), None, "{location}");
        }
    }

    /// Answers like a server that leads from `/0` to `/1` and so on until `/last`.
    fn chain(last: u32) -> impl FnMut(&Address) -> std::result::Result<Answer, HttpError> {
        move |address| {
            let at: u32 = address.path[1..].parse().unwrap();
            let status = if at < last { 302 } else { 200 };
            Ok(Answer {
                reply: Reply {
                    status,
                    ..Reply::default()
                },
                location: if at < last { format!("/{}", at + 1) } else { String::new() },
            })
        }
    }

    #[test]
    fn follows_a_few_redirects() {
        let asked = RefCell::new(Vec::new());
        let may_follow = |from: &str, to: &str| {
            asked.borrow_mut().push(format!("{from} {to}"));
            true
        };
        let ask = request("HTTP://Example.com/0#x", &may_follow);
        assert_eq!(follow(&ask, chain(MAX_REDIRECTS)).map(|reply| reply.status), Ok(200));
        assert_eq!(asked.borrow().len(), 5);
        assert_eq!(asked.borrow()[1], "http://example.com/1 http://example.com/2");
        assert_eq!(follow(&ask, chain(MAX_REDIRECTS + 1)), Err(HttpError::Redirect));
    }

    #[test]
    fn a_refused_redirect_is_never_asked() {
        let mut asked = 0;
        let result = follow(&request("https://example.com/", &|_, _| false), |_| {
            asked += 1;
            Ok(Answer {
                reply: Reply {
                    status: 301,
                    ..Reply::default()
                },
                location: "https://other.example/".into(),
            })
        });
        assert_eq!((result, asked), (Err(HttpError::Redirect), 1));
    }

    #[test]
    fn plain_http_needs_a_permission() {
        let secure = |url| Request {
            allow_plain: false,
            ..request(url, &|_, _| true)
        };
        let nobody = |_: &Address| panic!("not asked");
        assert_eq!(follow(&secure("http://example.com/"), nobody), Err(HttpError::Insecure));
        assert_eq!(follow(&secure("example.com"), nobody), Err(HttpError::Address));
        let mut asked = 0;
        let result = follow(&secure("https://example.com/"), |_| {
            asked += 1;
            Ok(Answer {
                reply: Reply {
                    status: 307,
                    ..Reply::default()
                },
                location: "http://example.com/".into(),
            })
        });
        assert_eq!((result, asked), (Err(HttpError::Insecure), 1));
    }

    #[test]
    fn a_header_cannot_start_another_one() {
        let ask = Request {
            accept: "text/calendar",
            etag: "\"a\"\r\nHost: other.example",
            last_modified: "Fri, 01 Jan 2027 00:00:00 GMT",
            ..request("https://example.com/", &|_, _| false)
        };
        assert_eq!(
            headers(&ask),
            "Accept: text/calendar\r\nIf-Modified-Since: Fri, 01 Jan 2027 00:00:00 GMT\r\n"
        );
    }

    #[test]
    fn no_error_contains_an_address() {
        for error in [
            HttpError::Address,
            HttpError::Insecure,
            HttpError::Redirect,
            HttpError::Other(12152),
        ] {
            assert!(!error.to_string().contains("://"), "{error}");
        }
    }
}

/// Against a small server on this PC.
#[cfg(all(test, windows))]
mod server_tests {
    use super::{download, get, Duration, HttpError, Instant, Reply, Request, Write};
    use base64::Engine;
    use std::io::Read;
    use std::net::{TcpListener, TcpStream};
    use std::thread::{sleep, JoinHandle};

    /// 20,000 zeros, packed.
    const ZEROS: &str = "H4sIAAAAAAAC/+3BMQEAAADCoPVPbQ0PoAAAAAAAAAAAAAAAAAAAAAAAAAB4MAJTL5cgTgAA";

    type Answer = Box<dyn Fn(&mut TcpStream) + Send>;

    /// Answers one request after the other and gives back what was asked.
    fn serve(answers: Vec<Answer>) -> (String, JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let thread = std::thread::spawn(move || {
            let mut asked = Vec::new();
            for answer in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let (mut text, mut byte) = (Vec::new(), [0]);
                while !text.ends_with(b"\r\n\r\n") && stream.read(&mut byte).is_ok_and(|count| count > 0) {
                    text.push(byte[0]);
                }
                asked.push(String::from_utf8(text).unwrap());
                answer(&mut stream);
            }
            asked
        });
        (address, thread)
    }

    fn say(head: &str, body: &[u8]) -> Answer {
        let mut text = format!("HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes();
        text.extend_from_slice(body);
        Box::new(move |stream| stream.write_all(&text).unwrap_or_default())
    }

    fn request<'a>(url: &'a str, may_follow: &'a dyn Fn(&str, &str) -> bool) -> Request<'a> {
        Request {
            url,
            accept: "",
            etag: "",
            last_modified: "",
            max_bytes: 30_000,
            timeout: Duration::from_secs(20),
            allow_plain: true,
            may_follow,
        }
    }

    fn unpacked(text: &str) -> Vec<u8> {
        base64::engine::general_purpose::STANDARD.decode(text).unwrap()
    }

    #[test]
    fn asks_without_cookies_and_follows_by_hand() {
        let (server, asked) = serve(vec![
            say("302 Found\r\nSet-Cookie: a=b; Path=/\r\nLocation: /two?x=%2F%7e", b"ignored"),
            say("200 OK\r\nETag: \"1\"\r\nLast-Modified: Fri, 01 Jan 2027 00:00:00 GMT", b"hello"),
        ]);
        let url = format!("{server}/one%20/a=(b)?c=ä");
        let reply = get(&Request {
            accept: "text/calendar",
            etag: "W/\"0\"",
            ..request(&url, &|from, to| from.ends_with("?c=%C3%A4") && to.ends_with("/two?x=%2F%7e"))
        })
        .unwrap();
        assert_eq!(
            reply,
            Reply {
                status: 200,
                etag: "\"1\"".into(),
                last_modified: "Fri, 01 Jan 2027 00:00:00 GMT".into(),
                body: b"hello".to_vec(),
            }
        );
        let asked = asked.join().unwrap();
        assert!(asked[0].starts_with("GET /one%20/a=(b)?c=%C3%A4 HTTP/1.1\r\n"), "{}", asked[0]);
        assert!(asked[1].starts_with("GET /two?x=%2F%7e HTTP/1.1\r\n"), "{}", asked[1]);
        for text in asked {
            let text = text.to_lowercase();
            assert!(text.contains("\r\nuser-agent: nobledesktop\r\n"), "{text}");
            assert!(text.contains("\r\naccept: text/calendar\r\n"), "{text}");
            assert!(text.contains("\r\nif-none-match: w/\"0\"\r\n"), "{text}");
            assert!(!text.contains("cookie") && !text.contains("referer"), "{text}");
        }
    }

    #[test]
    fn only_a_200_has_a_body() {
        for (status, head) in [
            (304, "304 Not Modified"),
            (404, "404 Not Found"),
            (403, "403 Forbidden"),
            (401, "401 Unauthorized\r\nWWW-Authenticate: NTLM"),
        ] {
            let (server, asked) = serve(vec![say(head, if status == 304 { b"" } else { b"text" })]);
            let mut out = Vec::new();
            let reply = download(&request(&server, &|_, _| true), &mut out).unwrap();
            assert_eq!((reply.status, out.len()), (status, 0));
            assert_eq!(asked.join().unwrap().len(), 1);
        }
    }

    #[test]
    fn the_limit_counts_what_was_unpacked() {
        let packed = || say("200 OK\r\nContent-Encoding: gzip", &unpacked(ZEROS));
        let (server, _) = serve(vec![packed(), packed()]);
        let ask = request(&server, &|_, _| false);
        assert_eq!(get(&ask).unwrap().body, vec![0; 20_000]);
        let small = Request { max_bytes: 10_000, ..ask };
        assert_eq!(get(&small), Err(HttpError::TooLarge));

        // Packed it is longer than unpacked, which must not look like a cut connection.
        let (server, _) = serve(vec![say(
            "200 OK\r\nContent-Encoding: gzip",
            &unpacked("H4sIAAAAAAAC/8vIBACsKpPYAgAAAA=="),
        )]);
        assert_eq!(get(&request(&server, &|_, _| false)).unwrap().body, b"hi");
    }

    #[test]
    fn exactly_the_limit_is_fine() {
        let (server, _) = serve(vec![say("200 OK", &[7; 100]), say("200 OK", &[7; 101])]);
        let ask = Request {
            max_bytes: 100,
            ..request(&server, &|_, _| false)
        };
        assert_eq!(get(&ask).unwrap().body.len(), 100);
        assert_eq!(get(&ask), Err(HttpError::TooLarge));
    }

    #[test]
    fn a_cut_answer_is_an_error() {
        let (server, _) = serve(vec![Box::new(|stream| {
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nhalf").unwrap();
        })]);
        assert!(get(&request(&server, &|_, _| false)).is_err());
    }

    #[test]
    fn a_slow_server_cannot_hold_us() {
        // Both would go on for more than a minute.
        let (silent, _) = serve(vec![Box::new(|_| sleep(Duration::from_secs(90)))]);
        let (dripping, _) = serve(vec![Box::new(|stream| {
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n");
            while stream.write_all(b"x").is_ok() {
                sleep(Duration::from_millis(100));
            }
        })]);
        for server in [silent, dripping] {
            let started = Instant::now();
            let ask = Request {
                timeout: Duration::from_secs(1),
                ..request(&server, &|_, _| false)
            };
            assert_eq!(get(&ask), Err(HttpError::Timeout));
            // The silent one took four seconds on Windows.
            assert!(started.elapsed() < Duration::from_secs(20), "{:?}", started.elapsed());
        }
    }

    #[test]
    fn nobody_answers() {
        // Bound and closed again, so nothing listens there.
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let url = format!("http://127.0.0.1:{port}/");
        assert_eq!(get(&request(&url, &|_, _| false)), Err(HttpError::Offline));
    }

    #[test]
    fn an_error_while_writing_ends_the_download() {
        struct Full;
        impl Write for Full {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::from_raw_os_error(112))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let (server, _) = serve(vec![say("200 OK", b"text")]);
        assert_eq!(download(&request(&server, &|_, _| false), &mut Full), Err(HttpError::Other(112)));
    }

    /// The way an update takes, with a small file of another project.
    #[test]
    #[ignore = "needs the internet"]
    fn downloads_a_release_file_on_real_windows() {
        let follow = noble_core::update::may_follow;
        let url = "https://github.com/jedisct1/minisign/releases/download/0.11/minisign-0.11.tar.gz.minisig";
        let ask = Request {
            allow_plain: false,
            timeout: Duration::from_secs(60),
            ..request(url, &follow)
        };
        let mut out = Vec::new();
        assert_eq!(download(&ask, &mut out).unwrap().status, 200);
        assert!(out.starts_with(b"untrusted comment:"), "{}", String::from_utf8_lossy(&out));
        let nowhere = Request {
            may_follow: &|_, _| false,
            ..ask
        };
        assert_eq!(get(&nowhere), Err(HttpError::Redirect));
    }

    #[test]
    #[ignore = "needs the internet"]
    fn asks_for_a_release_on_real_windows() {
        let ask = Request {
            url: "https://api.github.com/repos/jedisct1/minisign/releases/latest",
            accept: "application/vnd.github+json",
            allow_plain: false,
            ..request("", &|_, _| false)
        };
        let reply = get(&ask).unwrap();
        // Runners share their addresses, so GitHub may have had enough of them.
        assert!([200, 403, 429].contains(&reply.status), "{}", reply.status);
    }

    #[test]
    #[ignore = "needs the internet"]
    fn refuses_bad_certificates_on_real_windows() {
        for host in ["expired", "wrong.host", "self-signed"] {
            let url = format!("https://{host}.badssl.com/");
            let result = get(&request(&url, &|_, _| false));
            println!("{host}: {result:?}");
            // The server belongs to somebody else and may be away.
            let errors = [HttpError::Certificate, HttpError::Offline, HttpError::Timeout];
            assert!(result.is_err_and(|error| errors.contains(&error)), "{host}");
        }
    }
}

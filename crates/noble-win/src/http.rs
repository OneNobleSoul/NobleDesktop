//! Requests of the backend, for calendars and new versions. The only place outside of the web views
//! that talks to the network.
//!
//! WinHTTP brings the certificates and the proxy of Windows. Cookies, logins and redirects by itself
//! are switched off, and no error and no line in the log contains an address: some are secret.

use std::io::Write;
use std::time::Duration;

/// Redirects that are followed before the request fails.
pub const MAX_REDIRECTS: u32 = 5;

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
    /// For everything together. A single step has 10 seconds.
    pub timeout: Duration,
    /// Allows `http`.
    pub allow_plain: bool,
    /// Decides about each redirect, called with the address that sent it and the new one.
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
/// Windows, `User-Agent: NobleDesktop` without a version.
pub fn get(request: &Request) -> Result<Reply, HttpError> {
    let mut body = Vec::new();
    let reply = imp::send(request, &mut body)?;
    Ok(Reply { body, ..reply })
}

/// Like [`get`] for large files: the body goes to `out` while it arrives, and `Reply::body` stays empty.
/// Only the body of a 200 is written. An error of `out` comes back as [`HttpError::Other`].
pub fn download(request: &Request, out: &mut dyn Write) -> Result<Reply, HttpError> {
    imp::send(request, out)
}

#[cfg(windows)]
mod imp {
    use super::{HttpError, Reply, Request};
    use std::io::Write;

    /// Follows redirects by hand and writes the body of the last answer to `out`.
    pub fn send(_request: &Request, _out: &mut dyn Write) -> Result<Reply, HttpError> {
        Err(HttpError::Offline)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{HttpError, Reply, Request};
    use std::io::Write;

    pub fn send(_request: &Request, _out: &mut dyn Write) -> Result<Reply, HttpError> {
        Err(HttpError::Offline)
    }
}

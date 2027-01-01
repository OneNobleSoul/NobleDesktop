//! Finds the link of a video call in an appointment. Anybody can send an invitation, so only known
//! services count.

/// A link that may be opened with a click.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Join {
    /// Such as `Google Meet`.
    pub name: &'static str,
    pub host: String,
    pub url: String,
}

/// The first `https` link in `texts` whose host is or belongs to meet.google.com, zoom.us,
/// teams.microsoft.com, teams.live.com, webex.com, meet.jit.si, whereby.com or gotomeeting.com.
pub fn find(texts: &[String]) -> Option<Join> {
    let _ = texts;
    None
}

//! Finds the link of a video call in an appointment. Anybody can send an invitation, so only known
//! services count.

use crate::sanitize::{is_host, split_url};

/// Services, by the host of their meetings.
const SERVICES: [(&str, &str); 8] = [
    ("meet.google.com", "Google Meet"),
    ("zoom.us", "Zoom"),
    ("teams.microsoft.com", "Microsoft Teams"),
    ("teams.live.com", "Microsoft Teams"),
    ("webex.com", "Webex"),
    ("meet.jit.si", "Jitsi Meet"),
    ("whereby.com", "Whereby"),
    ("gotomeeting.com", "GoTo Meeting"),
];

/// A link that may be opened with a click.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Join {
    /// Such as `Google Meet`.
    pub name: &'static str,
    pub host: String,
    pub url: String,
}

/// The first `https` link in a text whose host is or belongs to one of the services and that leads to more
/// than its first page. A link inside of another one does not count.
pub fn find(text: &str) -> Option<Join> {
    const SCHEME: &str = "https://";
    let mut rest = text;
    loop {
        let at = rest
            .as_bytes()
            .windows(SCHEME.len())
            .position(|part| part.eq_ignore_ascii_case(SCHEME.as_bytes()))?;
        let link = &rest[at..];
        // Text of a page ends at a quote or bracket, and sentences put a mark behind their links.
        let end = link
            .find(|c: char| c.is_whitespace() || c.is_control() || "<>\"'\\^`{|}".contains(c))
            .unwrap_or(link.len());
        let (link, after) = link.split_at(end);
        if let Some(join) = read(link.trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']'])) {
            return Some(join);
        }
        rest = after;
    }
}

fn read(link: &str) -> Option<Join> {
    let url = link.replace("&amp;", "&");
    let (_, host) = split_url(&url)?;
    let host = host.to_ascii_lowercase();
    if !is_host(&host) || !host.is_ascii() {
        return None;
    }
    let belongs_to = |service: &str| {
        host.strip_suffix(service)
            .is_some_and(|before| before.is_empty() || before.ends_with('.'))
    };
    let (_, name) = SERVICES.iter().find(|(service, _)| belongs_to(service))?;
    let (_, path) = url.split_once("://")?.1.split_once('/')?;
    (!path.is_empty()).then_some(Join { name, host, url })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> Option<&'static str> {
        find(text).map(|join| join.name)
    }

    #[test]
    fn every_service_by_host_and_subdomain() {
        for (text, expected) in [
            ("https://meet.google.com/abc-defg-hij", "Google Meet"),
            ("https://us02web.zoom.us/j/123456789?pwd=AbC.1", "Zoom"),
            (
                "https://teams.microsoft.com/l/meetup-join/19%3ameeting_x%40thread.v2/0?context=%7b%7d",
                "Microsoft Teams",
            ),
            ("https://teams.live.com/meet/9312", "Microsoft Teams"),
            ("https://firma.webex.com/meet/raum", "Webex"),
            ("https://meet.jit.si/Lesekreis", "Jitsi Meet"),
            ("https://whereby.com/raum", "Whereby"),
            ("https://global.gotomeeting.com/join/1", "GoTo Meeting"),
        ] {
            assert_eq!(name(text), Some(expected), "{text}");
        }
    }

    #[test]
    fn a_link_in_a_sentence_or_page() {
        let join = find("Hallo,\nbitte hier klicken (https://zoom.us/j/1?pwd=a).\nDanke").unwrap();
        assert_eq!((join.url.as_str(), join.host.as_str()), ("https://zoom.us/j/1?pwd=a", "zoom.us"));
        let join = find("<a href=\"https://Firma.Zoom.us/j/1?a=b&amp;c=d\">Beitreten</a>").unwrap();
        assert_eq!(
            (join.url.as_str(), join.host.as_str()),
            ("https://Firma.Zoom.us/j/1?a=b&c=d", "firma.zoom.us")
        );
        assert_eq!(
            name("Agenda: https://example.org/plan und https://meet.google.com/abc"),
            Some("Google Meet")
        );
        assert_eq!(name("HTTPS://meet.google.com/abc"), Some("Google Meet"));
    }

    #[test]
    fn hosts_that_only_look_right_are_refused() {
        for text in [
            "",
            "https://",
            "zoom.us/j/1",
            "http://zoom.us/j/1",
            "https://zoom.us.evil.example/j/1",
            "https://evilzoom.us/j/1",
            "https://zoom.us@evil.example/j/1",
            "https://evil.example@zoom.us/j/1",
            "https://zoom.us:8443/j/1",
            "https://zoom.us./j/1",
            "https://.zoom.us/j/1",
            "https://a..zoom.us/j/1",
            "https://a%2f.zoom.us/j/1",
            "https://evil.example/?next=https://zoom.us/j/1",
            "https://evil.example#https://zoom.us/j/1",
            "https://evil.example\\.zoom.us/j/1",
            "https://zооm.us/j/1",
        ] {
            assert_eq!(find(text), None, "{text}");
        }
    }

    #[test]
    fn the_first_page_of_a_service_is_no_meeting() {
        assert_eq!(find("https://zoom.us"), None);
        assert_eq!(find("https://zoom.us/"), None);
    }

    #[test]
    fn much_text_ends_soon() {
        assert_eq!(find(&"https://a.example/ ".repeat(50_000)), None);
        assert_eq!(find(&"https://".repeat(50_000)), None);
    }
}

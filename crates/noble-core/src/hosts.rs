//! Website blocker: validation of domains and the managed section of the hosts file.
//!
//! The hosts file belongs to the user. Everything outside of our two markers stays exactly
//! as it is, including line endings, a byte order mark and a missing line break at the end.

use crate::{CoreError, Result};
use std::collections::HashSet;
use std::ops::Range;

const BEGIN: &str = "# >>> NobleDesktop";
const END: &str = "# <<< NobleDesktop";
const BLOCK_ADDRESS: &str = "0.0.0.0";
const BOM: char = '\u{feff}';

const MAX_INPUT: usize = 2048;
/// DNS allows 253, four of them are needed for `www.`.
const MAX_DOMAIN: usize = 249;
const MAX_LABEL: usize = 63;

/// Names for local networks and other special use (RFC 6761, RFC 6762, RFC 8375 and common router
/// defaults). Blocking them would break the home or company network instead of a website.
const LOCAL_SUFFIXES: [&str; 14] = [
    "localhost",
    "localdomain",
    "local",
    "internal",
    "intranet",
    "private",
    "lan",
    "home",
    "corp",
    "workgroup",
    "arpa",
    "test",
    "example",
    "invalid",
];

/// Checks and normalises a domain that should be blocked.
///
/// Accepts what people paste from the address bar: `https://www.Example.com/page` becomes `example.com`.
pub fn validate_domain(input: &str) -> Result<String> {
    let refuse = |why: &str| Err(CoreError::Invalid(format!("{}: {why}", shorten(input))));
    if input.len() > MAX_INPUT {
        return refuse("too long");
    }
    let lower = input.trim().to_ascii_lowercase();
    let host = host_part(&lower);
    if host.is_empty() {
        return refuse("no domain");
    }
    if host.contains('*') {
        return refuse("wildcards do not work in the hosts file");
    }
    if !host.is_ascii() {
        return refuse("please use the xn-- form of this domain");
    }
    let mut domain = host;
    while let Some(rest) = domain.strip_prefix("www.").filter(|rest| rest.contains('.')) {
        domain = rest;
    }
    if domain.len() > MAX_DOMAIN {
        return refuse("too long");
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if !labels.iter().all(|label| is_label(label)) {
        return refuse("not a valid domain");
    }
    let last = labels[labels.len() - 1];
    if LOCAL_SUFFIXES.contains(&last) {
        return refuse("local names cannot be blocked");
    }
    // No top level domain contains digits, except in punycode. This also rules out every way to write an IPv4 address.
    let is_tld = last.len() >= 2 && (last.starts_with("xn--") || last.bytes().all(|b| b.is_ascii_lowercase()));
    if labels.len() < 2 || !is_tld {
        return refuse("not a website domain");
    }
    Ok(domain.to_owned())
}

/// Cuts scheme, port, path, query, fragment and the dot of a fully qualified name off.
fn host_part(url: &str) -> &str {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(url);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = match authority.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => authority,
    };
    host.strip_suffix('.').unwrap_or(host)
}

fn is_label(label: &str) -> bool {
    // Hyphens at position three and four are reserved for punycode.
    let reserved = label.get(2..4) == Some("--") && !label.starts_with("xn--");
    (1..=MAX_LABEL).contains(&label.len())
        && label.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !label.starts_with('-')
        && !label.ends_with('-')
        && !reserved
}

/// Keeps error messages readable when somebody pastes a whole document.
fn shorten(input: &str) -> String {
    let printable: String = input.trim().chars().filter(|c| !c.is_control()).take(61).collect();
    match printable.char_indices().nth(60) {
        Some((end, _)) => format!("{}…", &printable[..end]),
        None => printable,
    }
}

/// Returns the hosts file with the managed section set to `domains`.
///
/// An existing section is replaced where it is, a new one goes to the end. Without domains the section
/// disappears. Invalid domains are skipped, because a line break in one could smuggle in other entries.
/// Applying a list and then an empty one gives back the original text.
pub fn apply_block(current: &str, domains: &[String]) -> String {
    let (bom, body) = split_bom(current);
    let file = Parsed::new(body);
    let mut unique: Vec<String> = Vec::new();
    for domain in domains.iter().filter_map(|d| validate_domain(d).ok()) {
        if !unique.contains(&domain) {
            unique.push(domain);
        }
    }

    let mut result = String::with_capacity(current.len() + unique.len() * 64);
    result.push_str(bom);
    let (before, after) = file.rest.split_at(file.position);
    result.push_str(before);
    if !unique.is_empty() {
        let eol = line_ending(body);
        // A last line without a line break needs one now. Our section goes without it instead,
        // so that removing the section can tell the two cases apart.
        let unfinished = !before.is_empty() && !before.ends_with('\n');
        if unfinished {
            result.push_str(eol);
        }
        result.push_str(BEGIN);
        for domain in &unique {
            result.push_str(&format!("{eol}{BLOCK_ADDRESS} {domain}{eol}{BLOCK_ADDRESS} www.{domain}"));
        }
        result.push_str(eol);
        result.push_str(END);
        if !unfinished {
            result.push_str(eol);
        }
    }
    result.push_str(after);
    result
}

/// Domains inside the managed section, without the `www.` variants.
pub fn blocked_domains(current: &str) -> Vec<String> {
    Parsed::new(split_bom(current).1).domains
}

fn split_bom(text: &str) -> (&str, &str) {
    text.split_at(if text.starts_with(BOM) { BOM.len_utf8() } else { 0 })
}

/// Line ending of the file, `\r\n` for a file without lines because that is what Windows uses.
fn line_ending(text: &str) -> &'static str {
    match text.find('\n') {
        Some(at) if !text[..at].ends_with('\r') => "\n",
        _ => "\r\n",
    }
}

/// A hosts file taken apart into our entries and everything else.
struct Parsed {
    /// The file without our section.
    rest: String,
    /// Where the section starts in `rest`, the end when there is none.
    position: usize,
    domains: Vec<String>,
}

impl Parsed {
    fn new(body: &str) -> Self {
        let lines: Vec<&str> = body.split_inclusive('\n').collect();
        let mut rest = String::with_capacity(body.len());
        let mut position = None;
        let mut domains = Vec::new();
        let mut known = HashSet::new();
        let mut section = 0..0;
        for (i, line) in lines.iter().enumerate() {
            let text = line.trim();
            if text == BEGIN {
                position.get_or_insert(rest.len());
                section = section_after(&lines, i);
            } else if let Some(domain) = own_entry(text).filter(|_| section.contains(&i)) {
                if known.insert(domain.clone()) {
                    domains.push(domain);
                }
            } else if text != END {
                rest.push_str(line);
            }
        }
        // A section without a final line break took it from the line before, see `apply_block`.
        if lines.last() == Some(&END) {
            let kept = rest.strip_suffix('\n').map(|r| r.strip_suffix('\r').unwrap_or(r)).map(str::len);
            rest.truncate(kept.unwrap_or(rest.len()));
        }
        Self {
            position: position.unwrap_or(rest.len()).min(rest.len()),
            rest,
            domains,
        }
    }
}

/// Lines that may contain our entries after the begin marker in line `begin`.
///
/// Without an end marker only the unbroken run of our own entries counts. A block list that the
/// user keeps further down has the same format and must survive.
fn section_after(lines: &[&str], begin: usize) -> Range<usize> {
    let first = begin + 1;
    let following = || lines[first..].iter().map(|line| line.trim());
    let marker = following().position(|text| text == BEGIN || text == END);
    let length = match marker {
        Some(at) if lines[first + at].trim() == END => at,
        _ => following().take_while(|text| own_entry(text).is_some()).count(),
    };
    first..first + length
}

/// The domain of a line in the format we write, without `www.`.
fn own_entry(text: &str) -> Option<String> {
    let mut words = text.split_whitespace();
    let (Some(BLOCK_ADDRESS), Some(host), None) = (words.next(), words.next(), words.next()) else {
        return None;
    };
    let domain = validate_domain(host).ok()?;
    let written_by_us = host == domain || host.strip_prefix("www.") == Some(&domain);
    written_by_us.then_some(domain)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOWS_DEFAULT: &str = "# Copyright (c) 1993-2009 Microsoft Corp.\r\n#\r\n#\t127.0.0.1       localhost\r\n";

    fn list(domains: &[&str]) -> Vec<String> {
        domains.iter().map(|d| d.to_string()).collect()
    }

    #[test]
    fn accepts_what_people_paste() {
        for (input, expected) in [
            ("example.com", "example.com"),
            ("  Example.COM  ", "example.com"),
            ("https://www.youtube.com/watch?v=1#t", "youtube.com"),
            ("http://news.example.co.uk:8080/a/b", "news.example.co.uk"),
            ("example.com?x=1", "example.com"),
            ("example.com.", "example.com"),
            ("www.www.example.com", "example.com"),
            ("www.de", "www.de"),
            ("xn--mnchen-3ya.de", "xn--mnchen-3ya.de"),
            ("site.xn--p1ai", "site.xn--p1ai"),
            ("a-b.x1.io", "a-b.x1.io"),
            ("mylocal.com", "mylocal.com"),
        ] {
            assert_eq!(validate_domain(input).unwrap(), expected, "{input}");
        }
    }

    #[test]
    fn refuses_everything_else() {
        let long_label = format!("{}.com", "a".repeat(64));
        let long_name = format!("{}com", "abcdefghi.".repeat(25));
        let huge = "a".repeat(5000);
        for input in [
            "",
            "   ",
            "https://",
            "com",
            "*.example.com",
            "münchen.de",
            "exam ple.com",
            "example.com evil.com",
            "example.com\n0.0.0.0 evil.com",
            "example.com\t#",
            "-a.com",
            "a-.com",
            "a..com",
            ".com",
            "ab--cd.com",
            "a_b.com",
            "user@example.com",
            "https://user:pw@example.com",
            "ftp://example.com",
            "javascript:alert(1)",
            "c:\\windows",
            "localhost",
            "app.localhost",
            "printer.local",
            "nas.lan",
            "router.home.arpa",
            "wiki.corp",
            "server.internal",
            "127.0.0.1",
            "10.1",
            "0x7f.0x1",
            "1.2.3.4:80",
            "[::1]",
            "::1",
            "example.c0m",
            "example.c",
            &long_label,
            &long_name,
            &huge,
        ] {
            assert!(validate_domain(input).is_err(), "{input}");
        }
    }

    #[test]
    fn validation_is_stable() {
        let longest = format!("{}.com", ["a".repeat(63), "b".repeat(63), "c".repeat(63), "d".repeat(53)].join("."));
        assert_eq!(longest.len(), MAX_DOMAIN);
        for input in ["https://www.example.com/", &longest] {
            let once = validate_domain(input).unwrap();
            assert_eq!(validate_domain(&once).unwrap(), once);
        }
    }

    #[test]
    fn error_messages_stay_short() {
        let message = validate_domain(&"ü\n".repeat(1500)).unwrap_err().to_string();
        assert!(message.chars().count() < 120 && !message.contains('\n'), "{message}");
    }

    #[test]
    fn adds_a_section_at_the_end() {
        let result = apply_block(WINDOWS_DEFAULT, &list(&["example.com", "a.b.org"]));
        let expected = format!(
            "{WINDOWS_DEFAULT}# >>> NobleDesktop\r\n0.0.0.0 example.com\r\n0.0.0.0 www.example.com\r\n\
             0.0.0.0 a.b.org\r\n0.0.0.0 www.a.b.org\r\n# <<< NobleDesktop\r\n"
        );
        assert_eq!(result, expected);
        assert_eq!(blocked_domains(&result), ["example.com", "a.b.org"]);
    }

    #[test]
    fn removing_the_section_gives_the_original_back() {
        let files = [
            "",
            "\u{feff}",
            "\n",
            "\r\n",
            "127.0.0.1 nas",
            "127.0.0.1 nas\n",
            "127.0.0.1 nas\n\n\n",
            "127.0.0.1 nas\r\n10.0.0.1 x",
            WINDOWS_DEFAULT,
            "\u{feff}# Kommentar mit Umlaut ä\r\n\r\n10.0.0.1\tx  # y\r\n",
            "mixed\r\nendings\nhere",
            "0.0.0.0 ads.example.net\n0.0.0.0 www.ads.example.net\n",
            "no end marker # <<< NobleDesktop",
        ];
        for original in files {
            let blocked = apply_block(original, &list(&["example.com"]));
            assert!(blocked.starts_with(original), "{original:?}");
            assert_eq!(blocked_domains(&blocked), ["example.com"], "{original:?}");
            assert_eq!(apply_block(&blocked, &list(&["example.com"])), blocked, "{original:?}");
            assert_eq!(apply_block(&blocked, &[]), original, "{original:?}");
            assert_eq!(apply_block(original, &[]), original, "{original:?}");
        }
    }

    #[test]
    fn keeps_the_line_endings_of_the_file() {
        let unix = apply_block("127.0.0.1 a\n", &list(&["example.com"]));
        assert!(!unix.contains('\r'));
        let windows = apply_block("127.0.0.1 a\r\n", &list(&["example.com"]));
        assert_eq!(windows.matches('\n').count(), windows.matches("\r\n").count());
        assert!(apply_block("", &list(&["example.com"])).contains("\r\n"));
    }

    #[test]
    fn replaces_the_section_in_place() {
        let first = apply_block("# top\n", &list(&["example.com"]));
        let edited = format!("{first}10.0.0.5 nas\n");
        let second = apply_block(&edited, &list(&["other.org"]));
        assert_eq!(
            second,
            "# top\n# >>> NobleDesktop\n0.0.0.0 other.org\n0.0.0.0 www.other.org\n# <<< NobleDesktop\n10.0.0.5 nas\n"
        );
        assert_eq!(apply_block(&second, &[]), "# top\n10.0.0.5 nas\n");
    }

    #[test]
    fn skips_invalid_and_repeated_domains() {
        let result = apply_block(
            "",
            &list(&["example.com", "www.example.com", "bad\n127.0.0.1 bank.com", "localhost"]),
        );
        assert_eq!(blocked_domains(&result), ["example.com"]);
        assert!(!result.contains("bank.com"));
        assert_eq!(apply_block("x\n", &list(&["localhost"])), "x\n");
    }

    #[test]
    fn user_lines_inside_the_section_survive() {
        let file = "# >>> NobleDesktop\n0.0.0.0 example.com\n10.0.0.5 nas\n# mine\n0.0.0.0 www.example.com\n# <<< NobleDesktop\n";
        assert_eq!(apply_block(file, &[]), "10.0.0.5 nas\n# mine\n");
        let again = apply_block(file, &list(&["other.org"]));
        assert!(again.ends_with("# <<< NobleDesktop\n10.0.0.5 nas\n# mine\n"), "{again}");
    }

    #[test]
    fn a_missing_end_marker_does_not_eat_the_users_block_list() {
        let file = "# >>> NobleDesktop\n0.0.0.0 example.com\n0.0.0.0 www.example.com\n\n# my list\n0.0.0.0 ads.net\n";
        assert_eq!(blocked_domains(file), ["example.com"]);
        assert_eq!(apply_block(file, &[]), "\n# my list\n0.0.0.0 ads.net\n");
    }

    #[test]
    fn a_missing_begin_marker_only_removes_the_end_marker() {
        let file = "10.0.0.5 nas\n0.0.0.0 example.com\n# <<< NobleDesktop\n";
        assert!(blocked_domains(file).is_empty());
        assert_eq!(apply_block(file, &[]), "10.0.0.5 nas\n0.0.0.0 example.com\n");
    }

    #[test]
    fn several_sections_become_one() {
        let section = "# >>> NobleDesktop\n0.0.0.0 example.com\n0.0.0.0 www.example.com\n# <<< NobleDesktop\n";
        let file = format!("a\n{section}b\n# >>> NobleDesktop\n0.0.0.0 x.org\n{section}c\n");
        assert_eq!(blocked_domains(&file), ["example.com", "x.org"]);
        assert_eq!(apply_block(&file, &[]), "a\nb\nc\n");
        let merged = apply_block(&file, &list(&["y.org"]));
        assert_eq!(merged.matches(BEGIN).count(), 1);
        assert!(merged.starts_with("a\n# >>> NobleDesktop\n0.0.0.0 y.org\n"));
    }

    /// Takes minutes when every entry is compared with every other.
    #[test]
    fn huge_files_are_read_in_one_go() {
        let entries: String = (0..100_000).map(|i| format!("0.0.0.0 a{i}.example.com\n")).collect();
        let file = format!("{BEGIN}\n{entries}{END}\n");
        assert_eq!(blocked_domains(&file).len(), 100_000);
        assert_eq!(apply_block(&file, &[]), "");
        assert_eq!(apply_block(&format!("{BEGIN}\n").repeat(100_000), &[]), "");
    }

    #[test]
    fn extra_spaces_do_not_matter() {
        let file = "  # >>> NobleDesktop \r\n0.0.0.0\texample.com \r\n# <<< NobleDesktop\t\r\nx\r\n";
        assert_eq!(blocked_domains(file), ["example.com"]);
        assert_eq!(apply_block(file, &[]), "x\r\n");
    }
}

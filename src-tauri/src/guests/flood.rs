//! Counts what the page of a widget asks for. WebView2 hands every request to the thread of our windows, so
//! a page that loads pictures in an endless loop could jam the whole app.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use crate::state::lock;

const WINDOW: Duration = Duration::from_secs(10);
/// A package has at most 64 files, so this is enough to load it four times.
const MOST: u32 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Serve,
    /// The first request that is too much. The desk has to be told.
    Stop,
    Refuse,
}

struct Count {
    since: Instant,
    requests: u32,
}

impl Count {
    fn add(&mut self, now: Instant) -> Verdict {
        if now.saturating_duration_since(self.since) >= WINDOW {
            (self.since, self.requests) = (now, 0);
        }
        self.requests = self.requests.saturating_add(1);
        match self.requests {
            0..=MOST => Verdict::Serve,
            requests if requests == MOST + 1 => Verdict::Stop,
            _ => Verdict::Refuse,
        }
    }
}

/// Counts one request of the page in this slot of this window.
pub fn count(label: &str, slot: u32) -> Verdict {
    static COUNTS: LazyLock<Mutex<HashMap<(String, u32), Count>>> = LazyLock::new(Mutex::default);
    let now = Instant::now();
    let mut counts = lock(&COUNTS);
    let count = counts.entry((label.to_owned(), slot));
    count.or_insert(Count { since: now, requests: 0 }).add(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_a_page_that_asks_without_end() {
        let start = Instant::now();
        let mut count = Count { since: start, requests: 0 };
        let mut verdicts = (0..500).map(|n| count.add(start + Duration::from_millis(n)));
        assert!(verdicts.by_ref().take(300).all(|verdict| verdict == Verdict::Serve));
        assert_eq!(verdicts.next(), Some(Verdict::Stop), "only the first one is told");
        assert!(verdicts.all(|verdict| verdict == Verdict::Refuse));
        // It starts again, and stops again.
        let later = start + WINDOW;
        assert_eq!(count.add(later), Verdict::Serve);
        let stops = (0..1000).filter(|_| count.add(later) == Verdict::Stop).count();
        assert_eq!(stops, 1);
    }

    #[test]
    fn every_page_has_its_own_count() {
        for _ in 0..MOST {
            assert_eq!(count("desk-7", 1), Verdict::Serve);
        }
        assert_eq!(count("desk-7", 1), Verdict::Stop);
        assert_eq!(count("desk-7", 2), Verdict::Serve);
        assert_eq!(count("desk-8", 1), Verdict::Serve);
    }
}

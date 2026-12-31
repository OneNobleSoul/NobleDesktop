use super::{Download, DownloadStatus};

const MAX_RUNNING: usize = 2;
/// Older entries that are over leave the list.
const MAX_ENTRIES: usize = 100;

/// The list of downloads, newest first. `J` is what the app needs to run one.
#[derive(Debug)]
pub struct Queue<J>(Vec<(Download, J)>);

impl<J> Queue<J> {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    pub fn list(&self) -> Vec<Download> {
        self.0.iter().map(|(download, _)| download.clone()).collect()
    }

    /// Adds a download and returns it. When the same is already on its way that one is returned.
    /// A failed attempt at the same makes room for the new one.
    pub fn add(&mut self, download: Download, job: J) -> Download {
        let is_same = |old: &Download| old.url == download.url && old.quality == download.quality;
        if let Some((old, _)) = self.0.iter().find(|(old, _)| is_same(old) && !old.state.is_over()) {
            return old.clone();
        }
        self.0
            .retain(|(old, _)| !is_same(old) || !matches!(old.state, DownloadStatus::Failed | DownloadStatus::Cancelled));
        self.0.insert(0, (download.clone(), job));
        let mut place = 0;
        self.0.retain(|(old, _)| {
            place += 1;
            place <= MAX_ENTRIES || !old.state.is_over()
        });
        download
    }

    /// The download that waits longest, if there is room for one more. It counts as running.
    pub fn start_next(&mut self) -> Option<(Download, &J)> {
        let running = self.0.iter().filter(|(download, _)| download.state.is_active()).count();
        if running >= MAX_RUNNING {
            return None;
        }
        let (download, job) = self.0.iter_mut().rev().find(|(d, _)| d.state == DownloadStatus::Waiting)?;
        download.state = DownloadStatus::Running;
        Some((download.clone(), job))
    }

    /// Changes a download that is not over yet. False when it is over or gone.
    pub fn update(&mut self, id: &str, change: impl FnOnce(&mut Download)) -> bool {
        let found = self.0.iter_mut().find(|(d, _)| d.id == id && !d.state.is_over());
        if let Some((download, _)) = found {
            change(download);
            return true;
        }
        false
    }

    /// Returns the jobs that have to be stopped. `None` cancels everything.
    pub fn cancel(&mut self, id: Option<&str>) -> Vec<&J> {
        let mut jobs = Vec::new();
        for (download, job) in &mut self.0 {
            if !download.state.is_over() && id.is_none_or(|id| download.id == id) {
                download.state = DownloadStatus::Cancelled;
                download.bytes_per_sec = 0.0;
                download.eta_sec = 0.0;
                jobs.push(&*job);
            }
        }
        jobs
    }

    /// Removes everything that is over.
    pub fn clear(&mut self) {
        self.0.retain(|(download, _)| !download.state.is_over());
    }
}

impl<J> Default for Queue<J> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::super::DownloadQuality;
    use super::*;
    use DownloadStatus::*;

    fn download(id: &str) -> Download {
        Download {
            id: id.into(),
            url: format!("https://example.org/{id}"),
            ..Default::default()
        }
    }

    fn queue(ids: &[&str]) -> Queue<()> {
        let mut queue = Queue::new();
        for id in ids {
            queue.add(download(id), ());
        }
        queue
    }

    fn states(queue: &Queue<()>) -> Vec<(String, DownloadStatus)> {
        queue.list().into_iter().map(|d| (d.id, d.state)).collect()
    }

    #[test]
    fn two_run_and_the_oldest_waits_first() {
        let mut queue = queue(&["a", "b", "c", "d"]);
        let mut next = || queue.start_next().map(|(download, ())| download.id);
        assert_eq!([next(), next(), next()], [Some("a".into()), Some("b".into()), None]);
        queue.update("a", |d| d.state = Converting);
        assert!(queue.start_next().is_none(), "converting is work as well");
        queue.update("b", |d| d.state = Done);
        assert_eq!(queue.start_next().unwrap().0.id, "c");
    }

    #[test]
    fn the_same_download_is_not_started_twice() {
        let mut queue = queue(&["a"]);
        let again = |id: &str, quality| Download {
            id: id.into(),
            quality,
            ..download("a")
        };
        assert_eq!(queue.add(again("x", DownloadQuality::Best), ()).id, "a");
        assert_eq!(
            queue.add(again("y", DownloadQuality::Audio), ()).id,
            "y",
            "another quality is another file"
        );
        queue.update("a", |d| d.state = Failed);
        queue.add(again("z", DownloadQuality::Best), ());
        assert_eq!(
            states(&queue),
            [("z".into(), Waiting), ("y".into(), Waiting)],
            "a new attempt replaces the old one"
        );
        queue.update("z", |d| d.state = Done);
        queue.add(again("w", DownloadQuality::Best), ());
        assert_eq!(queue.list().len(), 3, "a finished file stays in the list");
    }

    #[test]
    fn what_is_over_does_not_change_any_more() {
        let mut queue = queue(&["a", "b", "c"]);
        queue.start_next();
        assert_eq!(queue.cancel(Some("a")).len(), 1);
        assert!(!queue.update("a", |d| d.state = Done));
        assert_eq!(queue.cancel(Some("a")).len(), 0);
        assert_eq!(queue.cancel(None).len(), 2);
        assert!(states(&queue).iter().all(|(_, state)| *state == Cancelled));
        queue.clear();
        assert!(queue.list().is_empty());
    }

    #[test]
    fn the_list_does_not_grow_forever() {
        let mut queue = Queue::new();
        for n in 0..150 {
            queue.add(download(&n.to_string()), ());
            if n > 0 {
                queue.update(&n.to_string(), |d| d.state = Done);
            }
        }
        assert_eq!(queue.list().len(), MAX_ENTRIES + 1);
        assert!(queue.list().iter().any(|download| download.id == "0"), "what still waits is kept");
    }
}

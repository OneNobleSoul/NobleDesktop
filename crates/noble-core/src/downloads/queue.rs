use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{Download, DownloadQuality, DownloadStatus};

const MAX_RUNNING: usize = 2;
/// Older entries that are over leave the list.
const MAX_ENTRIES: usize = 100;

/// Error of a download the app was still working on when it ended. There is a sentence for it in
/// `problems.ts` like for the codes of [`super::problem`].
const INTERRUPTED: &str = "interrupted";

/// A download that has to be remembered, so that it appears again after the next start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Unfinished {
    pub id: String,
    pub url: String,
    pub title: String,
    pub quality: DownloadQuality,
    pub started_at: i64,
    /// Where the unfinished file is.
    pub folder: PathBuf,
}

impl From<Unfinished> for Download {
    /// It does not start by itself, the user can try again.
    fn from(old: Unfinished) -> Self {
        Self {
            id: old.id,
            url: old.url,
            title: old.title,
            quality: old.quality,
            started_at: old.started_at,
            state: DownloadStatus::Failed,
            error: INTERRUPTED.into(),
            ..Default::default()
        }
    }
}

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
        self.stop(id, DownloadStatus::Cancelled, "")
    }

    /// Like cancelling everything, but the downloads stay among the [`Self::unfinished`] ones.
    pub fn interrupt(&mut self) -> Vec<&J> {
        self.stop(None, DownloadStatus::Failed, INTERRUPTED)
    }

    fn stop(&mut self, id: Option<&str>, state: DownloadStatus, error: &str) -> Vec<&J> {
        let mut jobs = Vec::new();
        for (download, job) in &mut self.0 {
            if !download.state.is_over() && id.is_none_or(|id| download.id == id) {
                download.state = state;
                download.error = error.into();
                download.bytes_per_sec = 0.0;
                download.eta_sec = 0.0;
                jobs.push(&*job);
            }
        }
        jobs
    }

    /// What the next start of the app has to know about. `folder` is where a job works.
    pub fn unfinished(&self, folder: impl Fn(&J) -> PathBuf) -> Vec<Unfinished> {
        let is_unfinished = |download: &Download| !download.state.is_over() || download.error == INTERRUPTED;
        self.0
            .iter()
            .filter(|(download, _)| is_unfinished(download))
            .map(|(download, job)| Unfinished {
                id: download.id.clone(),
                url: download.url.clone(),
                title: download.title.clone(),
                quality: download.quality,
                started_at: download.started_at,
                folder: folder(job),
            })
            .collect()
    }

    /// Puts a download of the last run behind all others.
    pub fn restore(&mut self, old: Unfinished, job: J) {
        self.0.push((old.into(), job));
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
    fn what_was_not_finished_comes_back_without_starting() {
        let mut before = queue(&["a", "b", "c", "d", "e"]);
        before.start_next();
        before.update("a", |d| d.state = Done);
        before.start_next();
        before.update("b", |d| (d.state, d.error) = (Failed, "offline".into()));
        before.cancel(Some("c"));
        before.start_next();
        let ids = |queue: &Queue<()>| -> Vec<String> { queue.unfinished(|()| PathBuf::new()).into_iter().map(|u| u.id).collect() };
        assert_eq!(ids(&before), ["e", "d"], "after a crash");
        assert_eq!(before.interrupt().len(), 2);
        assert!(!before.update("d", |d| d.state = Done), "its folder is gone");
        assert_eq!(ids(&before), ["e", "d"], "after quitting");

        let json = serde_json::to_string(&before.unfinished(|()| r"D:\Filme".into())).unwrap();
        let mut after = Queue::new();
        for old in serde_json::from_str::<Vec<Unfinished>>(&json).unwrap() {
            assert_eq!(old.folder, PathBuf::from(r"D:\Filme"));
            after.restore(old, ());
        }
        assert_eq!(states(&after), [("e".into(), Failed), ("d".into(), Failed)]);
        assert_eq!(after.list()[0].error, "interrupted");
        assert!(after.start_next().is_none());
        assert_eq!(ids(&after), ["e", "d"], "until the user decides");
        after.add(
            Download {
                id: "x".into(),
                ..download("e")
            },
            (),
        );
        assert_eq!(ids(&after), ["x", "d"], "a new attempt replaces it");
        after.clear();
        assert_eq!(ids(&after), ["x"]);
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

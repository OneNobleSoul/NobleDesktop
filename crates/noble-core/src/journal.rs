//! Restore journal: remembers how Windows looked before NobleDesktop changed it.
//!
//! The order of steps matters. A caller records the old value first and changes Windows
//! only after [`Journal::record_once`] returned `Ok`. A crash in between leaves a harmless
//! entry behind instead of a change nobody can undo.

use crate::model::LocalText;
use crate::store::{read_json, write_atomic};
use crate::{CoreError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "restore.json";

/// One change as shown in the settings. Mirror of `RestoreEntry` in `types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreEntry {
    pub id: String,
    pub label: LocalText,
    /// Short description of the original state.
    pub detail: String,
    pub changed_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    id: String,
    label: LocalText,
    #[serde(default)]
    detail: String,
    original: Value,
    #[serde(default)]
    changed_at: i64,
}

/// Original values of everything that is currently changed, oldest change first.
#[derive(Debug)]
pub struct Journal {
    path: PathBuf,
    records: Vec<Record>,
}

impl Journal {
    /// Loads the journal from `dir` and creates the folder when needed.
    pub fn open(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir).map_err(|e| CoreError::io(dir, e))?;
        let path = dir.join(FILE_NAME);
        let mut records: Vec<Record> = Vec::new();
        for record in read_json::<Vec<Record>>(&path)?.unwrap_or_default() {
            let known = records.iter().any(|r| r.id == record.id);
            if !record.id.is_empty() && !known {
                records.push(record);
            }
        }
        Ok(Self { path, records })
    }

    /// Saves the original value of `id` unless one is known already, and returns whether it was new.
    ///
    /// Only the first value counts: a later one would describe a state that NobleDesktop itself created.
    /// After an error nothing is recorded and the caller must not change Windows.
    pub fn record_once(&mut self, id: &str, label_de: &str, label_en: &str, detail: &str, original: Value, now_ms: i64) -> Result<bool> {
        if id.is_empty() {
            return Err(CoreError::Invalid("restore entry without id".into()));
        }
        if self.original(id).is_some() {
            return Ok(false);
        }
        let mut next = self.records.clone();
        next.push(Record {
            id: id.into(),
            label: LocalText::Localized {
                de: label_de.into(),
                en: label_en.into(),
            },
            detail: detail.into(),
            original,
            changed_at: now_ms,
        });
        self.commit(next)?;
        Ok(true)
    }

    /// Replaces the original value of a change that grows while it lasts. Call it before Windows is
    /// changed further, as with [`Journal::record_once`]. Unknown ids are an error.
    pub fn amend(&mut self, id: &str, original: Value) -> Result<()> {
        let mut next = self.records.clone();
        let record = next.iter_mut().find(|r| r.id == id);
        record.ok_or_else(|| CoreError::NotFound(id.into()))?.original = original;
        self.commit(next)
    }

    /// Everything that can be restored, oldest change first.
    pub fn entries(&self) -> Vec<RestoreEntry> {
        self.records
            .iter()
            .map(|r| RestoreEntry {
                id: r.id.clone(),
                label: r.label.clone(),
                detail: r.detail.clone(),
                changed_at: r.changed_at,
            })
            .collect()
    }

    /// The value Windows had before the first change.
    pub fn original(&self, id: &str) -> Option<&Value> {
        self.records.iter().find(|r| r.id == id).map(|r| &r.original)
    }

    /// Drops an entry after its original value is back in place. Unknown ids are fine.
    pub fn forget(&mut self, id: &str) -> Result<()> {
        if self.original(id).is_none() {
            return Ok(());
        }
        self.commit(self.records.iter().filter(|r| r.id != id).cloned().collect())
    }

    /// Ids in the order they have to be restored: the newest change goes first,
    /// because it may build on an older one.
    pub fn ids_for_restore(&self) -> Vec<String> {
        self.records.iter().rev().map(|r| r.id.clone()).collect()
    }

    /// Writes `next` to disk and only then makes it the current state.
    fn commit(&mut self, next: Vec<Record>) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(&next).map_err(|source| CoreError::Json {
            path: self.path.clone(),
            source,
        })?;
        write_atomic(&self.path, &bytes)?;
        self.records = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record(journal: &mut Journal, id: &str, original: Value, now_ms: i64) -> Result<bool> {
        journal.record_once(id, "Zeiger", "Pointer", "Standard", original, now_ms)
    }

    #[test]
    fn keeps_the_first_original() {
        let dir = tempfile::tempdir().unwrap();
        let mut journal = Journal::open(dir.path()).unwrap();
        assert!(record(&mut journal, "cursor", json!({"scheme": "Aero"}), 10).unwrap());
        assert!(!record(&mut journal, "cursor", json!({"scheme": "Noble"}), 20).unwrap());
        assert_eq!(journal.original("cursor"), Some(&json!({"scheme": "Aero"})));
        assert_eq!(journal.entries()[0].changed_at, 10);
    }

    #[test]
    fn a_change_can_grow() {
        let dir = tempfile::tempdir().unwrap();
        let mut journal = Journal::open(dir.path()).unwrap();
        assert!(journal.amend("mics", json!(["a"])).is_err());
        record(&mut journal, "mics", json!(["a"]), 10).unwrap();
        journal.amend("mics", json!(["a", "b"])).unwrap();
        let reopened = Journal::open(dir.path()).unwrap();
        assert_eq!(reopened.original("mics"), Some(&json!(["a", "b"])));
        assert_eq!(reopened.entries()[0].changed_at, 10);
    }

    #[test]
    fn null_is_a_valid_original() {
        let dir = tempfile::tempdir().unwrap();
        let mut journal = Journal::open(dir.path()).unwrap();
        assert!(record(&mut journal, "gamma", Value::Null, 1).unwrap());
        assert!(!record(&mut journal, "gamma", json!(1), 2).unwrap());
        assert_eq!(Journal::open(dir.path()).unwrap().original("gamma"), Some(&Value::Null));
    }

    #[test]
    fn is_on_disk_when_the_call_returns() {
        let dir = tempfile::tempdir().unwrap();
        let mut journal = Journal::open(dir.path()).unwrap();
        record(&mut journal, "taskbar", json!(true), 1).unwrap();
        let reopened = Journal::open(dir.path()).unwrap();
        assert_eq!(reopened.original("taskbar"), Some(&json!(true)));
        assert_eq!(reopened.entries(), journal.entries());
    }

    #[test]
    fn restores_newest_first_and_forgets() {
        let dir = tempfile::tempdir().unwrap();
        let mut journal = Journal::open(dir.path()).unwrap();
        for (i, id) in ["a", "b", "c"].iter().enumerate() {
            record(&mut journal, id, json!(i), i as i64).unwrap();
        }
        assert_eq!(journal.ids_for_restore(), ["c", "b", "a"]);
        journal.forget("b").unwrap();
        journal.forget("unknown").unwrap();
        let reopened = Journal::open(dir.path()).unwrap();
        assert_eq!(reopened.ids_for_restore(), ["c", "a"]);
        assert_eq!(reopened.original("b"), None);
    }

    /// Puts a file where the folder was, so nothing can be saved there.
    fn block_writes(folder: &Path) {
        fs::remove_dir_all(folder).unwrap();
        fs::write(folder, "").unwrap();
    }

    #[test]
    fn a_failed_write_records_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let mut journal = Journal::open(&data).unwrap();
        block_writes(&data);
        assert!(record(&mut journal, "cursor", json!(1), 1).is_err());
        assert!(journal.entries().is_empty());
        fs::remove_file(&data).unwrap();
        assert!(record(&mut journal, "cursor", json!(1), 2).unwrap());
    }

    #[test]
    fn a_failed_forget_keeps_the_entry() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let mut journal = Journal::open(&data).unwrap();
        record(&mut journal, "cursor", json!(1), 1).unwrap();
        block_writes(&data);
        assert!(journal.forget("cursor").is_err());
        assert_eq!(journal.original("cursor"), Some(&json!(1)));
    }

    #[test]
    fn a_corrupt_file_falls_back_to_the_last_good_version() {
        let dir = tempfile::tempdir().unwrap();
        let mut journal = Journal::open(dir.path()).unwrap();
        record(&mut journal, "a", json!("first"), 1).unwrap();
        record(&mut journal, "b", json!("second"), 2).unwrap();
        fs::write(dir.path().join(FILE_NAME), b"[{\"id\":").unwrap();
        assert_eq!(Journal::open(dir.path()).unwrap().original("a"), Some(&json!("first")));
    }

    #[test]
    fn duplicate_and_empty_ids_in_the_file_are_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let entry = |id: &str, original: i32| json!({"id": id, "label": "x", "original": original});
        let file = json!([entry("a", 1), entry("a", 2), entry("", 3)]);
        fs::write(dir.path().join(FILE_NAME), file.to_string()).unwrap();
        let mut journal = Journal::open(dir.path()).unwrap();
        assert_eq!(journal.ids_for_restore(), ["a"]);
        assert_eq!(journal.original("a"), Some(&json!(1)));
        assert!(record(&mut journal, "", json!(1), 1).is_err());
    }

    #[test]
    fn entries_match_the_ui_type() {
        let dir = tempfile::tempdir().unwrap();
        let mut journal = Journal::open(dir.path()).unwrap();
        record(&mut journal, "cursor", json!(1), 7).unwrap();
        assert_eq!(
            serde_json::to_value(journal.entries()).unwrap(),
            json!([{"id": "cursor", "label": {"de": "Zeiger", "en": "Pointer"}, "detail": "Standard", "changedAt": 7}])
        );
    }
}

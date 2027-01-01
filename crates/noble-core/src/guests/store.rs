//! The folder with the installed widgets.

use super::{mime, GuestWidget, Package, EXTENSION, KIND_PREFIX, MAX_DATA, MAX_PACKAGE_BYTES, SLOTS};
use crate::looks::check_id;
use crate::model::LocalText;
use crate::store::{read_json, retry, write_atomic};
use crate::{CoreError, Result};
use serde_json::Value;
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// What the files of a widget are called after its id. `store` adds the last parts. The package comes
/// last, so that nothing stays behind unseen when removing is interrupted.
const FILES: [&str; 7] = [
    "json.bak",
    "json.tmp",
    "json.corrupt",
    "json",
    "noblewidget.bak",
    "noblewidget.tmp",
    EXTENSION,
];

/// The installed widgets: `<id>.noblewidget` and what each one has stored in `<id>.json`.
#[derive(Debug)]
pub struct GuestStore {
    dir: PathBuf,
    /// Sorted by id.
    widgets: Vec<Installed>,
    /// Of the last install. Never the same twice in a run, also not after removing a widget.
    revision: u32,
}

#[derive(Debug)]
struct Installed {
    id: String,
    /// `None` for files that were put into the folder by hand although it was full.
    slot: Option<u32>,
    revision: u32,
    linked: bool,
    /// The content, or why it cannot be used. Read from the file when it is needed for the first time.
    package: OnceLock<std::result::Result<Package, String>>,
}

impl GuestStore {
    /// Lists the packages in the folder `widgets` below `data` and gives each a slot. Only looks at the
    /// names, the content is read later. Never fails.
    pub fn open(data: &Path) -> Self {
        let dir = data.join("widgets");
        finish_replacing(&dir);
        let mut ids: Vec<String> = names(&dir).iter().filter_map(|name| id_of(name)).collect();
        ids.sort_unstable();
        ids.dedup();
        let widget = |(id, slot): (String, u32)| Installed {
            id,
            slot: (slot < SLOTS).then_some(slot),
            revision: 1,
            linked: false,
            package: OnceLock::new(),
        };
        Self {
            dir,
            widgets: ids.into_iter().zip(0..).map(widget).collect(),
            revision: 1,
        }
    }

    /// Folder of the packages.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Sorted by id. One whose file is damaged, or has another name than its id, is listed as broken.
    pub fn list(&self) -> Vec<GuestWidget> {
        self.widgets.iter().map(|widget| self.describe(widget)).collect()
    }

    /// Writes a package and replaces one with the same id, which keeps its slot and what it has
    /// stored. Error `refused: 32 widgets are installed already`.
    pub fn install(&mut self, package: &Package, linked: bool) -> Result<GuestWidget> {
        let id = &package.manifest.id;
        check_id(id)?;
        let place = self.widgets.binary_search_by(|widget| widget.id.cmp(id));
        let free = |slot: &u32| self.widgets.iter().all(|widget| widget.slot != Some(*slot));
        let slot = place.ok().and_then(|at| self.widgets[at].slot).or_else(|| (0..SLOTS).find(free));
        let slot = slot.ok_or_else(|| CoreError::Refused(format!("{SLOTS} widgets are installed already")))?;
        let packed = package.to_zip()?;
        if place.is_err() {
            // Left over from a widget whose package was deleted by hand. Somebody else's data by now.
            self.delete_files(id)?;
        }
        write_atomic(&self.file(id, EXTENSION), &packed)?;
        self.revision += 1;
        let widget = Installed {
            id: id.clone(),
            slot: Some(slot),
            revision: self.revision,
            linked,
            package: OnceLock::from(Ok(package.clone())),
        };
        let at = match place {
            Ok(at) => {
                self.widgets[at] = widget;
                at
            }
            Err(at) => {
                self.widgets.insert(at, widget);
                at
            }
        };
        Ok(self.describe(&self.widgets[at]))
    }

    /// Deletes a package, what it has stored and both backups. `NotFound` for an unknown id.
    pub fn remove(&mut self, id: &str) -> Result<()> {
        let at = self.position(id).ok_or_else(|| CoreError::NotFound(id.to_owned()))?;
        self.delete_files(id)?;
        self.widgets.remove(at);
        Ok(())
    }

    /// An installed package, for sharing it, its preview and the backup. `None` for a broken one.
    pub fn package(&self, id: &str) -> Option<&Package> {
        self.content(&self.widgets[self.position(id)?]).ok()
    }

    /// The widget that has this slot, also a broken one.
    pub fn id_in(&self, slot: u32) -> Option<&str> {
        self.in_slot(slot).map(|widget| widget.id.as_str())
    }

    /// A file for the page in `slot`. Only exact names of the widget that has this slot, and only files
    /// with a [`mime`] type.
    pub fn read(&self, slot: u32, id: &str, path: &str) -> Option<&[u8]> {
        let widget = self.in_slot(slot).filter(|widget| widget.id == id)?;
        mime(path)?;
        self.content(widget).ok()?.files.get(path).map(Vec::as_slice)
    }

    /// What a widget has stored, `Null` when nothing. A file that cannot be opened is an error, so that
    /// nobody takes it for empty and writes over it.
    pub fn data(&self, id: &str) -> Result<Value> {
        if self.position(id).is_none() {
            return Ok(Value::Null);
        }
        Ok(read_json(&self.file(id, "json"))?.unwrap_or_default())
    }

    /// Stores up to [`MAX_DATA`] bytes of JSON. Errors: `NotFound` for an unknown id,
    /// `refused: the data of a widget may have 16 KB`.
    pub fn save_data(&mut self, id: &str, value: &Value) -> Result<()> {
        if self.position(id).is_none() {
            return Err(CoreError::NotFound(id.to_owned()));
        }
        // Without line breaks, which could make a multiple of it.
        let json = value.to_string();
        if json.len() > MAX_DATA {
            return Err(CoreError::Refused("the data of a widget may have 16 KB".into()));
        }
        write_atomic(&self.file(id, "json"), json.as_bytes())
    }

    fn in_slot(&self, slot: u32) -> Option<&Installed> {
        self.widgets.iter().find(|widget| widget.slot == Some(slot))
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.widgets.binary_search_by(|widget| widget.id.as_str().cmp(id)).ok()
    }

    /// The id comes from [`check_id`] or from a name in this folder, so it never leads out of it.
    fn file(&self, id: &str, ending: &str) -> PathBuf {
        self.dir.join(format!("{id}.{ending}"))
    }

    fn delete_files(&self, id: &str) -> Result<()> {
        for ending in FILES {
            let path = self.file(id, ending);
            match retry(|| fs::remove_file(&path)) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(CoreError::io(path, error)),
                _ => {}
            }
        }
        Ok(())
    }

    fn content<'a>(&self, widget: &'a Installed) -> std::result::Result<&'a Package, &'a str> {
        let read = || {
            if widget.slot.is_none() {
                return Err(format!("{SLOTS} widgets are installed already"));
            }
            load(&self.file(&widget.id, EXTENSION), &widget.id).map_err(|error| error.to_string())
        };
        widget.package.get_or_init(read).as_ref().map_err(String::as_str)
    }

    fn describe(&self, widget: &Installed) -> GuestWidget {
        match self.content(widget) {
            Ok(package) => package.widget(widget.slot.unwrap_or_default(), widget.revision, widget.linked),
            Err(reason) => GuestWidget {
                kind: format!("{KIND_PREFIX}{}", widget.id),
                name: LocalText::Plain(widget.id.clone()),
                id: widget.id.clone(),
                slot: widget.slot.unwrap_or_default(),
                revision: widget.revision,
                broken: Some(reason.to_owned()),
                ..GuestWidget::default()
            },
        }
    }
}

fn load(path: &Path, id: &str) -> Result<Package> {
    let read = || {
        let mut bytes = Vec::new();
        // One byte more than allowed is enough to refuse a huge file.
        File::open(path)?.take(MAX_PACKAGE_BYTES as u64 + 1).read_to_end(&mut bytes)?;
        Ok(bytes)
    };
    // Without the path, because this text goes to the user as the reason.
    let bytes = retry(read).map_err(|error| CoreError::Invalid(error.to_string()))?;
    let package = Package::from_zip(&bytes)?;
    if package.manifest.id != id {
        let name = format!("{}.{EXTENSION}", package.manifest.id);
        return Err(CoreError::Invalid(format!("the file has to be called {name}")));
    }
    Ok(package)
}

/// The app ended between the two steps of [`write_atomic`], and only the version before is there.
fn finish_replacing(dir: &Path) {
    for backup in names(dir).iter().filter(|name| name.ends_with(".noblewidget.bak")) {
        let package = dir.join(backup.trim_end_matches(".bak"));
        if !package.exists() {
            // When that fails, the widget is missing in the list and its backup stays for the next start.
            let _ = fs::rename(dir.join(backup), package);
        }
    }
}

/// Names of the files in a folder, without folders and links.
fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

/// Windows does not tell capital letters apart, so `Sanduhr.noblewidget` is the file of `sanduhr`.
fn id_of(name: &str) -> Option<String> {
    let name = if cfg!(windows) {
        name.to_ascii_lowercase()
    } else {
        name.to_owned()
    };
    let id = name.strip_suffix(EXTENSION)?.strip_suffix('.')?;
    (!id.is_empty()).then(|| id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::super::{Manifest, Size};
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;

    fn package(id: &str, version: &str) -> Package {
        let manifest =
            json!({ "format": 1, "id": id, "name": "Name", "author": "Jemand", "version": version, "size": { "w": 200, "h": 100 } });
        let files = BTreeMap::from([
            ("widget.json".to_owned(), manifest.to_string().into_bytes()),
            ("index.html".to_owned(), b"<script src=/noble-1.js></script>".to_vec()),
            ("notes.txt".to_owned(), b"x".to_vec()),
        ]);
        let manifest: Manifest = serde_json::from_value(manifest).unwrap();
        Package { manifest, files }
    }

    fn files(data: &Path) -> Vec<String> {
        let mut files = names(&data.join("widgets"));
        files.sort();
        files
    }

    #[test]
    fn keeps_widgets_and_their_data() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = GuestStore::open(dir.path());
        assert_eq!(store.list(), []);
        let uhr = store.install(&package("uhr", "1.0"), false).unwrap();
        assert_eq!((uhr.kind.as_str(), uhr.slot, uhr.linked), ("guest-uhr", 0, false));
        assert_eq!((uhr.min, uhr.max), (Size { w: 100, h: 80 }, Size { w: 400, h: 200 }));
        let ball = store.install(&package("ball", "1.0"), true).unwrap();
        assert_eq!((ball.slot, ball.linked), (1, true));
        store.save_data("uhr", &json!({ "n": 1 })).unwrap();

        // An update keeps the slot and the data.
        let newer = store.install(&package("uhr", "2.0"), false).unwrap();
        assert_eq!((newer.slot, newer.version.as_str()), (0, "2.0"));
        assert!(newer.revision > uhr.revision);
        assert_eq!(store.data("uhr").unwrap(), json!({ "n": 1 }));
        assert_eq!(store.package("uhr").unwrap(), &package("uhr", "2.0"));

        let store = GuestStore::open(dir.path());
        let list = store.list();
        assert_eq!(list.iter().map(|widget| widget.id.as_str()).collect::<Vec<_>>(), ["ball", "uhr"]);
        assert!(list.iter().all(|widget| widget.broken.is_none() && !widget.linked));
        assert_eq!(store.data("uhr").unwrap(), json!({ "n": 1 }));
        assert_eq!(store.data("ball").unwrap(), Value::Null);
        assert_eq!(store.data("other").unwrap(), Value::Null);
    }

    #[test]
    fn serves_only_the_widget_of_the_slot() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = GuestStore::open(dir.path());
        store.install(&package("uhr", "1.0"), false).unwrap();
        store.install(&package("ball", "1.0"), false).unwrap();
        assert!(store.read(0, "uhr", "index.html").is_some());
        assert_eq!((store.id_in(1), store.id_in(2)), (Some("ball"), None));
        for (slot, id, path) in [
            (1, "uhr", "index.html"),
            (0, "ball", "index.html"),
            (2, "uhr", "index.html"),
            (0, "uhr", "INDEX.html"),
            (0, "uhr", "notes.txt"),
            (0, "uhr", ""),
            (0, "uhr", "../uhr.json"),
            (0, "", "index.html"),
        ] {
            assert_eq!(store.read(slot, id, path), None, "{slot} {id} {path}");
        }
    }

    #[test]
    fn removing_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = GuestStore::open(dir.path());
        for version in ["1", "2"] {
            store.install(&package("uhr", version), false).unwrap();
            store.save_data("uhr", &json!(version)).unwrap();
        }
        store.install(&package("uhr-2", "1"), false).unwrap();
        assert_eq!(files(dir.path()).len(), 5);
        fs::write(dir.path().join("widgets/uhr.json"), "{").unwrap();
        assert_eq!(store.data("uhr").unwrap(), json!("1"), "the version before");
        store.remove("uhr").unwrap();
        assert_eq!(files(dir.path()), ["uhr-2.noblewidget"]);
        assert_eq!(store.remove("uhr").unwrap_err().to_string(), "not found: uhr");
        // A frame that is still open must not take the next one for the same page.
        assert_eq!(store.install(&package("uhr", "1"), false).unwrap().revision, 5);
        assert_eq!(store.data("uhr").unwrap(), Value::Null);
    }

    #[test]
    fn a_new_widget_does_not_get_the_data_of_a_stranger() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = GuestStore::open(dir.path());
        fs::create_dir_all(store.dir()).unwrap();
        fs::write(store.dir().join("uhr.json"), "1").unwrap();
        store.install(&package("uhr", "1"), false).unwrap();
        assert_eq!(store.data("uhr").unwrap(), Value::Null);
    }

    #[test]
    fn damaged_files_are_listed_and_can_be_removed() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("widgets");
        fs::create_dir_all(folder.join("folder.noblewidget")).unwrap();
        for (name, content) in [
            ("a.noblewidget", vec![0; 10]),
            ("b.noblewidget", package("uhr", "1").to_zip().unwrap()),
            ("c c.noblewidget", vec![0; MAX_PACKAGE_BYTES + 1]),
            ("d.noblewidget", package("d", "1").to_zip().unwrap()),
            ("e.txt", vec![]),
            (".noblewidget", vec![]),
        ] {
            fs::write(folder.join(name), content).unwrap();
        }
        let mut store = GuestStore::open(dir.path());
        let broken: Vec<_> = store
            .list()
            .into_iter()
            .map(|widget| (widget.id, widget.slot, widget.broken))
            .collect();
        let reason = |text: &str| Some(text.to_owned());
        assert_eq!(
            broken,
            [
                ("a".into(), 0, reason("this is not a widget file")),
                ("b".into(), 1, reason("the file has to be called uhr.noblewidget")),
                ("c c".into(), 2, reason("the widget is too large")),
                ("d".into(), 3, None),
            ]
        );
        assert!(store.package("a").is_none() && store.read(0, "a", "index.html").is_none());
        // A good file takes the place of a broken one.
        assert_eq!(store.install(&package("a", "1"), false).unwrap().slot, 0);
        for id in ["a", "b", "c c"] {
            store.remove(id).unwrap();
        }
        assert_eq!(files(dir.path()), [".noblewidget", "d.noblewidget", "e.txt"]);
    }

    #[test]
    fn there_is_room_for_32() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = GuestStore::open(dir.path());
        for number in 0..SLOTS {
            let widget = store.install(&package(&format!("w{number}"), "1"), false).unwrap();
            assert_eq!(widget.slot, number);
        }
        let refused = store.install(&package("more", "1"), false).unwrap_err();
        assert_eq!(refused.to_string(), "refused: 32 widgets are installed already");
        assert!(!store.dir().join("more.noblewidget").exists());
        store.install(&package("w7", "2"), false).unwrap();
        store.remove("w20").unwrap();
        assert_eq!(store.install(&package("more", "1"), false).unwrap().slot, 20);

        // Somebody copies one more into the folder by hand.
        fs::copy(store.dir().join("w0.noblewidget"), store.dir().join("zu-viel.noblewidget")).unwrap();
        let list = GuestStore::open(dir.path()).list();
        assert_eq!(list.len(), 33);
        assert_eq!(list[32].broken.as_deref(), Some("32 widgets are installed already"));
        let mut slots: Vec<u32> = list[..32].iter().map(|widget| widget.slot).collect();
        slots.dedup();
        assert_eq!(slots, (0..SLOTS).collect::<Vec<_>>());
    }

    #[test]
    fn data_has_a_limit() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = GuestStore::open(dir.path());
        assert_eq!(store.save_data("uhr", &json!(1)).unwrap_err().to_string(), "not found: uhr");
        store.install(&package("uhr", "1"), false).unwrap();
        let most = json!("x".repeat(MAX_DATA - 2));
        store.save_data("uhr", &most).unwrap();
        for value in [json!("x".repeat(MAX_DATA - 1)), json!(vec![0; MAX_DATA / 2 + 1])] {
            let refused = store.save_data("uhr", &value).unwrap_err();
            assert_eq!(refused.to_string(), "refused: the data of a widget may have 16 KB");
        }
        assert_eq!(store.data("uhr").unwrap(), most);
        assert_eq!(fs::metadata(store.dir().join("uhr.json")).unwrap().len(), MAX_DATA as u64);
    }

    #[test]
    fn an_interrupted_update_keeps_the_version_before() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = GuestStore::open(dir.path());
        store.install(&package("uhr", "1"), false).unwrap();
        let file = store.dir().join("uhr.noblewidget");
        fs::rename(&file, store.dir().join("uhr.noblewidget.bak")).unwrap();
        assert_eq!(GuestStore::open(dir.path()).list()[0].version, "1");
        assert!(file.exists());
    }
}

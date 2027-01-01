//! Reads, checks and writes packages.

use super::{mime, printable, Manifest, Package, MAX_DEPTH, MAX_FILE, MAX_FILES, MAX_PACKAGE_BYTES, MAX_PATH, MAX_PREVIEW, MAX_UNPACKED};
use crate::looks::is_device_name;
use crate::{CoreError, Result};
use memchr::memmem;
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

const MANIFEST: &str = "widget.json";
const PAGE: &str = "index.html";
/// What every page has to load to talk to the desk.
const SCRIPT: &[u8] = b"/noble-1.js";

impl Package {
    /// Unpacks and checks a package from strangers. Counts real bytes and trusts no size in the
    /// header. Refuses encrypted entries, links, names that differ only in case, files of other kinds
    /// than html css js json svg png jpg jpeg webp gif woff2 txt md, and compression other than
    /// stored and deflate. One folder around everything is removed.
    ///
    /// Errors: `this is not a widget file`, `the widget is too large`, `widget.json is missing`,
    /// `widget.json: <field>: <reason>`, `index.html is missing`, `index.html does not load /noble-1.js`,
    /// `<path>: files of this kind are not allowed`, `<path>: this name is not allowed`,
    /// `this widget needs a newer version of NobleDesktop`.
    pub fn from_zip(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_PACKAGE_BYTES {
            return Err(too_large());
        }
        let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| not_a_package())?;
        // Programs disagree about which one of two entries with the same name counts.
        if archive.has_duplicate_names() {
            return Err(not_a_package());
        }
        // Says more about some other zip file than the first name in there that is not allowed.
        if !archive
            .file_names_raw()
            .any(|name| name.rsplit(|b| *b == b'/').next() == Some(MANIFEST.as_bytes()))
        {
            return Err(missing(MANIFEST));
        }
        let mut files = Files::default();
        for index in 0..archive.len() {
            let entry = archive.by_index(index).map_err(|_| not_a_package())?;
            let name = String::from_utf8_lossy(entry.name_raw()).into_owned();
            if name.ends_with('/') {
                continue;
            }
            if entry.is_symlink() {
                return Err(wrong_kind(&name));
            }
            files.add(&name, entry, |_| not_a_package())?;
        }
        Self::checked(without_top_folder(files.content))
    }

    /// Reads a folder an author works in. Same rules and errors as [`Package::from_zip`], and
    /// `widget.json` has to be directly in there. Names with a leading dot are skipped, links are refused.
    pub fn from_folder(folder: &Path) -> Result<Self> {
        // Also stops right away when somebody has chosen a whole drive.
        if !folder.join(MANIFEST).is_file() {
            return Err(missing(MANIFEST));
        }
        let mut files = Files::default();
        let mut folders = vec![(folder.to_owned(), String::new())];
        let mut seen = 0;
        while let Some((folder, prefix)) = folders.pop() {
            for entry in fs::read_dir(&folder).map_err(|error| CoreError::io(&folder, error))? {
                let entry = entry.map_err(|error| CoreError::io(&folder, error))?;
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    continue;
                }
                let (name, path) = (format!("{prefix}{name}"), entry.path());
                let failed = |error| CoreError::io(&path, error);
                let kind = entry.file_type().map_err(failed)?;
                if kind.is_dir() {
                    seen += 1;
                    if seen > MAX_FILES {
                        return Err(too_large());
                    }
                    check_name(&name)?;
                    folders.push((path, format!("{name}/")));
                } else if kind.is_file() {
                    files.add(&name, File::open(&path).map_err(failed)?, failed)?;
                } else {
                    return Err(wrong_kind(&name));
                }
            }
        }
        let package = Self::checked(files.content)?;
        // Here the limit for the packed size has not been looked at yet.
        package.to_zip()?;
        Ok(package)
    }

    /// Packs the files again. Nothing of the original container is kept. Error `the widget is too large`.
    pub fn to_zip(&self) -> Result<Vec<u8>> {
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .compression_level(Some(9))
            .last_modified_time(DateTime::default());
        let pack = || {
            let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
            for (name, content) in &self.files {
                zip.start_file(name.as_str(), options)?;
                zip.write_all(content)?;
            }
            zip.finish().map(Cursor::into_inner)
        };
        let packed = pack().map_err(|error| CoreError::Invalid(format!("the widget cannot be packed: {error}")))?;
        if packed.len() > MAX_PACKAGE_BYTES {
            return Err(too_large());
        }
        Ok(packed)
    }

    /// Kind and content of `preview.png`, `.webp` or `.jpg` in the root, up to [`MAX_PREVIEW`].
    pub fn preview(&self) -> Option<(&'static str, &[u8])> {
        let (name, content) = ["preview.png", "preview.webp", "preview.jpg"]
            .iter()
            .find_map(|name| self.files.get_key_value(*name))?;
        (content.len() <= MAX_PREVIEW).then_some((mime(name)?, content))
    }

    /// The rules that need to know all files.
    fn checked(files: BTreeMap<String, Vec<u8>>) -> Result<Self> {
        let mut lower = HashSet::new();
        for name in files.keys() {
            check_name(name)?;
            if !lower.insert(name.to_ascii_lowercase()) {
                return Err(wrong_name(name));
            }
        }
        let manifest = Manifest::parse(files.get(MANIFEST).ok_or_else(|| missing(MANIFEST))?)?;
        let page = files.get(PAGE).ok_or_else(|| missing(PAGE))?;
        if memmem::find(page, SCRIPT).is_none() {
            return Err(CoreError::Invalid("index.html does not load /noble-1.js".into()));
        }
        Ok(Self { manifest, files })
    }
}

/// Files of a package while it is read.
#[derive(Default)]
struct Files {
    content: BTreeMap<String, Vec<u8>>,
    bytes: usize,
}

impl Files {
    /// Checks name and kind, then reads as much as is still allowed and not more.
    fn add(&mut self, name: &str, content: impl Read, failed: impl FnOnce(io::Error) -> CoreError) -> Result<()> {
        if !is_plain(name) {
            return Err(wrong_name(name));
        }
        if !is_allowed(name) {
            return Err(wrong_kind(name));
        }
        let limit = MAX_FILE.min(MAX_UNPACKED - self.bytes);
        let mut bytes = Vec::new();
        content.take(limit as u64 + 1).read_to_end(&mut bytes).map_err(failed)?;
        if bytes.len() > limit || self.content.len() == MAX_FILES {
            return Err(too_large());
        }
        self.bytes += bytes.len();
        self.content.insert(name.to_owned(), bytes);
        Ok(())
    }
}

/// Explorer puts a folder around the files when somebody packs the folder and not its content.
fn without_top_folder(files: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    let top = files
        .keys()
        .next()
        .and_then(|name| name.split_once('/'))
        .map(|(top, _)| format!("{top}/"));
    match top {
        Some(top) if files.keys().all(|name| name.starts_with(&top)) => {
            let shorter = |(name, content): (String, Vec<u8>)| (name[top.len()..].to_owned(), content);
            files.into_iter().map(shorter).collect()
        }
        _ => files,
    }
}

fn check_name(name: &str) -> Result<()> {
    if is_plain(name) && name.len() <= MAX_PATH && name.split('/').count() <= MAX_DEPTH + 1 {
        Ok(())
    } else {
        Err(wrong_name(name))
    }
}

/// Segments of `[A-Za-z0-9._-]` that Windows accepts as the name of a file. Nothing here is ever
/// unpacked, but authors share the files in other ways too.
fn is_plain(name: &str) -> bool {
    name.split('/').all(|segment| {
        let is_allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-');
        let stem = segment.split('.').next().unwrap_or_default();
        !stem.is_empty() && !segment.ends_with('.') && segment.bytes().all(is_allowed) && !is_device_name(stem)
    })
}

/// `txt` and `md` may come along for people who look into the package.
fn is_allowed(name: &str) -> bool {
    mime(name).is_some() || super::extension(name).is_some_and(|kind| matches!(kind.as_str(), "txt" | "md"))
}

fn not_a_package() -> CoreError {
    CoreError::Invalid("this is not a widget file".into())
}

fn too_large() -> CoreError {
    CoreError::Invalid("the widget is too large".into())
}

fn missing(file: &str) -> CoreError {
    CoreError::Invalid(format!("{file} is missing"))
}

fn wrong_kind(name: &str) -> CoreError {
    CoreError::Invalid(format!("{}: files of this kind are not allowed", printable(name)))
}

fn wrong_name(name: &str) -> CoreError {
    CoreError::Invalid(format!("{}: this name is not allowed", printable(name)))
}

#[cfg(test)]
mod tests {
    use super::super::SLOTS;
    use super::*;

    const WIDGET: &str = r#"{ "format": 1, "id": "sanduhr", "name": "Sanduhr", "version": "1.0", "size": { "w": 220, "h": 260 } }"#;
    const INDEX: &str = r#"<!doctype html><script src="/noble-1.js"></script>"#;

    /// A package that is fine, with these files in addition.
    fn files<'a>(more: &[(&'a str, &'a [u8])]) -> Vec<(&'a str, &'a [u8])> {
        let mut all = vec![(MANIFEST, WIDGET.as_bytes()), (PAGE, INDEX.as_bytes())];
        all.extend_from_slice(more);
        all
    }

    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        zip_with(files, SimpleFileOptions::default().compression_method(CompressionMethod::Deflated))
    }

    fn zip_with(files: &[(&str, &[u8])], options: SimpleFileOptions) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files {
            zip.start_file(*name, options).unwrap();
            zip.write_all(content).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn error(bytes: &[u8]) -> String {
        Package::from_zip(bytes).unwrap_err().to_string()
    }

    /// Writes other bytes over every place that has `old`.
    fn replace(bytes: &mut [u8], old: &[u8], new: &[u8]) {
        assert_eq!(old.len(), new.len());
        let places: Vec<usize> = memmem::find_iter(bytes, old).collect();
        assert!(!places.is_empty());
        for at in places {
            bytes[at..at + new.len()].copy_from_slice(new);
        }
    }

    #[test]
    fn packs_what_it_has_read() {
        let more: [(&str, &[u8]); 4] = [("js/main.js", b"1"), ("Bild.PNG", b"png"), ("LIESMICH.md", b"x"), ("leer.css", b"")];
        let package = Package::from_zip(&zip(&files(&more))).unwrap();
        assert_eq!(package.manifest.id, "sanduhr");
        assert_eq!(package.files.len(), 6);
        assert_eq!(package.files["js/main.js"], b"1");
        assert_eq!(package.bytes(), WIDGET.len() + INDEX.len() + 5);
        let packed = package.to_zip().unwrap();
        assert_eq!(packed, package.to_zip().unwrap(), "the same files give the same package");
        assert_eq!(Package::from_zip(&packed).unwrap(), package);
        // Stored entries work too.
        let stored = zip_with(
            &files(&more),
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        );
        assert_eq!(Package::from_zip(&stored).unwrap(), package);
    }

    #[test]
    fn nothing_of_the_container_is_kept() {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        writer.set_comment("a secret comment").unwrap();
        for (name, content) in files(&[]) {
            writer
                .start_file(name, SimpleFileOptions::default().unix_permissions(0o4777))
                .unwrap();
            writer.write_all(content).unwrap();
        }
        let bytes = [b"MZ program in front".to_vec(), writer.finish().unwrap().into_inner()].concat();
        let packed = Package::from_zip(&bytes).unwrap().to_zip().unwrap();
        assert!(memmem::find(&packed, b"secret").is_none() && packed.starts_with(b"PK\x03\x04"));
    }

    #[test]
    fn one_folder_around_everything_is_removed() {
        let inside = zip(&[
            ("sanduhr/", b""),
            ("sanduhr/widget.json", WIDGET.as_bytes()),
            ("sanduhr/index.html", INDEX.as_bytes()),
            ("sanduhr/js/main.js", b"1"),
        ]);
        let package = Package::from_zip(&inside).unwrap();
        assert_eq!(
            package.files.keys().collect::<Vec<_>>(),
            ["index.html", "js/main.js", "widget.json"]
        );
        let twice = zip(&[("a/b/widget.json", WIDGET.as_bytes()), ("a/b/index.html", INDEX.as_bytes())]);
        assert_eq!(error(&twice), "widget.json is missing");
        let beside = zip(&[
            ("a/widget.json", WIDGET.as_bytes()),
            ("a/index.html", INDEX.as_bytes()),
            ("b.js", b""),
        ]);
        assert_eq!(error(&beside), "widget.json is missing");
    }

    #[test]
    fn refuses_names_that_lead_elsewhere() {
        let deep = "a/b/c/d/e/f.js";
        let long = format!("{}.js", "x".repeat(MAX_PATH - 2));
        for name in [
            "../x.js",
            "a/../x.js",
            "/x.js",
            "a//x.js",
            "./x.js",
            "C:x.js",
            "C:/x.js",
            "a\\b.js",
            "..\\x.js",
            "x.js:stream.js",
            "x.js ",
            "x y.js",
            ".hidden.js",
            "a/.git/x.js",
            "a./x.js",
            "x.js.",
            "con.js",
            "a/NUL.tar.js",
            "Com1/x.js",
            "lpt9.css",
            "ä.js",
            "x\u{0}.js",
            "x\u{202e}.js",
            deep,
            &long,
        ] {
            let result = error(&zip(&files(&[(name, b"")])));
            assert!(result.ends_with(": this name is not allowed"), "{name}: {result}");
            assert!(!result.contains(['\u{0}', '\u{202e}']));
        }
        Package::from_zip(&zip(&files(&[("a/b/c/d/f.js", b""), (&long[1..], b"")]))).unwrap();
    }

    #[test]
    fn refuses_names_that_differ_only_in_case() {
        assert_eq!(
            error(&zip(&files(&[("Main.js", b"1"), ("main.js", b"2")]))),
            "main.js: this name is not allowed"
        );
        assert_eq!(error(&zip(&files(&[("Index.html", b"1")]))), "index.html: this name is not allowed");
    }

    #[test]
    fn refuses_two_entries_with_one_name() {
        let mut bytes = zip(&files(&[("a1.js", b"1"), ("a2.js", b"2")]));
        replace(&mut bytes, b"a2.js", b"a1.js");
        assert_eq!(error(&bytes), "this is not a widget file");
    }

    #[test]
    fn refuses_other_kinds_of_files() {
        for name in ["a.exe", "a.wasm", "a.js.lnk", "a.htm", "readme", "a/b"] {
            let result = error(&zip(&files(&[(name, b"")])));
            assert_eq!(result, format!("{name}: files of this kind are not allowed"));
        }
    }

    #[test]
    fn refuses_links() {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files(&[]) {
            writer.start_file(name, SimpleFileOptions::default()).unwrap();
            writer.write_all(content).unwrap();
        }
        writer
            .add_symlink("secret.txt", "../../settings.json", SimpleFileOptions::default())
            .unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        assert_eq!(error(&bytes), "secret.txt: files of this kind are not allowed");
    }

    #[test]
    fn refuses_what_is_not_a_package() {
        let good = zip(&files(&[]));
        for bytes in [&b""[..], b"PK", b"PK\x05\x06", &[0; 1000], &good[..good.len() - 10], &good[30..]] {
            assert_eq!(error(bytes), "this is not a widget file");
        }
        assert_eq!(error(&zip(&[])), "widget.json is missing");
        assert_eq!(error(&zip(&[("Urlaub 2025.jpg", b"")])), "widget.json is missing");
        assert_eq!(error(&zip(&[(MANIFEST, WIDGET.as_bytes())])), "index.html is missing");
        assert_eq!(error(&zip(&[(PAGE, INDEX.as_bytes())])), "widget.json is missing");
        assert_eq!(
            error(&zip(&[(MANIFEST, WIDGET.as_bytes()), (PAGE, b"<p>")])),
            "index.html does not load /noble-1.js"
        );
        assert!(error(&zip(&[(MANIFEST, b"{"), (PAGE, INDEX.as_bytes())])).starts_with("widget.json: "));
    }

    #[test]
    fn refuses_encrypted_and_damaged_entries() {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let good = zip_with(&files(&[]), options);
        // The flag for encryption in the headers, which are six and eight bytes behind their marks.
        let mut encrypted = good.clone();
        for (mark, offset) in [(b"PK\x03\x04", 6), (b"PK\x01\x02", 8)] {
            let places: Vec<usize> = memmem::find_iter(&encrypted, mark).collect();
            places.into_iter().for_each(|at| encrypted[at + offset] |= 1);
        }
        assert_eq!(error(&encrypted), "this is not a widget file");
        let mut damaged = good.clone();
        replace(&mut damaged, b"<!doctype", b"<!Doctype");
        assert_eq!(error(&damaged), "this is not a widget file");
        // Method 12 is bzip2, which is not in this build.
        let mut other = good;
        let places: Vec<usize> = memmem::find_iter(&other, b"PK\x01\x02").collect();
        places.into_iter().for_each(|at| other[at + 10] = 12);
        assert_eq!(error(&other), "this is not a widget file");
    }

    #[test]
    fn counts_what_really_comes_out() {
        // 3 MB of zeros in a few KB.
        let zeros = vec![0; MAX_FILE + 1];
        let bomb = zip(&files(&[("a.css", &zeros)]));
        assert!(bomb.len() < 20_000);
        assert_eq!(error(&bomb), "the widget is too large");
        // The same with a header that talks of 5 bytes.
        let (real, small) = ((zeros.len() as u32).to_le_bytes(), 5u32.to_le_bytes());
        let mut liar = bomb.clone();
        replace(&mut liar, &real, &small);
        assert!(Package::from_zip(&liar).is_err());
        // A header that promises 4 GB reserves nothing.
        let mut braggart = zip(&files(&[("a.css", &[7; 99_999])]));
        replace(&mut braggart, &99_999u32.to_le_bytes(), &0xFFFF_FFF0u32.to_le_bytes());
        assert!(Package::from_zip(&braggart).is_ok_and(|package| package.files["a.css"].len() == 99_999));

        let half = &zeros[..MAX_FILE / 2 + 1];
        let many = [("a.css", half), ("b.css", half), ("c.css", half), ("d.css", half)];
        assert_eq!(error(&zip(&files(&many))), "the widget is too large");
        Package::from_zip(&zip(&files(&many[..3]))).unwrap();
        Package::from_zip(&zip(&files(&[("a.css", &zeros[1..])]))).unwrap();
        assert_eq!(error(&vec![0; MAX_PACKAGE_BYTES + 1]), "the widget is too large");
    }

    #[test]
    fn counts_the_files() {
        let names: Vec<String> = (0..MAX_FILES).map(|n| format!("f{n}.css")).collect();
        let more: Vec<(&str, &[u8])> = names.iter().map(|name| (name.as_str(), &b""[..])).collect();
        assert_eq!(error(&zip(&files(&more))), "the widget is too large");
        Package::from_zip(&zip(&files(&more[2..]))).unwrap();
        // Tens of thousands of entries that are only folders cost time and nothing else.
        let folders: Vec<String> = (0..15_000).map(|n| format!("f{n}/")).collect();
        let more: Vec<(&str, &[u8])> = folders.iter().map(|name| (name.as_str(), &b""[..])).collect();
        let bytes = zip(&files(&more));
        assert!(bytes.len() < MAX_PACKAGE_BYTES);
        assert_eq!(Package::from_zip(&bytes).unwrap().files.len(), 2);
    }

    #[test]
    fn a_long_mistake_gives_a_short_message() {
        let manifest = WIDGET.replace("220", &format!("\"{}\"", "ab\\n".repeat(100_000)));
        let message = error(&zip(&[(MANIFEST, manifest.as_bytes()), (PAGE, INDEX.as_bytes())]));
        assert!(message.starts_with("widget.json: invalid type"), "{message}");
        assert!(message.len() < 300 && !message.contains('\n'), "{message}");
    }

    #[test]
    fn finds_the_picture() {
        let preview = |more: &[(&str, &[u8])]| {
            let package = Package::from_zip(&zip(&files(more))).unwrap();
            package.preview().map(|(kind, content)| (kind, content.to_vec()))
        };
        assert_eq!(preview(&[]), None);
        assert_eq!(preview(&[("img/preview.png", b"1")]), None);
        assert_eq!(preview(&[("preview.jpg", b"1")]), Some(("image/jpeg", b"1".to_vec())));
        assert_eq!(
            preview(&[("preview.webp", b"1"), ("preview.png", b"2")]),
            Some(("image/png", b"2".to_vec()))
        );
        assert_eq!(preview(&[("preview.png", &vec![1; MAX_PREVIEW + 1])]), None);
    }

    fn folder(files: &[(&str, &[u8])]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, content) in files {
            let path = dir.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        dir
    }

    #[test]
    fn reads_the_folder_of_an_author() {
        let more: [(&str, &[u8]); 4] = [
            ("js/main.js", b"1"),
            (".git/config", b"x"),
            ("img/.DS_Store", b"x"),
            ("img/a.png", b"2"),
        ];
        let package = Package::from_folder(folder(&files(&more)).path()).unwrap();
        assert_eq!(
            package.files.keys().collect::<Vec<_>>(),
            ["img/a.png", "index.html", "js/main.js", "widget.json"]
        );
        let error = |files: &[(&str, &[u8])]| Package::from_folder(folder(files).path()).unwrap_err().to_string();
        assert_eq!(error(&[]), "widget.json is missing");
        assert_eq!(
            error(&[("a/widget.json", WIDGET.as_bytes()), ("a/index.html", INDEX.as_bytes())]),
            "widget.json is missing"
        );
        assert_eq!(
            error(&files(&[("src/main.ts", b"")])),
            "src/main.ts: files of this kind are not allowed"
        );
        assert_eq!(error(&files(&[("a b/main.js", b"")])), "a b: this name is not allowed");
        assert_eq!(error(&files(&[("big.js", &vec![0; MAX_FILE + 1])])), "the widget is too large");
        assert_eq!(
            Package::from_folder(Path::new("/does/not/exist")).unwrap_err().to_string(),
            "widget.json is missing"
        );
    }

    #[test]
    fn a_folder_that_cannot_be_packed_small_enough_is_refused_at_once() {
        // Noise does not get smaller, here from a simple generator.
        let mut state = 1u32;
        let noise: Vec<u8> = std::iter::repeat_with(|| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .take(MAX_FILE)
        .collect();
        let dir = folder(&files(&[("a.png", &noise), ("b.js", b"1")]));
        assert_eq!(Package::from_folder(dir.path()).unwrap_err().to_string(), "the widget is too large");
    }

    #[test]
    fn a_deep_or_wide_folder_ends_early() {
        let names: Vec<String> = (0..SLOTS * 3).map(|n| format!("f{n}/x.css")).collect();
        let more: Vec<(&str, &[u8])> = names.iter().map(|name| (name.as_str(), &b""[..])).collect();
        let error = |more: &[(&str, &[u8])]| Package::from_folder(folder(&files(more)).path()).unwrap_err().to_string();
        assert_eq!(error(&more), "the widget is too large");
        assert_eq!(error(&[("a/b/c/d/e/f.js", b"")]), "a/b/c/d/e/f.js: this name is not allowed");
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_with_a_link_is_refused() {
        let dir = folder(&files(&[("secret.js", b"")]));
        std::os::unix::fs::symlink(dir.path().join("secret.js"), dir.path().join("link.js")).unwrap();
        assert_eq!(
            Package::from_folder(dir.path()).unwrap_err().to_string(),
            "link.js: files of this kind are not allowed"
        );
    }
}

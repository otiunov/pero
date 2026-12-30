//! Unit tests of the embedding: the cases 65 to 68 and 70, on the rule function that the
//! build script calls, and the table that this binary holds.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use crate::embed::{
    ERROR_LINE_START, EmbedError, MAX_PAGE_FILES, MAX_PAGES_BYTES, Plan, content_type, error_line,
    name_text, plan, table,
};
use crate::pages::{page, page_files, pages_built};

use super::chain;

const HTML: &str = "text/html; charset=utf-8";
const OCTETS: &str = "application/octet-stream";

/// A folder `pages` of a test, with `not-built.html`.
struct Pages {
    _temp: tempfile::TempDir,
    pages: PathBuf,
}

impl Pages {
    fn new() -> Pages {
        let temp = tempfile::tempdir().unwrap();
        let pages = temp.path().join("pages");
        std::fs::create_dir(&pages).unwrap();
        std::fs::write(pages.join("not-built.html"), "not built").unwrap();
        Pages { _temp: temp, pages }
    }

    /// The path of a file below `pages/dist`.
    fn dist(&self, path: &str) -> PathBuf {
        self.pages.join("dist").join(path)
    }

    /// Writes a file below `pages/dist`, with the folders above it.
    fn file(&self, path: &str, bytes: &[u8]) {
        let file = self.dist(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }

    fn folder(&self, path: &str) {
        std::fs::create_dir_all(self.dist(path)).unwrap();
    }

    fn plan(&self) -> Result<Plan, EmbedError> {
        plan(&self.pages)
    }

    /// The built pages of case 67. Their files have 60 bytes together.
    fn built() -> Pages {
        let pages = Pages::new();
        for path in [
            "index.html",
            "assets/app-1.js",
            "assets/app-1.css",
            "assets/deep/x.svg",
            "a-b.txt",
            "a/b.txt",
        ] {
            pages.file(path, b"0123456789");
        }
        pages.folder("empty");
        pages.file(".DS_Store", b"x");
        pages.file(".vite/manifest.json", b"{}");
        pages
    }
}

/// The bytes of the six files of `Pages::built` together.
const BUILT_BYTES: usize = 60;

/// Case 65 (5.4).
#[test]
fn case_65_the_content_type_follows_from_the_extension() {
    let script = "text/javascript; charset=utf-8";
    for (path, expected) in [
        ("index.html", HTML),
        ("a/b.js", script),
        ("x.mjs", script),
        ("s.css", "text/css; charset=utf-8"),
        ("m.json", "application/json"),
        ("app.js.map", "application/json"),
        ("i.svg", "image/svg+xml"),
        ("p.png", "image/png"),
        ("favicon.ico", "image/x-icon"),
        ("f.woff2", "font/woff2"),
        ("robots.txt", "text/plain; charset=utf-8"),
        ("photo.jpg", "image/jpeg"),
        ("photo.jpeg", "image/jpeg"),
        ("a.gif", "image/gif"),
        ("a.webp", "image/webp"),
        ("f.woff", "font/woff"),
        ("f.ttf", "font/ttf"),
        ("m.wasm", "application/wasm"),
        ("site.webmanifest", "application/manifest+json"),
        ("LICENSE", OCTETS),
        ("a.JS", OCTETS),
        ("archive.tar.gz", OCTETS),
        ("x.", OCTETS),
        // The extension is that of the last segment.
        ("a.html/b", OCTETS),
    ] {
        assert_eq!(content_type(path), expected, "{path}");
    }
}

/// Case 66 (E2, E5): without `dist/index.html` as a file the pages are not built, and the
/// table is the one page that says so, whatever else `dist` holds.
#[test]
fn case_66_without_an_index_file_the_pages_are_the_one_page_that_says_so() {
    let none = Pages::new();
    let empty = Pages::new();
    empty.folder("");
    let other = Pages::new();
    other.file("app.js", b"x");
    // Ignored in this state, although E4 would refuse it in built pages.
    other.file("my file.js", b"x");
    let folder = Pages::new();
    folder.folder("index.html");
    let missing = Pages::new();
    let gone = missing.pages.join("nowhere");

    for (name, found) in [
        ("no dist", none.plan()),
        ("an empty dist", empty.plan()),
        ("a dist without index.html", other.plan()),
        ("index.html is a folder", folder.plan()),
        ("no folder pages", plan(&gone)),
    ] {
        let found = found.unwrap();
        assert!(!found.built, "{name}");
        assert_eq!(found.files.len(), 1, "{name}");
        assert_eq!(found.files[0].path, "index.html", "{name}");
        assert_eq!(found.files[0].content_type, HTML, "{name}");
        assert_eq!(found.files[0].source, "not-built.html", "{name}");
    }
}

/// Case 67 (E3): the built pages are the regular files outside the parts that start with
/// `.`, in the order of the bytes of their paths.
#[test]
fn case_67_built_pages_are_the_files_outside_the_dot_parts_in_byte_order() {
    let found = Pages::built().plan().unwrap();
    assert!(found.built);
    let listed: Vec<(&str, &str, &str)> = found
        .files
        .iter()
        .map(|file| (file.path.as_str(), file.content_type, file.source.as_str()))
        .collect();
    assert_eq!(
        listed,
        [
            ("a-b.txt", "text/plain; charset=utf-8", "dist/a-b.txt"),
            ("a/b.txt", "text/plain; charset=utf-8", "dist/a/b.txt"),
            (
                "assets/app-1.css",
                "text/css; charset=utf-8",
                "dist/assets/app-1.css"
            ),
            (
                "assets/app-1.js",
                "text/javascript; charset=utf-8",
                "dist/assets/app-1.js"
            ),
            (
                "assets/deep/x.svg",
                "image/svg+xml",
                "dist/assets/deep/x.svg"
            ),
            ("index.html", HTML, "dist/index.html"),
        ]
    );
}

/// What the rule function refuses, as the text of the error with its cause.
fn refused(pages: &Pages) -> String {
    let error = pages.plan().unwrap_err();
    let text = chain(&error);
    assert!(!text.contains('\n'), "{text:?}");
    // The line of the build script is the fixed start and this text.
    assert_eq!(
        ERROR_LINE_START,
        "cargo::error=the dashboard pages cannot be embedded: "
    );
    assert_eq!(error_line(&error), format!("{ERROR_LINE_START}{text}"));
    text
}

/// Case 68 (E2, E4): what built pages may not hold.
#[test]
fn case_68_built_pages_that_cannot_be_embedded_are_refused_with_their_path() {
    // `dist/index.html` is a symbolic link to a file: built, as `test -f` says, and refused.
    let pages = Pages::built();
    std::fs::remove_file(pages.dist("index.html")).unwrap();
    std::fs::write(pages.pages.join("real.html"), "x").unwrap();
    symlink(pages.pages.join("real.html"), pages.dist("index.html")).unwrap();
    assert!(pages.dist("index.html").is_file());
    let text = refused(&pages);
    assert!(text.starts_with("dist/index.html is neither"), "{text}");

    let pages = Pages::built();
    symlink(pages.dist("a-b.txt"), pages.dist("link.js")).unwrap();
    assert!(refused(&pages).starts_with("dist/link.js is neither a regular file nor a folder"));

    let pages = Pages::built();
    symlink(pages.dist("assets"), pages.dist("dir")).unwrap();
    assert!(refused(&pages).starts_with("dist/dir is neither a regular file nor a folder"));

    // A link in a folder below, and a link that names nothing.
    let pages = Pages::built();
    symlink(pages.dist("nowhere"), pages.dist("assets/deep/y.svg")).unwrap();
    assert!(refused(&pages).starts_with("dist/assets/deep/y.svg is neither"));

    let pages = Pages::built();
    pages.file("my file.js", b"x");
    assert!(refused(&pages).starts_with("dist/my file.js has a character"));

    let pages = Pages::built();
    pages.file("ü.js", b"x");
    assert!(refused(&pages).starts_with("dist/ü.js has a character"));

    let pages = Pages::built();
    pages.file("assets/logo@2x.png", b"x");
    assert!(refused(&pages).starts_with("dist/assets/logo@2x.png has a character"));

    let pages = Pages::built();
    pages.file("api", b"x");
    assert!(refused(&pages).starts_with("dist/api has the name api"));

    let pages = Pages::built();
    pages.file("api/x.js", b"x");
    assert!(refused(&pages).starts_with("dist/api has the name api"));

    // `api` is refused at the top only.
    let pages = Pages::built();
    pages.file("assets/api/x.js", b"x");
    pages.file("apix", b"x");
    assert_eq!(pages.plan().unwrap().files.len(), 8);
}

/// Case 68 (E4): the two limits, met exactly and passed by one.
#[test]
fn case_68_the_limits_of_the_pages_are_met_exactly_and_not_passed() {
    // 256 files, then 257.
    let pages = Pages::built();
    for number in 6..MAX_PAGE_FILES {
        pages.file(&format!("many/f{number}.txt"), b"");
    }
    let found = pages.plan().unwrap();
    assert!(found.built);
    assert_eq!(found.files.len(), MAX_PAGE_FILES);
    pages.file("one-more.txt", b"");
    let text = refused(&pages);
    assert_eq!(text, "dist holds more than 256 files");

    // 2 097 152 bytes, then 2 097 153.
    let pages = Pages::built();
    pages.file("big.bin", &vec![0_u8; MAX_PAGES_BYTES - BUILT_BYTES - 1]);
    pages.file("last.bin", b"x");
    let found = pages.plan().unwrap();
    assert!(found.built);
    assert_eq!(found.files.len(), 8);
    pages.file("last.bin", b"xy");
    let text = refused(&pages);
    assert_eq!(
        text,
        "the files of dist have more than 2097152 bytes together"
    );

    // What is in a part that starts with `.` counts for neither limit.
    let pages = Pages::built();
    pages.file(".cache/big.bin", &vec![0_u8; MAX_PAGES_BYTES + 1]);
    assert_eq!(pages.plan().unwrap().files.len(), 6);
}

/// Case 68 (E4): a name that is not UTF-8, which no test needs to create as a file.
#[test]
fn case_68_a_name_that_is_not_utf_8_is_refused() {
    let name = OsStr::from_bytes(&[0x66, 0xFF]);
    let error = name_text(name, "assets/").unwrap_err();
    assert!(matches!(error, EmbedError::NotUtf8 { .. }));
    let text = error.to_string();
    assert!(text.starts_with("dist/assets/f"), "{text}");
    assert!(text.ends_with("has a name that is not UTF-8"), "{text}");
    assert!(!error_line(&error).contains('\n'));

    assert_eq!(name_text(OsStr::new("app.js"), "").unwrap(), "app.js");
}

/// E4: what cannot be read fails the build with its path and the error of the system, in
/// one line.
#[test]
fn an_error_of_the_system_is_reported_with_the_path_and_no_line_feed() {
    let error = EmbedError::Read {
        path: "dist/assets".to_owned(),
        source: std::io::Error::other("no\nentry"),
    };
    assert_eq!(
        error_line(&error),
        "cargo::error=the dashboard pages cannot be embedded: cannot read dist/assets: no entry"
    );
}

/// Case 70 (E8): the page that stands in for the pages.
#[test]
fn case_70_the_page_of_the_unbuilt_pages_is_small_and_loads_nothing() {
    let text = include_str!("../../pages/not-built.html");
    assert!(text.len() <= 2_048, "{} bytes", text.len());
    assert!(text.is_ascii());
    assert!(text.contains("<!DOCTYPE html>") || text.contains("<!doctype html>"));
    assert!(text.trim_end().ends_with("</html>"));
    for held in [
        "The dashboard pages are not built into this binary.",
        "bun install --frozen-lockfile",
        "bun run build",
        "crates/pero-dashboard/ui",
    ] {
        assert!(text.contains(held), "{held}");
    }
    let lower = text.to_ascii_lowercase();
    for absent in ["<script", "<link", "src=", "href="] {
        assert!(!lower.contains(absent), "{absent}");
    }
}

/// E6, E7: the table of this binary is what the rule function gives for the folder `pages`
/// of the crate, and the source that the build script writes names every file of the plan.
#[test]
fn the_table_of_this_binary_is_the_plan_of_the_folder_of_the_crate() {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("pages");
    let planned = plan(&pages).unwrap();
    assert_eq!(pages_built(), planned.built);
    assert_eq!(page_files().len(), planned.files.len());
    for (file, planned) in page_files().iter().zip(&planned.files) {
        assert_eq!(file.path, planned.path);
        assert_eq!(file.content_type, planned.content_type);
        assert_eq!(
            file.bytes,
            std::fs::read(pages.join(&planned.source)).unwrap()
        );
    }
    assert!(
        page_files()
            .windows(2)
            .all(|pair| pair[0].path < pair[1].path)
    );
    assert!(page_files().len() <= MAX_PAGE_FILES);

    // P1: a page is an exact path, and the empty path is `index.html`.
    let index = page("").unwrap();
    assert_eq!(index.path, "index.html");
    assert_eq!(page("index.html").unwrap(), index);
    for file in page_files() {
        assert_eq!(page(file.path).unwrap(), file);
    }
    for rest in [
        "INDEX.HTML",
        "index.html/",
        "./index.html",
        "/",
        "index.htm",
        "nope",
    ] {
        assert!(page(rest).is_none(), "{rest}");
    }

    let source = table(&planned);
    assert!(source.contains(&format!(
        "pub(crate) const BUILT: bool = {};",
        planned.built
    )));
    for planned in &planned.files {
        assert!(source.contains(&format!(
            "PageFile {{ path: {:?}, content_type: {:?}, bytes: include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?})) }},",
            planned.path,
            planned.content_type,
            format!("/pages/{}", planned.source)
        )));
    }
}

/// Takes every permission from a path of a test and gives the old ones back when it is
/// dropped, also when the test fails, so that the temporary folder can remove itself.
struct Locked {
    path: PathBuf,
    before: std::fs::Permissions,
}

impl Locked {
    fn new(path: PathBuf) -> Locked {
        let before = std::fs::metadata(&path).unwrap().permissions();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        Locked { path, before }
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        // Never a panic in a drop: a mode that cannot be put back shows as a temporary
        // folder that is left behind.
        let _ = std::fs::set_permissions(&self.path, self.before.clone());
    }
}

/// E4, the last sentence: a file and a folder of the pages that cannot be read fail the
/// build like every other fault, with the one line, the path below `pages` and the error of
/// the system. The file is met by the rule function and not by the compiler.
///
/// The case needs a user whom the system denies something. For the user id 0 a mode of 000
/// denies nothing, and the case cannot run: it then fails and says so; it never passes
/// without having seen the refusal.
#[test]
fn a_file_or_a_folder_of_the_pages_that_cannot_be_read_is_refused_with_its_path() {
    // The file.
    let pages = Pages::built();
    pages.file("assets/secret.js", b"x");
    let locked = Locked::new(pages.dist("assets/secret.js"));
    assert!(
        std::fs::File::open(&locked.path).is_err(),
        "this user reads a file of the mode 000, as the user id 0 does: the case cannot run here"
    );
    let text = refused(&pages);
    let denied = std::fs::File::open(&locked.path).unwrap_err().to_string();
    assert_eq!(text, format!("cannot read dist/assets/secret.js: {denied}"));
    assert!(matches!(
        pages.plan().unwrap_err(),
        EmbedError::Read { path, .. } if path == "dist/assets/secret.js"
    ));
    drop(locked);
    // With its mode back the file is a page like every other.
    assert_eq!(pages.plan().unwrap().files.len(), 7);

    // The folder.
    let pages = Pages::built();
    pages.file("locked/x.js", b"x");
    let locked = Locked::new(pages.dist("locked"));
    assert!(
        std::fs::read_dir(&locked.path).is_err(),
        "this user lists a folder of the mode 000, as the user id 0 does: the case cannot run here"
    );
    let text = refused(&pages);
    let denied = std::fs::read_dir(&locked.path).unwrap_err().to_string();
    assert_eq!(text, format!("cannot read dist/locked/: {denied}"));
    drop(locked);
    assert_eq!(pages.plan().unwrap().files.len(), 7);

    // A file of the mode 000 in a part that starts with `.` is no part of the pages.
    let pages = Pages::built();
    let locked = Locked::new(pages.dist(".DS_Store"));
    assert_eq!(pages.plan().unwrap().files.len(), 6);
    drop(locked);
}

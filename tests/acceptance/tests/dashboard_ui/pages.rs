//! Cases 19 to 24: the embedded pages and the headers of every answer (specification, E2 to
//! E5, E7 to E9, P1 to P6, H1, H2, N1, sections 5.2 and 5.4).
//!
//! The cases 19 and 20 assert the state of the pages that they find: the built pages, or the
//! one page that stands in for them when the dashboard was never built in this checkout.
//! Neither state fails a case, and no case builds the pages.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pero_acceptance::{HttpAnswer, Sandbox};
use pero_contracts::api::MAX_REQUEST_BYTES;
use pero_dashboard::{MAX_PAGE_FILES, MAX_PAGES_BYTES, page_files, pages_built};

use crate::support::{
    JSON, METHOD_TEXT, PAGE_TEXT, Ui, alone, assert_index, assert_page, described, fixed,
    fixed_head, index, plain, with_daemon,
};

/// The sentence of E8 that the page of the unbuilt pages holds.
const NOT_BUILT_SENTENCE: &str = "The dashboard pages are not built into this binary.";

/// `PAGES` of case 19: the folder `crates/pero-dashboard/pages`, found from the manifest
/// folder of the acceptance crate, which is two levels below the root of the workspace.
fn pages_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/pero-dashboard/pages")
}

/// The content type that the table of section 5.4 gives for a path: by the text after the
/// last `.` of its last segment, compared exactly.
fn content_type_of(path: &str) -> &'static str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let Some((_, extension)) = name.rsplit_once('.') else {
        return "application/octet-stream";
    };
    match extension {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "wasm" => "application/wasm",
        "webmanifest" => "application/manifest+json",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// The regular files below `folder` whose path has no part that starts with `.`, by their
/// path below `folder` with `/` between its parts.
fn files_below(folder: &Path, prefix: &str, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let below = format!("{prefix}{name}");
        // The entry itself, a link not followed: the build refuses a link (E4).
        let kind = std::fs::symlink_metadata(&path).unwrap().file_type();
        if kind.is_dir() {
            files_below(&path, &format!("{below}/"), into);
        } else if kind.is_file() {
            into.insert(below, std::fs::read(&path).unwrap());
        } else {
            panic!(
                "{} is neither a file nor a folder, and the pages were built",
                path.display()
            );
        }
    }
}

#[test]
fn case_19_the_table_of_the_pages_is_what_the_folder_of_the_pages_holds() {
    let pages = pages_folder();
    // As `Path::is_file` says: a regular file, a symbolic link followed.
    let built = pages.join("dist/index.html").is_file();

    let files = page_files();

    assert_eq!(
        pages_built(),
        built,
        "`pages_built()` and whether {} is a file",
        pages.join("dist/index.html").display()
    );
    if built {
        // Exactly the files of the build, by path and bytes.
        let mut expected = BTreeMap::new();
        files_below(&pages.join("dist"), "", &mut expected);
        let found: BTreeMap<String, Vec<u8>> = files
            .iter()
            .map(|file| (file.path.to_owned(), file.bytes.to_vec()))
            .collect();
        assert_eq!(
            found.keys().collect::<Vec<_>>(),
            expected.keys().collect::<Vec<_>>()
        );
        for (path, bytes) in &expected {
            assert!(
                found[path] == *bytes,
                "the embedded bytes of {path} are not those of the file"
            );
        }
        assert_eq!(files.len(), expected.len());
    } else {
        // Exactly the one page that says that the pages are not built.
        let page = std::fs::read(pages.join("not-built.html")).unwrap();
        assert_eq!(files.len(), 1, "{:?}", paths_of());
        assert_eq!(files[0].path, "index.html");
        assert_eq!(files[0].content_type, "text/html; charset=utf-8");
        assert!(
            files[0].bytes == page.as_slice(),
            "the one page is not the file not-built.html"
        );
    }

    // In both states.
    for pair in files.windows(2) {
        assert!(
            pair[0].path.as_bytes() < pair[1].path.as_bytes(),
            "{:?} does not come before {:?}",
            pair[0].path,
            pair[1].path
        );
    }
    assert_eq!(
        files
            .iter()
            .filter(|file| file.path == "index.html")
            .count(),
        1
    );
    assert!(files.len() <= MAX_PAGE_FILES, "{} files", files.len());
    let total: usize = files.iter().map(|file| file.bytes.len()).sum();
    assert!(total <= MAX_PAGES_BYTES, "{total} bytes");
    for file in files {
        assert_eq!(
            file.content_type,
            content_type_of(file.path),
            "{}",
            file.path
        );
    }
}

/// The paths of `page_files()`, for a message.
fn paths_of() -> Vec<&'static str> {
    page_files().iter().map(|file| file.path).collect()
}

/// `V` of case 20: every value of an attribute `src="…"` or `href="…"` in the text, other
/// than a value that starts with `data:` or with `#`.
fn addresses_of(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for attribute in ["src=\"", "href=\""] {
        let mut rest = text;
        while let Some(at) = rest.find(attribute) {
            let value = &rest[at + attribute.len()..];
            let Some(end) = value.find('"') else {
                panic!("an attribute of the page has no closing quote: {value:?}");
            };
            found.push(&value[..end]);
            rest = &value[end..];
        }
    }
    found.retain(|value| !value.starts_with("data:") && !value.starts_with('#'));
    found
}

#[test]
fn case_20_every_address_of_the_first_page_is_relative_and_served() {
    let (_sb, ui) = alone(20);
    let text = std::str::from_utf8(index().bytes).unwrap();
    let v = addresses_of(text);

    for value in &v {
        assert!(!value.starts_with('/'), "{value:?} starts with /");
        assert!(!value.contains("://"), "{value:?} names another origin");
        let Some(path) = value.strip_prefix("./") else {
            panic!("the address {value:?} of the first page does not start with ./");
        };
        let Some(file) = page_files().iter().find(|file| file.path == path) else {
            panic!(
                "the address {value:?} of the first page names no embedded file: {:?}",
                paths_of()
            );
        };

        let a = ui.get(&ui.at(path));

        assert_page(&a, file);
        assert_eq!(a.header("content-type"), Some(file.content_type), "{path}");
    }
    let g = ui.get(&ui.at(""));
    assert_index(&g);

    if pages_built() {
        // The built page names its script.
        assert!(!v.is_empty(), "the built first page names no file");
        assert!(
            v.iter().any(|value| value.ends_with(".js")),
            "no address of the built first page ends with .js: {v:?}"
        );
    } else {
        assert!(v.is_empty(), "{v:?}");
        assert!(text.contains(NOT_BUILT_SENTENCE), "{text:?}");
    }
}

#[test]
fn case_21_every_embedded_file_is_served_under_its_exact_path() {
    let (_sb, ui) = alone(21);

    for f in page_files() {
        let a = ui.get(&ui.at(f.path));

        assert_page(&a, f);
        assert_eq!(a.header("content-type"), Some(f.content_type), "{}", f.path);
        fixed(&a);
    }
    let b = ui.get(&ui.at(""));

    // An empty rest names `index.html`.
    assert_index(&b);
    assert_eq!(b.header("content-type"), Some(index().content_type));
}

#[test]
fn case_22_a_path_that_is_no_embedded_file_is_no_page() {
    let (_sb, ui) = alone(22);
    let again = format!("../{}/index.html", ui.s);
    let rests = [
        "nope",
        "index.htm",
        "INDEX.HTML",
        "index.html/",
        "/",
        "/index.html",
        "./index.html",
        again.as_str(),
        "%69ndex.html",
        "index.html%00",
        "?x=1",
        "index.html?v=1",
        "api",
        "apix",
        "runs/1",
        "assets",
        "assets/",
    ];
    // The case has nothing to say about a path that is a file of the pages.
    for rest in rests {
        assert!(
            !page_files().iter().any(|file| file.path == rest),
            "{rest:?} is a path of `page_files()`: the list of case 22 needs another path"
        );
    }

    for rest in rests {
        let a = ui.get(&ui.at(rest));

        assert_eq!(a.status, 404, "{rest:?}: {}", described(&a));
        plain(&a, 404, PAGE_TEXT);
        fixed(&a);
    }
    let post = ui.req("POST", &ui.at("nope"), &[], b"{}");
    let head = ui.req("HEAD", &ui.at("nope"), &[], b"");

    plain(&post, 404, PAGE_TEXT);
    fixed(&post);
    assert_eq!(head.status, 404, "{}", described(&head));
    assert_eq!(head.body, b"");
}

#[test]
fn case_23_a_page_is_read_with_get_only() {
    let (_sb, ui) = alone(23);

    for target in [ui.at(""), ui.at("index.html")] {
        for method in ["POST", "PUT", "DELETE", "OPTIONS", "HEAD"] {
            let a = ui.req(method, &target, &[], b"");

            assert_eq!(a.status, 405, "{method} {target}: {}", described(&a));
            assert_eq!(a.header("allow"), Some("GET"), "{method} {target}");
            if method == "HEAD" {
                // H3: the headers of its answer, and no body.
                fixed_head(&a, METHOD_TEXT.len() + 1);
            } else {
                plain(&a, 405, METHOD_TEXT);
                fixed(&a);
            }
        }
    }
}

#[test]
fn case_24_every_kind_of_answer_has_the_fixed_headers() {
    let (_sb, _script, _daemon, ui) = with_daemon(24);
    // A second `ui`, on a socket with nothing behind it.
    let sb2 = Sandbox::new();
    let ui2 = Ui::start(&sb2, 124);
    let large = vec![b' '; MAX_REQUEST_BYTES + 1];
    let status = ui.api_target("daemon_status");

    let answers: Vec<(&str, u16, HttpAnswer)> = vec![
        ("the entry", 303, ui.get(&ui.entry())),
        (
            "a wrong Host",
            403,
            ui.bare("GET", &ui.at(""), &[("Host", "example.com")], b""),
        ),
        (
            "a foreign Origin",
            403,
            ui.req("GET", &ui.at(""), &[("Origin", "http://example.com")], b""),
        ),
        ("no key", 403, ui.get("/")),
        ("no such page", 404, ui.get(&ui.at("nope"))),
        (
            "a page with POST",
            405,
            ui.req("POST", &ui.at(""), &[], b""),
        ),
        ("a page", 200, ui.get(&ui.at(""))),
        ("a forwarded answer", 200, ui.api("daemon_status", b"{}")),
        (
            "a forwarded error",
            404,
            ui.api("daemon_status", b"status 404"),
        ),
        (
            "a command that changes state",
            403,
            ui.api("run_start", b"{}"),
        ),
        (
            "an unknown command",
            404,
            ui.req("POST", &ui.api_target("nope"), &[], b"{}"),
        ),
        ("a command with GET", 405, ui.req("GET", &status, &[], b"")),
        ("too large a body", 413, ui.api("daemon_status", &large)),
        ("no daemon", 503, ui2.api("daemon_status", b"{}")),
    ];

    for (at, (what, status, a)) in answers.iter().enumerate() {
        assert_eq!(a.status, *status, "{what}: {}", described(a));
        fixed(a);
        // Only the entry has a location.
        assert_eq!(a.header("location").is_some(), at == 0, "{what}");
        // The seven answers to API requests.
        if at >= 7 {
            assert_eq!(a.header("content-type"), Some(JSON), "{what}");
        }
    }
    assert_eq!(answers.len(), 14);
}

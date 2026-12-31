//! Cases 1, 2, 6 and 12: paths that nobody changes during a call (specification, W1 to W5, L1,
//! L5, L7, L9, A1, O1, P1 to P3, G1, H6, N3).
//!
//! A call gives what the system itself gives for the path: `open_walked` the file that an open
//! of the system opens, `walk_path` the place that the system resolves the path to; and where
//! the system refuses the path, the call refuses it with an `Io` of the same kind.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use pero_platform::{EntryKind, LastLink, open_regular, open_walked, walk_path};

use crate::support::{
    Folder, Names, expect_a_walk, expect_bytes, expect_io, expect_io_as, expect_not, expect_walked,
    file, file_of_the_mode, link, me, no_link_on, put, read, remove_file, same_bytes, shown, whole,
};

#[test]
fn case_01_a_path_without_a_link_reads_as_an_open_does() {
    let c = Folder::in_c();
    let f = c.at("d/f");
    // The mode is set and read back.
    file_of_the_mode(&f, b"plain", 0o640);
    let me = me();

    let mut walks = Vec::new();
    for calls in ["the first calls", "the second calls"] {
        let what = format!("case 1, {calls}: open_walked(<c>/d/f)");
        let opened = match open_walked(&f) {
            Ok(opened) => opened,
            Err(error) => panic!("{what}: expected Ok, got the error {error:?}"),
        };
        let beside = match open_regular(Path::new(&f), LastLink::Refuse) {
            Ok(beside) => beside,
            Err(error) => {
                panic!("{what}: open_regular of the same path beside it failed: {error:?}")
            }
        };
        let values = (opened.mode(), opened.owner(), opened.size());
        assert_eq!(
            values,
            (0o640, me, 5),
            "{what}: the mode, the owner and the size"
        );
        assert_eq!(
            values,
            (beside.mode(), beside.owner(), beside.size()),
            "{what}: the mode, the owner and the size, as the file of open_regular has them"
        );
        let (bytes, bytes_beside) = match (whole(opened), whole(beside)) {
            (Ok(bytes), Ok(bytes_beside)) => (bytes, bytes_beside),
            other => panic!("{what}: cannot read the two opened files: {other:?}"),
        };
        assert_eq!(shown(&bytes), "plain", "{what}: the bytes");
        assert_eq!(
            bytes, bytes_beside,
            "{what}: the bytes, as the file of open_regular has them"
        );

        // A path without a link asks for no link.
        let what = format!("case 1, {calls}: walk_path(<c>/d/f)");
        let walked = expect_walked(&what, walk_path(&f), &f, Names::File, 0);
        assert_eq!(
            (walked.mode(), walked.owner()),
            (0o640, me),
            "{what}: the mode and the owner"
        );
        assert!(
            same_bytes(&walked.clone().into_path(), &f),
            "{what}: into_path() is not the path of path()"
        );
        walks.push(walked);
    }
    assert_eq!(
        walks[0], walks[1],
        "case 1: the second walk_path gives the same as the first"
    );
}

/// The layout of case 2, in `c`.
fn the_layout_of_case_2(c: &Folder) {
    file(&c.at("d/f"), b"f");
    file(&c.at("d/sub/g"), b"g");
    link(&c.at("rel"), "d/f");
    link(&c.at("abs"), &c.at("d/f"));
    link(&c.at("dir"), "d");
    link(&c.at("up"), "d/sub/../f");
    link(&c.at("slash"), "d/");
    link(&c.at("nowhere"), "missing");
    link(&c.at("d/back"), "../dir/sub/g");
    link(&c.at("two"), "dir/back");
}

/// What case 2 expects of `read(<c>/p)`.
enum Read {
    /// `Bytes(b)`, and the test's own `std::fs::read` gives the same bytes.
    Bytes(&'static [u8]),
    /// `Not(Folder)`.
    AFolder,
    /// `Io(NotFound)`, and the test's own `std::fs::read` fails with that kind.
    NotFound,
    /// `IoAs(<c>/d/f/x)`: a file where a folder is needed. The test's own `std::fs::read`
    /// fails with an error of the same kind.
    BelowAFile,
}

/// The paths of case 2, each with what the row expects.
const READS: [(&str, Read); 20] = [
    ("d/f", Read::Bytes(b"f")),
    ("rel", Read::Bytes(b"f")),
    ("abs", Read::Bytes(b"f")),
    ("dir/f", Read::Bytes(b"f")),
    ("up", Read::Bytes(b"f")),
    ("slash/f", Read::Bytes(b"f")),
    ("dir/../d/f", Read::Bytes(b"f")),
    ("dir/sub/g", Read::Bytes(b"g")),
    ("d/back", Read::Bytes(b"g")),
    ("two", Read::Bytes(b"g")),
    ("d//sub/./g", Read::Bytes(b"g")),
    // A link to a folder, also with a `/` at the end of its text or of the path.
    ("slash", Read::AFolder),
    ("dir", Read::AFolder),
    ("dir/", Read::AFolder),
    ("nowhere", Read::NotFound),
    ("missing/f", Read::NotFound),
    // A file where a folder is needed, also behind a link.
    ("d/f/", Read::BelowAFile),
    ("d/f/x", Read::BelowAFile),
    ("rel/", Read::BelowAFile),
    ("rel/x", Read::BelowAFile),
];

#[test]
fn case_02_links_on_the_path_are_read_as_the_system_follows_them() {
    let c = Folder::in_c();
    the_layout_of_case_2(&c);
    let below_a_file = c.at("d/f/x");

    for (p, expected) in READS {
        let path = c.at(p);
        let what = format!("case 2: read(<c>/{p})");
        let answer = read(&path);
        // Beside each, the test's own read, in which the system follows every link.
        let own = fs::read(&path);
        match expected {
            Read::Bytes(bytes) => {
                expect_bytes(&what, &answer, bytes);
                match own {
                    Ok(own) => assert!(
                        own == bytes,
                        "{what}: the test's own std::fs::read gives the bytes {:?}, and the row \
                         has {:?}",
                        shown(&own),
                        shown(bytes)
                    ),
                    Err(error) => panic!(
                        "{what}: the test's own std::fs::read fails where the row has bytes: \
                         {error}"
                    ),
                }
            }
            Read::AFolder => {
                expect_not(&what, answer, &path, EntryKind::Folder);
            }
            Read::NotFound => {
                expect_io(&what, answer, &path, ErrorKind::NotFound);
                expect_the_kind_of_the_system(&what, own, ErrorKind::NotFound);
            }
            Read::BelowAFile => {
                let source = expect_io_as(&what, answer, &path, &below_a_file);
                expect_the_kind_of_the_system(&what, own, source.kind());
            }
        }
    }
}

/// “Wherever the row says `Io`, `std::fs::read` fails with an error of the same kind.”
fn expect_the_kind_of_the_system(what: &str, own: std::io::Result<Vec<u8>>, kind: ErrorKind) {
    match own {
        Err(error) => assert_eq!(
            error.kind(),
            kind,
            "{what}: the kind of the error of the test's own std::fs::read, {error:?}, is not \
             the kind of the source of the Io"
        ),
        Ok(bytes) => panic!(
            "{what}: the test's own std::fs::read gives the bytes {:?} where the row has an Io",
            shown(&bytes)
        ),
    }
}

/// What case 6 asks of every `path()`: it starts with `/`, has no part `.` or `..`, no `/` at
/// its end but for `/`, and no path above it or equal to it is a symbolic link by
/// `std::fs::symlink_metadata`.
fn expect_the_form_of_a_walked_path(what: &str, path: &Path) {
    let Some(text) = path.to_str() else {
        panic!("{what}: path() is {path:?}, which is not UTF-8, and nothing in the case is");
    };
    assert!(text.starts_with('/'), "{what}: path() is {text:?}");
    if text != "/" {
        assert!(!text.ends_with('/'), "{what}: path() is {text:?}");
        for part in text[1..].split('/') {
            assert!(
                !part.is_empty() && part != "." && part != "..",
                "{what}: path() is {text:?}, with the part {part:?}"
            );
        }
    }
    assert!(
        no_link_on(path),
        "{what}: a path above path() {text:?}, or the path itself, is a symbolic link, or \
         cannot be asked"
    );
}

#[test]
fn case_06_walk_path_gives_the_path_without_links_and_what_it_names() {
    let c = Folder::in_c();
    the_layout_of_case_2(&c);
    let d = c.at("d");

    // A link to a folder, also with a `/` at the end of the path or of its text.
    for p in ["dir", "dir/", "slash"] {
        let what = format!("case 6: walk_path(<c>/{p})");
        let walked = expect_walked(&what, walk_path(&c.at(p)), &d, Names::Folder, 1);
        expect_the_form_of_a_walked_path(&what, walked.path());
    }

    // Its own text, `dir`, `back`, and `dir` a second time.
    let what = "case 6: walk_path(<c>/two)";
    let walked = expect_walked(
        what,
        walk_path(&c.at("two")),
        &c.at("d/sub/g"),
        Names::File,
        4,
    );
    expect_the_form_of_a_walked_path(what, walked.path());

    let what = "case 6: walk_path(<c>/abs)";
    let walked = expect_walked(what, walk_path(&c.at("abs")), &c.at("d/f"), Names::File, 1);
    expect_the_form_of_a_walked_path(what, walked.path());

    let nowhere = c.at("nowhere");
    expect_io(
        "case 6: walk_path(<c>/nowhere)",
        walk_path(&nowhere),
        &nowhere,
        ErrorKind::NotFound,
    );

    let below = c.at("d/f/");
    expect_io_as(
        "case 6: walk_path(<c>/d/f/)",
        walk_path(&below),
        &below,
        &c.at("d/f/x"),
    );

    let what = "case 6: walk_path(/)";
    let walked = expect_walked(what, walk_path("/"), "/", Names::Folder, 0);
    expect_the_form_of_a_walked_path(what, walked.path());

    // A new `t`, used as it is: on macOS it leads through a link.
    let t = Folder::bare();
    let f = t.at("d/f");
    file(&f, b"f");
    let what = "case 6: walk_path(<t>/d/f)";
    let walked = expect_a_walk(what, walk_path(&f));
    assert!(walked.is_file(), "{what}: is_file() of {walked:?}");
    let resolved = match fs::canonicalize(&f) {
        Ok(resolved) => resolved,
        Err(error) => panic!("{what}: the test's own std::fs::canonicalize failed: {error}"),
    };
    assert_eq!(
        walked.path(),
        resolved.as_path(),
        "{what}: path() is not std::fs::canonicalize(<t>/d/f)"
    );
    expect_the_form_of_a_walked_path(what, walked.path());
}

#[test]
fn case_12_nothing_is_kept_from_one_call_to_the_next() {
    let t = Folder::bare();
    file(&t.at("r1/f"), b"one");
    file(&t.at("r2/f"), b"two");
    let cur = t.at("cur");
    link(&cur, "r1");
    let through = t.at("cur/f");
    let (r1, r2) = (t.c_at("r1"), t.c_at("r2"));

    // After each step: `read(<t>/cur/f)` and `walk_path(<t>/cur)`.
    let expect_the_target = |step: &str, bytes: &[u8], target: &str| {
        let what = format!("case 12, {step}: read(<t>/cur/f)");
        expect_bytes(&what, &read(&through), bytes);
        let what = format!("case 12, {step}: walk_path(<t>/cur)");
        let walked = expect_a_walk(&what, walk_path(&cur));
        assert!(
            same_bytes(walked.path(), target),
            "{what}: path() is {:?}, expected {target:?}",
            walked.path()
        );
    };

    // (1) Nothing.
    expect_the_target("step 1, nothing was done", b"one", &r1);

    // (2) The link is replaced in one step.
    put(&cur, "r2");
    expect_the_target("step 2, after put(<t>/cur, r2)", b"two", &r2);

    // (3) A link that is removed is gone.
    remove_file(&cur);
    expect_io(
        "case 12, step 3, after the link was removed: read(<t>/cur/f)",
        read(&through),
        &through,
        ErrorKind::NotFound,
    );
    expect_io(
        "case 12, step 3, after the link was removed: walk_path(<t>/cur)",
        walk_path(&cur),
        &cur,
        ErrorKind::NotFound,
    );

    // (4) As (1): nothing is kept from one call to the next.
    link(&cur, "r1");
    expect_the_target("step 4, after link(<t>/cur, r1)", b"one", &r1);
}

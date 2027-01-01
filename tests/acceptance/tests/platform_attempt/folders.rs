//! Cases 5 and 6: the listing of a folder at a place, and whether a folder may be entered
//! (specification, Q3, Q4, G2).

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;

use pero_platform::{AttemptError, Listing, WalkAttempt};

use crate::support::{
    Folder, as_user_0, did_not_check, dir, expect_io, expect_ok, expect_place, file, is_a_file,
    link, me, mode_until_dropped,
};

/// The names of a listing, sorted by their bytes. Every item must be `Ok`.
fn names_of(what: &str, listing: Result<Listing, AttemptError>) -> Vec<OsString> {
    let listing = match listing {
        Ok(listing) => listing,
        Err(error) => panic!("{what}: expected a listing, got the error {error:?}"),
    };
    let mut names = Vec::new();
    for item in listing {
        // The item type of a listing is part of the interface: a name, or the error of this
        // crate.
        let item: Result<OsString, AttemptError> = item;
        match item {
            Ok(name) => names.push(name),
            Err(error) => panic!("{what}: every item must be Ok, and one is the error {error:?}"),
        }
    }
    names.sort_by(|one, other| one.as_bytes().cmp(other.as_bytes()));
    names
}

/// The four names of the folder `c/d`, sorted.
fn the_four_names() -> Vec<OsString> {
    ["a", "b", "l", "sub"].map(OsString::from).to_vec()
}

#[test]
fn case_05_the_listing() {
    let c = Folder::in_c();
    file(&c.at("d/a"), b"");
    file(&c.at("d/b"), b"");
    link(&c.at("d/l"), "a");
    dir(&c.at("d/sub"));
    dir(&c.at("empty"));
    link(&c.at("ld"), "d");
    file(&c.at("f"), b"");
    dir(&c.at("closed"));

    let mut attempt = WalkAttempt::new(10_000);

    // Step 1: the names of a folder, without `.` and `..`.
    let (p, _) = expect_ok("case 5, step 1: walk(c/d)", attempt.walk(&c.at("d")));
    let names = names_of("case 5, step 1: list(p)", attempt.list(&p));
    assert_eq!(
        names,
        the_four_names(),
        "case 5, step 1: the names of list(p)"
    );

    // Step 2: an empty folder.
    let (e, _) = expect_ok(
        "case 5, step 2: walk(c/empty)",
        attempt.walk(&c.at("empty")),
    );
    let names = names_of("case 5, step 2: list(e)", attempt.list(&e));
    assert!(
        names.is_empty(),
        "case 5, step 2: list(e) of an empty folder gave the items {names:?}"
    );

    // Step 3: a folder behind a link is listed at its walked path.
    let (behind, _) = expect_place(
        "case 5, step 3: walk(c/ld)",
        attempt.walk(&c.at("ld")),
        &c.at("d"),
        1,
    );
    let names = names_of(
        "case 5, step 3: list of the place of walk(c/ld)",
        attempt.list(&behind),
    );
    assert_eq!(
        names,
        the_four_names(),
        "case 5, step 3: the names of the listing"
    );

    // Step 4: a file is not listed.
    let (fp, _) = expect_ok("case 5, step 4: walk(c/f)", attempt.walk(&c.at("f")));
    let kind = match fs::read_dir(c.at("f")) {
        Err(error) => error.kind(),
        Ok(_) => panic!("case 5, step 4: the test's own std::fs::read_dir of a file must fail"),
    };
    expect_io(
        "case 5, step 4: list(fp)",
        attempt.list(&fp),
        &c.at("f"),
        kind,
    );

    // Step 5: a folder that may not be read.
    let (cp, _) = expect_ok(
        "case 5, step 5: walk(c/closed)",
        attempt.walk(&c.at("closed")),
    );
    if me() == 0 {
        as_user_0(5, "a folder that may not be read");
    } else {
        let guard = mode_until_dropped(&c.at("closed"), 0o300);
        let kept = attempt.list(&cp);
        drop(guard);
        expect_io(
            "case 5, step 5: list(cp) of a folder with the mode 0300",
            kept,
            &c.at("closed"),
            ErrorKind::PermissionDenied,
        );
    }

    // Step 6: a name that is not UTF-8.
    dir(&c.at("raw"));
    let raw_name = OsStr::from_bytes(&[0xff]);
    let raw_file = std::path::Path::new(&c.at("raw")).join(raw_name);
    if fs::write(&raw_file, b"").is_err() {
        did_not_check(5, "the volume takes no name that is not UTF-8");
    } else {
        let (raw, _) = expect_ok("case 5, step 6: walk(c/raw)", attempt.walk(&c.at("raw")));
        let names = names_of("case 5, step 6: list of c/raw", attempt.list(&raw));
        assert_eq!(
            names,
            vec![raw_name.to_owned()],
            "case 5, step 6: the one item of the listing has the one byte 0xff"
        );
        let what = "case 5, step 6: entry of the place of walk(c/raw) with the name";
        let (_, found) = expect_ok(what, attempt.entry(&raw, raw_name));
        assert!(is_a_file(&found), "{what}: expected File, got {found:?}");
    }

    // Step 7.
    assert!(attempt.holds(), "case 5, step 7: holds()");
}

#[test]
fn case_06_whether_a_folder_may_be_entered() {
    let c = Folder::in_c();
    dir(&c.at("open"));
    dir(&c.at("shut"));
    file(&c.at("f"), b"");

    let mut attempt = WalkAttempt::new(10_000);

    // Step 1: a folder that may be searched.
    let (p, _) = expect_ok("case 6, step 1: walk(c/open)", attempt.walk(&c.at("open")));
    match attempt.enter(&p) {
        Ok(()) => {}
        Err(error) => panic!("case 6, step 1: enter(p): expected Ok(()), got {error:?}"),
    }

    // Step 2: a folder that may not be searched.
    let (s, _) = expect_ok("case 6, step 2: walk(c/shut)", attempt.walk(&c.at("shut")));
    if me() == 0 {
        as_user_0(6, "a folder that may not be searched");
    } else {
        let guard = mode_until_dropped(&c.at("shut"), 0o600);
        let kept = attempt.enter(&s);
        drop(guard);
        expect_io(
            "case 6, step 2: enter(s) of a folder with the mode 0600",
            kept,
            &c.at("shut"),
            ErrorKind::PermissionDenied,
        );
    }

    // Step 3: a file, as the system answers for it with `/.` behind.
    let (fp, _) = expect_ok("case 6, step 3: walk(c/f)", attempt.walk(&c.at("f")));
    let what = "case 6, step 3: enter(fp)";
    match fs::symlink_metadata(c.at("f/.")) {
        Err(error) => expect_io(what, attempt.enter(&fp), &c.at("f"), error.kind()),
        Ok(_) => match attempt.enter(&fp) {
            Ok(()) => {}
            Err(error) => panic!(
                "{what}: the test's own std::fs::symlink_metadata(c/f/.) answers, and enter gave \
                 the error {error:?}"
            ),
        },
    }

    // Step 4: the root.
    let (root, _) = expect_ok("case 6, step 4: walk(\"/\")", attempt.walk("/"));
    match attempt.enter(&root) {
        Ok(()) => {}
        Err(error) => panic!("case 6, step 4: enter(root): expected Ok(()), got {error:?}"),
    }

    // Step 5.
    assert!(attempt.holds(), "case 6, step 5: holds()");
}

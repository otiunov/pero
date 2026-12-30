//! Cases 15 to 19: symbolic links (specification, L1 to L3, K1, K3, O7, E1, E2).

use std::io;
use std::path::Path;

use pero_platform::{EntryKind, OpenError};

use crate::support::{
    F, R, at, bytes, expect_io, expect_not_regular, expect_ok, file, folder, link, me,
    number_of_a_circle, open, pipe, same_path, temp, threaded,
};

/// Case 15: a link to a regular file, and a link to that link. `Follow` gives the values and
/// the bytes of the file; `Refuse` answers `Link`. A path that ends in `/` or `/.` behind the
/// link is resolved through it by the system and is `NotADirectory`, with its path as it was
/// given.
#[test]
fn case_15_a_link_to_a_regular_file_is_followed_or_refused() {
    let t = temp();
    let (real, l, ll) = (at(&t, "real"), at(&t, "l"), at(&t, "ll"));
    file(&real, b"A=1\n", 0o640);
    link(&l, &real);
    link(&ll, &l);

    let what = "case 15: open(t/l, F) of a link to a regular file";
    let opened = expect_ok(what, open(&l, F), 0o640, me(), 4);
    assert_eq!(bytes(what, opened), b"A=1\n", "{what}: the bytes");

    expect_ok(
        "case 15: open(t/ll, F) of a link to a link to a regular file",
        open(&ll, F),
        0o640,
        me(),
        4,
    );

    expect_not_regular("case 15: open(t/l, R)", open(&l, R), &l, EntryKind::Link);
    expect_not_regular("case 15: open(t/ll, R)", open(&ll, R), &ll, EntryKind::Link);

    for rest in ["l/", "l/."] {
        let path = at(&t, rest);
        let what = format!("case 15: open(t/{rest}, R) behind a link to a regular file");
        expect_io(&what, open(&path, R), &path, io::ErrorKind::NotADirectory);
    }
}

/// Case 16: links to a device, to a folder and to a named pipe. `Follow` answers as for what
/// the link leads to, `Refuse` answers `Link`. A path that ends in `/` or `/.` behind the
/// link to the folder is `Folder` and not `Link`: the link is not its last component.
#[test]
fn case_16_links_to_what_is_not_a_regular_file() {
    let t = temp();
    let (n, d, ld, p, lp) = (
        at(&t, "n"),
        at(&t, "d"),
        at(&t, "ld"),
        at(&t, "p"),
        at(&t, "lp"),
    );
    link(&n, Path::new("/dev/null"));
    folder(&d);
    link(&ld, &d);
    pipe(&p);
    link(&lp, &p);

    expect_not_regular(
        "case 16: open(t/n, F) of a link to /dev/null",
        open(&n, F),
        &n,
        EntryKind::Device,
    );
    expect_not_regular(
        "case 16: open(t/n, R) of a link to /dev/null",
        open(&n, R),
        &n,
        EntryKind::Link,
    );

    expect_not_regular(
        "case 16: open(t/ld, F) of a link to a folder",
        open(&ld, F),
        &ld,
        EntryKind::Folder,
    );
    expect_not_regular(
        "case 16: open(t/ld, R) of a link to a folder",
        open(&ld, R),
        &ld,
        EntryKind::Link,
    );

    // The two calls on the link to the named pipe may meet the pipe: they are threaded.
    for (name, last_link, kind) in [("F", F, EntryKind::NamedPipe), ("R", R, EntryKind::Link)] {
        let what = format!("case 16: open(t/lp, {name}) of a link to a named pipe");
        let path = lp.clone();
        let answer = threaded(&what, move || open(&path, last_link));
        expect_not_regular(&what, answer, &lp, kind);
    }

    for rest in ["ld/", "ld/."] {
        let path = at(&t, rest);
        let what = format!("case 16: open(t/{rest}, R) behind a link to a folder");
        expect_not_regular(&what, open(&path, R), &path, EntryKind::Folder);
    }
}

/// Case 17: a link that leads nowhere is `NotFound` when it is followed and `Link` when it is
/// refused.
#[test]
fn case_17_a_link_that_leads_nowhere() {
    let t = temp();
    let l = at(&t, "l");
    link(&l, &at(&t, "nowhere"));

    expect_io(
        "case 17: open(t/l, F) of a link that leads nowhere",
        open(&l, F),
        &l,
        io::ErrorKind::NotFound,
    );
    expect_not_regular(
        "case 17: open(t/l, R) of a link that leads nowhere",
        open(&l, R),
        &l,
        EntryKind::Link,
    );
}

/// Case 18: a link in a circle. `Follow` is `Io` with the error of the system for the circle:
/// its number is the one that `std::fs::metadata` gets for the same path, and its kind is
/// not `NotFound`. `Refuse` answers `Link`.
#[test]
fn case_18_a_link_in_a_circle() {
    let t = temp();
    let (a, b) = (at(&t, "a"), at(&t, "b"));
    let number = number_of_a_circle(18, &a, &b);

    let what = "case 18: open(t/a, F) of a link in a circle";
    match open(&a, F) {
        Err(OpenError::Io { path, source }) => {
            assert_eq!(
                source.raw_os_error(),
                Some(number),
                "{what}: the number of the source {source:?}, expected the one that \
                 std::fs::metadata got for the same path"
            );
            assert_ne!(
                source.kind(),
                io::ErrorKind::NotFound,
                "{what}: the kind of the source {source:?}"
            );
            assert!(
                same_path(&path, &a),
                "{what}: the path in the error is {path:?}, and {a:?} was given"
            );
        }
        other => panic!("{what}: expected Io with the number {number}, got {other:?}"),
    }

    expect_not_regular(
        "case 18: open(t/a, R) of a link in a circle",
        open(&a, R),
        &a,
        EntryKind::Link,
    );
}

/// Case 19: a link in a folder above the last component is followed for both values of
/// `LastLink`.
#[test]
fn case_19_links_in_the_folders_above_the_last_component_are_followed() {
    let t = temp();
    let real = at(&t, "real");
    folder(&real);
    file(&at(&t, "real/f"), b"x", 0o600);
    link(&at(&t, "linked"), &real);

    let path = at(&t, "linked/f");
    for (name, last_link) in [("R", R), ("F", F)] {
        let what = format!("case 19: open(t/linked/f, {name})");
        expect_ok(&what, open(&path, last_link), 0o600, me(), 1);
    }
}

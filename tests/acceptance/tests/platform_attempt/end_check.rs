//! Cases 7 and 8: the end check of links that are held and of a link that is not
//! (specification, R4, C2 to C4, C6, H1 to H3, H5, X3).
//!
//! Every part has a new folder in `c` and a new attempt. The attempt makes its walks, the part
//! makes its change, and then `holds()` is asked. Nothing moves while a question is asked: a
//! change is made by the thread of the test, between the last walk and the end check.

use std::fs;
use std::io::ErrorKind;

use pero_platform::WalkAttempt;

use crate::support::{
    Folder, dir, expect_file, expect_io, file, link, make_the_fill, put, remove, walk_the_fill_in_c,
};

/// What one part changes between the walks of its attempt and the end check.
type Change = fn(&Folder);

/// The folder of a part of case 7.
fn folder_of_case_7() -> Folder {
    let c = Folder::in_c();
    file(&c.at("r1/v"), b"1");
    file(&c.at("r2/v"), b"22");
    link(&c.at("cur"), "r1");
    link(&c.at("other"), "r1");
    c
}

/// `walk(c/cur/v)`, which is `Place(c/r1/v; 1)`.
fn walk_through_cur(what: &str, attempt: &mut WalkAttempt, c: &Folder) {
    expect_file(
        &format!("{what}: walk(c/cur/v)"),
        attempt.walk(&c.at("cur/v")),
        &c.at("r1/v"),
        1,
    );
}

#[test]
fn case_07_the_end_check_of_links_that_are_held() {
    let parts: [(&str, Change, bool); 9] = [
        ("part 1, no change", |_| {}, true),
        (
            "part 2, put(c/cur, \"r2\")",
            |c| put(&c.at("cur"), "r2"),
            false,
        ),
        (
            "part 3, put(c/cur, \"r1\"), a new link with the same text",
            |c| put(&c.at("cur"), "r1"),
            false,
        ),
        (
            "part 4, put(c/cur, \"r2\") and put(c/cur, \"r1\"), there and back",
            |c| {
                put(&c.at("cur"), "r2");
                put(&c.at("cur"), "r1");
            },
            false,
        ),
        ("part 5, remove(c/cur)", |c| remove(&c.at("cur")), false),
        (
            "part 6, remove(c/cur) and dir(c/cur)",
            |c| {
                remove(&c.at("cur"));
                dir(&c.at("cur"));
            },
            false,
        ),
        (
            "part 6, in another folder, remove(c/cur) and file(c/cur, b\"x\")",
            |c| {
                remove(&c.at("cur"));
                file(&c.at("cur"), b"x");
            },
            false,
        ),
        (
            "part 7, put(c/other, \"r2\"), a link that the attempt did not read",
            |c| put(&c.at("other"), "r2"),
            true,
        ),
        (
            "part 8, std::fs::write(c/r1/v, b\"333\")",
            |c| {
                if let Err(error) = fs::write(c.at("r1/v"), b"333") {
                    panic!("case 7, part 8: cannot write the file c/r1/v: {error}");
                }
            },
            true,
        ),
    ];
    for (part, change, expected) in parts {
        let what = format!("case 7, {part}");
        let c = folder_of_case_7();
        let mut attempt = WalkAttempt::new(10_000);
        walk_through_cur(&what, &mut attempt, &c);
        change(&c);
        assert_eq!(attempt.holds(), expected, "{what}: holds()");
    }

    // Part 9: the attempt read no link.
    let what = "case 7, part 9";
    let c = folder_of_case_7();
    let mut attempt = WalkAttempt::new(10_000);
    expect_file(
        &format!("{what}: walk(c/r1/v)"),
        attempt.walk(&c.at("r1/v")),
        &c.at("r1/v"),
        0,
    );
    put(&c.at("cur"), "r2");
    assert!(
        attempt.holds(),
        "{what}: holds() after put(c/cur, \"r2\"), a link that the attempt did not read"
    );

    // Part 10: a link that a failed walk crossed is kept.
    let what = "case 7, part 10";
    let c = folder_of_case_7();
    link(&c.at("gone"), "nowhere");
    let mut attempt = WalkAttempt::new(10_000);
    walk_through_cur(what, &mut attempt, &c);
    expect_io(
        &format!("{what}: walk(c/gone/x)"),
        attempt.walk(&c.at("gone/x")),
        &c.at("gone/x"),
        ErrorKind::NotFound,
    );
    put(&c.at("gone"), "nowhere");
    assert!(
        !attempt.holds(),
        "{what}: holds() after put(c/gone, \"nowhere\"), a link that a failed walk crossed"
    );
}

#[test]
fn case_08_the_end_check_of_a_link_that_is_not_held() {
    let parts: [(&str, Change, bool); 6] = [
        ("part 1, no change", |_| {}, true),
        (
            "part 2, put(c/cur, \"r2\")",
            |c| put(&c.at("cur"), "r2"),
            false,
        ),
        (
            "part 3, put(c/cur, \"r1\"), a new link with the same text, once",
            |c| put(&c.at("cur"), "r1"),
            false,
        ),
        ("part 4, remove(c/cur)", |c| remove(&c.at("cur")), false),
        (
            "part 5, put(c/fill/f40, \"target\"), the forty-first link",
            |c| put(&c.at("fill/f40"), "target"),
            false,
        ),
        (
            "part 6, put(c/fill/f00, \"target\"), a link that is held",
            |c| put(&c.at("fill/f00"), "target"),
            false,
        ),
    ];
    for (part, change, expected) in parts {
        let what = format!("case 8, {part}");
        let c = Folder::in_c();
        make_the_fill(c.root());
        file(&c.at("r1/v"), b"1");
        file(&c.at("r2/v"), b"22");
        link(&c.at("cur"), "r1");

        let mut attempt = WalkAttempt::new(10_000);
        // The fill first: `c/fill/f40` and `c/cur` are the forty-first and the forty-second
        // link of the attempt.
        walk_the_fill_in_c(&what, &mut attempt, c.root());
        walk_through_cur(&what, &mut attempt, &c);
        change(&c);
        assert_eq!(attempt.holds(), expected, "{what}: holds()");
    }
}

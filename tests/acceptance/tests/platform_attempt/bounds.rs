//! Cases 11 and 12: the bound of an attempt, and ten thousand links in one attempt
//! (specification, R4, R6, X2, C5, Q5, B1, H5).

use std::ffi::OsStr;

use pero_platform::WalkAttempt;

use crate::support::{Folder, dir, expect_file, expect_too_many_kept, file, link, put};

/// The folder of a part of case 11: one file and four links to it.
fn folder_of_case_11() -> Folder {
    let c = Folder::in_c();
    file(&c.at("v"), b"v");
    for index in 1..=4 {
        link(&c.at(&format!("l{index}")), "v");
    }
    c
}

/// Part 1 of case 11, up to its end check: an attempt with the bound 3 reads three links,
/// crosses one of them again, is full at the fourth, and answers every later call as a full
/// attempt does.
fn a_full_attempt(what: &str, c: &Folder) -> WalkAttempt {
    let the_file = c.at("v");
    let mut attempt = WalkAttempt::new(3);
    let (p, _) = expect_file(
        &format!("{what}: walk(c/l1)"),
        attempt.walk(&c.at("l1")),
        &the_file,
        1,
    );
    for rest in ["l2", "l3"] {
        expect_file(
            &format!("{what}: walk(c/{rest})"),
            attempt.walk(&c.at(rest)),
            &the_file,
            1,
        );
    }
    // A kept path that is crossed again is never refused.
    expect_file(
        &format!("{what}: walk(c/l1) again"),
        attempt.walk(&c.at("l1")),
        &the_file,
        1,
    );

    let asked = c.at("l4");
    let error = expect_too_many_kept(
        &format!("{what}: walk(c/l4)"),
        attempt.walk(&asked),
        &asked,
        3,
    );
    assert_eq!(
        error.to_string(),
        format!(
            "more than 3 symbolic links were read in one attempt; the path {asked} was not \
             answered"
        ),
        "{what}: walk(c/l4): the message"
    );

    // From then on every call answers the same, with its own path, and asks nothing.
    expect_too_many_kept(
        &format!("{what}: walk(c/v) of a full attempt"),
        attempt.walk(&the_file),
        &the_file,
        3,
    );
    expect_too_many_kept(
        &format!("{what}: walk(c/l1) of a full attempt"),
        attempt.walk(&c.at("l1")),
        &c.at("l1"),
        3,
    );
    expect_too_many_kept(
        &format!("{what}: entry(p, \"x\") of a full attempt"),
        attempt.entry(&p, OsStr::new("x")),
        &c.at("v/x"),
        3,
    );
    expect_too_many_kept(
        &format!("{what}: list(p) of a full attempt"),
        attempt.list(&p),
        &the_file,
        3,
    );
    expect_too_many_kept(
        &format!("{what}: enter(p) of a full attempt"),
        attempt.enter(&p),
        &the_file,
        3,
    );
    attempt
}

#[test]
fn case_11_the_bound() {
    // Part 1: a full attempt is checked for what it keeps.
    let what = "case 11, part 1, A(3)";
    let c = folder_of_case_11();
    let attempt = a_full_attempt(what, &c);
    assert!(attempt.holds(), "{what}: holds()");

    // Part 2: and it does not hold when a link that it keeps was replaced.
    let what = "case 11, part 2, A(3)";
    let c = folder_of_case_11();
    let attempt = a_full_attempt(what, &c);
    put(&c.at("l2"), "v");
    assert!(!attempt.holds(), "{what}: holds() after put(c/l2, \"v\")");

    // Part 3: a bound of 0 refuses the first link.
    let what = "case 11, part 3, A(0)";
    let c = folder_of_case_11();
    let mut attempt = WalkAttempt::new(0);
    expect_file(
        &format!("{what}: walk(c/v)"),
        attempt.walk(&c.at("v")),
        &c.at("v"),
        0,
    );
    expect_too_many_kept(
        &format!("{what}: walk(c/l1)"),
        attempt.walk(&c.at("l1")),
        &c.at("l1"),
        0,
    );
    assert!(attempt.holds(), "{what}: holds()");

    // Part 4: exactly as many kept paths as the bound says are no error.
    let what = "case 11, part 4, A(4)";
    let c = folder_of_case_11();
    let mut attempt = WalkAttempt::new(4);
    for rest in ["l1", "l2", "l3", "l4"] {
        expect_file(
            &format!("{what}: walk(c/{rest})"),
            attempt.walk(&c.at(rest)),
            &c.at("v"),
            1,
        );
    }
    assert!(attempt.holds(), "{what}: holds()");
}

/// The links of case 12.
const LINKS: usize = 10_000;

#[test]
fn case_12_ten_thousand_links_in_one_attempt() {
    let c = Folder::in_c();
    file(&c.at("files/w"), b"w");
    dir(&c.at("s/pero"));
    for index in 0..LINKS {
        link(&c.at(&format!("s/pero/w{index:05}.yaml")), "../../files/w");
    }
    link(&c.at("extra"), "files/w");
    let the_file = c.at("files/w");

    let mut attempt = WalkAttempt::new(10_000);
    let (p, _) = match attempt.walk(&c.at("s/pero")) {
        Ok(answer) => answer,
        Err(error) => panic!("case 12: walk(c/s/pero): expected Ok, got the error {error:?}"),
    };

    let listing = match attempt.list(&p) {
        Ok(listing) => listing,
        Err(error) => panic!("case 12: list(p): expected a listing, got the error {error:?}"),
    };
    let mut names = Vec::with_capacity(LINKS);
    for item in listing {
        match item {
            Ok(name) => names.push(name),
            Err(error) => panic!("case 12: list(p): an item is the error {error:?}"),
        }
    }
    assert_eq!(names.len(), LINKS, "case 12: the names of list(p)");

    // Every name is a link that is new to the attempt: the first 40 are held, and the 9 960
    // others are not.
    for (index, name) in names.iter().enumerate() {
        let answer = attempt.entry(&p, name);
        if !matches!(&answer, Ok((place, found))
            if place.links() == 1 && crate::support::is_a_file(found)
                && crate::support::same_bytes(place.path(), &the_file))
        {
            // The helper names what differs; it is kept out of the 10 000 answers that are as
            // expected.
            expect_file(
                &format!(
                    "case 12: entry(p, {name:?}), the entry number {} that the attempt asked",
                    index + 1
                ),
                answer,
                &the_file,
                1,
            );
        }
    }

    // The attempt keeps 10 000 paths, which is its bound.
    expect_too_many_kept(
        "case 12: walk(c/extra)",
        attempt.walk(&c.at("extra")),
        &c.at("extra"),
        10_000,
    );

    // A full attempt is checked for all that it keeps.
    assert!(attempt.holds(), "case 12: holds()");
}

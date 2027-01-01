//! Cases 9, 10 and 13: one link that is reached under two walked paths, by two spellings on a
//! volume that ignores case or by a second path of its folder; among the first forty links of
//! an attempt, whose records are held, and after them (specification, R3, R4, R6, C2, H2 to
//! H4).
//!
//! Every part has a new folder in `c` and a new attempt. Nothing moves while a question is
//! asked: a `put` is made by the thread of the test, between two walks.

use pero_platform::WalkAttempt;

use crate::support::mounts::second_path;
use crate::support::{
    Folder, NO_SECOND_PATH, NUMBER_AGAIN, TELLS_CASE_APART, did_not_check, did_not_run,
    expect_file, expect_too_many_kept, file, gives_a_number_again, ignores_case, link,
    make_the_fill, put, walk_the_fill_in_c,
};

/// The second way to the link `c/cur` of a part.
struct Second {
    /// The second text of the link itself: `<c>/CUR` or `<c2>/cur`.
    link: String,
    /// The folder under which the places of the second walk lie: `<c>` or `<c2>`.
    root: String,
}

/// The folder of a part: the two trees and the link, and the fill where the case has one.
fn folder_of_a_part(fill: bool) -> Folder {
    let c = Folder::in_c();
    if fill {
        make_the_fill(c.root());
    }
    file(&c.at("r1/v"), b"1");
    file(&c.at("r2/v"), b"22");
    link(&c.at("cur"), "r1");
    c
}

/// The first walk of a part: `walk(c/cur/v)`, which is `Place(c/r1/v; 1)`.
fn first_walk(what: &str, attempt: &mut WalkAttempt, c: &Folder) {
    expect_file(
        &format!("{what}: walk(c/cur/v)"),
        attempt.walk(&c.at("cur/v")),
        &c.at("r1/v"),
        1,
    );
}

/// The second walk of a part, by the second way: it must be `Place(<root>/<tree>/v; 1)`.
fn second_walk(what: &str, attempt: &mut WalkAttempt, second: &Second, tree: &str) {
    let text = format!("{}/v", second.link);
    expect_file(
        &format!("{what}: walk({text:?})"),
        attempt.walk(&text),
        &format!("{}/{tree}/v", second.root),
        1,
    );
}

/// A new attempt of a part, which has walked the fill where the case has one.
fn new_attempt(what: &str, c: &Folder, fill: bool) -> WalkAttempt {
    let mut attempt = WalkAttempt::new(10_000);
    if fill {
        walk_the_fill_in_c(what, &mut attempt, c.root());
    }
    attempt
}

/// The parts 1 to 3 of case 9, which the cases 10 and 13 have too: the link at rest, replaced
/// once between the two walks, and replaced there and back between them. `the_first` is the
/// folder that the case has asked about before its first part, and it is the folder of part 1.
/// `third` says whether part 3 is made.
fn parts_1_to_3(
    case: u32,
    fill: bool,
    the_first: Folder,
    second_of: impl Fn(&Folder) -> Second,
    third: bool,
) {
    // Part 1: nothing moves, and the second way meets the record of the first.
    let what = format!("case {case}, part 1");
    let c = the_first;
    let second = second_of(&c);
    let mut attempt = new_attempt(&what, &c, fill);
    first_walk(&what, &mut attempt, &c);
    second_walk(&what, &mut attempt, &second, "r1");
    assert!(attempt.holds(), "{what}: holds()");

    // Part 2: the link is replaced between the two walks.
    let what = format!("case {case}, part 2");
    let c = folder_of_a_part(fill);
    let second = second_of(&c);
    let mut attempt = new_attempt(&what, &c, fill);
    first_walk(&what, &mut attempt, &c);
    put(&c.at("cur"), "r2");
    second_walk(&what, &mut attempt, &second, "r2");
    assert!(
        !attempt.holds(),
        "{what}: holds() after put(c/cur, \"r2\") between the two walks"
    );

    // Part 3: the link goes there and back between the two walks.
    if !third {
        return;
    }
    let what = format!("case {case}, part 3");
    let c = folder_of_a_part(fill);
    let second = second_of(&c);
    let mut attempt = new_attempt(&what, &c, fill);
    first_walk(&what, &mut attempt, &c);
    put(&c.at("cur"), "r2");
    put(&c.at("cur"), "r1");
    second_walk(&what, &mut attempt, &second, "r1");
    assert!(
        !attempt.holds(),
        "{what}: holds() after put(c/cur, \"r2\") and put(c/cur, \"r1\") between the two walks"
    );
}

/// The second spelling of the link of a folder whose volume ignores case.
fn by_the_second_spelling(case: u32, c: &Folder) -> Second {
    assert!(
        ignores_case(c),
        "case {case}: the volume of the temporary folder {:?} tells case apart, and the folder \
         that was asked before the first part did not",
        c.root()
    );
    Second {
        link: c.at("CUR"),
        root: c.root().to_owned(),
    }
}

/// The link of a folder below the second path of that folder.
fn by_the_second_path(case: u32, c: &Folder) -> Second {
    let Some(c2) = second_path(c.root()) else {
        panic!(
            "case {case}: the temporary folder {:?} has no second path, and the folder that was \
             asked before the first part had one",
            c.root()
        );
    };
    Second {
        link: format!("{c2}/cur"),
        root: c2,
    }
}

#[test]
fn case_09_one_link_under_two_spellings() {
    let the_first = folder_of_a_part(false);
    if !ignores_case(&the_first) {
        did_not_run(9, TELLS_CASE_APART);
        return;
    }
    parts_1_to_3(9, false, the_first, |c| by_the_second_spelling(9, c), true);

    // Part 4: the second walked path of a link is a kept path of its own.
    let what = "case 9, part 4";
    let c = folder_of_a_part(false);
    let second = by_the_second_spelling(9, &c);
    let mut attempt = WalkAttempt::new(1);
    first_walk(&format!("{what}, A(1)"), &mut attempt, &c);
    let text = format!("{}/v", second.link);
    expect_too_many_kept(
        &format!("{what}, A(1): walk({text:?})"),
        attempt.walk(&text),
        &text,
        1,
    );
    let mut attempt = WalkAttempt::new(2);
    first_walk(&format!("{what}, A(2)"), &mut attempt, &c);
    second_walk(&format!("{what}, A(2)"), &mut attempt, &second, "r1");
    assert!(attempt.holds(), "{what}, A(2): holds()");
}

#[test]
fn case_10_one_link_under_a_second_path_of_its_folder() {
    let the_first = folder_of_a_part(false);
    if second_path(the_first.root()).is_none() {
        did_not_run(10, NO_SECOND_PATH);
        return;
    }
    parts_1_to_3(10, false, the_first, |c| by_the_second_path(10, c), true);
}

#[test]
fn case_13_one_link_under_a_second_path_of_its_folder_after_the_fortieth_link() {
    let the_first = folder_of_a_part(true);
    if second_path(the_first.root()).is_none() {
        did_not_run(13, NO_SECOND_PATH);
        return;
    }
    // Asked once, in a folder of its own in the temporary folder of the case.
    let again = gives_a_number_again(&the_first.at("number-again"));
    if again {
        did_not_check(13, NUMBER_AGAIN);
    }
    parts_1_to_3(13, true, the_first, |c| by_the_second_path(13, c), !again);
}

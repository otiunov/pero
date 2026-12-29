//! Stamps: the cases 34 to 38.
//!
//! `A` is the path `S/pero/a.yaml`, and “the stamp” is that of the file at `A`. Every date
//! is set by the test, to a moment built from `std::time::UNIX_EPOCH`; no clock is read and
//! no case rests on the date that the file system gives a new file.

use std::time::{Duration, UNIX_EPOCH};

use pero_config::{SpaceScan, WorkflowFile};

use crate::support::{Case, assert_bytes, assert_files, date, file_at, file_with, say, set_date};

/// The file at `A` of a scan, which must hold exactly that file.
fn only_a<'a>(what: &str, case: &Case, scan: &'a SpaceScan) -> &'a WorkflowFile {
    let a = case.s("pero/a.yaml");
    assert_files(what, scan, std::slice::from_ref(&a));
    file_at(what, scan, &a)
}

#[test]
fn case_34_a_file_that_did_not_change_has_an_equal_stamp_and_a_read_does_not_change_it() {
    let case = Case::with_space();
    let a = case.s("pero/a.yaml");
    file_with(&a, b"12345");
    file_with(&case.s("pero/empty.yaml"), b"");
    date(&a, 1_700_000_000);

    let first = case.scan("case 34, the first scan");
    let second = case.scan("case 34, the second scan");
    assert_bytes(
        "case 34",
        file_at("case 34", &second, &a).read(10),
        b"12345",
    );
    let third = case.scan("case 34, the third scan");

    let files = [
        file_at("case 34, the first scan", &first, &a),
        file_at("case 34, the second scan", &second, &a),
        file_at("case 34, the third scan", &third, &a),
    ];
    assert_eq!(files[0].stamp().size(), 5, "case 34: the size of the stamp");
    assert_eq!(
        file_at("case 34", &first, &case.s("pero/empty.yaml"))
            .stamp()
            .size(),
        0,
        "case 34: the size of the stamp of the empty file"
    );
    assert_eq!(files[0].stamp(), files[1].stamp(), "case 34: the stamps");
    assert_eq!(files[1].stamp(), files[2].stamp(), "case 34: the stamps");
    assert_eq!(files[0], files[1], "case 34: the WorkflowFile values");
    assert_eq!(files[1], files[2], "case 34: the WorkflowFile values");
    for (x, y) in [(&first, &second), (&second, &third), (&first, &third)] {
        assert!(x.same_as(y), "case 34: the scans are the same");
        assert!(y.same_as(x), "case 34: the scans are the same");
    }
}

#[test]
fn case_35_another_modification_date_is_another_stamp() {
    let case = Case::with_space();
    let a = case.s("pero/a.yaml");
    file_with(&a, b"12345");
    date(&a, 1_700_000_000);
    let before = case.scan("case 35, before");

    date(&a, 1_700_000_001);
    let after = case.scan("case 35, after");

    let old = only_a("case 35, before", &case, &before);
    let new = only_a("case 35, after", &case, &after);
    assert_ne!(old.stamp(), new.stamp(), "case 35: the stamps");
    assert_ne!(old, new, "case 35: the WorkflowFile values");
    assert!(
        !before.same_as(&after),
        "case 35: the scans are not the same"
    );
    assert!(
        !after.same_as(&before),
        "case 35: the scans are not the same"
    );
    assert_eq!(new.stamp().size(), 5, "case 35: the size is still 5");
    assert_bytes("case 35", new.read(10), b"12345");
}

#[test]
fn case_36_another_size_is_another_stamp() {
    let case = Case::with_space();
    let a = case.s("pero/a.yaml");
    file_with(&a, b"12345");
    date(&a, 1_700_000_001);
    let before = case.scan("case 36, before");

    // The file is written again, and gets the date that it had.
    file_with(&a, b"123456");
    date(&a, 1_700_000_001);
    let after = case.scan("case 36, after");

    let old = only_a("case 36, before", &case, &before);
    let new = only_a("case 36, after", &case, &after);
    assert_ne!(old.stamp(), new.stamp(), "case 36: the stamps");
    assert_eq!(new.stamp().size(), 6, "case 36: the size of the new stamp");
}

#[test]
fn case_37_a_replacement_by_rename_is_another_stamp() {
    let case = Case::with_space();
    let a = case.s("pero/a.yaml");
    file_with(&a, b"123456");
    date(&a, 1_700_000_001);
    let before = case.scan("case 37, before");

    // Another file of the same size and with the same modification date takes the place.
    // Both files exist at once before the rename, so they are two files for the system.
    let replacement = case.at("new.yaml");
    file_with(&replacement, b"abcdef");
    date(&replacement, 1_700_000_001);
    if let Err(error) = std::fs::rename(&replacement, &a) {
        panic!("case 37: cannot rename {replacement:?} to {a:?}: {error}");
    }
    let after = case.scan("case 37, after");

    let old = only_a("case 37, before", &case, &before);
    let new = only_a("case 37, after", &case, &after);
    assert_eq!(old.stamp().size(), 6, "case 37: the size before");
    assert_eq!(new.stamp().size(), 6, "case 37: the size after");
    assert_ne!(
        old.stamp(),
        new.stamp(),
        "case 37: the stamps, although the size and the modification date are the same"
    );
    assert_bytes("case 37", new.read(10), b"abcdef");
}

#[test]
fn case_38_a_date_in_the_future_or_before_1970_is_a_value_like_any_other() {
    let case = Case::with_space();
    let a = case.s("pero/a.yaml");
    file_with(&a, b"12345");

    // The year 2100.
    date(&a, 4_102_444_800);
    let future = case.scan("case 38, the year 2100");
    let future = only_a("case 38, the year 2100", &case, &future).stamp();

    // One second after the start of 1970.
    date(&a, 1);
    let early = case.scan("case 38, the second 1");
    let early = only_a("case 38, the second 1", &case, &early).stamp();

    assert_ne!(
        future, early,
        "case 38: the stamps of 2100 and of the second 1"
    );

    // One day before 1970. A file system may refuse such a date: then this part does not
    // run, and says so.
    let Some(before_1970) = UNIX_EPOCH.checked_sub(Duration::from_secs(86_400)) else {
        panic!("case 38: this system has no moment one day before 1970");
    };
    if let Err(error) = set_date(&a, before_1970) {
        say(&format!(
            "config_sources: case 38 did not run for a date before 1970: {error}"
        ));
        return;
    }
    let past = case.scan("case 38, before 1970");
    let past = only_a("case 38, before 1970", &case, &past).stamp();

    assert_ne!(
        past, future,
        "case 38: the stamps of before 1970 and of 2100"
    );
    assert_ne!(
        past, early,
        "case 38: the stamps of before 1970 and of the second 1"
    );
}

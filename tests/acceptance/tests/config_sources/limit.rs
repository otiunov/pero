//! The limit of one scan: the cases 29 and 30.

use std::fs;

use pero_config::scan_space;

use crate::support::{Case, assert_sources, assert_too_many, dir, scanned};

/// Creates an empty file in a folder that is there.
fn empty_file(path: &str) {
    if let Err(error) = fs::File::create(path) {
        panic!("cannot create the file {path:?}: {error}");
    }
}

#[test]
fn case_29_ten_thousand_entries_are_scanned_and_one_more_is_too_many() {
    let case = Case::with_space();
    let pero = case.s("pero");
    dir(&pero);
    for index in 0..9_990 {
        empty_file(&format!("{pero}/n{index}.txt"));
    }
    for index in 0..9 {
        empty_file(&format!("{pero}/w{index}.yaml"));
    }
    dir(&case.s("pero/sub"));

    // Exactly 10 000 entries are no error.
    let scan = scanned("case 29, 10 000 entries", scan_space(&case.space()));
    assert_eq!(
        scan.files().len(),
        9,
        "case 29: the files of a pero folder with 10 000 entries"
    );

    // An entry that is passed over counts.
    empty_file(&case.s("pero/.one-more"));
    assert_too_many(
        "case 29, 10 001 entries",
        scan_space(&case.space()),
        &case.space(),
    );
}

#[test]
fn case_30_the_count_runs_over_the_space_folder_and_every_pero_folder() {
    let case = Case::with_space();
    let space = case.space();
    for index in 0..4_998 {
        empty_file(&format!("{space}/f{index}"));
    }
    for source in ["a", "b"] {
        let pero = case.s(&format!("{source}/pero"));
        dir(&pero);
        for index in 0..2_500 {
            empty_file(&format!("{pero}/n{index}"));
        }
    }

    // The listings return 5 000, 2 500 and 2 500 entries.
    let scan = scanned("case 30, 10 000 entries", scan_space(&space));
    assert_sources("case 30", &scan, &[case.s("a"), case.s("b")]);
    assert!(
        scan.files().is_empty(),
        "case 30: no entry is a workflow file"
    );

    empty_file(&case.s("b/pero/one-more"));
    assert_too_many("case 30, 10 001 entries", scan_space(&space), &space);
}

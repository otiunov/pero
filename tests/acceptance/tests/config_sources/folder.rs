//! The space folder: the cases 7 to 12.

use std::io::ErrorKind;

use pero_config::scan_space;

use crate::support::{
    Case, assert_faults, assert_files, assert_missing, assert_no_double_slash, assert_not_absolute,
    assert_roots, assert_scan_not_a_folder, assert_scan_read, assert_sources, file, link, paths_of,
    scanned,
};

#[test]
fn case_07_a_folder_that_is_no_absolute_path_is_refused() {
    for folder in ["", "space", "./space", "~/space", "spaces/prod", " /space"] {
        assert_not_absolute(
            &format!("case 7, the folder {folder:?}"),
            scan_space(folder),
            folder,
        );
    }
}

#[test]
fn case_08_a_folder_that_is_not_there_is_missing_with_the_text_as_given() {
    let case = Case::bare();
    // `<t>/gone` does not exist: the link leads nowhere.
    link(&case.at("space"), &case.at("gone"));

    for folder in [case.at("nope"), case.at("nope/"), case.at("space")] {
        assert_missing(
            &format!("case 8, the folder {folder:?}"),
            scan_space(&folder),
            &folder,
        );
    }
}

#[test]
fn case_09_a_file_and_a_link_to_a_file_are_not_a_folder() {
    let case = Case::bare();
    file(&case.at("space"));
    link(&case.at("link"), &case.at("space"));

    for folder in [case.at("space"), case.at("link")] {
        assert_scan_not_a_folder(
            &format!("case 9, the folder {folder:?}"),
            scan_space(&folder),
            &folder,
        );
    }
}

#[test]
fn case_10_a_question_that_fails_in_another_way_is_a_read_error() {
    let case = Case::bare();
    file(&case.at("plain"));
    link(&case.at("loop"), &case.at("loop"));

    // A path that leads through a file.
    let through_a_file = case.at("plain/space");
    assert_scan_read(
        "case 10, a path through a file",
        scan_space(&through_a_file),
        &through_a_file,
        Some(ErrorKind::NotADirectory),
    );

    // A link that leads in a circle: the kind of the cause differs by system and is not
    // compared.
    let circle = case.at("loop");
    assert_scan_read(
        "case 10, a link in a circle",
        scan_space(&circle),
        &circle,
        None,
    );

    // The four characters `/a<NUL>b`: no panic, and the text has no control character.
    let with_nul = "/a\0b";
    let text = assert_scan_read(
        "case 10, a text with NUL",
        scan_space(with_nul),
        with_nul,
        Some(ErrorKind::InvalidInput),
    );
    assert_eq!(text, "cannot read /a\u{fffd}b", "case 10: the text");
}

#[test]
fn case_11_a_space_folder_that_is_a_link_keeps_its_text_in_every_path() {
    let case = Case::bare();
    file(&case.at("real/pero/a.yaml"));
    link(&case.at("space"), &case.at("real"));

    let scan = case.scan("case 11");
    assert_sources("case 11", &scan, &[case.space()]);
    assert_files("case 11", &scan, &[case.s("pero/a.yaml")]);
    assert_roots("case 11", &scan, &[case.space()]);
    assert_faults("case 11", &scan, &[]);
}

#[test]
fn case_12_the_slashes_at_the_end_of_the_folder_do_not_reach_the_paths() {
    // (a) The space folder is the one source.
    let case = Case::with_space();
    file(&case.s("pero/a.yaml"));
    for folder in [format!("{}/", case.space()), format!("{}//", case.space())] {
        let what = format!("case 12 (a), the folder {folder:?}");
        let scan = scanned(&what, scan_space(&folder));
        assert_sources(&what, &scan, &[case.space()]);
        assert_files(&what, &scan, &[case.s("pero/a.yaml")]);
        assert_roots(&what, &scan, &[case.space()]);
        for path in scan
            .sources()
            .iter()
            .map(String::as_str)
            .chain(paths_of(&scan))
        {
            assert_no_double_slash(&what, &case, path);
        }
    }

    // (b) A subfolder is the source.
    let case = Case::with_space();
    file(&case.s("billing/pero/a.yaml"));
    let folder = format!("{}/", case.space());
    let what = "case 12 (b)";
    let scan = scanned(what, scan_space(&folder));
    assert_sources(what, &scan, &[case.s("billing")]);
    assert_files(what, &scan, &[case.s("billing/pero/a.yaml")]);
    for path in scan
        .sources()
        .iter()
        .map(String::as_str)
        .chain(paths_of(&scan))
        .chain(scan.files().iter().map(|file| file.source_root()))
    {
        assert_no_double_slash(what, &case, path);
    }
}

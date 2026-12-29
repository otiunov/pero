//! Sources: the cases 13 to 21.

use std::io::ErrorKind;

use pero_config::scan_space;

use crate::support::{
    Case, Fault, assert_faults, assert_files, assert_nothing_found, assert_roots, assert_scan_read,
    assert_sources, dir, file, link, mode, permissions_stop_this_user, scanned,
};

#[test]
fn case_13_a_space_folder_with_a_pero_folder_is_the_one_source() {
    let case = Case::with_space();
    file(&case.s("pero/a.yaml"));
    file(&case.s("sub/pero/b.yaml"));

    let scan = case.scan("case 13");
    assert_sources("case 13", &scan, &[case.space()]);
    assert_files("case 13", &scan, &[case.s("pero/a.yaml")]);
    assert_roots("case 13", &scan, &[case.space()]);
    assert_faults("case 13", &scan, &[]);
}

#[test]
fn case_14_an_empty_space_folder_is_an_empty_result_and_an_empty_pero_folder_is_a_source() {
    // (a) The empty `S`.
    let case = Case::with_space();
    let scan = case.scan("case 14 (a)");
    assert_nothing_found("case 14 (a)", &scan);

    // (b) `S` with an empty `pero`.
    let case = Case::with_space();
    dir(&case.s("pero"));
    let scan = case.scan("case 14 (b)");
    assert_sources("case 14 (b)", &scan, &[case.space()]);
    assert_files("case 14 (b)", &scan, &[]);
    assert_faults("case 14 (b)", &scan, &[]);
}

#[test]
fn case_15_the_direct_subfolders_with_a_pero_folder_are_the_sources() {
    let case = Case::with_space();
    file(&case.s("billing/pero/x.yaml"));
    file(&case.s("crm/pero/y.yml"));
    file(&case.s("docs/readme.md"));
    file(&case.s("notes.yaml"));
    file(&case.s(".hidden/pero/h.yaml"));
    dir(&case.s("empty/pero"));
    file(&case.s("group/billing/pero/deep.yaml"));
    // A file named `pero`.
    file(&case.s("odd/pero"));

    let scan = case.scan("case 15");
    assert_sources(
        "case 15",
        &scan,
        &[case.s("billing"), case.s("crm"), case.s("empty")],
    );
    assert_files(
        "case 15",
        &scan,
        &[case.s("billing/pero/x.yaml"), case.s("crm/pero/y.yml")],
    );
    assert_roots("case 15", &scan, &[case.s("billing"), case.s("crm")]);
    assert_faults("case 15", &scan, &[]);
}

#[test]
fn case_16_a_file_named_pero_in_the_space_folder_does_not_make_it_a_source() {
    let case = Case::with_space();
    // A file named `pero`.
    file(&case.s("pero"));
    file(&case.s("a/pero/w.yaml"));

    let scan = case.scan("case 16");
    assert_sources("case 16", &scan, &[case.s("a")]);
    assert_files("case 16", &scan, &[case.s("a/pero/w.yaml")]);
    assert_faults("case 16", &scan, &[]);
}

#[test]
fn case_17_sources_and_files_come_in_the_byte_order_of_their_paths() {
    let case = Case::with_space();
    file(&case.s("a/pero/x.yaml"));
    file(&case.s("a-b/pero/x.yaml"));
    file(&case.s("B/pero/x.yaml"));
    file(&case.s("a0/pero/x.yaml"));
    file(&case.s("a/pero/Z.yaml"));

    let scan = case.scan("case 17");
    // The root of `a` comes before the root of `a-b`.
    assert_sources(
        "case 17",
        &scan,
        &[case.s("B"), case.s("a"), case.s("a-b"), case.s("a0")],
    );
    // The files of `a-b` come before those of `a`: `-` is less than `/`.
    assert_files(
        "case 17",
        &scan,
        &[
            case.s("B/pero/x.yaml"),
            case.s("a-b/pero/x.yaml"),
            case.s("a/pero/Z.yaml"),
            case.s("a/pero/x.yaml"),
            case.s("a0/pero/x.yaml"),
        ],
    );
}

#[test]
fn case_18_links_are_followed_and_the_paths_go_through_them() {
    // (a) A source that is a link, and a `pero` that is a link.
    let case = Case::with_space();
    file(&case.at("clones/billing/pero/x.yaml"));
    link(&case.s("billing"), &case.at("clones/billing"));
    file(&case.at("elsewhere/y.yaml"));
    dir(&case.s("crm"));
    link(&case.s("crm/pero"), &case.at("elsewhere"));

    let scan = case.scan("case 18 (a)");
    assert_sources("case 18 (a)", &scan, &[case.s("billing"), case.s("crm")]);
    assert_files(
        "case 18 (a)",
        &scan,
        &[case.s("billing/pero/x.yaml"), case.s("crm/pero/y.yaml")],
    );
    assert_faults("case 18 (a)", &scan, &[]);

    // (b) The `pero` of the space folder is a link with a full target.
    let case = Case::with_space();
    file(&case.at("elsewhere/a.yaml"));
    link(&case.s("pero"), &case.at("elsewhere"));

    let scan = case.scan("case 18 (b)");
    assert_sources("case 18 (b)", &scan, &[case.space()]);
    assert_files("case 18 (b)", &scan, &[case.s("pero/a.yaml")]);
    assert_faults("case 18 (b)", &scan, &[]);

    // (c) The same with a relative target.
    let case = Case::with_space();
    file(&case.s("real/a.yaml"));
    link(&case.s("pero"), "real");

    let scan = case.scan("case 18 (c)");
    assert_sources("case 18 (c)", &scan, &[case.space()]);
    assert_files("case 18 (c)", &scan, &[case.s("pero/a.yaml")]);
    assert_faults("case 18 (c)", &scan, &[]);

    // (d) One folder that a link shows as two sources: each has its own files with its own
    // paths (design review 1, finding 9 (a)).
    let case = Case::with_space();
    file(&case.s("a/pero/x.yaml"));
    link(&case.s("b"), &case.s("a"));

    let scan = case.scan("case 18 (d)");
    assert_sources("case 18 (d)", &scan, &[case.s("a"), case.s("b")]);
    assert_files(
        "case 18 (d)",
        &scan,
        &[case.s("a/pero/x.yaml"), case.s("b/pero/x.yaml")],
    );
    assert_roots("case 18 (d)", &scan, &[case.s("a"), case.s("b")]);
    assert_faults("case 18 (d)", &scan, &[]);
    let files = scan.files();
    assert_eq!(
        files[0].stamp(),
        files[1].stamp(),
        "case 18 (d): the two stamps describe one file"
    );
    assert_ne!(
        files[0], files[1],
        "case 18 (d): the two values have different paths and roots"
    );
}

#[test]
fn case_19_a_link_that_cannot_be_followed_is_a_fault_of_its_entry() {
    // `<t>/nothing` never exists.

    // (a) An entry of the space folder that leads nowhere.
    let case = Case::with_space();
    link(&case.s("gone"), &case.at("nothing"));
    file(&case.s("a/pero/x.yaml"));

    let scan = case.scan("case 19 (a)");
    assert_sources("case 19 (a)", &scan, &[case.s("a")]);
    assert_files("case 19 (a)", &scan, &[case.s("a/pero/x.yaml")]);
    assert_faults(
        "case 19 (a)",
        &scan,
        &[Fault::ReadOf(case.s("gone"), ErrorKind::NotFound)],
    );
    assert!(
        scan.hides(&case.s("gone/pero/w.yaml")),
        "case 19 (a): a file below the fault is hidden"
    );
    assert!(
        !scan.hides(&case.s("a/pero/x.yaml")),
        "case 19 (a): a file of a source that was read is not hidden"
    );

    // (b) The `pero` of the space folder leads nowhere.
    let case = Case::with_space();
    link(&case.s("pero"), &case.at("nothing"));

    let scan = case.scan("case 19 (b)");
    assert_sources("case 19 (b)", &scan, &[]);
    assert_files("case 19 (b)", &scan, &[]);
    assert_faults(
        "case 19 (b)",
        &scan,
        &[Fault::ReadOf(case.s("pero"), ErrorKind::NotFound)],
    );
    assert!(
        scan.hides(&case.s("pero/a.yaml")),
        "case 19 (b): a file below the fault is hidden"
    );

    // (c) The `pero` of the space folder leads in a circle: the question about it fails in
    // another way than “nothing is there”. The kind of the cause is not compared.
    let case = Case::with_space();
    link(&case.s("pero"), &case.s("pero"));

    assert_scan_read(
        "case 19 (c)",
        scan_space(&case.space()),
        &case.s("pero"),
        None,
    );

    // (d) A `pero` of a subfolder and an entry of the space folder that lead in a circle.
    // On the word of design review 1, finding 2, there is no folder `S/d` whose `pero` leads
    // nowhere: nothing is frozen about such a link.
    let case = Case::with_space();
    dir(&case.s("a"));
    link(&case.s("a/pero"), &case.s("a/pero"));
    link(&case.s("b"), &case.s("b"));
    file(&case.s("c/pero/x.yaml"));

    let scan = case.scan("case 19 (d)");
    assert_sources("case 19 (d)", &scan, &[case.s("c")]);
    assert_files("case 19 (d)", &scan, &[case.s("c/pero/x.yaml")]);
    assert_faults(
        "case 19 (d)",
        &scan,
        &[Fault::Read(case.s("a/pero")), Fault::Read(case.s("b"))],
    );
}

#[test]
fn case_20_a_space_folder_that_cannot_be_searched_or_listed() {
    if !permissions_stop_this_user("20", "") {
        return;
    }

    // (a) and (b) The space folder cannot be searched: the question about `S/pero` fails.
    for (part, bits) in [("a", 0o000), ("b", 0o400)] {
        let case = Case::with_space();
        file(&case.s("pero/a.yaml"));
        let guard = mode(&case.space(), bits);
        let result = scan_space(&case.space());
        drop(guard);
        assert_scan_read(
            &format!("case 20 ({part}), the mode {bits:04o}"),
            result,
            &case.s("pero"),
            Some(ErrorKind::PermissionDenied),
        );
    }

    // (c) The space folder can be searched and not listed.
    let case = Case::with_space();
    file(&case.s("a/pero/a.yaml"));
    let guard = mode(&case.space(), 0o300);
    let result = scan_space(&case.space());
    drop(guard);
    assert_scan_read(
        "case 20 (c), the mode 0300",
        result,
        &case.space(),
        Some(ErrorKind::PermissionDenied),
    );

    // (d) The space folder is the one source, so it is not listed.
    let case = Case::with_space();
    file(&case.s("pero/a.yaml"));
    let guard = mode(&case.space(), 0o100);
    let result = scan_space(&case.space());
    drop(guard);
    let scan = scanned("case 20 (d), the mode 0100", result);
    assert_sources("case 20 (d)", &scan, &[case.space()]);
    assert_files("case 20 (d)", &scan, &[case.s("pero/a.yaml")]);
}

#[test]
fn case_21_a_source_that_cannot_be_read_is_a_fault_beside_the_sound_ones() {
    if !permissions_stop_this_user("21", "") {
        return;
    }

    let case = Case::with_space();
    file(&case.s("a/pero/x.yaml"));
    file(&case.s("b/pero/x.yaml"));
    file(&case.s("c/pero/x.yaml"));
    file(&case.s("c/pero/y.yaml"));
    file(&case.s("d/pero/x.yaml"));
    let guard_a = mode(&case.s("a"), 0o000);
    let guard_b = mode(&case.s("b/pero"), 0o000);
    let guard_c = mode(&case.s("c/pero"), 0o400);
    let result = scan_space(&case.space());
    drop(guard_c);
    drop(guard_b);
    drop(guard_a);

    let scan = scanned("case 21", result);
    // `a` is no source: the question about its `pero` failed. `b` and `c` are.
    assert_sources("case 21", &scan, &[case.s("b"), case.s("c"), case.s("d")]);
    assert_files("case 21", &scan, &[case.s("d/pero/x.yaml")]);
    assert_faults(
        "case 21",
        &scan,
        &[
            Fault::ReadOf(case.s("a/pero"), ErrorKind::PermissionDenied),
            Fault::ReadOf(case.s("b/pero"), ErrorKind::PermissionDenied),
            Fault::ReadOf(case.s("c/pero/x.yaml"), ErrorKind::PermissionDenied),
            Fault::ReadOf(case.s("c/pero/y.yaml"), ErrorKind::PermissionDenied),
        ],
    );
    for hidden in ["a/pero/x.yaml", "b/pero/x.yaml", "c/pero/x.yaml"] {
        assert!(
            scan.hides(&case.s(hidden)),
            "case 21: S/{hidden} is hidden by a fault"
        );
    }
    for seen in ["c/pero/z.yaml", "d/pero/x.yaml"] {
        assert!(
            !scan.hides(&case.s(seen)),
            "case 21: S/{seen} is not hidden by a fault"
        );
    }
}

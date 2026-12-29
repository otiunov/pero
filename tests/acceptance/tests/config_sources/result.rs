//! The result of a scan, `hides` and `same_as`: the cases 31 to 33.

use std::io::ErrorKind;

use pero_config::{SpaceScan, resolve_workdir, scan_space};

use crate::support::{
    Case, Fault, assert_bytes, assert_faults, assert_files, dir, file, file_with, link, record,
    remove_file, remove_folder,
};

#[test]
fn case_31_hides_is_true_at_and_below_the_path_of_a_fault() {
    // (a) Two faults: a folder with the name of a workflow file, and a link that leads
    // nowhere.
    let case = Case::with_space();
    link(&case.s("gone"), &case.at("nothing"));
    file(&case.s("a/pero/q.yaml"));
    dir(&case.s("a/pero/p.yaml"));

    let scan = case.scan("case 31 (a)");
    assert_faults(
        "case 31 (a)",
        &scan,
        &[
            Fault::NotAFile(case.s("a/pero/p.yaml")),
            Fault::Read(case.s("gone")),
        ],
    );

    for hidden in [
        case.s("gone"),
        case.s("gone/pero/x.yaml"),
        case.s("gone/"),
        case.s("a/pero/p.yaml"),
    ] {
        assert!(scan.hides(&hidden), "case 31 (a): hides({hidden:?})");
    }
    for seen in [
        case.s("gone-2/pero/x.yaml"),
        case.s("gon"),
        case.s("a/pero/p.yaml.bak"),
        case.s("a/pero/q.yaml"),
        case.s("a/pero"),
        case.s("a"),
        case.space(),
        String::new(),
        "/".to_owned(),
    ] {
        assert!(!scan.hides(&seen), "case 31 (a): hides({seen:?})");
    }

    // (b) A scan without a fault hides nothing.
    let case = Case::with_space();
    file(&case.s("pero/a.yaml"));
    let scan = case.scan("case 31 (b)");
    assert!(
        !scan.hides(&case.s("pero/a.yaml")),
        "case 31 (b): a scan without a fault hides nothing"
    );
}

/// `same_as` in both directions.
fn assert_same(what: &str, a: &SpaceScan, b: &SpaceScan) {
    assert!(a.same_as(b), "{what}: the first is the same as the second");
    assert!(b.same_as(a), "{what}: the second is the same as the first");
}

/// Not `same_as`, in both directions.
fn assert_not_same(what: &str, a: &SpaceScan, b: &SpaceScan) {
    assert!(
        !a.same_as(b),
        "{what}: the first is not the same as the second"
    );
    assert!(
        !b.same_as(a),
        "{what}: the second is not the same as the first"
    );
}

#[test]
fn case_32_same_as_compares_sources_files_stamps_and_faults() {
    // The steps follow one another in one case folder, and each scan is kept.
    let case = Case::with_space();
    file(&case.s("a/pero/x.yaml"));
    link(&case.s("gone"), &case.at("nothing"));

    // (1) Two scans of a folder in which nothing changed.
    let first = case.scan("case 32 (1)");
    let again = case.scan("case 32 (1), again");
    assert!(
        first.same_as(&first),
        "case 32 (1): a scan is the same as itself"
    );
    assert!(
        again.same_as(&again),
        "case 32 (1): a scan is the same as itself"
    );
    assert_same("case 32 (1)", &first, &again);
    assert_eq!(first.files(), again.files(), "case 32 (1): the files");
    assert_faults(
        "case 32 (1)",
        &first,
        &[Fault::ReadOf(case.s("gone"), ErrorKind::NotFound)],
    );

    // (2) Entries that are passed over change nothing.
    file(&case.s("a/pero/.hidden.yaml"));
    file(&case.s("a/pero/notes.txt"));
    file(&case.s("readme.md"));
    dir(&case.s("no-pero"));
    let second = case.scan("case 32 (2)");
    assert_same("case 32 (2)", &first, &second);

    // (3) The fault at `S/gone` gets another cause: the link leads in a circle.
    remove_file(&case.s("gone"));
    link(&case.s("gone"), &case.s("gone"));
    let third = case.scan("case 32 (3)");
    assert_faults("case 32 (3)", &third, &[Fault::Read(case.s("gone"))]);
    assert_same("case 32 (3)", &first, &third);

    // (4) A source more.
    dir(&case.s("b/pero"));
    let fourth = case.scan("case 32 (4)");
    assert_not_same("case 32 (4)", &first, &fourth);

    // (5) A file more.
    file(&case.s("b/pero/y.yaml"));
    let fifth = case.scan("case 32 (5)");
    assert_not_same("case 32 (5)", &fourth, &fifth);

    // (6) In the place of the file a folder: the fault `NotAFile`.
    remove_file(&case.s("b/pero/y.yaml"));
    dir(&case.s("b/pero/y.yaml"));
    let sixth = case.scan("case 32 (6)");
    assert_faults(
        "case 32 (6)",
        &sixth,
        &[
            Fault::NotAFile(case.s("b/pero/y.yaml")),
            Fault::Read(case.s("gone")),
        ],
    );

    // (7) In its place a link that leads nowhere: the fault `Read`, at the same path.
    remove_folder(&case.s("b/pero/y.yaml"));
    link(&case.s("b/pero/y.yaml"), &case.at("nothing"));
    let seventh = case.scan("case 32 (7)");
    assert_faults(
        "case 32 (7)",
        &seventh,
        &[
            Fault::Read(case.s("b/pero/y.yaml")),
            Fault::Read(case.s("gone")),
        ],
    );
    assert_not_same("case 32 (6) and (7)", &sixth, &seventh);

    // (8) A fault less.
    remove_file(&case.s("gone"));
    let eighth = case.scan("case 32 (8)");
    assert_not_same("case 32 (8)", &seventh, &eighth);
}

#[test]
fn case_33_nothing_on_the_disk_is_created_removed_or_changed() {
    let case = Case::with_space();
    file(&case.s("billing/pero/x.yaml"));
    file_with(&case.s("crm/pero/y.yml"), b"y");
    link(&case.s("gone"), &case.at("nothing"));
    dir(&case.at("apps/billing"));

    let before = record(case.t());

    let scan = case.scan("case 33");
    // The reads below must have something to read.
    assert_files(
        "case 33",
        &scan,
        &[case.s("billing/pero/x.yaml"), case.s("crm/pero/y.yml")],
    );
    assert_bytes("case 33, x.yaml", scan.files()[0].read(10), b"x");
    assert_bytes("case 33, y.yml", scan.files()[1].read(10), b"y");
    let _ = scan.hides(&case.s("gone/pero/a.yaml"));
    let _ = scan.same_as(&scan);
    let apps = [case.at("apps")];
    let _ = resolve_workdir(Some("billing"), &apps, None);
    let _ = resolve_workdir(Some("./x"), &apps, Some(&case.s("billing")));
    let _ = scan_space(&case.at("nope"));

    let after = record(case.t());
    assert_eq!(before, after, "case 33: the entries below <t>");
}

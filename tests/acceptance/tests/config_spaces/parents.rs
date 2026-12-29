//! Cases 58 to 61: the parent of a space is a space that has no parent itself, checked when
//! every file is read (H1 to H3, Q3, Z1).

use pero_config::ValueError;

use crate::support::{assert_value, case_folder, in_file, loaded, parent_of, space};

#[test]
fn case_58_a_parent_is_a_space_with_a_folder_or_with_a_file() {
    // (a) The parent has a folder and no file.
    let case = case_folder();
    case.space("dev", "parent = \"prod\"\n");
    case.folders(&["prod"]);
    let spaces = loaded("(a)", case.spaces(&[]));
    assert_eq!(parent_of(space(&spaces, "dev")), Some("prod"));
    assert_eq!(parent_of(space(&spaces, "prod")), None);

    // (b) The parent has a file and no folder: it is managed through the API.
    let case = case_folder();
    case.space("base", "managed_by = \"api\"\n");
    case.space("dev", "parent = \"base\"\n");
    let spaces = loaded("(b)", case.spaces(&[]));
    assert_eq!(parent_of(space(&spaces, "dev")), Some("base"));
    assert_eq!(parent_of(space(&spaces, "base")), None);
}

#[test]
fn case_59_a_parent_that_names_no_space_is_refused_at_its_place_in_the_file_of_the_child() {
    // (a) A name with two letters exchanged.
    let case = case_folder();
    case.folders(&["prod"]);
    case.space("dev", "managed_by = \"api\"\nparent = \"prdo\"\n");
    assert_value(
        "(a)",
        case.spaces(&[]),
        "parent",
        in_file(&case.sf("dev"), 2, 10),
        ValueError::UnknownSpace {
            value: "prdo".to_owned(),
        },
    );

    // (b) A folder that is ignored is no space.
    let case = case_folder();
    case.folders(&["Docs"]);
    case.space("dev", "parent = \"docs\"\n");
    assert_value(
        "(b)",
        case.spaces(&[]),
        "parent",
        in_file(&case.sf("dev"), 1, 10),
        ValueError::UnknownSpace {
            value: "docs".to_owned(),
        },
    );
}

/// `P(x)` of case 60: a space file that names the parent `x`.
fn p(x: &str) -> String {
    format!("parent = \"{x}\"\n")
}

#[test]
fn case_60_a_parent_cannot_have_a_parent_and_the_children_are_checked_by_name() {
    // (a) Three spaces in a row.
    let case = case_folder();
    case.space("a", p("b"));
    case.space("b", p("c"));
    case.space("c", "");
    assert_value(
        "(a)",
        case.spaces(&[]),
        "parent",
        in_file(&case.sf("a"), 1, 10),
        ValueError::ParentHasParent {
            value: "b".to_owned(),
            parent: "c".to_owned(),
        },
    );

    // (b) Two spaces that name each other.
    let case = case_folder();
    case.space("a", p("b"));
    case.space("b", p("a"));
    assert_value(
        "(b)",
        case.spaces(&[]),
        "parent",
        in_file(&case.sf("a"), 1, 10),
        ValueError::ParentHasParent {
            value: "b".to_owned(),
            parent: "a".to_owned(),
        },
    );

    // (c) Two children with a fault: the one whose name comes first is reported.
    let case = case_folder();
    case.space("a", p("nope"));
    case.space("b", p("c"));
    case.space("c", p("d"));
    case.space("d", "");
    assert_value(
        "(c), first",
        case.spaces(&[]),
        "parent",
        in_file(&case.sf("a"), 1, 10),
        ValueError::UnknownSpace {
            value: "nope".to_owned(),
        },
    );
    case.space("a", "");
    assert_value(
        "(c), second",
        case.spaces(&[]),
        "parent",
        in_file(&case.sf("b"), 1, 10),
        ValueError::ParentHasParent {
            value: "c".to_owned(),
            parent: "d".to_owned(),
        },
    );
}

#[test]
fn case_61_the_values_of_every_file_are_checked_before_the_parents() {
    let case = case_folder();
    case.space("a", "parent = \"nope\"\n");
    case.space("z", "managed_by = \"git\"\n");
    assert_value(
        "a parent that names no space, and a mode that is none",
        case.spaces(&[]),
        "managed_by",
        in_file(&case.sf("z"), 1, 14),
        ValueError::NotAManagementMode {
            value: "git".to_owned(),
        },
    );
}

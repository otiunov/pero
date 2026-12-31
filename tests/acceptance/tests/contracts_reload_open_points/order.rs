//! Cases 9 to 11: the order of `DaemonReloadResponse::new` (specification, O1 to O4, with
//! `OL`, `OE` and the long list of its section 6).
//!
//! Two of these cases are the only ones that catch a fault of the function (test cases, the
//! paragraph after case 11): case 9 for files compared as paths and for longer files first,
//! and case 11 for a sort that is not stable.

use pero_contracts::WorkflowName;
use pero_contracts::api::{DaemonReloadResponse, ReloadedFile};

use crate::support::{rej, removed};

/// `OL`: the eleven entries, in the order of its table.
fn ol() -> Vec<ReloadedFile> {
    vec![
        rej("team-eu", "/srv/pero/spaces/team-eu/main/pero/nightly.yaml"),
        rej("team", "/srv/pero/spaces/team/portal/pero/nightly.yaml"),
        rej("team", "/srv/pero/spaces/team/portal-eu/pero/report.yaml"),
        removed("team-eu", None, "beta", 6),
        rej("team", "/srv/pero/spaces/team/portal"),
        rej("team", "/srv/pero/spaces/team"),
        removed("team", None, "zeta", 9),
        rej("team", "/srv/pero/spaces/team/portal/pero"),
        rej("team-eu", "/srv/pero/spaces/team-eu"),
        removed("team", None, "alpha", 1),
        rej("team-eu", "/a.yaml"),
    ]
}

/// The entries of `OL` with these numbers of its table, which count from 1.
fn of_ol(numbers: [usize; 11]) -> Vec<ReloadedFile> {
    let list = ol();
    numbers
        .iter()
        .map(|number| list[number - 1].clone())
        .collect()
}

/// The space, the file and the workflow of an entry.
type Key<'a> = (&'a str, Option<&'a str>, Option<&'a str>);

/// The space, the file and the workflow of every entry of an answer.
fn keys(answer: &DaemonReloadResponse) -> Vec<Key<'_>> {
    answer
        .files
        .iter()
        .map(|file| {
            (
                file.space.as_str(),
                file.file.as_deref(),
                file.workflow.as_ref().map(WorkflowName::as_str),
            )
        })
        .collect()
}

/// The last nine entries of `OE`, which stand the same in the cases 9 and 10.
const OE_AFTER_THE_FIRST_TWO: [Key<'static>; 9] = [
    ("team", Some("/srv/pero/spaces/team"), None),
    ("team", Some("/srv/pero/spaces/team/portal"), None),
    (
        "team",
        Some("/srv/pero/spaces/team/portal-eu/pero/report.yaml"),
        None,
    ),
    ("team", Some("/srv/pero/spaces/team/portal/pero"), None),
    (
        "team",
        Some("/srv/pero/spaces/team/portal/pero/nightly.yaml"),
        None,
    ),
    ("team-eu", None, Some("beta")),
    ("team-eu", Some("/a.yaml"), None),
    ("team-eu", Some("/srv/pero/spaces/team-eu"), None),
    (
        "team-eu",
        Some("/srv/pero/spaces/team-eu/main/pero/nightly.yaml"),
        None,
    ),
];

#[test]
fn case_9_a_text_stands_before_a_longer_text_that_starts_with_it() {
    let given = ol();
    assert_eq!(given.len(), 11);

    let answer = DaemonReloadResponse::new(given);

    // The order `OE`: the space `team` before `team-eu`; an entry without a file before every
    // file of its space and after every entry of the space before; `portal` before
    // `portal-eu/…` before `portal/pero`; and a folder before what lies below it.
    let mut expected: Vec<Key<'_>> =
        vec![("team", None, Some("zeta")), ("team", None, Some("alpha"))];
    expected.extend(OE_AFTER_THE_FIRST_TWO);
    assert_eq!(keys(&answer), expected);

    // Every entry of `OL` is in the answer as it was given.
    assert_eq!(answer.files, of_ol([7, 10, 6, 5, 3, 8, 2, 4, 11, 9, 1]));
    assert_eq!(answer.files[0], removed("team", None, "zeta", 9));
    assert_eq!(answer.files[1], removed("team", None, "alpha", 1));
    assert_eq!(answer.files[7], removed("team-eu", None, "beta", 6));
}

#[test]
fn case_10_entries_of_one_space_without_a_file_keep_the_order_they_were_given_in() {
    let mut given = ol();
    given.reverse();
    assert_eq!(given[0], rej("team-eu", "/a.yaml"));

    let answer = DaemonReloadResponse::new(given);

    // The order of case 9 with its first two entries in the other order: nothing but the
    // space and the file is compared.
    let mut expected: Vec<Key<'_>> =
        vec![("team", None, Some("alpha")), ("team", None, Some("zeta"))];
    expected.extend(OE_AFTER_THE_FIRST_TWO);
    assert_eq!(keys(&answer), expected);

    assert_eq!(answer.files, of_ol([10, 7, 6, 5, 3, 8, 2, 4, 11, 9, 1]));
}

/// The workflows of the long list, in the order they are given in: `wMM` with `MM` equal to
/// `(i * 7) % 24` for `i` from 0 to 23, written out.
const LONG_WORKFLOWS: [&str; 24] = [
    "w00", "w07", "w14", "w21", "w04", "w11", "w18", "w01", "w08", "w15", "w22", "w05", "w12",
    "w19", "w02", "w09", "w16", "w23", "w06", "w13", "w20", "w03", "w10", "w17",
];

#[test]
fn case_11_a_long_list_keeps_the_order_of_its_entries_without_a_file() {
    // The long list: for `i` from 0 to 23 an entry with the file `/f/NN.yaml`, `NN` equal to
    // `23 - i`, and then an entry without a file, with the workflow `wMM` and the version
    // `i + 1`.
    let mut given = Vec::new();
    for i in 0..24u32 {
        given.push(rej("s", &format!("/f/{:02}.yaml", 23 - i)));
        given.push(removed("s", None, &format!("w{:02}", (i * 7) % 24), i + 1));
    }
    assert_eq!(given.len(), 48);
    assert_eq!(given[0], rej("s", "/f/23.yaml"));
    assert_eq!(given[1], removed("s", None, "w00", 1));
    assert_eq!(given[46], rej("s", "/f/00.yaml"));
    assert_eq!(given[47], removed("s", None, "w17", 24));

    let answer = DaemonReloadResponse::new(given);

    // First the 24 without a file, in the order they were given in, with the versions 1 to
    // 24; then the 24 with a file, `/f/00.yaml` to `/f/23.yaml` in rising order.
    let mut expected = Vec::new();
    for (workflow, version) in LONG_WORKFLOWS.iter().zip(1u32..) {
        expected.push(removed("s", None, workflow, version));
    }
    for number in 0..24u32 {
        expected.push(rej("s", &format!("/f/{number:02}.yaml")));
    }
    assert_eq!(expected.len(), 48);
    assert_eq!(answer.files.len(), 48);
    assert_eq!(answer.files, expected);

    assert!(answer.files[..24].iter().all(|file| file.file.is_none()));
    assert_eq!(answer.files[24].file.as_deref(), Some("/f/00.yaml"));
    assert_eq!(answer.files[47].file.as_deref(), Some("/f/23.yaml"));
}

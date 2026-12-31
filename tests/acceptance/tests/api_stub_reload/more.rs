//! Cases 58 to 60: three more actions on every row of the table (specification, FO4 and RL16;
//! 016, B39 for the order of the files, and B41).
//!
//! Case 58 is kind B case 202 of 016 and case 59 is kind B case 221 of 023; case 60 is the
//! same for the rows that neither names. For each row:
//!
//! 1. *The opposite order.* The row is run again, on a stub of its own, with every folder
//!    built backward; for a row that starts after another row, the folders of both. Each
//!    folder built backward equals the folder built forward, and every check of the row is
//!    made again.
//! 2. *A second reload*, by `carol` at `T2`, on that stub: exactly the `rejected` entries of
//!    the first answer, and the whole snapshot as before. This is one of the rules under which
//!    two answers of the stub are compared with each other (F2; 016, B41).
//! 3. *One to one*, for a row whose first answer has no `rejected` entry: the folder and the
//!    workflows of each space agree.
//!
//! Each case asserts the number of its rows and the list of the rows without a `rejected`
//! entry, so none passes by counting nothing.

use crate::seeds::Order;
use crate::support::{BOB, CAROL, files_of, hash, listed, path, root, space, t2, workflow};
use crate::table::{Begin, Ran, Row, Side, rejected_of, row_of, rows, run};
use crate::values::named_by;

/// Action 3 for one space: the folder has no unreadable path and is not marked as one that
/// cannot be read; `list(bob, space)` has as many workflows as the folder has files; and
/// every file is the accepted copy of the workflow that its text names, whose record has the
/// path of the file as `source_file` and its root as `source_root`.
fn one_to_one(what: &str, ran: &Ran, side: &Side) {
    let what = format!("{what}, one to one in {}", side.space);
    assert!(
        !side.plan.has_unreadable() && !side.plan.cannot_be_read,
        "{what}: an answer without a rejected entry, for a folder with something that cannot be read"
    );
    let files = side.plan.files();
    let names = listed(&what, &ran.started.list(BOB, side.space));
    assert_eq!(
        names.len(),
        files.len(),
        "{what}: as many workflows as files: {names:?}"
    );

    let after = ran.started.snapshot();
    let s = space(side.space);
    for (written, text) in files {
        let name = named_by(text);
        let w = workflow(name);
        let full = path(written);
        assert_eq!(
            after.workflow_yaml(&s, &w),
            Some(text),
            "{what}: the file {written} is the accepted copy of {name}"
        );
        let Some(record) = after.accepted_workflow(&s, &w) else {
            panic!("{what}: the workflow {name} of the file {written} has no record");
        };
        assert_eq!(record.hash, hash(text), "{what}: the hash of {name}");
        assert_eq!(
            record.source_root,
            Some(root(&full)),
            "{what}: the source_root of {name}"
        );
        assert_eq!(
            record.source_file,
            Some(full),
            "{what}: the source_file of {name}"
        );
    }
}

/// The three actions for one row. Returns whether the first answer had no `rejected` entry.
fn three_actions(all: &[Row], number: usize) -> bool {
    let row = row_of(all, number);
    let what = format!("{}, more actions", row.label());

    // 1. The folders of the row, and of the row that it starts after, built backward.
    let mut plans: Vec<&Side> = row.sides();
    if let Begin::After(earlier) = row.team.begin {
        plans.extend(row_of(all, earlier).sides());
    }
    for side in plans {
        assert!(
            side.plan.build(Order::Backward) == side.plan.build(Order::Forward),
            "{what}: a folder of {} built backward equals the folder built forward",
            side.space
        );
    }
    let ran = run(number, Order::Backward);

    // 2. A second reload, by `carol` at `T2`, with nothing changed in between.
    let before = ran.started.snapshot();
    ran.started.at(t2());
    let answer = row.reload(&ran.started, CAROL);
    let again = files_of(&format!("{what}, the second reload"), &answer);
    let rejected = rejected_of(&ran.files);
    assert!(
        again == rejected,
        "{what}: the second reload answers exactly the rejected entries of the first:\n  the second answer is {again:?}\n  the rejected entries of the first are {rejected:?}"
    );
    ran.started
        .assert_state(&format!("{what}, after the second reload"), &before);

    // 3. One to one, where the first answer has no `rejected` entry.
    let clean = rejected.is_empty();
    if clean {
        for side in row.sides() {
            one_to_one(&what, &ran, side);
        }
    }
    clean
}

/// The three actions for each of these rows; the rows whose first answer had no `rejected`
/// entry must be exactly `clean`.
fn more_actions(numbers: impl IntoIterator<Item = usize>, count: usize, clean: &[usize]) {
    let all = rows();
    let mut ran = 0;
    let mut without_rejected = Vec::new();
    for number in numbers {
        if three_actions(&all, number) {
            without_rejected.push(number);
        }
        ran += 1;
    }
    assert_eq!(ran, count, "the number of rows that the case ran");
    assert_eq!(
        without_rejected, clean,
        "the rows whose first answer has no rejected entry"
    );
}

#[test]
fn case_58_owed_202_the_opposite_order_a_second_reload_and_one_to_one_for_the_rows_of_016() {
    // The twelve rows that kind B case 202 names, and row 32, the last reload of kind B case
    // 204, for which 016, B41 says the same.
    more_actions(
        (1..=28).chain(30..=32),
        31,
        &[1, 2, 5, 10, 11, 13, 17, 21, 22, 25, 26, 27, 32],
    );
}

#[test]
fn case_59_owed_221_the_opposite_order_a_second_reload_and_one_to_one_for_the_rows_of_023() {
    // Every start of kind B case 218 and both reloads of kind B case 217. The two rows are the
    // second reload of case 217 and case 219.
    more_actions(33..=50, 18, &[46, 50]);
}

#[test]
fn case_60_the_opposite_order_a_second_reload_and_one_to_one_for_the_other_rows() {
    // Row 51 is kind B case 220, which case 221 leaves out.
    more_actions(std::iter::once(29).chain(51..=57), 8, &[54, 55, 57]);
}

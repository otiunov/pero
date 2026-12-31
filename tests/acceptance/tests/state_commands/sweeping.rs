//! Cases 36 to 42: the sweep (specification, section 8.6, CS1 to CS6; CO1, CO2; CC6; CK1 to
//! CK3, CK5; RS5; section 9).

use crate::support::{
    Out, Said, Tmp, assert_sweep, c, created, exists, is_empty_folder, is_file, is_folder, is_link,
    link, litter, log, no_log, not_owned, refused, remove, result, said, sweep, swept, write,
};

#[test]
fn case_36_the_sweep_of_a_new_value_removes_what_an_earlier_value_left() {
    let tmp = Tmp::new();
    let a = tmp.store();
    tmp.placed(&a, &c(0));
    tmp.placed(&a, &c(1));
    tmp.placed(&a, &c(2));
    match remove(&a, &c(2)) {
        Ok(true) => {}
        other => panic!("remove_command(c(2)) gave {other:?}"),
    }
    write(&format!("{}/.result.json.tmp", tmp.dir(&c(0))), b"half");
    write(&format!("{}/.output.log.tmp", tmp.dir(&c(0))), b"half");

    // The next daemon process: a new value, which owns nothing.
    let b = tmp.store();
    let swept_by_b = swept(&b);
    assert_sweep(&swept_by_b, 2, 0, 0, 0);
    assert!(swept_by_b.first_failure.is_none(), "{swept_by_b:?}");
    assert_eq!(tmp.seen().names(), ["data", "data/commands"]);
    assert!(is_empty_folder(&tmp.commands()));

    // The first value still owns its place, which is gone, until it removes it.
    match result(&a, &c(0)) {
        Ok(None) => {}
        other => panic!("command_result gave {other:?}"),
    }
    assert_eq!(refused(log(&a, &c(0), None, None)), no_log(tmp.log(&c(0))));
    match remove(&a, &c(0)) {
        Ok(false) => {}
        other => panic!("the first remove_command gave {other:?}"),
    }
    assert_eq!(refused(remove(&a, &c(0))), not_owned(&c(0)));

    let files = created(&b, &c(0));
    assert_eq!(files, tmp.files(&c(0)));
}

#[test]
fn case_37_a_sweep_leaves_the_places_of_its_own_value_and_removes_the_others() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    tmp.placed(&store, &c(1));
    tmp.filled(&c(2));
    write(&format!("{}/file.txt", tmp.parked(&c(3))), b"old");

    let before = tmp.seen();
    let sweep = swept(&store);
    assert_sweep(&sweep, 2, 2, 0, 0);
    assert!(sweep.first_failure.is_none(), "{sweep:?}");
    tmp.assert_gone(&before, &[&tmp.dir(&c(2)), &tmp.parked(&c(3))], "the sweep");

    for n in [0, 1] {
        match result(&store, &c(n)) {
            Ok(Some(_)) => {}
            other => panic!("command_result(c({n})) after the sweep gave {other:?}"),
        }
    }
}

#[test]
fn case_38_what_is_no_place_and_no_parked_folder_is_counted_and_left() {
    let tmp = Tmp::new();
    let out = Out::new();
    let commands = tmp.commands();
    let place = out.place(&c(5));

    write(&format!("{commands}/notes.txt"), b"notes");
    write(&format!("{commands}/not-an-id/file.txt"), b"keep");
    // A regular file with a place name, and a link with a place name.
    write(&tmp.dir(&c(4)), b"keep");
    link(&place, &tmp.dir(&c(5)));
    // A link and a regular file with a parked name.
    link(
        &place,
        &format!("{commands}/.2026-12-10T03-06-00Z_0000.removed"),
    );
    write(
        &format!("{commands}/.2026-12-10T03-07-00Z_0000.removed"),
        b"keep",
    );
    write(&format!("{commands}/.hidden/file.txt"), b"keep");
    write(&format!("{commands}/.x.tmp"), b"keep");
    // Two folders whose names have the shape of an id and are none.
    write(
        &format!("{commands}/2026-13-40T25-61-61Z_k7f2/file.txt"),
        b"keep",
    );
    write(
        &format!("{commands}/.2026-13-40T25-61-61Z_k7f2.removed/file.txt"),
        b"keep",
    );
    assert_eq!(
        tmp.parked(&c(6)),
        format!("{commands}/.2026-12-10T03-06-00Z_0000.removed")
    );
    assert!(is_file(&tmp.dir(&c(4))));
    assert!(is_link(&tmp.dir(&c(5))));
    assert!(is_link(&tmp.parked(&c(6))));
    assert!(is_file(&tmp.parked(&c(7))));

    let store = tmp.store();
    let before = tmp.seen();
    let outside = out.picture();
    let sweep = swept(&store);
    assert_sweep(&sweep, 0, 0, 10, 0);
    assert!(sweep.first_failure.is_none(), "{sweep:?}");
    tmp.assert_unchanged(&before, "the sweep");
    out.assert_unchanged(&outside);
}

#[test]
fn case_39_a_leftover_place_goes_with_everything_in_it_and_a_link_goes_as_a_link() {
    let tmp = Tmp::new();
    let out = Out::new();
    tmp.filled(&c(0));
    litter(&tmp.dir(&c(0)), &out, &c(0));

    let store = tmp.store();
    let outside = out.picture();
    let sweep = swept(&store);
    assert_sweep(&sweep, 1, 0, 0, 0);
    assert!(is_empty_folder(&tmp.commands()));
    out.assert_unchanged(&outside);
}

#[test]
fn case_40_a_without_commands_a_sweep_answers_zeros_and_makes_nothing() {
    let tmp = Tmp::new();
    write(&format!("{}/runs/keep.txt", tmp.root()), b"keep");
    let store = tmp.store();

    let before = tmp.seen();
    let sweep = swept(&store);
    assert_sweep(&sweep, 0, 0, 0, 0);
    assert!(sweep.first_failure.is_none(), "{sweep:?}");
    tmp.assert_unchanged(&before, "the sweep");
    assert!(!exists(&tmp.commands()), "commands was made");
}

#[test]
fn case_40_b_a_regular_file_at_commands_ends_the_sweep() {
    let tmp = Tmp::new();
    write(&format!("{}/runs/keep.txt", tmp.root()), b"keep");
    write(&tmp.commands(), b"keep");
    let store = tmp.store();

    let before = tmp.seen();
    assert_eq!(refused(sweep(&store)), Said::NotAFolder(tmp.commands()));
    tmp.assert_unchanged(&before, "the refused sweep");
}

#[test]
fn case_40_c_a_link_at_commands_ends_the_sweep_and_is_not_followed() {
    let tmp = Tmp::new();
    let out = Out::new();
    write(&format!("{}/runs/keep.txt", tmp.root()), b"keep");
    let target = out.commands();
    write(&format!("{target}/{}/file.txt", c(0)), b"keep");
    link(&target, &tmp.commands());
    let store = tmp.store();

    let before = tmp.seen();
    let outside = out.picture();
    assert_eq!(refused(sweep(&store)), Said::NotAFolder(tmp.commands()));
    tmp.assert_unchanged(&before, "the refused sweep");
    out.assert_unchanged(&outside);
}

#[test]
fn case_41_a_second_sweep_removes_nothing_and_a_swept_id_is_free() {
    let tmp = Tmp::new();
    tmp.filled(&c(0));
    tmp.filled(&c(1));
    let store = tmp.store();

    assert_sweep(&swept(&store), 2, 0, 0, 0);
    let second = swept(&store);
    assert_sweep(&second, 0, 0, 0, 0);
    assert!(second.first_failure.is_none(), "{second:?}");

    let files = created(&store, &c(0));
    assert_eq!(files, tmp.files(&c(0)));
    assert!(is_empty_folder(&tmp.dir(&c(0))));
}

#[test]
fn case_42_a_removal_that_fails_is_counted_and_the_sweep_goes_on() {
    let tmp = Tmp::new();
    tmp.filled(&c(0));
    write(&tmp.parked(&c(0)), b"keep");
    tmp.filled(&c(1));
    let store = tmp.store();

    let before = tmp.seen();
    let sweep = swept(&store);
    assert_sweep(&sweep, 1, 0, 1, 1);
    assert_eq!(
        sweep.first_failure.as_ref().map(said),
        Some(Said::NotAFolder(tmp.parked(&c(0))))
    );
    tmp.assert_gone(&before, &[&tmp.dir(&c(1))], "the sweep");
    assert!(is_folder(&tmp.dir(&c(0))));
    assert!(is_file(&tmp.result(&c(0))));
    assert!(is_file(&tmp.log(&c(0))));
    assert!(is_file(&tmp.parked(&c(0))));
}

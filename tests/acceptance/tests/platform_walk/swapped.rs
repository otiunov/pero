//! Cases 20 to 29: links that are replaced during the call (specification, H1 to H3, H6 to
//! H8, L1, L3, L4, L9, A1 to A3, T4 to T6).
//!
//! The nine cases 20 to 28 cannot fail for a correct walk: only names move, every move of a
//! link is a rename of a newly made link, a tree that a link has left is changed only after
//! the move, a paced swapper moves at most once during a call, and on macOS a swapper that is
//! not paced has a limit, so that a call sees nine moves at most (T5, as 036 has it). What
//! they catch is a matter of number. Each case names its two allowed answers, and `Changed`
//! where its row allows it (the cases 23 and 24); anything else fails the round at once.
//!
//! Case 29 has no reader. It holds the limit of the swapper: by built counts on both systems,
//! and by a swapper with a limit that is left without a returning call.
//!
//! The round, its floors, its ends, the lock by which the cases take turns and the lines that
//! a case writes are in `support::swap`.

use std::fs;

use pero_platform::{Platform, WalkError, open_walked, walk_path};

use crate::support::mounts::second_path;
use crate::support::swap::{
    Allowed, CALLS, Call, Limit, MOVES, MOVES_A_CALL, Pace, Plan, Side, Step, Verdict,
    moves_at_each_wait, relative_round, rounds,
};
use crate::support::{
    Folder, did_not_run, dir, file, file_of_the_mode, link, same_bytes, shown, whole,
};

/// The verdict for an error: `Changed` with the path as given is the one error that a row may
/// allow, and the support of the swap decides whether the case does. Every other error is not
/// allowed and is kept as a text.
fn refused(given: &str, error: WalkError) -> Verdict {
    match error {
        WalkError::Changed { path } if path == given => Verdict::Changed,
        other => Verdict::NotAllowed(format!("{other:?}")),
    }
}

/// The call of a reader that is `read(p)`, with the bytes of the two allowed answers.
fn read_call(path: String, first: &'static [u8], second: &'static [u8]) -> Call {
    Box::new(move || match open_walked(&path) {
        Ok(opened) => match whole(opened) {
            Ok(bytes) if bytes == first => Verdict::First,
            Ok(bytes) if bytes == second => Verdict::Second,
            Ok(bytes) => Verdict::NotAllowed(format!("Bytes({:?})", shown(&bytes))),
            Err(error) => {
                Verdict::NotAllowed(format!("an Ok whose file cannot be read: {error:?}"))
            }
        },
        Err(error) => refused(&path, error),
    })
}

/// A round whose swapper is not paced, with the floors of every case. On Linux that swapper
/// moves as fast as it can; on macOS it has the limit of [`MOVES_A_CALL`] as well.
fn not_paced(folder: Folder, name: String, first: Side, second: Side, call: Call) -> Plan {
    Plan {
        folder,
        name,
        first,
        second,
        pace: Pace::not_paced_on(Platform::current()),
        calls_floor: CALLS,
        moves_floor: MOVES,
        call,
    }
}

/// A round whose swapper is paced, with the floors of every case.
fn paced(folder: Folder, name: String, first: Side, second: Side, call: Call) -> Plan {
    Plan {
        folder,
        name,
        first,
        second,
        pace: Pace::Paced,
        calls_floor: CALLS,
        moves_floor: MOVES,
        call,
    }
}

/// “By rounds”: the texts of the two links of a round, the relative ones in the rounds 1, 3, 5
/// and so on and the absolute ones in the rounds 2, 4, 6 and so on.
fn by_rounds(number: u64, folder: &Folder, first: &str, second: &str) -> (String, String) {
    if relative_round(number) {
        (first.to_owned(), second.to_owned())
    } else {
        (folder.at(first), folder.at(second))
    }
}

#[test]
fn case_20_a_link_above_the_file_gives_one_file_with_its_own_values() {
    rounds(
        Allowed {
            case: 20,
            first: "the mode 0600, the size 2 and the bytes r1",
            second: "the mode 0644, the size 9 and the bytes r2-longer",
            changed: false,
        },
        |number| {
            let t = Folder::bare();
            file_of_the_mode(&t.at("r1/f"), b"r1", 0o600);
            file(&t.at("r2/f"), b"r2-longer");
            // The decoy: a file of the same name in the folder that holds the link.
            file(&t.at("f"), b"decoy");
            let (to_r1, to_r2) = by_rounds(number, &t, "r1", "r2");
            let name = t.at("cur");
            link(&name, &to_r1);

            let path = t.at("cur/f");
            let call: Call = Box::new(move || match open_walked(&path) {
                Ok(opened) => {
                    // The mode and the size first, and then every byte.
                    let (mode, size) = (opened.mode(), opened.size());
                    match whole(opened) {
                        Ok(bytes) => match (mode, size, bytes.as_slice()) {
                            (0o600, 2, b"r1") => Verdict::First,
                            (0o644, 9, b"r2-longer") => Verdict::Second,
                            _ => Verdict::NotAllowed(format!(
                                "an Ok with the mode {mode:04o}, the size {size} and the bytes \
                                 {:?}",
                                shown(&bytes)
                            )),
                        },
                        Err(error) => Verdict::NotAllowed(format!(
                            "an Ok whose file cannot be read: {error:?}"
                        )),
                    }
                }
                Err(error) => refused(&path, error),
            });
            not_paced(t, name, Side::link(&to_r1), Side::link(&to_r2), call)
        },
    );
}

#[test]
fn case_21_a_link_as_the_last_part_gives_one_of_its_two_files() {
    rounds(
        Allowed {
            case: 21,
            first: "Bytes(x)",
            second: "Bytes(y)",
            changed: false,
        },
        |number| {
            let t = Folder::bare();
            file(&t.at("x"), b"x");
            file(&t.at("y"), b"y");
            let (to_x, to_y) = by_rounds(number, &t, "x", "y");
            // The name is the last part of the path.
            let name = t.at("p");
            link(&name, &to_x);
            let call = read_call(name.clone(), b"x", b"y");
            not_paced(t, name, Side::link(&to_x), Side::link(&to_y), call)
        },
    );
}

/// The round of the cases 22, 23 and 24: the four files of case 22, and in each tree a link
/// `s` whose text leads back through the link that is replaced, to `a` in one tree and to `b`
/// in the other. `back` is that way back, up to and with the name of the link: `../cur`,
/// `../CUR`, or `<alt>/cur`. The name is `cur`, a link to `r1`, then one to `r2`, and the
/// reader calls `read(cur/s)`.
fn crossed_twice(folder: Folder, back: &str) -> Plan {
    file(&folder.at("r1/a"), b"r1a");
    file(&folder.at("r1/b"), b"r1b");
    file(&folder.at("r2/a"), b"r2a");
    file(&folder.at("r2/b"), b"r2b");
    link(&folder.at("r1/s"), &format!("{back}/a"));
    link(&folder.at("r2/s"), &format!("{back}/b"));
    let name = folder.at("cur");
    link(&name, "r1");
    let call = read_call(folder.at("cur/s"), b"r1a", b"r2b");
    not_paced(folder, name, Side::link("r1"), Side::link("r2"), call)
}

#[test]
fn case_22_a_path_that_crosses_the_link_twice_has_one_text_for_it() {
    rounds(
        Allowed {
            case: 22,
            first: "Bytes(r1a)",
            second: "Bytes(r2b)",
            changed: false,
        },
        |_| crossed_twice(Folder::bare(), "../cur"),
    );
}

/// Makes `file(<t>/casecheck, "x")` and asks `std::fs::symlink_metadata(<t>/CASECHECK)`:
/// whether the volume of the folder takes the two spellings for one name.
fn ignores_case(folder: &Folder) -> bool {
    file(&folder.at("casecheck"), b"x");
    fs::symlink_metadata(folder.at("CASECHECK")).is_ok()
}

#[test]
fn case_23_one_link_under_two_spellings_is_one_link() {
    // Asked once, in a folder of its own, before the first round.
    if !ignores_case(&Folder::bare()) {
        did_not_run(23, "the volume of the temporary folder tells case apart");
        return;
    }
    rounds(
        Allowed {
            case: 23,
            first: "Bytes(r1a)",
            second: "Bytes(r2b)",
            changed: true,
        },
        |number| {
            let t = Folder::bare();
            assert!(
                ignores_case(&t),
                "case 23, round {number}: the volume of the temporary folder {:?} tells case \
                 apart, and the folder that was asked before the first round did not",
                t.root()
            );
            // The second crossing spells the link otherwise.
            crossed_twice(t, "../CUR")
        },
    );
}

#[test]
fn case_24_one_link_under_two_paths_of_its_folder_is_one_link() {
    // Asked once, for a folder of its own, before the first round.
    if second_path(Folder::in_c().root()).is_none() {
        did_not_run(24, "no second path to the temporary folder");
        return;
    }
    rounds(
        Allowed {
            case: 24,
            first: "Bytes(r1a)",
            second: "Bytes(r2b)",
            changed: true,
        },
        |number| {
            let c = Folder::in_c();
            let Some(alt) = second_path(c.root()) else {
                panic!(
                    "case 24, round {number}: the temporary folder {:?} has no second path, and \
                     the folder that was asked before the first round had one",
                    c.root()
                );
            };
            // The second crossing reaches the link through another path of its folder.
            crossed_twice(c, &format!("{alt}/cur"))
        },
    );
}

#[test]
fn case_25_a_second_link_in_the_folder_of_the_name_is_not_taken_for_the_first() {
    rounds(
        Allowed {
            case: 25,
            first: "Bytes(sa)",
            second: "Bytes(sb)",
            changed: false,
        },
        |_| {
            let t = Folder::bare();
            file(&t.at("shared/a"), b"sa");
            file(&t.at("shared/b"), b"sb");
            link(&t.at("r1/s"), "../other/a");
            link(&t.at("r2/s"), "../other/b");
            // A second link in the folder of the name, which is never moved.
            link(&t.at("other"), "shared");
            let name = t.at("cur");
            link(&name, "r1");
            let call = read_call(t.at("cur/s"), b"sa", b"sb");
            not_paced(t, name, Side::link("r1"), Side::link("r2"), call)
        },
    );
}

#[test]
fn case_26_a_name_that_is_a_file_and_a_link_in_turn_gives_one_of_the_two_files() {
    rounds(
        Allowed {
            case: 26,
            first: "Bytes(file)",
            second: "Bytes(two)",
            changed: false,
        },
        |_| {
            let t = Folder::bare();
            file(&t.at("two"), b"two");
            // The name: a regular file with the bytes `file`, then a link to `two`.
            let name = t.at("p");
            file(&name, b"file");
            let call = read_call(name.clone(), b"file", b"two");
            paced(t, name, Side::file(b"file"), Side::link("two"), call)
        },
    );
}

#[test]
fn case_27_an_old_target_that_is_gone_at_once_is_walked_again() {
    rounds(
        Allowed {
            case: 27,
            first: "Bytes(r1)",
            second: "Bytes(r2)",
            changed: false,
        },
        |_| {
            let t = Folder::bare();
            file(&t.at("k/r1/f"), b"r1");
            file(&t.at("park/r2/f"), b"r2");
            let name = t.at("k/cur");
            link(&name, "r1");

            // A move to `r2` is three steps: the new tree comes, the link is replaced, and the
            // tree that the link has left is gone at once. A move to `r1` is the same with
            // the two numbers exchanged.
            let step = |from: &str, to: &str| Step {
                from: t.at(from),
                to: t.at(to),
            };
            let to_r1 = Side::with("r1", step("park/r1", "k/r1"), step("k/r2", "park/r2"));
            let to_r2 = Side::with("r2", step("park/r2", "k/r2"), step("k/r1", "park/r1"));
            let call = read_call(t.at("k/cur/f"), b"r1", b"r2");
            paced(t, name, to_r1, to_r2, call)
        },
    );
}

#[test]
fn case_28_walk_path_leads_into_the_old_target_or_into_the_new_one() {
    rounds(
        Allowed {
            case: 28,
            first: "an Ok with is_folder() whose path() is <c>/r1/app",
            second: "an Ok with is_folder() whose path() is <c>/r2/app",
            changed: false,
        },
        |number| {
            let t = Folder::bare();
            dir(&t.at("r1/app"));
            dir(&t.at("r2/app"));
            // The decoy: a folder of the same name in the folder that holds the link.
            dir(&t.at("app"));
            let (to_r1, to_r2) = by_rounds(number, &t, "r1", "r2");
            let name = t.at("cur");
            link(&name, &to_r1);

            let path = t.at("cur/app");
            let (in_r1, in_r2) = (t.c_at("r1/app"), t.c_at("r2/app"));
            let call: Call = Box::new(move || match walk_path(&path) {
                Ok(walked) if walked.is_folder() && same_bytes(walked.path(), &in_r1) => {
                    Verdict::First
                }
                Ok(walked) if walked.is_folder() && same_bytes(walked.path(), &in_r2) => {
                    Verdict::Second
                }
                Ok(walked) => Verdict::NotAllowed(format!("{walked:?}")),
                Err(error) => refused(&path, error),
            });
            not_paced(t, name, Side::link(&to_r1), Side::link(&to_r2), call)
        },
    );
}

#[test]
fn case_29_a_swapper_with_a_limit_makes_eight_moves_and_waits_for_a_call() {
    // Which swapper a case has whose swapper is not paced: the value is asked for both
    // systems, whichever runs the test.
    assert_eq!(Pace::not_paced_on(Platform::Linux), Pace::Free);
    assert_eq!(Pace::not_paced_on(Platform::Macos), Pace::Limited);

    // The limit, and the one move that was on its way when the call before returned, are
    // fewer than the sixteen holds that the walk makes of one link in one step (028, D18).
    // The target does not build with a limit that is not.
    assert_eq!(MOVES_A_CALL, 8);
    const { assert!(MOVES_A_CALL + 1 < 16) };

    // The rule, by built counts. No call has returned: eight moves, and then none.
    let mut limit = Limit::default();
    for made in 0..MOVES_A_CALL {
        assert!(
            limit.allows(0),
            "case 29: after {made} moves and no call the swapper may move"
        );
        limit.moved();
    }
    assert!(
        !limit.allows(0),
        "case 29: the ninth move while no call has returned"
    );
    assert!(!limit.allows(0), "case 29: asking again allows no move");
    // One call has returned: eight moves more, and then none.
    for made in 0..MOVES_A_CALL {
        assert!(
            limit.allows(1),
            "case 29: after {made} moves since one call returned the swapper may move"
        );
        limit.moved();
    }
    assert!(
        !limit.allows(1),
        "case 29: the ninth move since one call returned"
    );
    // Several calls have returned since the last move: the count starts again all the same,
    // and it starts again only when the count of calls is another.
    assert!(limit.allows(7));
    limit.moved();
    assert!(limit.allows(7));
    for _ in 1..MOVES_A_CALL {
        limit.moved();
    }
    assert!(!limit.allows(7));
    assert!(
        limit.allows(6),
        "case 29: another count of calls allows a move"
    );

    // The swapper itself, with a limit and without a reader: it has made exactly eight moves
    // when it waits for the first time, and exactly eight more at every wait that follows one
    // returned call. The same on both systems: the pace is given here and is not asked.
    let t = Folder::bare();
    file(&t.at("x"), b"x");
    file(&t.at("y"), b"y");
    let name = t.at("p");
    link(&name, "x");
    let noted = moves_at_each_wait(&name, "x", "y", 5);
    assert_eq!(
        noted,
        [8, 16, 24, 32, 40],
        "case 29: the moves of a swapper with a limit at each of its waits"
    );
}

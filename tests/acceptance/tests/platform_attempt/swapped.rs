//! Cases 20 to 26: the attempt while another thread replaces links (specification, H1 to H6,
//! C6, T4 to T7).
//!
//! A call of the reader is one attempt: a new `WalkAttempt`, the questions of the case, and
//! `holds`. The cases make the same scan of a text `s`: `walk(s)` must be a folder;
//! `entry(space, "pero")` must be a folder; `list(pero)`, every item `Ok`, the names sorted by
//! their bytes; `entry(pero, name)` must be a file for every name, whose `size` is taken; and
//! `holds()`. The answer is the text `name=size` for every name, joined with `,`.
//!
//! The verdict of a call (T6): when a question answered `AttemptError::OutOfDate`, or `holds`
//! was false, the call is out of date, whatever the attempt had answered before. Otherwise an
//! answer that the case lists is that answer, and everything else is not allowed, with its
//! text: another answer, a step that must be a file or a folder and is not, and any other
//! error of a question. The reader of `support/swap.rs` ends the round at the first answer
//! that is not allowed, and no case accepts an answer that its row does not name.
//!
//! The swappers, the rounds, the floors and the lines are in `support/swap.rs`. The cases 20
//! to 23, 25 and 26 have the swapper in bursts. Case 24 alone is paced, and every link of its
//! call is held.

use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;

use pero_platform::{AttemptError, WalkAttempt};

use crate::support::mounts::second_path;
use crate::support::swap::{Allowed, CALLS, Call, LONG_CALLS, Pace, Plan, Put, Said, rounds};
use crate::support::{
    FILL_LINKS, Folder, NO_SECOND_PATH, NUMBER_AGAIN, TELLS_CASE_APART, did_not_check, did_not_run,
    file_of_the_size, fill_name, gives_a_number_again, ignores_case, is_a_file, is_a_folder, link,
    make_the_fill,
};

// ---------------------------------------------------------------------------------------------
// The call
// ---------------------------------------------------------------------------------------------

/// Why the questions of a call ended before their answer.
enum Stop {
    /// A question answered `AttemptError::OutOfDate`.
    OutOfDate,
    /// A step was not what it must be, or a question gave another error: the text of it.
    Not(String),
}

/// The error of a question, as the end of the questions of a call.
fn stop(what: &str, error: AttemptError) -> Stop {
    match error {
        AttemptError::OutOfDate { .. } => Stop::OutOfDate,
        other => Stop::Not(format!("{what} gave the error {other:?}")),
    }
}

/// The attempt walks the fill below `b`: `walk(b/fill/f00)` to `walk(b/fill/f40)` in that
/// order, each of which must be a file.
fn walk_the_fill(attempt: &mut WalkAttempt, b: &str) -> Result<(), Stop> {
    for index in 0..FILL_LINKS {
        let path = format!("{b}/fill/{}", fill_name(index));
        let what = format!("the fill: walk({path:?})");
        let (_, found) = attempt.walk(&path).map_err(|error| stop(&what, error))?;
        if !is_a_file(&found) {
            return Err(Stop::Not(format!("{what} must be File and gave {found:?}")));
        }
    }
    Ok(())
}

/// The steps 1 to 4 of the scan of `s`, which give the answer of the attempt.
fn scan(attempt: &mut WalkAttempt, s: &str) -> Result<String, Stop> {
    let what = format!("walk({s:?})");
    let (space, found) = attempt.walk(s).map_err(|error| stop(&what, error))?;
    if !is_a_folder(&found) {
        return Err(Stop::Not(format!(
            "{what} must be Folder and gave {found:?}"
        )));
    }

    let what = "entry(space, \"pero\")";
    let (pero, found) = attempt
        .entry(&space, "pero".as_ref())
        .map_err(|error| stop(what, error))?;
    if !is_a_folder(&found) {
        return Err(Stop::Not(format!(
            "{what} must be Folder and gave {found:?}"
        )));
    }

    let what = "list(pero)";
    let listing = attempt.list(&pero).map_err(|error| stop(what, error))?;
    let mut names: Vec<OsString> = Vec::new();
    for item in listing {
        let item: Result<OsString, AttemptError> = item;
        names.push(item.map_err(|error| stop("an item of list(pero)", error))?);
    }
    names.sort_by(|one, other| one.as_bytes().cmp(other.as_bytes()));

    let mut answer = String::new();
    for name in &names {
        let what = format!("entry(pero, {name:?})");
        let (_, found) = attempt
            .entry(&pero, name)
            .map_err(|error| stop(&what, error))?;
        if !is_a_file(&found) {
            return Err(Stop::Not(format!("{what} must be File and gave {found:?}")));
        }
        if !answer.is_empty() {
            answer.push(',');
        }
        answer.push_str(&format!("{}={}", name.to_string_lossy(), found.size));
    }
    Ok(answer)
}

/// One call of the reader: one attempt from its `new` to its `holds`, and its verdict. With
/// `fill` the attempt walks the fill below that folder before the scan.
fn one_attempt(s: &str, fill: Option<&str>) -> Said {
    let mut attempt = WalkAttempt::new(10_000);
    let answer = match fill {
        Some(b) => walk_the_fill(&mut attempt, b).and_then(|()| scan(&mut attempt, s)),
        None => scan(&mut attempt, s),
    };
    // Step 5: the attempt is ended, whatever its questions gave.
    let held = attempt.holds();
    match answer {
        Err(Stop::OutOfDate) => Said::OutOfDate,
        _ if !held => Said::OutOfDate,
        Ok(answer) => Said::Answer(answer),
        Err(Stop::Not(text)) => Said::NotAllowed(format!("{text}, in an attempt that held")),
    }
}

/// The call of a case: the scan of `s`, behind the walk of the fill below `fill` where the
/// case has one.
fn call_of(s: String, fill: Option<String>) -> Call {
    Box::new(move || one_attempt(&s, fill.as_deref()))
}

// ---------------------------------------------------------------------------------------------
// The entries and the cycles
// ---------------------------------------------------------------------------------------------

/// The entries of a round of case 20.
fn entries_of_case_20(t: &Folder) {
    for (tree, size) in [("r1", 1), ("r2", 2)] {
        file_of_the_size(&t.at(&format!("{tree}/space/pero/a.yaml")), size);
        file_of_the_size(&t.at(&format!("{tree}/space/pero/b.yaml")), size);
    }
    link(&t.at("cur"), "r1");
}

/// The cycle of the cases 20, 22, 23 and 26: the one link `t/cur` there and back.
fn cycle_of_cur(t: &Folder) -> Vec<Put> {
    vec![Put::new(&t.at("cur"), "r2"), Put::new(&t.at("cur"), "r1")]
}

/// The entries of a round of case 21, which the cases 24 and 25 have too.
fn entries_of_case_21(t: &Folder) {
    for (tree, size) in [("oa", 1), ("ob", 2)] {
        file_of_the_size(&t.at(&format!("{tree}/space/pero/m.yaml")), size);
        link(
            &t.at(&format!("{tree}/space/pero/w.yaml")),
            &t.at("inner/w"),
        );
    }
    file_of_the_size(&t.at("ia/w"), 1);
    file_of_the_size(&t.at("ib/w"), 2);
    link(&t.at("outer"), "oa");
    link(&t.at("inner"), "ia");
}

/// The cycle of the cases 21, 24 and 25. The two links are together (oa, ia), (ob, ia),
/// (ob, ib), (ob, ia), and never (oa, ib).
fn cycle_of_case_21(t: &Folder) -> Vec<Put> {
    vec![
        Put::new(&t.at("outer"), "ob"),
        Put::new(&t.at("inner"), "ib"),
        Put::new(&t.at("inner"), "ia"),
        Put::new(&t.at("outer"), "oa"),
    ]
}

/// The entries of a round of case 22, which the cases 23 and 26 have with another text of the
/// link `y.yaml`: `second` is the second way to the link `t/cur`, `<t>/CUR` or `<t2>/cur`.
fn entries_of_case_22(t: &Folder, second: &str) {
    for (tree, size) in [("r1", 1), ("r2", 2)] {
        file_of_the_size(&t.at(&format!("{tree}/v")), size);
        link(&t.at(&format!("{tree}/space/pero/x.yaml")), &t.at("cur/v"));
        link(
            &t.at(&format!("{tree}/space/pero/y.yaml")),
            &format!("{second}/v"),
        );
    }
    link(&t.at("cur"), "r1");
}

/// `<t2>/cur` of a round: the link `t/cur` below the second path of the folder `t`.
fn cur_by_the_second_path(case: u32, t: &Folder) -> String {
    let Some(t2) = second_path(t.c()) else {
        panic!(
            "case {case}: the temporary folder {:?} has no second path, and the folder of the \
             first round had one",
            t.root()
        );
    };
    format!("{t2}/cur")
}

// ---------------------------------------------------------------------------------------------
// What the cases allow
// ---------------------------------------------------------------------------------------------

/// The listed answers of the cases 21, 24 and 25, in the order of the row.
const ANSWERS_OF_CASE_21: &[&str] = &[
    "m.yaml=1,w.yaml=1",
    "m.yaml=2,w.yaml=1",
    "m.yaml=2,w.yaml=2",
];

/// The mix of the cases 21, 24 and 25: the outer link of the first state with the inner link
/// of the third.
const MIX_OF_CASE_21: &[&str] = &["m.yaml=1,w.yaml=2"];

/// The listed answers of the cases 22, 23 and 26, in the order of the row.
const ANSWERS_OF_CASE_22: &[&str] = &["x.yaml=1,y.yaml=1", "x.yaml=2,y.yaml=2"];

/// The two mixes of the cases 22, 23 and 26: the one link read as two.
const MIXES_OF_CASE_22: &[&str] = &["x.yaml=1,y.yaml=2", "x.yaml=2,y.yaml=1"];

// ---------------------------------------------------------------------------------------------
// The cases
// ---------------------------------------------------------------------------------------------

#[test]
fn case_20_one_link_above_a_tree() {
    let allowed = Allowed {
        case: 20,
        answers: &["a.yaml=1,b.yaml=1", "a.yaml=2,b.yaml=2"],
        mixes: &[],
        mix_counts: false,
        to_see: 2,
        twice_out_of_date: true,
    };
    rounds(allowed, |_| {
        let t = Folder::bare();
        entries_of_case_20(&t);
        Plan {
            cycle: cycle_of_cur(&t),
            pace: Pace::Bursts,
            calls_floor: CALLS,
            call: call_of(t.at("cur/space"), None),
            folder: t,
        }
    });
}

/// A round of the layout of case 21: its entries and its cycle, with the pace and the floor
/// of the case, and with the fill where the case has one.
fn round_of_case_21(t: Folder, pace: Pace, calls_floor: u64, fill: bool) -> Plan {
    entries_of_case_21(&t);
    if fill {
        make_the_fill(t.root());
    }
    Plan {
        cycle: cycle_of_case_21(&t),
        pace,
        calls_floor,
        call: call_of(t.at("outer/space"), fill.then(|| t.root().to_owned())),
        folder: t,
    }
}

#[test]
fn case_21_two_links_that_each_go_there_and_back() {
    let allowed = Allowed {
        case: 21,
        answers: ANSWERS_OF_CASE_21,
        mixes: MIX_OF_CASE_21,
        mix_counts: false,
        to_see: 2,
        twice_out_of_date: true,
    };
    rounds(allowed, |_| {
        round_of_case_21(Folder::bare(), Pace::Bursts, CALLS, false)
    });
}

#[test]
fn case_22_one_link_under_two_spellings_replaced() {
    // Asked for the folder of the first round, which is then the folder of that round.
    let the_first = Folder::bare();
    if !ignores_case(&the_first) {
        did_not_run(22, TELLS_CASE_APART);
        return;
    }
    let mut the_first = Some(the_first);
    let allowed = Allowed {
        case: 22,
        answers: ANSWERS_OF_CASE_22,
        mixes: MIXES_OF_CASE_22,
        mix_counts: false,
        to_see: 2,
        twice_out_of_date: true,
    };
    rounds(allowed, |_| {
        let t = the_first.take().unwrap_or_else(Folder::bare);
        entries_of_case_22(&t, &t.at("CUR"));
        Plan {
            cycle: cycle_of_cur(&t),
            pace: Pace::Bursts,
            calls_floor: CALLS,
            call: call_of(t.at("cur/space"), None),
            folder: t,
        }
    });
}

/// A round of the layout of case 23: the entries of case 22 with the second path of the
/// folder in the link of `y.yaml`, with the floor of the case, and with the fill where the
/// case has one.
fn round_of_case_23(case: u32, t: Folder, calls_floor: u64, fill: bool) -> Plan {
    entries_of_case_22(&t, &cur_by_the_second_path(case, &t));
    if fill {
        make_the_fill(t.root());
    }
    Plan {
        cycle: cycle_of_cur(&t),
        pace: Pace::Bursts,
        calls_floor,
        call: call_of(t.at("cur/space"), fill.then(|| t.root().to_owned())),
        folder: t,
    }
}

#[test]
fn case_23_one_link_under_a_second_path_replaced() {
    // Asked for the folder `t` of the first round.
    let the_first = Folder::bare();
    if second_path(the_first.c()).is_none() {
        did_not_run(23, NO_SECOND_PATH);
        return;
    }
    let mut the_first = Some(the_first);
    let allowed = Allowed {
        case: 23,
        answers: ANSWERS_OF_CASE_22,
        mixes: MIXES_OF_CASE_22,
        mix_counts: false,
        to_see: 2,
        twice_out_of_date: true,
    };
    rounds(allowed, |_| {
        let t = the_first.take().unwrap_or_else(Folder::bare);
        round_of_case_23(23, t, CALLS, false)
    });
}

#[test]
fn case_24_one_move_costs_at_most_one_attempt() {
    let allowed = Allowed {
        case: 24,
        answers: ANSWERS_OF_CASE_21,
        mixes: MIX_OF_CASE_21,
        mix_counts: false,
        to_see: 2,
        // Every link of the call is held, so a move is felt at one moment, and the call after
        // one that was out of date is made while the swapper rests.
        twice_out_of_date: false,
    };
    rounds(allowed, |_| {
        round_of_case_21(Folder::bare(), Pace::Paced, CALLS, false)
    });
}

#[test]
fn case_25_two_links_that_each_go_there_and_back_after_the_fortieth_link() {
    // Asked before the first round, in a folder of its own in the folder of that round.
    let the_first = Folder::bare();
    let again = gives_a_number_again(&the_first.at("number-again"));
    if again {
        did_not_check(25, NUMBER_AGAIN);
    }
    let mut the_first = Some(the_first);
    let allowed = Allowed {
        case: 25,
        answers: ANSWERS_OF_CASE_21,
        mixes: MIX_OF_CASE_21,
        // Where a number comes back the mix is a fourth allowed answer, and its count is
        // written. A count of 0 there does not say that the limit is empty.
        mix_counts: again,
        to_see: 2,
        twice_out_of_date: true,
    };
    rounds(allowed, |_| {
        let t = the_first.take().unwrap_or_else(Folder::bare);
        round_of_case_21(t, Pace::Bursts, LONG_CALLS, true)
    });
}

#[test]
fn case_26_one_link_under_a_second_path_replaced_after_the_fortieth_link() {
    // Asked for the folder `t` of the first round.
    let the_first = Folder::bare();
    if second_path(the_first.c()).is_none() {
        did_not_run(26, NO_SECOND_PATH);
        return;
    }
    // Asked before the first round, in a folder of its own in the folder of that round.
    let again = gives_a_number_again(&the_first.at("number-again"));
    if again {
        did_not_check(26, NUMBER_AGAIN);
    }
    let mut the_first = Some(the_first);
    let allowed = Allowed {
        case: 26,
        answers: ANSWERS_OF_CASE_22,
        mixes: MIXES_OF_CASE_22,
        // Where a number comes back the two mixes together are a third allowed answer, and
        // their count is written. A count of 0 there does not say that the limit is empty.
        mix_counts: again,
        to_see: 2,
        twice_out_of_date: true,
    };
    rounds(allowed, |_| {
        let t = the_first.take().unwrap_or_else(Folder::bare);
        round_of_case_23(26, t, LONG_CALLS, true)
    });
}

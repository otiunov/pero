//! Cases 20 to 23 and 30 to 38: a path that changes while it is read (specification, G1 to
//! G5, X5 to X8, X12, D1, D5, D16, D18, T4 to T6).
//!
//! These thirteen cases cannot fail for a correct `pero-config`: only names move, every move
//! is a rename, a paced swapper moves at most once during a call, and a read that follows no
//! link through the system and has one text for one link has no third answer. What they catch
//! is a matter of number (T6): a faulty read fails them now and then, and by an answer that
//! the failure names. Such a failure is never flaky and is never run again.
//!
//! The round, its floors, its ends, the lock by which the cases take turns and the lines that
//! a case writes are in `support::swap`. Each test here makes the entries of one round and
//! says what the name is, what its two entries are, what the reader calls and which two
//! answers are allowed. Every round has a temporary folder of its own.

use pero_config::{SecretsError, WorkflowFile, WorkflowFileError};

use crate::support::swap::{Call, Entry, Plan, Side, Verdict, rounds};
use crate::support::{
    Bytes, FOUR, Fetched, Folder, GOOD, ONE, THREE, TWO, WIDE, dir, exposed, fetch_of, file, hard,
    is_bytes, is_not_a_file, is_open_to_others, is_value, is_wnot_a_file, kept, link, note_on,
    pipe, scan, short,
};

/// The floor of calls of a round.
const CALLS: u64 = 20_000;

/// The floor of calls of a round of the cases 31 and 36, whose decoy is a folder.
const CALLS_WITH_A_DECOY: u64 = 50_000;

/// The floor of moves of a round whose swapper is not paced and moves symbolic links.
const MOVES: u64 = 3_000;

/// The floor of moves of a round whose swapper is paced or moves hard links.
const FEWER_MOVES: u64 = 1_000;

/// The reader of a secrets case: `fetch(prod, [A])` with one provider for the whole round.
/// An answer that is neither the first nor the second allowed one is kept as a text, with the
/// values exposed: every value of a test is plainly made up. The text says so when the answer
/// is the error of X8.
fn fetching(
    folder: &Folder,
    first: impl Fn(&Fetched) -> bool + Send + 'static,
    second: impl Fn(&Fetched) -> bool + Send + 'static,
) -> Call {
    let provider = folder.provider();
    Box::new(move || {
        let answer = fetch_of(&provider, "prod", &["A"]);
        if first(&answer) {
            Verdict::First
        } else if second(&answer) {
            Verdict::Second
        } else {
            let note = match &answer {
                Err(SecretsError::Read { source, .. }) => note_on(source),
                _ => "",
            };
            Verdict::NotAllowed(format!("{:?}{note}", exposed(&answer)))
        }
    })
}

/// The reader of a workflow case: `read(100)` of one kept `WorkflowFile` for the whole round.
fn reading(
    file: WorkflowFile,
    first: impl Fn(&Bytes) -> bool + Send + 'static,
    second: impl Fn(&Bytes) -> bool + Send + 'static,
) -> Call {
    Box::new(move || {
        let answer = file.read(100);
        if first(&answer) {
            Verdict::First
        } else if second(&answer) {
            Verdict::Second
        } else {
            let note = match &answer {
                Err(WorkflowFileError::Read { source, .. }) => note_on(source),
                _ => "",
            };
            Verdict::NotAllowed(format!("{}{note}", short(&answer)))
        }
    })
}

/// Whether a round has relative link texts: the rounds 1, 3, 5 and so on. The rounds 2, 4, 6
/// and so on have absolute ones.
fn relative(round: u64) -> bool {
    round % 2 == 1
}

/// A move of the cases 32 and 37 to the folder `to`, away from the folder `from`: the folder
/// `to` comes out of `park`, the link is replaced, and the folder that the link has left goes
/// into `park` at once. `home` is the folder that holds the two.
fn gone(home: &str, park: &str, to: &str, from: &str) -> Side {
    Side::with(
        Entry::Link(to.to_owned()),
        (format!("{park}/{to}"), format!("{home}/{to}")),
        (format!("{home}/{from}"), format!("{park}/{from}")),
    )
}

// ---------------------------------------------------------------------------------------------
// A path that crosses the replaced link two times
// ---------------------------------------------------------------------------------------------

#[test]
fn case_20_a_secrets_path_that_crosses_the_replaced_link_twice_names_no_third_file() {
    rounds(
        20,
        [
            "the value made-up-one of r1/a.env",
            "the value made-up-two of r2/b.env",
        ],
        |round| {
            let case = Folder::case();
            file(&case.at("k/r1/a.env"), ONE.as_bytes(), 0o600);
            file(&case.at("k/r2/b.env"), TWO.as_bytes(), 0o600);
            // The two files that the path names at no moment.
            file(&case.at("k/r1/b.env"), THREE.as_bytes(), 0o600);
            file(&case.at("k/r2/a.env"), FOUR.as_bytes(), 0o600);
            // The path crosses the link `cur` two times: once by itself, and once more through
            // the text of the link `prod.env`.
            let (cur_1, cur_2, to_a, to_b) = if relative(round) {
                (
                    "r1".to_owned(),
                    "r2".to_owned(),
                    "../cur/a.env".to_owned(),
                    "../cur/b.env".to_owned(),
                )
            } else {
                (
                    case.at("k/r1"),
                    case.at("k/r2"),
                    case.at("k/cur/a.env"),
                    case.at("k/cur/b.env"),
                )
            };
            link(&case.at("k/r1/prod.env"), &to_a);
            link(&case.at("k/r2/prod.env"), &to_b);
            case.named("prod", &case.at("k/cur/prod.env"));

            let name = case.at("k/cur");
            link(&name, &cur_1);
            Plan {
                call: fetching(
                    &case,
                    |answer| is_value(answer, "made-up-one"),
                    |answer| is_value(answer, "made-up-two"),
                ),
                folder: case,
                name,
                first: Side::of(Entry::Link(cur_1)),
                second: Side::of(Entry::Link(cur_2)),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_21_a_workflow_path_that_crosses_the_replaced_link_twice_names_no_third_file() {
    rounds(
        21,
        ["the bytes one of r1/files/a", "the bytes two of r2/files/b"],
        |round| {
            let t = Folder::bare();
            file(&t.at("r1/files/a"), b"one", 0o644);
            file(&t.at("r2/files/b"), b"two", 0o644);
            // The two files that the path names at no moment.
            file(&t.at("r1/files/b"), b"three", 0o644);
            file(&t.at("r2/files/a"), b"four", 0o644);
            let (cur_1, cur_2, to_a, to_b) = if relative(round) {
                (
                    "r1".to_owned(),
                    "r2".to_owned(),
                    "../../../../cur/files/a".to_owned(),
                    "../../../../cur/files/b".to_owned(),
                )
            } else {
                (
                    t.at("r1"),
                    t.at("r2"),
                    t.at("cur/files/a"),
                    t.at("cur/files/b"),
                )
            };
            link(&t.at("r1/space/src/pero/a.yaml"), &to_a);
            link(&t.at("r2/space/src/pero/a.yaml"), &to_b);
            let name = t.at("cur");
            link(&name, &cur_1);

            // The scan is made before the swapper starts.
            let a = kept(
                &scan(&t.at("cur/space")),
                &t.at("cur/space/src/pero/a.yaml"),
            );
            Plan {
                call: reading(
                    a,
                    |answer| is_bytes(answer, b"one"),
                    |answer| is_bytes(answer, b"two"),
                ),
                folder: t,
                name,
                first: Side::of(Entry::Link(cur_1)),
                second: Side::of(Entry::Link(cur_2)),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

// ---------------------------------------------------------------------------------------------
// A file and a symbolic link in turn
// ---------------------------------------------------------------------------------------------

#[test]
fn case_22_a_secrets_file_and_a_link_in_turn_are_read_as_one_of_the_two() {
    rounds(
        22,
        [
            "the value made-up-good of the file good.env itself",
            "OpenToOthers with the mode 0644 of wide.env behind the link",
        ],
        |_| {
            let case = Folder::case();
            file(&case.at("k/good.env"), GOOD.as_bytes(), 0o600);
            file(&case.at("k/wide.env"), WIDE.as_bytes(), 0o644);
            let name = case.at("k/p.env");
            case.named("prod", &name);
            // The name is the file `good.env` itself, by a hard link, and then a symbolic link
            // with the text `wide.env`: a walk that found a file can meet a link at the look
            // or at the open, and a walk that found a link can meet a file.
            let good = case.at("k/good.env");
            hard(&name, &good);
            let p = name.clone();
            Plan {
                call: fetching(
                    &case,
                    |answer| is_value(answer, "made-up-good"),
                    move |answer| is_open_to_others(answer, "prod", &p, 0o644),
                ),
                folder: case,
                name,
                first: Side::of(Entry::Hard(good)),
                second: Side::of(Entry::Link("wide.env".to_owned())),
                paced: true,
                calls_floor: CALLS,
                moves_floor: FEWER_MOVES,
            }
        },
    );
}

#[test]
fn case_23_a_workflow_file_and_a_link_in_turn_are_read_as_one_of_the_two() {
    rounds(
        23,
        [
            "the bytes one of the file itself",
            "the bytes two of the file behind the link",
        ],
        |_| {
            let t = Folder::bare();
            let (one, two) = (t.at("files/one"), t.at("files/two"));
            file(&one, b"one", 0o644);
            file(&two, b"two", 0o644);
            let name = t.at("space/src/pero/a.yaml");
            hard(&name, &one);
            let a = kept(&scan(&t.at("space")), &name);
            Plan {
                call: reading(
                    a,
                    |answer| is_bytes(answer, b"one"),
                    |answer| is_bytes(answer, b"two"),
                ),
                folder: t,
                name,
                first: Side::of(Entry::Hard(one)),
                second: Side::of(Entry::Link(two)),
                paced: true,
                calls_floor: CALLS,
                moves_floor: FEWER_MOVES,
            }
        },
    );
}

// ---------------------------------------------------------------------------------------------
// The secrets read
// ---------------------------------------------------------------------------------------------

#[test]
fn case_30_a_secrets_link_that_is_replaced_gives_the_bytes_and_the_mode_of_one_file() {
    rounds(
        30,
        [
            "the value made-up-good of good.env",
            "OpenToOthers with the mode 0644 of wide.env",
        ],
        |_| {
            let case = Folder::case();
            file(&case.at("k/good.env"), GOOD.as_bytes(), 0o600);
            file(&case.at("k/wide.env"), WIDE.as_bytes(), 0o644);
            let name = case.at("k/p.env");
            case.named("prod", &name);
            link(&name, "good.env");
            let p = name.clone();
            Plan {
                call: fetching(
                    &case,
                    |answer| is_value(answer, "made-up-good"),
                    move |answer| is_open_to_others(answer, "prod", &p, 0o644),
                ),
                folder: case,
                name,
                first: Side::of(Entry::Link("good.env".to_owned())),
                second: Side::of(Entry::Link("wide.env".to_owned())),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_31_a_link_above_a_secrets_file_that_is_replaced_never_leads_to_the_decoy() {
    rounds(
        31,
        [
            "the value made-up-one of r1/prod.env",
            "the value made-up-two of r2/prod.env",
        ],
        |round| {
            let case = Folder::case();
            file(&case.at("k/r1/prod.env"), ONE.as_bytes(), 0o600);
            file(&case.at("k/r2/prod.env"), TWO.as_bytes(), 0o600);
            // The decoy: a folder of the name of the file, in the folder that holds the link.
            dir(&case.at("k/prod.env"));
            case.named("prod", &case.at("k/cur/prod.env"));
            let (cur_1, cur_2) = if relative(round) {
                ("r1".to_owned(), "r2".to_owned())
            } else {
                (case.at("k/r1"), case.at("k/r2"))
            };
            let name = case.at("k/cur");
            link(&name, &cur_1);
            Plan {
                call: fetching(
                    &case,
                    |answer| is_value(answer, "made-up-one"),
                    |answer| is_value(answer, "made-up-two"),
                ),
                folder: case,
                name,
                first: Side::of(Entry::Link(cur_1)),
                second: Side::of(Entry::Link(cur_2)),
                paced: false,
                calls_floor: CALLS_WITH_A_DECOY,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_32_a_secrets_folder_that_is_moved_away_at_once_is_never_missing() {
    rounds(
        32,
        [
            "the value made-up-one of r1/prod.env",
            "the value made-up-two of r2/prod.env",
        ],
        |_| {
            let case = Folder::case();
            file(&case.at("k/r1/prod.env"), ONE.as_bytes(), 0o600);
            file(&case.at("park/r2/prod.env"), TWO.as_bytes(), 0o600);
            case.named("prod", &case.at("k/cur/prod.env"));
            let name = case.at("k/cur");
            link(&name, "r1");
            // A move is three steps, so the folder that the link has left is gone at once.
            let (home, park) = (case.at("k"), case.at("park"));
            Plan {
                call: fetching(
                    &case,
                    |answer| is_value(answer, "made-up-one"),
                    |answer| is_value(answer, "made-up-two"),
                ),
                folder: case,
                name,
                first: gone(&home, &park, "r1", "r2"),
                second: gone(&home, &park, "r2", "r1"),
                paced: true,
                calls_floor: CALLS,
                moves_floor: FEWER_MOVES,
            }
        },
    );
}

#[test]
fn case_33_a_secrets_name_that_is_two_files_in_turn_gives_the_bytes_and_the_mode_of_one() {
    rounds(
        33,
        [
            "the value made-up-good of good.env",
            "OpenToOthers with the mode 0644 of wide.env",
        ],
        |_| {
            let case = Folder::case();
            let (good, wide) = (case.at("k/good.env"), case.at("k/wide.env"));
            file(&good, GOOD.as_bytes(), 0o600);
            file(&wide, WIDE.as_bytes(), 0o644);
            let name = case.at("k/p.env");
            case.named("prod", &name);
            // By hard links: the name is the file itself, and no link is on the path below
            // the temporary folder.
            hard(&name, &good);
            let p = name.clone();
            Plan {
                call: fetching(
                    &case,
                    |answer| is_value(answer, "made-up-good"),
                    move |answer| is_open_to_others(answer, "prod", &p, 0o644),
                ),
                folder: case,
                name,
                first: Side::of(Entry::Hard(good)),
                second: Side::of(Entry::Hard(wide)),
                paced: false,
                calls_floor: CALLS,
                moves_floor: FEWER_MOVES,
            }
        },
    );
}

#[test]
fn case_34_a_secrets_name_that_is_a_file_and_a_named_pipe_in_turn_never_holds_the_call() {
    rounds(
        34,
        [
            "the value made-up-good of good.env",
            "NotAFile for the named pipe",
        ],
        |_| {
            let case = Folder::case();
            let (good, q) = (case.at("k/good.env"), case.at("k/q"));
            file(&good, GOOD.as_bytes(), 0o600);
            // Nothing ever opens `q` for writing: a call that waited in the open of the pipe
            // would never return, and the watchdog would end the case.
            pipe(&q);
            let name = case.at("k/p.env");
            case.named("prod", &name);
            hard(&name, &good);
            let p = name.clone();
            Plan {
                call: fetching(
                    &case,
                    |answer| is_value(answer, "made-up-good"),
                    move |answer| is_not_a_file(answer, "prod", &p),
                ),
                folder: case,
                name,
                first: Side::of(Entry::Hard(good)),
                second: Side::of(Entry::Hard(q)),
                paced: false,
                calls_floor: CALLS,
                moves_floor: FEWER_MOVES,
            }
        },
    );
}

// ---------------------------------------------------------------------------------------------
// The read of a workflow file
// ---------------------------------------------------------------------------------------------

#[test]
fn case_35_a_workflow_link_that_is_replaced_gives_one_of_the_two_files() {
    rounds(
        35,
        ["the bytes one of files/one", "the bytes two of files/two"],
        |_| {
            let t = Folder::bare();
            let (one, two) = (t.at("files/one"), t.at("files/two"));
            file(&one, b"one", 0o644);
            file(&two, b"two", 0o644);
            let name = t.at("space/src/pero/a.yaml");
            link(&name, &one);
            let a = kept(&scan(&t.at("space")), &name);
            Plan {
                call: reading(
                    a,
                    |answer| is_bytes(answer, b"one"),
                    |answer| is_bytes(answer, b"two"),
                ),
                folder: t,
                name,
                first: Side::of(Entry::Link(one)),
                second: Side::of(Entry::Link(two)),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_36_a_link_above_a_workflow_file_that_is_replaced_never_leads_to_the_decoy() {
    rounds(
        36,
        [
            "the bytes one of r1/space/src/pero/a.yaml",
            "the bytes two of r2/space/src/pero/a.yaml",
        ],
        |round| {
            let t = Folder::bare();
            file(&t.at("r1/space/src/pero/a.yaml"), b"one", 0o644);
            file(&t.at("r2/space/src/pero/a.yaml"), b"two", 0o644);
            // The decoy: a folder where the rest of the path leads from the folder that holds
            // the link.
            dir(&t.at("space/src/pero/a.yaml"));
            let (cur_1, cur_2) = if relative(round) {
                ("r1".to_owned(), "r2".to_owned())
            } else {
                (t.at("r1"), t.at("r2"))
            };
            let name = t.at("cur");
            link(&name, &cur_1);
            // The scan is made before the swapper starts.
            let a = kept(
                &scan(&t.at("cur/space")),
                &t.at("cur/space/src/pero/a.yaml"),
            );
            Plan {
                call: reading(
                    a,
                    |answer| is_bytes(answer, b"one"),
                    |answer| is_bytes(answer, b"two"),
                ),
                folder: t,
                name,
                first: Side::of(Entry::Link(cur_1)),
                second: Side::of(Entry::Link(cur_2)),
                paced: false,
                calls_floor: CALLS_WITH_A_DECOY,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_37_a_workflow_folder_that_is_moved_away_at_once_is_never_missing() {
    rounds(
        37,
        [
            "the bytes one of r1/space/src/pero/a.yaml",
            "the bytes two of r2/space/src/pero/a.yaml",
        ],
        |_| {
            let t = Folder::bare();
            file(&t.at("r1/space/src/pero/a.yaml"), b"one", 0o644);
            file(&t.at("park/r2/space/src/pero/a.yaml"), b"two", 0o644);
            let name = t.at("cur");
            link(&name, "r1");
            let a = kept(
                &scan(&t.at("cur/space")),
                &t.at("cur/space/src/pero/a.yaml"),
            );
            let (home, park) = (t.root().to_owned(), t.at("park"));
            Plan {
                call: reading(
                    a,
                    |answer| is_bytes(answer, b"one"),
                    |answer| is_bytes(answer, b"two"),
                ),
                folder: t,
                name,
                first: gone(&home, &park, "r1", "r2"),
                second: gone(&home, &park, "r2", "r1"),
                paced: true,
                calls_floor: CALLS,
                moves_floor: FEWER_MOVES,
            }
        },
    );
}

#[test]
fn case_38_a_workflow_name_that_is_a_file_and_a_named_pipe_in_turn_never_holds_the_call() {
    rounds(
        38,
        ["the bytes one of files/one", "NotAFile for the named pipe"],
        |_| {
            let t = Folder::bare();
            let (one, q) = (t.at("files/one"), t.at("files/q"));
            file(&one, b"one", 0o644);
            // Nothing ever opens `q` for writing.
            pipe(&q);
            let name = t.at("space/src/pero/a.yaml");
            hard(&name, &one);
            let a = kept(&scan(&t.at("space")), &name);
            let p = name.clone();
            Plan {
                call: reading(
                    a,
                    |answer| is_bytes(answer, b"one"),
                    move |answer| is_wnot_a_file(answer, &p),
                ),
                folder: t,
                name,
                first: Side::of(Entry::Hard(one)),
                second: Side::of(Entry::Hard(q)),
                paced: false,
                calls_floor: CALLS,
                moves_floor: FEWER_MOVES,
            }
        },
    );
}

//! Cases 20 to 26: a scan while a link on its way is replaced (specification, H1 to H4, E2,
//! E4, E5, P3, P6, P7, P9, N1 to N4, D3, D10, T3 to T8).
//!
//! These seven cases cannot fail for a correct `pero-config`: only names move, every move of
//! a link is a rename, the tree that a link has left is changed only after the move, and a
//! paced swapper moves at most once during a call. A scan then gives the result for the first
//! tree, the result for the second, or, where the swapper is not paced, the refusal of a call
//! whose two attempts were both out of date. What the cases catch is a matter of number (T7):
//! a faulty scan fails them now and then, and by an answer that the failure names. Such a
//! failure is never flaky and is never run again.
//!
//! The round, its floors, its ends, the lock by which the cases take turns and the lines that
//! a case writes are in `support::swap`. Each test here makes the entries of one round and
//! says what the name is, what its two texts are and which answers are allowed. Every round
//! has a temporary folder of its own.

use pero_config::scan_space;

use crate::support::answers::{Cause, Shape, brief, is_scan, is_sread};
use crate::support::swap::{Allowed, Call, Plan, Side, Step, Verdict, rounds};
use crate::support::{CHANGED, Folder, dir, file, link};

/// The floor of calls of a round.
const CALLS: u64 = 3_000;

/// The floor of moves of a round whose swapper is not paced.
const MOVES: u64 = 500;

/// The floor of moves of a round whose swapper is paced.
const PACED_MOVES: u64 = 300;

/// The workflow files of the first tree of `trees`, below its space folder.
const FILES_OF_ONE: [&str; 3] = ["a/pero/x.yaml", "b/pero/x.yaml", "b/pero/y.yaml"];

/// The workflow files of the second tree of `trees`, below its space folder.
const FILES_OF_TWO: [&str; 3] = ["b/pero/x.yaml", "b/pero/z.yaml", "c/pero/x.yaml"];

/// The bytes of every workflow file of the first tree.
const BYTES_OF_ONE: &[u8] = b"1";

/// The bytes of every workflow file of the second tree.
const BYTES_OF_TWO: &[u8] = b"22";

/// `trees(a, b)` of the test cases: below `a` three workflow files of one byte, below `b`
/// three of two bytes. The source `b` and its file `x.yaml` are in both trees, with another
/// size, and every other source and file is in one of them.
fn trees(a: &str, b: &str) {
    for rest in FILES_OF_ONE {
        file(&format!("{a}/space/{rest}"), BYTES_OF_ONE);
    }
    for rest in FILES_OF_TWO {
        file(&format!("{b}/space/{rest}"), BYTES_OF_TWO);
    }
}

/// `ONE(S)` of the test cases.
fn one(s: &str) -> Shape {
    Shape::of_sources(s, &["a", "b"], &FILES_OF_ONE.map(|rest| (rest, 1)))
}

/// `TWO(S)` of the test cases.
fn two(s: &str) -> Shape {
    Shape::of_sources(s, &["b", "c"], &FILES_OF_TWO.map(|rest| (rest, 2)))
}

/// The text of `ONE(S)` in the lines of a case.
const ONE_TEXT: &str = "ONE(S), the sources a and b of the first tree with its three files";

/// The text of `TWO(S)` in the lines of a case.
const TWO_TEXT: &str = "TWO(S), the sources b and c of the second tree with its three files";

/// The reader of a scan case: `scan_space(S)`. An answer is the first shape, the second, or
/// `REFUSED(S)`, which is `SReadText(S, CHANGED)`; anything else is kept as a text. Where the
/// case does not allow the refusal, the text says that the answer is it.
fn scanning(s: &str, first: Shape, second: Shape, refusal_allowed: bool) -> Call {
    let s = s.to_owned();
    let changed = Cause::text(CHANGED);
    Box::new(move || {
        let answer = scan_space(&s);
        if is_scan(&answer, &first) {
            Verdict::First
        } else if is_scan(&answer, &second) {
            Verdict::Second
        } else if is_sread(&answer, &s, &changed) {
            if refusal_allowed {
                Verdict::Refusal
            } else {
                Verdict::NotAllowed(format!(
                    "{answer:?}, which is the refusal of a call whose two attempts were both out \
                     of date: with a paced swapper no call sees more than one move, so a second \
                     attempt is never out of date (T6)"
                ))
            }
        } else {
            // First in the notation of the test cases, then as it is.
            Verdict::NotAllowed(format!(
                "{}; written with {{:?}}: {answer:?}",
                brief(&answer)
            ))
        }
    })
}

/// Whether a round has relative link texts: the rounds 1, 3, 5 and so on. The rounds 2, 4, 6
/// and so on have absolute ones.
fn relative(round: u64) -> bool {
    round % 2 == 1
}

// ---------------------------------------------------------------------------------------------
// Both trees stand
// ---------------------------------------------------------------------------------------------

#[test]
fn case_20_a_link_above_the_space_folder_that_is_replaced_gives_one_tree_or_the_refusal() {
    rounds(
        Allowed {
            case: 20,
            first: ONE_TEXT,
            second: Some(TWO_TEXT),
            refusal: true,
        },
        |round| {
            let t = Folder::bare();
            trees(&t.at("r1"), &t.at("r2"));
            // The decoy: a space folder of the same name in the folder that holds the link.
            file(&t.at("space/d/pero/x.yaml"), b"333");
            let (to_1, to_2) = if relative(round) {
                ("r1".to_owned(), "r2".to_owned())
            } else {
                (t.at("r1"), t.at("r2"))
            };
            let name = t.at("cur");
            link(&name, &to_1);
            let s = t.at("cur/space");
            Plan {
                call: scanning(&s, one(&s), two(&s), true),
                folder: t,
                name,
                spare: None,
                first: Side::link(&to_1),
                second: Side::link(&to_2),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_21_a_space_folder_that_is_a_link_which_is_replaced_gives_one_tree_or_the_refusal() {
    rounds(
        Allowed {
            case: 21,
            first: ONE_TEXT,
            second: Some(TWO_TEXT),
            refusal: true,
        },
        |round| {
            let t = Folder::bare();
            trees(&t.at("r1"), &t.at("r2"));
            // The decoy: a `pero` folder in the folder that holds the link.
            file(&t.at("pero/d.yaml"), b"333");
            let (to_1, to_2) = if relative(round) {
                ("r1/space".to_owned(), "r2/space".to_owned())
            } else {
                (t.at("r1/space"), t.at("r2/space"))
            };
            // The name is the space folder itself.
            let s = t.at("space");
            link(&s, &to_1);
            Plan {
                call: scanning(&s, one(&s), two(&s), true),
                folder: t,
                name: s,
                spare: None,
                first: Side::link(&to_1),
                second: Side::link(&to_2),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_22_a_source_that_is_a_link_which_is_replaced_has_the_files_of_one_tree() {
    rounds(
        Allowed {
            case: 22,
            first: "the source app with x.yaml and y.yaml of the size 1, beside the source fix",
            second: Some(
                "the source app with x.yaml and z.yaml of the size 2, beside the source fix",
            ),
            refusal: true,
        },
        |round| {
            let t = Folder::bare();
            file(&t.at("space/fix/pero/k.yaml"), b"k");
            file(&t.at("rel/1/pero/x.yaml"), b"1");
            file(&t.at("rel/1/pero/y.yaml"), b"1");
            file(&t.at("rel/2/pero/x.yaml"), b"22");
            file(&t.at("rel/2/pero/z.yaml"), b"22");
            dir(&t.at("spare"));
            let (to_1, to_2) = if relative(round) {
                ("../rel/1".to_owned(), "../rel/2".to_owned())
            } else {
                (t.at("rel/1"), t.at("rel/2"))
            };
            // The name is one source of two.
            let name = t.at("space/app");
            link(&name, &to_1);
            let s = t.at("space");
            let first = Shape::of_sources(
                &s,
                &["app", "fix"],
                &[
                    ("app/pero/x.yaml", 1),
                    ("app/pero/y.yaml", 1),
                    ("fix/pero/k.yaml", 1),
                ],
            );
            let second = Shape::of_sources(
                &s,
                &["app", "fix"],
                &[
                    ("app/pero/x.yaml", 2),
                    ("app/pero/z.yaml", 2),
                    ("fix/pero/k.yaml", 1),
                ],
            );
            Plan {
                call: scanning(&s, first, second, true),
                // The spare link is made outside the space folder: inside it, it would be an
                // entry of the listing for a moment, and a source of its own (D10).
                spare: Some(t.at("spare/app")),
                folder: t,
                name,
                first: Side::link(&to_1),
                second: Side::link(&to_2),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_23_two_workflow_files_through_one_link_that_is_replaced_are_of_one_tree() {
    rounds(
        Allowed {
            case: 23,
            first: "a.yaml and b.yaml, both of the size 1",
            second: Some("a.yaml and b.yaml, both of the size 2"),
            refusal: true,
        },
        |round| {
            let t = Folder::bare();
            file(&t.at("r1/a"), b"1");
            file(&t.at("r1/b"), b"1");
            file(&t.at("r2/a"), b"22");
            file(&t.at("r2/b"), b"22");
            // The decoys, in the folder that holds the link.
            file(&t.at("a"), b"333");
            file(&t.at("b"), b"333");
            // Two workflow files lead through the one link `cur`, which no path of the result
            // names.
            let (to_a, to_b, to_1, to_2) = if relative(round) {
                (
                    "../../../cur/a".to_owned(),
                    "../../../cur/b".to_owned(),
                    "r1".to_owned(),
                    "r2".to_owned(),
                )
            } else {
                (t.at("cur/a"), t.at("cur/b"), t.at("r1"), t.at("r2"))
            };
            link(&t.at("space/app/pero/a.yaml"), &to_a);
            link(&t.at("space/app/pero/b.yaml"), &to_b);
            let name = t.at("cur");
            link(&name, &to_1);
            let s = t.at("space");
            let of_the_size = |size: u64| {
                Shape::of_sources(
                    &s,
                    &["app"],
                    &[("app/pero/a.yaml", size), ("app/pero/b.yaml", size)],
                )
            };
            Plan {
                call: scanning(&s, of_the_size(1), of_the_size(2), true),
                folder: t,
                name,
                spare: None,
                first: Side::link(&to_1),
                second: Side::link(&to_2),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

#[test]
fn case_24_a_workflow_file_that_is_a_link_which_is_replaced_is_listed_once_and_is_one_file() {
    rounds(
        Allowed {
            case: 24,
            first: "a.yaml of the size 1, beside k.yaml and the twenty files w00.yaml to w19.yaml",
            second: Some(
                "a.yaml of the size 2, beside k.yaml and the twenty files w00.yaml to w19.yaml",
            ),
            refusal: true,
        },
        |round| {
            let t = Folder::bare();
            file(&t.at("r1/a"), b"1");
            file(&t.at("r2/a"), b"22");
            file(&t.at("space/app/pero/k.yaml"), b"k");
            // `W` of the test case.
            let w: Vec<String> = (0..20).map(|n| format!("app/pero/w{n:02}.yaml")).collect();
            for rest in &w {
                file(&t.at(&format!("space/{rest}")), b"k");
            }
            dir(&t.at("spare"));
            let (to_1, to_2) = if relative(round) {
                ("../../../r1/a".to_owned(), "../../../r2/a".to_owned())
            } else {
                (t.at("r1/a"), t.at("r2/a"))
            };
            // The name is a workflow file itself, so the workflows folder is listed while one
            // of its entries is renamed over.
            let name = t.at("space/app/pero/a.yaml");
            link(&name, &to_1);
            let s = t.at("space");
            let with_a_of_the_size = |size: u64| {
                let mut files = vec![("app/pero/a.yaml", size), ("app/pero/k.yaml", 1)];
                files.extend(w.iter().map(|rest| (rest.as_str(), 1)));
                Shape::of_sources(&s, &["app"], &files)
            };
            Plan {
                call: scanning(&s, with_a_of_the_size(1), with_a_of_the_size(2), true),
                // The spare link is made outside the workflows folder.
                spare: Some(t.at("spare/a")),
                folder: t,
                name,
                first: Side::link(&to_1),
                second: Side::link(&to_2),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

// ---------------------------------------------------------------------------------------------
// The tree that the link has left is taken away
// ---------------------------------------------------------------------------------------------

#[test]
fn case_25_a_tree_that_is_moved_away_right_after_the_link_left_it_is_never_read_in_part() {
    rounds(
        Allowed {
            case: 25,
            first: ONE_TEXT,
            second: Some(TWO_TEXT),
            refusal: false,
        },
        |_| {
            let t = Folder::bare();
            trees(&t.at("k/r1"), &t.at("park/r2"));
            // The decoy: a space folder of the same name in the folder that holds the link.
            file(&t.at("k/space/d/pero/x.yaml"), b"333");
            let name = t.at("k/cur");
            link(&name, "r1");
            // A move is three steps: the tree comes out of `park`, the link is replaced, and
            // the tree that the link has left goes into `park` at once.
            let to = |to: &str, from: &str| {
                Side::with(
                    to,
                    vec![Step::Rename {
                        from: t.at(&format!("park/{to}")),
                        to: t.at(&format!("k/{to}")),
                    }],
                    vec![Step::Rename {
                        from: t.at(&format!("k/{from}")),
                        to: t.at(&format!("park/{from}")),
                    }],
                )
            };
            let s = t.at("k/cur/space");
            Plan {
                call: scanning(&s, one(&s), two(&s), false),
                first: to("r1", "r2"),
                second: to("r2", "r1"),
                folder: t,
                name,
                spare: None,
                paced: true,
                calls_floor: CALLS,
                moves_floor: PACED_MOVES,
            }
        },
    );
}

#[test]
fn case_26_a_tree_that_is_emptied_right_after_the_link_left_it_is_never_read_in_part() {
    rounds(
        Allowed {
            case: 26,
            first: ONE_TEXT,
            second: Some(TWO_TEXT),
            refusal: false,
        },
        |_| {
            let t = Folder::bare();
            trees(&t.at("r1"), &t.at("r2"));
            // The decoy: a space folder of the same name in the folder that holds the link.
            file(&t.at("space/d/pero/x.yaml"), b"333");
            let name = t.at("cur");
            link(&name, "r1");
            // A move: the three workflow files of the tree that the link will lead to are
            // written, the link is replaced, and the three workflow files of the tree that
            // the link has left are removed one by one. Its folders stay.
            let written = |tree: &str, files: [&str; 3], bytes: &[u8]| -> Vec<Step> {
                files
                    .iter()
                    .map(|rest| Step::Write {
                        path: t.at(&format!("{tree}/space/{rest}")),
                        bytes: bytes.to_vec(),
                    })
                    .collect()
            };
            let removed = |tree: &str, files: [&str; 3]| -> Vec<Step> {
                files
                    .iter()
                    .map(|rest| Step::Remove {
                        path: t.at(&format!("{tree}/space/{rest}")),
                    })
                    .collect()
            };
            let to_1 = Side::with(
                "r1",
                written("r1", FILES_OF_ONE, BYTES_OF_ONE),
                removed("r2", FILES_OF_TWO),
            );
            let to_2 = Side::with(
                "r2",
                written("r2", FILES_OF_TWO, BYTES_OF_TWO),
                removed("r1", FILES_OF_ONE),
            );
            let s = t.at("cur/space");
            Plan {
                call: scanning(&s, one(&s), two(&s), false),
                first: to_1,
                second: to_2,
                folder: t,
                name,
                spare: None,
                paced: true,
                calls_floor: CALLS,
                moves_floor: PACED_MOVES,
            }
        },
    );
}

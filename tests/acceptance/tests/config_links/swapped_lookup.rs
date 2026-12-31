//! Cases 27 to 29: a lookup of a working directory while a link on its way is replaced
//! (specification, H1 to H3, L1, L2, E2, E4, P9, T3 to T8).
//!
//! These three cases cannot fail for a correct `pero-config`. A lookup then gives what the
//! first tree gives, what the second gives, or, where the swapper is not paced, the refusal
//! of a call whose two attempts were both out of date, with the candidate of the first root
//! as its path. What the cases catch is a matter of number (T7), and a failure names an
//! answer: it is never flaky and is never run again.
//!
//! The round, its floors, its ends, the lock by which the cases take turns and the lines that
//! a case writes are in `support::swap`.

use crate::support::answers::{
    Cause, Looked, is_found, is_wnot_a_folder, is_wnot_found, is_wread, look,
};
use crate::support::swap::{Allowed, Call, Plan, Side, Step, Verdict, rounds};
use crate::support::{CHANGED, Folder, dir, file, link};

/// The floor of calls of a round whose swapper is not paced.
const CALLS: u64 = 50_000;

/// The floor of moves of a round whose swapper is not paced.
const MOVES: u64 = 2_000;

/// The floor of calls of a round of case 29, whose swapper is paced.
const PACED_CALLS: u64 = 20_000;

/// The floor of moves of a round of case 29.
const PACED_MOVES: u64 = 500;

/// The working directory of every case.
const W: &str = "app";

/// The reader of a lookup case: `look("app", roots)`. An answer is the first allowed one, the
/// second, or the refusal, which is `WReadText("app", p, CHANGED)` with `p` the candidate of
/// the first root; anything else is kept as a text. Where the case does not allow the
/// refusal, the text says that the answer is it.
fn looking(
    roots: Vec<String>,
    first: impl Fn(&Looked) -> bool + Send + 'static,
    second: impl Fn(&Looked) -> bool + Send + 'static,
    refusal_allowed: bool,
) -> Call {
    let Some(first_root) = roots.first() else {
        panic!("the test gives a lookup no root");
    };
    let candidate_of_the_first_root = format!("{first_root}/{W}");
    let changed = Cause::text(CHANGED);
    Box::new(move || {
        let answer = look(W, &roots);
        if first(&answer) {
            Verdict::First
        } else if second(&answer) {
            Verdict::Second
        } else if is_wread(&answer, W, &candidate_of_the_first_root, &changed) {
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
            Verdict::NotAllowed(format!("{answer:?}"))
        }
    })
}

/// Whether a round has relative link texts: the rounds 1, 3, 5 and so on. The rounds 2, 4, 6
/// and so on have absolute ones.
fn relative(round: u64) -> bool {
    round % 2 == 1
}

#[test]
fn case_27_a_link_above_a_working_directory_that_is_replaced_gives_the_folder_of_one_tree() {
    rounds(
        Allowed {
            case: 27,
            first: "Ok with the candidate of the first root, which the first tree has",
            second: Some("Ok with the candidate of the main root, for the second tree"),
            refusal: true,
        },
        |round| {
            let t = Folder::bare();
            // The first tree has the folder and the second has not.
            dir(&t.at("r1/apps/app"));
            dir(&t.at("r2/apps"));
            dir(&t.at("main/app"));
            // The decoy: a file where the rest of the candidate leads from the folder that
            // holds the link.
            file(&t.at("apps/app"), b"decoy");
            let (to_1, to_2) = if relative(round) {
                ("r1".to_owned(), "r2".to_owned())
            } else {
                (t.at("r1"), t.at("r2"))
            };
            let name = t.at("cur");
            link(&name, &to_1);
            let (behind_the_link, in_the_main_root) = (t.at("cur/apps/app"), t.at("main/app"));
            Plan {
                call: looking(
                    vec![t.at("cur/apps"), t.at("main")],
                    move |answer| is_found(answer, &behind_the_link),
                    move |answer| is_found(answer, &in_the_main_root),
                    true,
                ),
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
fn case_28_a_candidate_that_is_a_link_to_a_file_or_to_nothing_is_never_a_folder() {
    rounds(
        Allowed {
            case: 28,
            first: "NotAFolder for the candidate, a link to a file",
            second: Some("NotFound with the one candidate, a link to nothing"),
            refusal: true,
        },
        |round| {
            let t = Folder::bare();
            file(&t.at("f1"), b"x");
            dir(&t.at("apps"));
            let (to_1, to_2) = if relative(round) {
                ("../f1".to_owned(), "../nothing".to_owned())
            } else {
                (t.at("f1"), t.at("nothing"))
            };
            // The name is the candidate itself. The link leads to a folder at no moment, and
            // the folder that holds it is one.
            let name = t.at("apps/app");
            link(&name, &to_1);
            let (candidate, candidates) = (name.clone(), vec![name.clone()]);
            Plan {
                call: looking(
                    vec![t.at("apps")],
                    move |answer| is_wnot_a_folder(answer, W, &candidate),
                    move |answer| is_wnot_found(answer, W, &candidates),
                    true,
                ),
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
fn case_29_a_lookup_never_falls_back_when_the_tree_behind_the_first_root_is_moved_away() {
    rounds(
        Allowed {
            case: 29,
            first: "Ok with the candidate of the first root, which both trees have",
            second: None,
            refusal: false,
        },
        |_| {
            let t = Folder::bare();
            // Both trees have the folder.
            dir(&t.at("k/r1/apps/app"));
            dir(&t.at("park/r2/apps/app"));
            dir(&t.at("main/app"));
            // The decoy: a file where the rest of the candidate leads from the folder that
            // holds the link.
            file(&t.at("k/apps/app"), b"decoy");
            let name = t.at("k/cur");
            link(&name, "r1");
            // A move is three steps, as in case 25: the tree comes out of `park`, the link is
            // replaced, and the tree that the link has left goes into `park` at once.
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
            let behind_the_link = t.at("k/cur/apps/app");
            Plan {
                call: looking(
                    vec![t.at("k/cur/apps"), t.at("main")],
                    move |answer| is_found(answer, &behind_the_link),
                    // The case has one allowed answer.
                    |_| false,
                    false,
                ),
                first: to("r1", "r2"),
                second: to("r2", "r1"),
                folder: t,
                name,
                spare: None,
                paced: true,
                calls_floor: PACED_CALLS,
                moves_floor: PACED_MOVES,
            }
        },
    );
}

//! Cases 24, 25 and 43: a path that is given to another entry while it is opened
//! (specification, V4, C1, O2, O3, O6, O7, N1, L2, K5, and section 7, “From the handle”,
//! point 3).
//!
//! A correct function gives no answer that is not allowed, on any machine and under any load:
//! the entries are never changed, only the name moves, and a rename is one step. A function
//! that asks the path and then opens it, or opens it and then asks the path, fails these
//! cases by number. The round, its floors and its ends are in `support::swap`.

use pero_platform::{EntryKind, OpenError};

use crate::support::swap::{Entry, Plan, round};
use crate::support::{F, R, at, file, me, number_of_a_circle, pipe, same_path, temp};

/// The content of `t/x`: ten bytes `x`.
const X: [u8; 10] = [b'x'; 10];
/// The content of `t/y`: twenty bytes `y`.
const Y: [u8; 20] = [b'y'; 20];

/// Case 24: the name leads to one of two files in turn. Every answer is the mode, the size
/// and the bytes of one and the same file; no error, and no `Ok` with the mode of one file
/// and the size or the bytes of the other.
#[test]
fn case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file() {
    let t = temp();
    let (x, y) = (at(&t, "x"), at(&t, "y"));
    file(&x, &X, 0o600);
    file(&y, &Y, 0o640);
    let me = me();

    round(
        t,
        Plan {
            case: 24,
            last_link: F,
            one: Entry::Link(y),
            other: Entry::Link(x),
            moves_floor: 3_000,
            answers: &[
                "(a) Ok(0600, me, 10) whose file gives ten bytes x",
                "(b) Ok(0640, me, 20) whose file gives twenty bytes y",
            ],
            judge: Box::new(move |seen, _name| {
                if seen.is_file(0o600, me, 10, &X) {
                    Some(0)
                } else if seen.is_file(0o640, me, 20, &Y) {
                    Some(1)
                } else {
                    None
                }
            }),
        },
    );
}

/// Case 25: the name leads to a file and to a named pipe in turn. Every answer is the file or
/// `NamedPipe`, and the reader ends: a call that waited in the open of the pipe would never
/// return, and the watchdog would end the test.
#[test]
fn case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call() {
    let t = temp();
    let (x, q) = (at(&t, "x"), at(&t, "q"));
    file(&x, &X, 0o600);
    pipe(&q);
    let me = me();

    round(
        t,
        Plan {
            case: 25,
            last_link: F,
            one: Entry::Link(q),
            other: Entry::Link(x),
            moves_floor: 3_000,
            answers: &[
                "(a) Ok(0600, me, 10) whose file gives ten bytes x",
                "(b) NotRegular(NamedPipe) with the path t/p",
            ],
            judge: Box::new(move |seen, name| {
                if seen.is_file(0o600, me, 10, &X) {
                    return Some(0);
                }
                match seen.refused() {
                    Some(OpenError::NotRegular {
                        path,
                        kind: EntryKind::NamedPipe,
                    }) if same_path(path, name) => Some(1),
                    _ => None,
                }
            }),
        },
    );
}

/// Case 43: with `Refuse`, the name is in turn the file `y` itself, by a hard link, and a
/// symbolic link to the file `x`. Every answer is the file itself, `Link`, or the one `Io` of
/// K5: the open met the link, and the question of O7 then met the file. Never an `Ok` with
/// the mode, the size or the bytes of `x`, the file behind the link, and no other error. The
/// third answer need not come.
#[test]
fn case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link() {
    let t = temp();
    let (x, y) = (at(&t, "x"), at(&t, "y"));
    file(&x, &X, 0o600);
    file(&y, &Y, 0o640);
    // The number that the system gives for a link that may not be followed is the one that
    // it gives for a link in a circle, and the test learns it as case 18 does.
    let number = number_of_a_circle(43, &at(&t, "a"), &at(&t, "b"));
    let me = me();

    round(
        t,
        Plan {
            case: 43,
            last_link: R,
            one: Entry::HardLink(y),
            other: Entry::Link(x),
            moves_floor: 2_000,
            answers: &[
                "(a) Ok(0640, me, 20) whose file gives twenty bytes y: the name was the file",
                "(b) NotRegular(Link) with the path t/p: the name was the link",
                "(c) Io with the path t/p whose source has the number of a link in a circle",
            ],
            judge: Box::new(move |seen, name| {
                if seen.is_file(0o640, me, 20, &Y) {
                    return Some(0);
                }
                match seen.refused() {
                    Some(OpenError::NotRegular {
                        path,
                        kind: EntryKind::Link,
                    }) if same_path(path, name) => Some(1),
                    Some(OpenError::Io { path, source })
                        if same_path(path, name) && source.raw_os_error() == Some(number) =>
                    {
                        Some(2)
                    }
                    _ => None,
                }
            }),
        },
    );
}

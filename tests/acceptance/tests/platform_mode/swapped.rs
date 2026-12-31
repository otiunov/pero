//! Cases 23, 24 and 50: a name that is given to another entry while the mode is changed
//! (specification, S1, S2, S3, L1, K2, E6, M4, D3, and T9 to T12).
//!
//! A correct function gives no answer that is not allowed and never changes the file `v`, on
//! any machine and under any load: only a socket ever gets the mode. A function that follows
//! a link fails case 23; a function that looks at the path and then changes by the path, or
//! changes without a look, fails case 24; and a function that changes by the path when the
//! change by the number found nothing fails case 50. The round, its floors, its ends and its
//! output are in `support::swap`.
//!
//! Every case checks the same things on both systems: each answer, and the file `v` after
//! every call. The one difference is the third answer, `Io` with the kind `NotFound`, which
//! macOS may give when the socket that the look saw is not found any more (E6): the cases 23
//! and 24 allow it there, and case 50, whose socket has no second name, waits for it there.
//! On Linux it is not allowed in any of the three.

use crate::support::swap::{Other, Socket, Swap, rounds};

/// Case 23: the name is in turn the socket itself and a symbolic link to the file `v`. Every
/// answer is `Ok(())` or `NotASocket` with `Link` and the path `t/p`, on macOS also `Io` with
/// `NotFound`. After every call `v` has the mode `0o644`, and at the end of each round the
/// socket has the mode `0o600`.
#[test]
fn case_23_a_socket_and_a_link_under_one_name_never_give_the_mode_to_what_the_link_leads_to() {
    rounds(Swap {
        case: 23,
        socket: Socket::SecondName,
        other: Other::LinkToV,
    });
}

/// Case 24: the name is in turn the socket itself and the file `v` itself, by a hard link.
/// Every answer is `Ok(())` or `RegularFile` with the path `t/p`, on macOS also `Io` with
/// `NotFound`. After every call `v` has the mode `0o644`, and at the end of each round the
/// socket has the mode `0o600`.
#[test]
fn case_24_a_socket_and_a_file_itself_under_one_name_never_give_the_mode_to_the_file() {
    rounds(Swap {
        case: 24,
        socket: Socket::SecondName,
        other: Other::VItself,
    });
}

/// Case 50: the name is in turn a socket that has no second name, bound anew for every turn,
/// and the file `v` itself, by a hard link, so that every move for the file takes the only
/// name of a socket away. Every answer is `Ok(())` or `RegularFile` with the path `t/p`, on
/// macOS also `Io` with `NotFound`, and there a round ends only when that answer was seen at
/// least once. After every call `v` has the mode `0o644`.
#[test]
fn case_50_a_socket_that_loses_its_only_name_never_gives_the_mode_to_the_file() {
    rounds(Swap {
        case: 50,
        socket: Socket::OnlyName,
        other: Other::VItself,
    });
}

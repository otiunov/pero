//! Case 5 (specification, Q10 and Q11; G4, G8, G9, G10 and G12): the function under the three
//! stagings, with the count of who refused.
//!
//! A round is five steps of the staging, each followed by one call:
//!
//! 1. `set_socket_mode(t/ls/, 0o600)`;
//! 2. `set_socket_mode(t/ls/., 0o600)`;
//! 3. `set_socket_mode(S/, 0o600)`, the path of the socket itself followed by `/`;
//! 4. the control `set_socket_mode(t/ls, 0o600)`;
//! 5. the control `set_socket_mode(S, 0o640)`.
//!
//! After each of the first four calls the mode of `S` is read first, with
//! `std::fs::symlink_metadata(S)`, and the case fails when it is not `0o755`, with `the socket
//! has the mode <mode> after <answer>`. Then each of the first three answers must be `Io` with
//! the kind `NotADirectory` and the path as it was given. It is counted as refused by the
//! system when its source has a number of the system, and as refused by the function when it
//! has none; then the text of the source must be the one of G8. Any split of the rounds
//! between the two passes. `set_socket_mode(t/ls, 0o600)` must be `NotASocket` with `Link` and
//! the path `t/ls`. `set_socket_mode(S, 0o640)` must be `Ok(())`, after which the mode of `S`
//! must be `0o640`; then the case sets the mode of `S` back to `0o755` and reads it back.
//!
//! A failure names the staging, the round, the call and the answer. **It names an answer: it
//! is never flaky and is never run again to make it pass.** The case writes one line for every
//! staging that ended.

use pero_platform::{EntryKind, set_socket_mode};

use crate::stagings::{Asked, IN_ORDER, Staging};
use crate::support::{
    MODE_OF_A_SOCKET, ROUNDS, RefusedBy, expect_not_a_directory, expect_not_a_socket, expect_ok,
    expect_the_mode_after, mode_of, set_mode_and_read_it_back, write_the_line,
};

/// One of the three calls that are counted.
struct Call {
    /// The call as the line of Q11 writes it.
    text: &'static str,
    /// The call as a failure writes it.
    written: &'static str,
    /// The path of the call.
    asked: Asked,
}

/// The three calls, in the order of a round and of the line.
const CALLS: [Call; 3] = [
    Call {
        text: "call(ls/)",
        written: "call(t/ls/, 0o600)",
        asked: Asked::BelowT("ls/"),
    },
    Call {
        text: "call(ls/.)",
        written: "call(t/ls/., 0o600)",
        asked: Asked::BelowT("ls/."),
    },
    Call {
        text: "call(s/)",
        written: "call(S/, 0o600)",
        asked: Asked::TheSocketAnd("/"),
    },
];

/// Refused by the system.
const BY_THE_SYSTEM: usize = 0;
/// Refused by the function.
const BY_THE_FUNCTION: usize = 1;

/// The line of the case for one staging (Q11).
fn line(staging: &str, times: [[u64; 2]; 3]) -> String {
    let mut line = format!("platform_mode_slash: case 5, staging {staging}: {ROUNDS} rounds");
    for (call, times) in CALLS.iter().zip(times) {
        line.push_str(&format!(
            "; {}: {} refused by the system, {} refused by the function",
            call.text, times[BY_THE_SYSTEM], times[BY_THE_FUNCTION]
        ));
    }
    line
}

/// The case: the three stagings one after the other, 200 rounds each.
pub fn case() {
    for kind in IN_ORDER {
        let staging_name = kind.name();
        let what = format!("platform_mode_slash: case 5, staging {staging_name}");
        let mut staging = Staging::start(&what, kind);
        let mut times = [[0_u64; 2]; 3];
        for round in 1..=ROUNDS {
            let what = format!("{what}, round {round} of {ROUNDS}");

            // 1 to 3: a path that asks for a folder.
            for (index, call) in CALLS.iter().enumerate() {
                staging.step(&what);
                let path = staging.path(call.asked);
                let answer = set_socket_mode(&path, 0o600);
                let what = format!("{what}: {}", call.written);
                // The mode of the socket first, before the answer is judged.
                expect_the_mode_after(
                    &what,
                    "the socket",
                    &staging.socket(),
                    MODE_OF_A_SOCKET,
                    &answer,
                );
                match expect_not_a_directory(&what, &answer, &path) {
                    RefusedBy::TheSystem => times[index][BY_THE_SYSTEM] += 1,
                    RefusedBy::TheFunction => times[index][BY_THE_FUNCTION] += 1,
                }
            }

            // 4: the link itself is refused as a link and is not followed.
            staging.step(&what);
            let ls = staging.at("ls");
            let answer = set_socket_mode(&ls, 0o600);
            let what_of_the_link = format!("{what}: the control call(t/ls, 0o600)");
            expect_the_mode_after(
                &what_of_the_link,
                "the socket",
                &staging.socket(),
                MODE_OF_A_SOCKET,
                &answer,
            );
            expect_not_a_socket(&what_of_the_link, &answer, &ls, EntryKind::Link);

            // 5: the socket by its own path gets the mode.
            staging.step(&what);
            let socket = staging.socket();
            let answer = set_socket_mode(&socket, 0o640);
            let what_of_the_socket = format!("{what}: the control call(S, 0o640)");
            let after = mode_of(&what_of_the_socket, &socket);
            expect_ok(&what_of_the_socket, &answer);
            assert!(
                after == 0o640,
                "{what_of_the_socket}: the socket has the mode {after:04o} after {answer:?}, and \
                 the call gave it the mode 0640"
            );
            set_mode_and_read_it_back(&what_of_the_socket, &socket, MODE_OF_A_SOCKET);
        }
        write_the_line(&line(staging_name, times));
    }
}

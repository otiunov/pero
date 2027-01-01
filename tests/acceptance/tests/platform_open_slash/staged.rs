//! Case 6 (specification, Q10 and Q11; F3, F5 and F8): the function under the three stagings,
//! with the count of who refused.
//!
//! A round is five steps of the staging, each followed by one call:
//!
//! 1. `open(t/l/, R)`;
//! 2. `open(t/l/, F)`;
//! 3. `open(t/l/., R)`;
//! 4. the control `open(t/l, F)`;
//! 5. the control `open(t/l, R)`.
//!
//! Each of the first three must be `Io` with the kind `NotADirectory` and the path as it was
//! given. It is counted as refused by the system when its source has a number of the system,
//! and as refused by the function when it has none; then the text of the source must be the
//! one of F5. Any split of the rounds between the two passes. `open(t/l, F)` must be `Ok` with
//! the size 4, and `open(t/l, R)` must be `NotRegular` with `Link` and the path `t/l`.
//!
//! A failure names the staging, the round, the call and the answer. **It names an answer: it
//! is never flaky and is never run again to make it pass.** The case writes one line for every
//! staging that ended.

use pero_platform::{EntryKind, LastLink, open_regular};

use crate::stagings::{IN_ORDER, Staging};
use crate::support::{
    ROUNDS, RefusedBy, expect_a_file_of_four_bytes, expect_not_a_directory, expect_not_regular,
    write_the_line,
};

/// One of the three calls that are counted.
struct Call {
    /// The call as the line of Q11 writes it.
    text: &'static str,
    /// The path of the call is `t/<rest>`, joined as bytes.
    rest: &'static str,
    /// The letter of the mode, for a failure.
    letter: &'static str,
    last_link: LastLink,
}

/// The three calls, in the order of a round and of the line.
const CALLS: [Call; 3] = [
    Call {
        text: "open(l/, R)",
        rest: "l/",
        letter: "R",
        last_link: LastLink::Refuse,
    },
    Call {
        text: "open(l/, F)",
        rest: "l/",
        letter: "F",
        last_link: LastLink::Follow,
    },
    Call {
        text: "open(l/., R)",
        rest: "l/.",
        letter: "R",
        last_link: LastLink::Refuse,
    },
];

/// Refused by the system.
const BY_THE_SYSTEM: usize = 0;
/// Refused by the function.
const BY_THE_FUNCTION: usize = 1;

/// The line of the case for one staging (Q11).
fn line(staging: &str, times: [[u64; 2]; 3]) -> String {
    let mut line = format!("platform_open_slash: case 6, staging {staging}: {ROUNDS} rounds");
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
        let what = format!("platform_open_slash: case 6, staging {staging_name}");
        let mut staging = Staging::start(&what, kind);
        let mut times = [[0_u64; 2]; 3];
        for round in 1..=ROUNDS {
            let what = format!("{what}, round {round} of {ROUNDS}");
            for (index, call) in CALLS.iter().enumerate() {
                staging.step(&what);
                let path = staging.at(call.rest);
                let answer = open_regular(&path, call.last_link);
                let what = format!("{what}: open(t/{}, {})", call.rest, call.letter);
                match expect_not_a_directory(&what, answer, &path) {
                    RefusedBy::TheSystem => times[index][BY_THE_SYSTEM] += 1,
                    RefusedBy::TheFunction => times[index][BY_THE_FUNCTION] += 1,
                }
            }

            staging.step(&what);
            let l = staging.at("l");
            expect_a_file_of_four_bytes(
                &format!("{what}: the control open(t/l, F)"),
                open_regular(&l, LastLink::Follow),
            );

            staging.step(&what);
            let l = staging.at("l");
            expect_not_regular(
                &format!("{what}: the control open(t/l, R)"),
                open_regular(&l, LastLink::Refuse),
                &l,
                EntryKind::Link,
            );
        }
        write_the_line(&line(staging_name, times));
    }
}

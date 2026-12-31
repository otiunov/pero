//! Case 30: the secrets read of 136 while the link that a space file names leads in turn to a
//! secrets file of the user of the tests and to `/bin/sh`, a file of another user (136 S1, S2
//! and G1; specification, section 13, point 2, and M10).
//!
//! The case tells the owner of the opened file from the owner of what the path names: a read
//! that takes the owner from a question about the path, and the mode from the opened file,
//! answers `OpenToOthers` with the mode of `/bin/sh`, which is the owner of one file with the
//! mode of the other. The read of 136 takes both from the one opened file, so it gives the
//! value or `ForeignOwner`, and nothing else. The frozen target `config_open` has no such
//! case; this one lives here so that no frozen file changes for it.
//!
//! The round, its floors, its ends, the lock by which the cases take turns and the lines that
//! a case writes are in `support::swap`.

use pero_config::SecretsError;

use crate::support::secrets::{
    OWN, VALUE, case_folder, exposed, fetch_once, is_foreign_owner, is_open_to_others, is_value,
    named, owner_and_mode_of_sh, provider, secret, space_name,
};
use crate::support::swap::{Allowed, Plan, Side, Verdict, rounds};
use crate::support::{as_user_0, file_of_the_mode, link, me};

/// The floor of calls of a round.
const CALLS: u64 = 20_000;

/// The floor of moves of a round.
const MOVES: u64 = 2_000;

#[test]
fn case_30_a_secrets_link_to_a_file_of_the_user_and_to_one_of_another_user_in_turn() {
    // `o` and `m` of the test case.
    let (o, m) = owner_and_mode_of_sh();
    let me = me();
    // The user of the tests owns `/bin/sh`: the owner check passes for both files, and the
    // mode of `/bin/sh` is what refuses it.
    let owns_sh = me == o;
    if owns_sh {
        as_user_0(
            30,
            "the owner check under a swap: the user of the tests owns /bin/sh",
        );
    }

    rounds(
        Allowed {
            case: 30,
            first: "the value made-up-one of own.env",
            second: Some(if owns_sh {
                "OpenToOthers with the mode of /bin/sh, which the user of the tests owns"
            } else {
                "ForeignOwner with the owner of /bin/sh"
            }),
            refusal: false,
        },
        |_| {
            let case = case_folder();
            let name = case.at("k/prod.env");
            named(&case, "prod", &name);
            file_of_the_mode(&case.at("k/own.env"), OWN, 0o600);
            // The path names in turn a file of the user of the tests and a file of another
            // user.
            link(&name, "own.env");

            // One provider for a round.
            let provider = provider(&case);
            let (prod, names) = (space_name("prod"), [secret("A")]);
            let p = name.clone();
            Plan {
                call: Box::new(move || {
                    let Some(answer) = fetch_once(&provider, &prod, &names) else {
                        return Verdict::NotAllowed(
                            "a future that is pending at its first poll".to_owned(),
                        );
                    };
                    let second = if owns_sh {
                        is_open_to_others(&answer, "prod", &p, m)
                    } else {
                        is_foreign_owner(&answer, "prod", &p, o, me)
                    };
                    if is_value(&answer, VALUE) {
                        Verdict::First
                    } else if second {
                        Verdict::Second
                    } else {
                        let note = match &answer {
                            Err(SecretsError::OpenToOthers { mode, .. }) if *mode == m => {
                                ", which is the owner of one file with the mode of the other: \
                                 the mode is that of /bin/sh, and the owner check passed"
                            }
                            _ => "",
                        };
                        // Every value of a test is plainly made up.
                        Verdict::NotAllowed(format!("{:?}{note}", exposed(&answer)))
                    }
                }),
                folder: case,
                name,
                spare: None,
                first: Side::link("own.env"),
                second: Side::link("/bin/sh"),
                paced: false,
                calls_floor: CALLS,
                moves_floor: MOVES,
            }
        },
    );
}

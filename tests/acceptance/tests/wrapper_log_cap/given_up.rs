//! Case 31: a log that the wrapper gave up, and its result (specification, CS1 to CS3, CS6,
//! CW2, CW5, CE5, section 9.2; 019 M1 to M5; 121 J4). It is the test that 019 asks for: a
//! failed append together with a result that is still written.
//!
//! The failure is a folder at the temporary name of the log, which the test makes in the
//! attempt folder of its sandbox: the drop cannot create its new file. Nothing is stopped,
//! and no step has a timeout. From the moment the log is given up the test can see nothing
//! more in it, so the command writes only what cannot block: the rest of round 3, 11 290
//! bytes into a pipe that was empty when the round began, and round 4 to the other pipe,
//! which has held nothing so far. Then it ends by itself.

use pero_contracts::state::{Exit, LogStopCause};

use crate::support::{
    CAP, Case, GIVEUP, HEADER, Reference, assert_bytes, create_folder, giveup_round, names_in,
    read_bytes, size_of, t0_plus, wrapper_ends_with_0,
};

#[tokio::test(flavor = "local")]
async fn case_31_a_drop_that_fails_gives_the_log_up_and_the_result_says_so() {
    // `round(0)` to `round(3)`, the rounds that go to standard error.
    let rounds: Vec<Vec<Vec<u8>>> = (0..4).map(giveup_round).collect();
    let entries = rounds.concat();
    let s = |r: usize| size_of(&rounds[..=r].concat());

    // `stopped`: the header followed by the longest beginning of these entries that has at
    // most 65 525 bytes.
    let mut stopped = HEADER.to_vec();
    for entry in &entries {
        if stopped.len() + entry.len() > HEADER.len() + 65_525 {
            break;
        }
        stopped.extend_from_slice(entry);
    }
    // It is the file of the reference in front of its first drop, which is due in round 3.
    let mut reference = Reference::new(CAP);
    let mut before_the_drop = reference.bytes();
    for entry in &entries {
        if reference.push(entry.clone()) {
            break;
        }
        before_the_drop = reference.bytes();
    }
    assert_eq!(reference.drops(), 1, "the entries of GIVEUP cause no drop");
    assert_bytes(&stopped, &before_the_drop);
    assert!(
        HEADER.len() as u64 + s(2) < stopped.len() as u64
            && (stopped.len() as u64) < HEADER.len() as u64 + s(3),
        "the first drop is not due in round 3: {} bytes",
        stopped.len()
    );

    let case = Case::new();
    let started = case.start(case.step(GIVEUP).log_cap(65_536)).await;

    // Round 0 is in the log, so the log exists. The folder comes long before the first drop.
    case.wait_until_end_is(s(0));
    create_folder(&case.tmp);
    case.set_clock(1);
    case.write_go(0);

    case.wait_until_end_is(s(1));
    case.set_clock(2);
    case.write_go(1);

    case.wait_until_end_is(s(2));
    case.set_clock(3);
    case.write_go(2);

    // Round 3: the drop cannot create its temporary file, and the log stays as it was. A
    // look that finds bytes that are no beginning of `stopped` fails the case at once.
    case.wait_until_log_is(&stopped);
    case.set_clock(4);
    case.write_go(3);

    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    // The command was neither stopped nor blocked: it ran to its end.
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(result.ended_at, t0_plus(4));
    assert_eq!(read_bytes(&case.work.join("done.txt")), b"finished\n");

    // The result says that the log was given up.
    assert_eq!(result.log_stop, Some(LogStopCause::WriteFailed));
    let text = case.result_text();
    assert!(
        text.contains(r#""log_stop": "write_failed""#)
            || text.contains(r#""log_stop":"write_failed""#),
        "{text}"
    );

    // The final log is exactly `stopped`: a header of 11 bytes, no note, whole entries, and
    // a line feed at its end.
    assert_bytes(&log, &stopped);
    assert!(log.starts_with(HEADER));
    assert_eq!(log.last(), Some(&b'\n'));

    // The folder at the temporary name is as the test made it.
    assert!(case.tmp.is_dir());
    assert_eq!(names_in(&case.tmp), [""; 0]);
    assert_eq!(
        names_in(&case.attempt),
        [
            ".attempt-1.log.tmp",
            "attempt-1.log",
            "attempt-1.result.json"
        ]
    );
}

//! Cases 30, 32 and 36: a command that writes more than the cap of its log, and runs to its
//! end (specification, CW1, CW5, CK3, CK5, CK6, CF1, CF4, CF12, CR6, CV1, CS2, CS3; 019 M3,
//! M4).
//!
//! Nothing is stopped here, and no step has a timeout. Each command writes a round only when
//! the test has seen the round before in the log, and leaves by itself when the test does not
//! answer.

use pero_contracts::state::Exit;
use pero_contracts::step_log::{LogEntry, LogPosition};

use crate::support::{
    BIG, CAP, Case, GIVEUP, Reference, assert_bytes, big_round, giveup_round, names_in, read_after,
    read_bytes, size_of, t0_plus, wrapper_ends_with_0,
};

/// `S(r)` for every round of these: the sum of the bytes of the entries of the rounds 0 to r.
fn sums_of(rounds: &[Vec<Vec<u8>>]) -> Vec<u64> {
    let mut sums = Vec::new();
    let mut sum = 0;
    for round in rounds {
        sum += size_of(round);
        sums.push(sum);
    }
    sums
}

/// Checks that the final log is the file of the reference with the cap 65 536 for these
/// entries, that it has a note and that it has at most 65 536 bytes.
#[track_caller]
fn is_the_capped_log_of(log: &[u8], entries: &[Vec<u8>]) {
    let reference = Reference::of(CAP, entries);
    assert_bytes(log, &reference.bytes());

    assert!(reference.drops() >= 1, "the reference made no drop");
    let read = read_after(log, LogPosition::START);
    assert!(read.header.gap_at.is_some(), "the final log has no note");
    let notes = read
        .entries
        .iter()
        .filter(|(_, entry)| matches!(entry, LogEntry::Gap(_)))
        .count();
    assert_eq!(notes, 1);
    assert_eq!(read.next, LogPosition::new(size_of(entries)));
    assert!(log.len() as u64 <= CAP, "{} bytes", log.len());
    assert_eq!(log.last(), Some(&b'\n'));
}

#[tokio::test(flavor = "local")]
async fn case_30_a_large_output_keeps_its_head_and_its_tail_and_every_look_is_whole() {
    // The lines of the command as entries: `round(0)` to `round(15)`. A round has 17 090
    // bytes, and 17 290 from round 10 on.
    let rounds: Vec<Vec<Vec<u8>>> = (0..16).map(big_round).collect();
    let sums = sums_of(&rounds);
    assert_eq!(sums[0], 17_090);
    assert_eq!(sums[10] - sums[9], 17_290);
    assert_eq!(sums[15], 274_640);

    let case = Case::new();
    let started = case.start(case.step(BIG).log_cap(65_536)).await;
    for (r, sum) in (0..).zip(&sums) {
        // The command wrote this round and waits at its gate. It writes the next round only
        // when the test has seen this one in the log, by its end: the wrapper has read all
        // of it then, and the pipe is empty again. Every look found a whole version, or
        // failed the case. The clock is moved while the command waits.
        case.wait_until_end_is(*sum);
        case.set_clock(r + 1);
        case.write_go(r);
    }
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(result.log_stop, None);
    assert_eq!(result.ended_at, t0_plus(16));

    // Byte for byte the file of the reference: every entry of round r carries T0 + r s, and
    // the note carries the time of the entry that caused the latest drop.
    is_the_capped_log_of(&log, &rounds.concat());
    assert_eq!(
        names_in(&case.attempt),
        ["attempt-1.log", "attempt-1.result.json"]
    );
}

/// Cases 32 and 36: the step of GIVEUP with this cap given, which the wrapper takes as
/// 65 536, without a failure.
async fn giveup_runs_to_its_end_under_the_cap(given: u64) {
    // `round(0)` to `round(4)`: every round has 17 090 bytes as entries.
    let rounds: Vec<Vec<Vec<u8>>> = (0..5).map(giveup_round).collect();
    let sums = sums_of(&rounds);
    assert_eq!(sums, [17_090, 34_180, 51_270, 68_360, 85_450]);

    let case = Case::new();
    let started = case.start(case.step(GIVEUP).log_cap(given)).await;
    // The rounds 0 to 3, each seen in the log by its end before the command goes on. Round 3
    // passes the cap: the wrapper drops the middle, and the end of the log goes on.
    for (r, sum) in (0..4).zip(&sums) {
        case.wait_until_end_is(*sum);
        case.set_clock(r + 1);
        case.write_go(r);
    }
    // Round 4 goes to the other stream, and the command ends by itself.
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    // The `exit`, the `stop` and the two times of case 31.
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(result.ended_at, t0_plus(4));
    // A log that dropped its middle is not given up.
    assert_eq!(result.log_stop, None);
    let text = case.result_text();
    assert!(!text.contains("log_stop"), "{text}");

    assert_eq!(read_bytes(&case.work.join("done.txt")), b"finished\n");
    is_the_capped_log_of(&log, &rounds.concat());
    assert_eq!(
        names_in(&case.attempt),
        ["attempt-1.log", "attempt-1.result.json"]
    );
}

#[tokio::test(flavor = "local")]
async fn case_32_the_same_step_without_the_failure_has_no_log_stop() {
    giveup_runs_to_its_end_under_the_cap(65_536).await;
}

#[tokio::test(flavor = "local")]
async fn case_36_a_cap_below_the_smallest_is_the_smallest() {
    giveup_runs_to_its_end_under_the_cap(1).await;
}

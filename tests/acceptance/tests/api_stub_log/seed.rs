//! Cases 4 to 6: the step that this task adds to the check of a seed (specification, LS4 to
//! LS6 and 5.3; 151, RS8 and RS9).
//!
//! A test names the variant of `SeedError` and of `SeedLogError` that it expects and treats
//! every other result as a failure with a wildcard arm. No test matches either enum
//! exhaustively: a later task may add a variant.
//!
//! A log that a case expects to be refused has its one fault and is otherwise a log that a
//! stub accepts; the one exception is the note `gap(X, 0, 2)` of case 4, whose fault is its
//! `bytes`.

use pero_api::stub::{AttemptSeed, RunSeed, Seed, SeedError, SeedLogError, StepSeed};
use pero_contracts::state::{RunStatus, StepKey, StepStatus};
use pero_contracts::step_log::LogEncodeError;

use crate::seeds::{
    O, a, bad, bad_at, big, day, done, e1, e4, e6, edge, f1, g3, g4, log_e2, log_e4, m1, many,
    note_first, note_last, note_only, one, one_done, r_rf_with, r_rr_with, r_rs_with, retry, rf,
    rf_fetch, rf_hook, ro, rr, rr_first, rr_second, rs, run_of, run_start, rz, s1, six, steps, t1,
    t2, t3, txt, users, with, x,
};
use crate::support::{
    ALICE, addr, assert_accepted, assert_refused_with, chain, key, m, new_stub, refused_log, show,
    space, start, step, ts,
};
use crate::values::{UNREAD, YL};

/// `Entry { step: fetch, attempt: 1, index, source }`.
fn entry(index: usize, source: LogEncodeError) -> SeedLogError {
    SeedLogError::Entry {
        step: key("fetch"),
        attempt: 1,
        index,
        source,
    }
}

/// `End { step: fetch, attempt: 1 }`.
fn end() -> SeedLogError {
    SeedLogError::End {
        step: key("fetch"),
        attempt: 1,
    }
}

/// The line feed of `bad`.
fn line_feed() -> LogEncodeError {
    LogEncodeError::LineFeed { index: 3 }
}

#[test]
fn case_04_a_log_that_cannot_be_the_log_of_a_step_is_refused() {
    let rows: Vec<(&str, Seed, SeedLogError)> = vec![
        (
            "A.e1.bad",
            one(with(a(), &[e1(), bad()])),
            entry(1, line_feed()),
        ),
        (
            "a line of 16385 bytes",
            one(a().line(x(), O, "a".repeat(16_385))),
            entry(0, LogEncodeError::TextTooLong { len: 16_385 }),
        ),
        (
            "A.e1.gap(X, 0, 2)",
            one(e1().on(a()).gap(x(), 0, 2)),
            entry(1, LogEncodeError::EmptyGap { bytes: 0, lines: 2 }),
        ),
        (
            "A.e1.gap(X, 86, 0)",
            one(e1().on(a()).gap(x(), 86, 0)),
            entry(
                1,
                LogEncodeError::EmptyGap {
                    bytes: 86,
                    lines: 0,
                },
            ),
        ),
        (
            "A.e1.g3.e4.g4",
            one(with(a(), &[e1(), g3(), e4(), g4()])),
            SeedLogError::SecondNote {
                step: key("fetch"),
                attempt: 1,
                index: 3,
            },
        ),
        (
            "A.gap(X, 18446744073709551615, 1)",
            one(a().gap(x(), 18_446_744_073_709_551_615, 1)),
            end(),
        ),
        (
            "A.gap(X, 18446744073709551585, 1).e6, whose end is u64::MAX",
            one(e6().on(a().gap(x(), 18_446_744_073_709_551_585, 1))),
            end(),
        ),
        (
            "A.e1.gap(X, 18446744073709551605, 1).e6, whose end is beyond u64::MAX",
            one(e6().on(e1().on(a()).gap(x(), 18_446_744_073_709_551_605, 1))),
            end(),
        ),
        (
            "A.e1.bad of an attempt that has ended, of a step with the status success",
            one_done(with(a(), &[e1(), bad()])),
            entry(1, line_feed()),
        ),
    ];
    for (what, seed, cause) in rows {
        assert_refused_with(what, new_stub(seed), &ro(), &cause);
    }

    // A missing log has nothing to check.
    assert_accepted("one(A.bad.without_log())", one(bad().on(a()).without_log()));
    // The seeds beside the bounds.
    assert_accepted(
        "a line of 16384 bytes",
        one(a().line(x(), O, "a".repeat(16_384))),
    );
    assert_accepted(
        "a note that ends at u64::MAX − 1",
        one(a().gap(x(), 18_446_744_073_709_551_614, 1)),
    );
    assert_accepted("one(EDGE(A))", one(edge().on(a())));

    // The names of the place: the second attempt of another step, in another run.
    let second = with(rr_second(), &[t3(), bad_at("04:01:03.500")]);
    assert_refused_with(
        "R_RR with a line feed in the log of the second attempt of transform",
        new_stub(users().run(r_rr_with(with(rr_first(), &[t1(), t2()]), second))),
        &rr(),
        &SeedLogError::Entry {
            step: key("transform"),
            attempt: 2,
            index: 1,
            source: line_feed(),
        },
    );
    // And the command of a hook.
    let hook = with(rf_hook(), &[m1()])
        .gap(ts("2026-12-09T03:00:05.300Z"), 86, 2)
        .gap(ts("2026-12-09T03:00:05.400Z"), 131, 3);
    assert_refused_with(
        "R_RF with two notes in the log of on_failure.0",
        new_stub(users().run(r_rf_with(with(rf_fetch(), &[f1()]), hook))),
        &rf(),
        &SeedLogError::SecondNote {
            step: key("on_failure.0"),
            attempt: 1,
            index: 2,
        },
    );
}

/// The members of a cause that is `Entry`.
#[track_caller]
fn entry_of(what: &str, cause: SeedLogError) -> (StepKey, u32, usize, LogEncodeError) {
    match cause {
        SeedLogError::Entry {
            step,
            attempt,
            index,
            source,
        } => (step, attempt, index, source),
        other => panic!("{what}: not Entry: {other:?}"),
    }
}

/// The run at `RF` with a line feed in the log of `fetch` and this attempt of the hook.
fn rf_with_bad_fetch(hook: AttemptSeed) -> RunSeed {
    r_rf_with(
        with(rf_fetch(), &[f1(), bad_at("2026-12-09T03:00:01.600Z")]),
        hook,
    )
}

/// The result is `Err(SeedError::NoSpace { space })` with `ghost`.
#[track_caller]
fn assert_no_ghost<T>(what: &str, result: Result<T, SeedError>) {
    match result {
        Ok(_) => panic!("{what}: accepted"),
        Err(SeedError::NoSpace { space: found }) => assert_eq!(found, space("ghost"), "{what}"),
        Err(other) => panic!("{what}: not NoSpace: {}", chain(&other)),
    }
}

/// The result is `Err(SeedError::RunCopy { run_id, .. })` with the run id of `RZ`.
#[track_caller]
fn assert_copy_of_rz<T>(what: &str, result: Result<T, SeedError>) {
    match result {
        Ok(_) => panic!("{what}: accepted"),
        Err(SeedError::RunCopy { run_id, .. }) => assert_eq!(run_id, rz().run_id, "{what}"),
        Err(other) => panic!("{what}: not RunCopy: {}", chain(&other)),
    }
}

#[test]
fn case_05_the_check_of_a_log_comes_last_and_goes_in_the_order_of_the_seed() {
    let ghost = addr("ghost", "portal-export", rz().run_id.as_str());
    let bad_one = || one(bad().on(a()));
    let fetch = key("fetch");

    // 1. Step 6 before step 8.
    assert_no_ghost(
        "a run in ghost beside a refused log",
        new_stub(bad_one().run(RunSeed::new(&ghost, 1, YL, RunStatus::Queued, day()))),
    );

    // 2. Step 7 before step 8, though the run of the log comes first.
    assert!(ro().run_id < rz().run_id, "RO comes before RZ");
    assert_copy_of_rz(
        "a copy that does not read beside a refused log",
        new_stub(bad_one().run(RunSeed::new(&rz(), 1, UNREAD, RunStatus::Queued, day()))),
    );

    // 3. The order of the runs: the space first, and then the run id.
    let what = "refused logs in RO and in RS";
    assert!(rs().space < ro().space, "sandbox comes before team");
    let cause = refused_log(
        what,
        new_stub(bad_one().run(r_rs_with(with(a(), &[s1(), bad()])))),
        &rs(),
    );
    let (found_step, attempt, index, _) = entry_of(what, cause);
    assert_eq!((&found_step, attempt, index), (&fetch, 1, 1), "{what}");

    let what = "refused logs in RO and in RF";
    assert!(rf().run_id < ro().run_id, "RF has the lesser run id");
    let cause = refused_log(
        what,
        new_stub(bad_one().run(rf_with_bad_fetch(with(rf_hook(), &[m1()])))),
        &rf(),
    );
    let (_, _, index, _) = entry_of(what, cause);
    assert_eq!(index, 1, "{what}");

    // 4. The order of the steps. A step before a command of a hook.
    let what = "refused logs of fetch and of on_failure.0";
    assert!(fetch < key("on_failure.0"), "{what}: the order of StepKey");
    let hook = with(rf_hook(), &[m1(), bad_at("2026-12-09T03:00:05.300Z")]);
    let cause = refused_log(what, new_stub(users().run(rf_with_bad_fetch(hook))), &rf());
    let (found_step, ..) = entry_of(what, cause);
    assert_eq!(found_step, fetch, "{what}");

    // Two steps by their ids, set in the other order.
    let what = "refused logs of transform and of fetch";
    assert!(fetch < key("transform"), "{what}: the order of StepKey");
    let transform = AttemptSeed::new(1, ts("2026-12-10T03:00:08.000Z"));
    let run = run_start()
        .step(
            StepSeed::new(step("transform"), StepStatus::Running)
                .attempt(bad_at("03:00:08.500").on(transform)),
        )
        .step(
            StepSeed::new(step("fetch"), StepStatus::Success)
                .attempt(done(with(a(), &[e1(), bad()]))),
        );
    let cause = refused_log(what, new_stub(users().run(run)), &ro());
    let (found_step, attempt, index, _) = entry_of(what, cause);
    assert_eq!((&found_step, attempt, index), (&fetch, 1, 1), "{what}");

    // 5. The order of the attempts.
    let what = "refused logs of both attempts of transform";
    let cause = refused_log(
        what,
        new_stub(users().run(r_rr_with(
            with(rr_first(), &[t1(), t2(), bad_at("04:00:02.950")]),
            with(rr_second(), &[t3(), bad_at("04:01:03.500")]),
        ))),
        &rr(),
    );
    let (_, attempt, index, _) = entry_of(what, cause);
    assert_eq!((attempt, index), (1, 2), "{what}");

    // 6. The order within a log.
    let what = "A.g3.g4.bad";
    match refused_log(what, new_stub(one(with(a(), &[g3(), g4(), bad()]))), &ro()) {
        SeedLogError::SecondNote { index, .. } => assert_eq!(index, 1, "{what}"),
        other => panic!("{what}: not SecondNote: {other:?}"),
    }

    let what = "A.bad.g3.g4";
    let cause = refused_log(what, new_stub(one(with(a(), &[bad(), g3(), g4()]))), &ro());
    let (_, _, index, source) = entry_of(what, cause);
    assert_eq!((index, source), (0, line_feed()), "{what}");

    // `encode` is asked before the note is counted.
    let what = "A.e1.g3.gap(X, 0, 0)";
    let cause = refused_log(
        what,
        new_stub(one(with(a(), &[e1(), g3()]).gap(x(), 0, 0))),
        &ro(),
    );
    let (_, _, index, source) = entry_of(what, cause);
    assert_eq!(
        (index, source),
        (2, LogEncodeError::EmptyGap { bytes: 0, lines: 0 }),
        "{what}"
    );

    // The entries before the end.
    let what = "A.gap(X, 18446744073709551615, 1).bad";
    let cause = refused_log(
        what,
        new_stub(one(bad().on(a().gap(x(), 18_446_744_073_709_551_615, 1)))),
        &ro(),
    );
    let (_, _, index, _) = entry_of(what, cause);
    assert_eq!(index, 1, "{what}");

    // 7. `set_run` makes the same steps for its run, in the same order.
    let s = start(one(log_e2().on(a())));
    let bad_fetch = || StepSeed::new(step("fetch"), StepStatus::Running).attempt(bad().on(a()));
    assert_no_ghost(
        "set_run of a run in ghost with a refused log",
        s.stub
            .set_run(RunSeed::new(&ghost, 1, YL, RunStatus::Queued, day()).step(bad_fetch())),
    );
    assert_copy_of_rz(
        "set_run of a run with a copy that does not read and a refused log",
        s.stub
            .set_run(RunSeed::new(&rz(), 1, UNREAD, RunStatus::Queued, day()).step(bad_fetch())),
    );
    // Step 6 comes before step 7 (151, RV2 with RS9).
    assert_no_ghost(
        "set_run of a run in ghost with a copy that does not read",
        s.stub
            .set_run(RunSeed::new(&ghost, 1, UNREAD, RunStatus::Queued, day())),
    );
    assert_refused_with(
        "set_run(run_of(A.bad))",
        s.stub.set_run(run_of(bad().on(a()))),
        &ro(),
        &entry(0, line_feed()),
    );
    s.assert_unchanged();
}

#[test]
fn case_06_the_check_refuses_no_other_log() {
    // Whether the tail of `fetch` of `RO` is answered 200 for the seed; the cases 29, 32 and
    // 38 read the logs of the others.
    let rows: Vec<(&str, Seed, bool)> = vec![
        ("RETRY", retry(), true),
        ("one(A.without_log())", one(a().without_log()), true),
        (
            "one_done(A.without_log())",
            one_done(a().without_log()),
            false,
        ),
        ("one_done(A)", one_done(a()), true),
        ("one(NOTE_ONLY(A))", one(note_only().on(a())), true),
        ("one(NOTE_FIRST(A))", one(note_first().on(a())), true),
        ("one(NOTE_LAST(A))", one(note_last().on(a())), true),
        ("one(E4(A))", one(log_e4().on(a())), true),
        ("one(TXT(A))", one(txt().on(a())), true),
        ("one(A.big)", one(big().on(a())), true),
        ("one(MANY(A))", one(many().on(a())), true),
        ("one(EDGE(A))", one(edge().on(a())), true),
        ("STEPS", steps(), false),
        ("SIX", six(), false),
    ];
    for (what, seed, read) in rows {
        assert_accepted(what, seed.clone());
        let s = start(seed);
        s.assert_unchanged();
        if read {
            let answer = s.log(ALICE, &ro(), "fetch", m());
            assert_eq!(answer.0, 200, "{what}: the tail is {}", show(&answer));
            s.assert_unchanged();
        }
    }
}

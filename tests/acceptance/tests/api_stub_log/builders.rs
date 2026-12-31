//! Cases 1 to 3: the log of an attempt as the builders state it (specification, LS1 to LS3,
//! 5.2 and 5.3). No stub is started.
//!
//! These cases call the builders with values that a stub would refuse or that a later task
//! may refuse: an entry with a line feed, a note for nothing, an entry with `continued` that
//! nothing precedes. A builder compares what it is given with nothing, and the results are
//! given to no stub.

use std::error::Error;
use std::fmt::Debug;

use pero_api::stub::{AttemptSeed, RUN_LOG_SLACK, RunSeed, SeedLogError, StepSeed};
use pero_contracts::state::{FailureReason, StepStatus};
use pero_contracts::step_log::LogEntry;

use crate::seeds::{
    E, O, a, bad, done, e1, e2, e3, e5, e7, g3, log_e2, log_e3, one, ro, run_of, with,
};
use crate::support::{assert_doc, at, step, ts};
use crate::values::{J_E1, J_E2, J_E3, J_E4, J_E5, J_E6, J_E7, J_G3, SS_A};

/// `[J(a),J(b)]`: the JSON text of a list of entries.
fn list(texts: &[&str]) -> String {
    format!("[{}]", texts.join(","))
}

#[test]
fn case_01_the_three_functions_add_the_entries_in_the_order_of_the_calls() {
    // 1. A new attempt has a log with no entry.
    let no_entries: &[LogEntry] = &[];
    assert_eq!(a().log(), Some(no_entries));
    assert_doc("A.log()", &a().log(), "[]");

    // 2. `line` gives `continued` false, `continued` gives it true, and `gap` gives the note.
    assert_doc(
        "E2(A).log()",
        &log_e2().on(a()).log(),
        &list(&[J_E1, J_E2, J_E3, J_E4, J_E5]),
    );
    assert_doc(
        "E3(A).log()",
        &log_e3().on(a()).log(),
        &list(&[J_E1, J_G3, J_E4, J_E5, J_E6]),
    );

    // 3. The order is the order of the calls: nothing is sorted, and nothing is joined.
    assert_doc(
        "A.e3.e1.log()",
        &with(a(), &[e3(), e1()]).log(),
        &list(&[J_E3, J_E1]),
    );
    assert_doc(
        "A.e1.e1.log()",
        &with(a(), &[e1(), e1()]).log(),
        &list(&[J_E1, J_E1]),
    );

    // 4. A builder refuses nothing.
    assert_doc(
        "A.bad.log()",
        &bad().on(a()).log(),
        r#"[{"kind":"line","at":"2026-12-10T03:00:03.000Z","stream":"out","continued":false,"text":"two\nlines"}]"#,
    );
    assert_doc(
        "the log of a note for nothing",
        &a().gap(ts("2026-12-10T03:00:05.100Z"), 0, 0).log(),
        r#"[{"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":0,"lines":0}]"#,
    );

    // 5. `text` takes a `&str` and a `String`.
    let t = at("03:00:03.004");
    assert_eq!(a().line(t, O, "done"), a().line(t, O, String::from("done")));
    assert_eq!(
        a().continued(t, O, "done"),
        a().continued(t, O, String::from("done"))
    );

    // 6. A log does not change the attempt: a step state holds none.
    assert_doc(
        "the step states of run_of(E2(A))",
        &run_of(log_e2().on(a())).step_states(),
        SS_A,
    );
    assert_doc(
        "the step states of run_of(A)",
        &run_of(a()).step_states(),
        SS_A,
    );
    assert_doc(
        "the step states of run_of(A.without_log())",
        &run_of(a().without_log()).step_states(),
        SS_A,
    );

    // 7. The functions of 151 do not change the log.
    let stated = log_e2()
        .on(a())
        .ended_at(ts("2026-12-10T03:00:07.000Z"))
        .exit_code(0)
        .signal(15)
        .reason(FailureReason::Timeout)
        .detail("x")
        .process(4242, "linux:1:2");
    assert_eq!(stated.log(), log_e2().on(a()).log());
    assert_doc(
        "the log after the functions of 151",
        &stated.log(),
        &list(&[J_E1, J_E2, J_E3, J_E4, J_E5]),
    );
}

#[test]
fn case_02_without_log_leaves_nothing_where_the_log_would_be() {
    assert_eq!(a().without_log().log(), None);
    assert_eq!(log_e2().on(a()).without_log().log(), None);

    // A later call starts a new log that holds that one entry.
    assert_doc(
        "E2(A).without_log().e7.log()",
        &e7().on(log_e2().on(a()).without_log()).log(),
        &list(&[J_E7]),
    );
    assert_doc(
        "A.without_log().g3.log()",
        &g3().on(a().without_log()).log(),
        &list(&[J_G3]),
    );
    assert_doc(
        "A.without_log().e5.log()",
        &e5().on(a().without_log()).log(),
        &list(&[J_E5]),
    );

    // `without_log()` of an attempt that has no log changes nothing.
    assert_eq!(a().without_log().without_log(), a().without_log());
}

/// The bounds that the specification gives the builders and the error of a log (5.2, 5.3).
fn bounds<T: Clone + Debug + PartialEq + Eq + Send + Sync + 'static>() {}

/// `SeedLogError` is an error.
fn is_an_error<T: Error>() {}

/// `RUN_LOG_SLACK` is a `u32`. Its value is written nowhere.
fn is_a_u32(_: u32) {}

#[test]
fn case_03_equality_takes_the_log_in() {
    let e2_of_a = || log_e2().on(a());
    let fetch =
        |attempt: AttemptSeed| StepSeed::new(step("fetch"), StepStatus::Running).attempt(attempt);

    // 1. A value equals itself, built again, and its clone.
    assert_eq!(a(), a());
    assert_eq!(e2_of_a(), e2_of_a());
    assert_eq!(e2_of_a().clone(), e2_of_a());

    // 2. Another log is another value: an entry more, another order, a missing log, a part of
    // a line in the place of a line, another stream.
    assert_ne!(e1().on(a()), a());
    assert_ne!(with(a(), &[e1(), e2()]), with(a(), &[e2(), e1()]));
    assert_ne!(a(), a().without_log());
    assert_ne!(
        e1().on(a()),
        a().continued(ts("2026-12-10T03:00:02.500Z"), O, "fetching page 1")
    );
    assert_ne!(
        e1().on(a()),
        a().line(ts("2026-12-10T03:00:02.500Z"), E, "fetching page 1")
    );

    // 3. `without_log` forgets the entries, and a later entry starts a new log.
    assert_eq!(e1().on(a()).without_log(), a().without_log());
    assert_eq!(e1().on(a().without_log()), e1().on(a()));

    // 4. The calls of a log and the calls of 151 do not see each other's order.
    assert_eq!(done(e1().on(a())), e1().on(done(a())));

    // 5. A step keeps the log of the attempt that it is given.
    assert_ne!(fetch(e2_of_a()), fetch(a()));
    assert_eq!(fetch(e2_of_a()), fetch(e2_of_a()));
    assert_eq!(fetch(a()), fetch(a()));

    // 6. So does a run, though its documents do not depend on a log.
    let (with_log, without): (RunSeed, RunSeed) = (run_of(e2_of_a()), run_of(a()));
    assert_ne!(with_log, without);
    assert_eq!(with_log.state(), without.state());
    assert_eq!(with_log.context(), without.context());
    assert_eq!(with_log.yaml(), without.yaml());
    assert_eq!(with_log.step_states(), without.step_states());
    assert_eq!(run_of(e2_of_a()), run_of(e2_of_a()));

    // 7. And a seed.
    assert_ne!(one(e2_of_a()), one(a()));
    assert_eq!(one(e2_of_a()), one(e2_of_a()));
    assert_eq!(one(e2_of_a()).run_seed(&ro()), Some(&run_of(e2_of_a())));
    assert_ne!(one(e2_of_a()).run_seed(&ro()), Some(&run_of(a())));

    // 8. The bounds of the interface.
    bounds::<AttemptSeed>();
    bounds::<StepSeed>();
    bounds::<RunSeed>();
    bounds::<SeedLogError>();
    is_an_error::<SeedLogError>();
    is_a_u32(RUN_LOG_SLACK);
}

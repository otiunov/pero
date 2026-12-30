//! Case 7: the stub as a value (specification, LS6 and LS7; 151, RV2 to RV4).
//!
//! This case is no walk: it replaces a log by a shorter one, by a missing one and by the
//! first again, to hold that `set_run` compares the new log with nothing. An answer of the
//! stub and of the stub made from its snapshot are each compared with the value of the test
//! cases, and not with each other.

use std::sync::Arc;

use pero_api::stub::{SeedLogError, Stub};
use pero_contracts::step_log::LogEncodeError;

use crate::seeds::{a, bad, e1, log_e1, log_e2, log_e3, one, one_done, ro, run_done, run_of, with};
use crate::support::{
    ALICE, Expected, assert_log, assert_refused_with, chain, got, items, key, log_on, m, start,
};

#[test]
fn case_07_set_run_puts_a_log_in_place_and_the_snapshot_holds_it() {
    let s = start(one(log_e2().on(a())));
    let tail = |what: &str, expected: Expected| {
        assert_log(what, &s.log(ALICE, &ro(), "fetch", m()), &expected);
    };

    // 1. A log that is refused changes nothing.
    let before = s.snapshot();
    assert_refused_with(
        "set_run(run_of(A.e1.bad))",
        s.stub.set_run(run_of(with(a(), &[e1(), bad()]))),
        &ro(),
        &SeedLogError::Entry {
            step: key("fetch"),
            attempt: 1,
            index: 1,
            source: LogEncodeError::LineFeed { index: 3 },
        },
    );
    s.assert_state(&before);
    tail("the tail after a refused set_run", log_e2().whole());

    // 2. A later version of the log.
    s.set_run(run_of(log_e3().on(a())));
    s.assert_state(&one(log_e3().on(a())));
    assert_eq!(
        s.snapshot().run_seed(&ro()),
        Some(&run_of(log_e3().on(a())))
    );
    tail("the tail of E3", log_e3().whole());

    // 3. A log is replaced by a shorter one.
    s.set_run(run_of(log_e1().on(a())));
    tail("the tail of E1", log_e1().whole());

    // 4. By a missing one.
    s.set_run(run_of(a().without_log()));
    tail("the tail of a missing log", got(items![], 0));

    // 5. By the first again, of an attempt that has ended.
    s.set_run(run_done(log_e2().on(a())));
    tail("the tail of E2, ended", log_e2().whole().ended());
    s.assert_state(&one_done(log_e2().on(a())));

    // 6. The stub made from the snapshot answers as the stub does.
    let other = match Stub::new(s.snapshot(), Arc::new(s.clock.clone())) {
        Ok(other) => other,
        Err(error) => panic!("the snapshot is refused as a seed: {}", chain(&error)),
    };
    assert_log(
        "the tail of E2, ended, from the stub of the snapshot",
        &log_on(&other, ALICE, &ro(), "fetch", &m()),
        &log_e2().whole().ended(),
    );
    assert_log(
        "attempt 1, after 97, limit 1 from the stub of the snapshot",
        &log_on(
            &other,
            ALICE,
            &ro(),
            "fetch",
            &m().attempt(1).after(97).limit(1),
        ),
        &got(items![e3 @ 97], 131).more().ended(),
    );
    assert!(other.snapshot() == s.snapshot());
}

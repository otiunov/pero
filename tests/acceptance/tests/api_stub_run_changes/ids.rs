//! Cases 10 and 11: the search for a run id whose address is free (specification, ID1 to
//! ID3, CG3 and CG6; 5.1 and 5.7).
//!
//! No test writes the value of `RUN_ID_TRIES`: the seeds that fill the addresses of a start
//! are built from the constant, `N` below. The message of the answer `internal` is checked
//! for its form alone.

use pero_contracts::RunId;

use crate::seeds::{ch, full, n1_at, with_marks, with_x, x};
use crate::support::{BOB, addr, assert_internal, assert_json, id, start, t, tries};
use crate::values::{I0, I1, I2, run_of, s_n1_at};

#[test]
fn case_10_a_start_passes_the_addresses_that_are_taken() {
    // `I0`, `I1` and `I2` are the run ids of the clock `T(0)` and the entropies 0, 1 and 2.
    for (entropy, text) in [(0, I0), (1, I1), (2, I2)] {
        assert_eq!(
            RunId::new(t(0), entropy),
            id(text),
            "the run id of T(0) and the entropy {entropy}"
        );
    }

    // An unusable mark at the first id and a run at the second: the third is taken.
    let seed = ch()
        .unusable_run(&addr("sandbox", "adhoc-report", I0))
        .run(x(1));
    let s = start(seed.clone());
    assert_json(
        "run_start(bob, sandbox, adhoc-report), with a mark at I0 and a run at I1",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(&s_n1_at(I2)),
    );
    s.assert_state(&seed.run(n1_at(id(I2))).entropy(3));
    // The run that stood in the way is as it was.
    s.assert_run(&x(1));

    // An entropy that gives the suffix `0000` again, where a run stands.
    let seed = ch().run(x(0)).entropy(1_679_616);
    let s = start(seed.clone());
    assert_json(
        "run_start(bob, sandbox, adhoc-report), with the entropy 1679616 and a run at I0",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(&s_n1_at(I1)),
    );
    s.assert_state(&seed.run(n1_at(id(I1))).entropy(1_679_618));
}

#[test]
fn case_11_a_start_answers_internal_when_every_address_that_it_tries_is_taken() {
    let n = tries();

    // A run at each of the `N` ids from the entropy 0.
    let s = start(full());
    assert_internal(
        "run_start(bob, sandbox, adhoc-report), with a run at every id that it tries",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
    );
    s.assert_unchanged();

    // The same from the entropy 7: the ids of 7 to `N + 6`.
    let s = start(with_x(ch().entropy(7), 7..n + 7));
    assert_internal(
        "run_start(bob, sandbox, adhoc-report), with the entropy 7 and a run at every id that it tries",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
    );
    s.assert_unchanged();

    // One id less is taken: the last try finds its address free.
    let seed = with_x(ch(), 0..n - 1);
    let s = start(seed.clone());
    let last = RunId::new(t(0), n - 1);
    assert_json(
        "run_start(bob, sandbox, adhoc-report), with a run at every id but the last",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
        &run_of(&s_n1_at(last.as_str())),
    );
    s.assert_state(&seed.run(n1_at(last)).entropy(n));

    // An unusable mark takes its id as a run does.
    let s = start(with_marks(ch(), 0..n));
    assert_internal(
        "run_start(bob, sandbox, adhoc-report), with an unusable mark at every id that it tries",
        &s.run_start(BOB, "sandbox", "adhoc-report"),
    );
    s.assert_unchanged();
}

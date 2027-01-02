//! Section 7 of the test cases, direct cases: the decision before a run is created. The
//! cases 34 to 41.

use std::pin::pin;

use pero_contracts::api::RunRef;
use pero_contracts::workflow::OnOverlap;
use pero_engine::Gate;
use pero_scheduler::{Limits, OverlapError, Reservation};

use crate::own::{
    allowed, assert_busy, assert_queue_taken, busy, gate, max, open_gate, pending, queue_taken,
    ready, refusal, reserve_w, run_w, space, spaces_s, wf,
};
use crate::support::{demo, w};

/// The answer of a row of the table of L33.
#[derive(Clone, Copy, Debug)]
enum Answer {
    Allowed,
    Busy,
    QueueTaken,
}

/// One row of the table of L33.
#[derive(Clone, Copy, Debug)]
struct Row {
    max_runs: u32,
    on_overlap: OnOverlap,
    holding: u32,
    waiting: u32,
    answer: Answer,
}

const fn row(
    max_runs: u32,
    on_overlap: OnOverlap,
    holding: u32,
    waiting: u32,
    answer: Answer,
) -> Row {
    Row {
        max_runs,
        on_overlap,
        holding,
        waiting,
        answer,
    }
}

/// The table of L33, row by row.
const TABLE: [Row; 12] = [
    row(1, OnOverlap::Skip, 0, 0, Answer::Allowed),
    row(1, OnOverlap::Skip, 1, 0, Answer::Busy),
    row(1, OnOverlap::Skip, 0, 1, Answer::Busy),
    row(1, OnOverlap::Queue, 1, 0, Answer::Allowed),
    row(1, OnOverlap::Queue, 1, 1, Answer::QueueTaken),
    row(1, OnOverlap::Queue, 0, 1, Answer::Allowed),
    row(1, OnOverlap::Queue, 0, 2, Answer::QueueTaken),
    row(2, OnOverlap::Skip, 1, 0, Answer::Allowed),
    row(2, OnOverlap::Skip, 1, 1, Answer::Busy),
    row(2, OnOverlap::Queue, 2, 0, Answer::Allowed),
    row(1, OnOverlap::Queue, 3, 0, Answer::Allowed),
    row(1, OnOverlap::Queue, 3, 1, Answer::QueueTaken),
];

/// "holding" of a row: so many `run_again` permits of `demo/w`, which the caller keeps.
fn holding(limits: &Limits, row: &Row) -> Vec<<Limits as Gate>::RunPermit> {
    let workflow = wf(row.max_runs);
    let mut permits = Vec::new();
    for number in 0..row.holding {
        let run = run_w(100 + number);
        let mut again = pin!(limits.run_again(&run, &workflow));
        permits.push(ready("run_again of a run that holds", again.as_mut()));
    }
    permits
}

/// Fails unless `reserve` of the row gives the answer of the row.
fn assert_row(limits: &Limits, row: &Row) {
    let answer = reserve_w(limits, row.max_runs, row.on_overlap);
    match row.answer {
        Answer::Allowed => drop(allowed(&format!("{row:?}"), answer)),
        Answer::Busy => {
            assert_eq!(
                refusal(&format!("{row:?}"), answer),
                busy(row.max_runs),
                "{row:?}"
            );
        }
        Answer::QueueTaken => {
            assert_eq!(
                refusal(&format!("{row:?}"), answer),
                queue_taken(row.max_runs),
                "{row:?}"
            );
        }
    }
}

/// Case 34: the table of L33, with reservations as the runs that wait.
#[tokio::test(flavor = "local")]
async fn case_34_the_table_of_l33() {
    let s = spaces_s();
    for row in &TABLE {
        let limits = open_gate(8, &s.spaces);
        let _permits = holding(&limits, row);
        // A reservation that is allowed whatever the row says: its own `max_runs` is far
        // above everything the row holds.
        let _reservations: Vec<Reservation> = (0..row.waiting)
            .map(|_| {
                allowed(
                    "a reservation that waits",
                    reserve_w(&limits, 100, OnOverlap::Skip),
                )
            })
            .collect();

        assert_row(&limits, row);
    }
}

/// Case 35: the same table with requests that wait, on a held gate.
#[tokio::test(flavor = "local")]
async fn case_35_the_same_table_with_requests_that_wait() {
    let s = spaces_s();
    let mut rows = 0;
    for row in TABLE.iter().filter(|row| row.waiting > 0) {
        rows += 1;
        let limits = gate(8, &s.spaces);
        let _permits = holding(&limits, row);
        let workflow = wf(row.max_runs);
        let runs: Vec<RunRef> = (0..row.waiting).map(|number| run_w(200 + number)).collect();
        let mut requests = Vec::new();
        for run in &runs {
            let mut request = Box::pin(limits.run(run, &workflow));
            pending("Gate::run on the held gate", request.as_mut());
            requests.push(request);
        }

        assert_row(&limits, row);
        drop(requests);
    }
    assert_eq!(rows, 6, "the rows with waiting 1 or 2");
}

/// Case 36: the errors, with their fields and their texts.
#[tokio::test(flavor = "local")]
async fn case_36_the_errors() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (held, one) = (run_w(1), wf(1));
    let mut again = pin!(limits.run_again(&held, &one));
    let _permit = ready("run_again of demo/w", again.as_mut());

    let error = refusal("reserve with Skip", reserve_w(&limits, 1, OnOverlap::Skip));
    assert_eq!(
        error,
        OverlapError::Busy {
            space: demo(),
            workflow: w(),
            max_runs: max(1),
        }
    );
    assert_eq!(
        error.to_string(),
        "workflow w in the space demo is at its limit of parallel runs (1): a further run is \
         skipped"
    );

    let _kept = allowed(
        "the first reserve with Queue",
        reserve_w(&limits, 1, OnOverlap::Queue),
    );
    let error = refusal(
        "the second reserve with Queue",
        reserve_w(&limits, 1, OnOverlap::Queue),
    );
    assert_eq!(
        error,
        OverlapError::QueueTaken {
            space: demo(),
            workflow: w(),
            max_runs: max(1),
        }
    );
    assert_eq!(
        error.to_string(),
        "workflow w in the space demo is at its limit of parallel runs (1) and a run already \
         waits: the queue holds one run"
    );
}

/// Case 37: a refusal changes nothing.
#[tokio::test(flavor = "local")]
async fn case_37_a_refusal_changes_nothing() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (held, one) = (run_w(1), wf(1));
    let mut again = pin!(limits.run_again(&held, &one));
    let permit = ready("run_again of demo/w", again.as_mut());

    assert_busy("the first reserve with Skip", &limits, 1);
    assert_busy("the second reserve with Skip", &limits, 1);
    assert_busy("the third reserve with Skip", &limits, 1);

    drop(permit);
    let _reservation = allowed(
        "reserve after the drop of the permit",
        reserve_w(&limits, 1, OnOverlap::Skip),
    );
}

/// Case 38: a reservation that is dropped.
#[tokio::test(flavor = "local")]
async fn case_38_a_reservation_that_is_dropped() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);

    let first = allowed("the first reserve", reserve_w(&limits, 1, OnOverlap::Skip));
    assert_busy("the second reserve, while the first is kept", &limits, 1);

    drop(first);
    let _third = allowed(
        "the third reserve, after the drop of the first",
        reserve_w(&limits, 1, OnOverlap::Skip),
    );
}

/// Case 39: a reservation delays no request.
#[tokio::test(flavor = "local")]
async fn case_39_a_reservation_delays_no_request() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let _reservation = allowed(
        "the reservation of demo/w",
        reserve_w(&limits, 1, OnOverlap::Skip),
    );
    let (asking, one) = (run_w(1), wf(1));

    let mut request = pin!(limits.run(&asking, &one));
    let _permit = ready("Gate::run beside a reservation", request.as_mut());

    assert_queue_taken(
        "reserve with Queue, one run holding and one reservation waiting",
        &limits,
        1,
    );
}

/// Case 40: `reserve` does not look at the state of the gate or at the configuration.
#[tokio::test(flavor = "local")]
async fn case_40_reserve_does_not_look_at_the_gate_or_the_configuration() {
    let s = spaces_s();
    let limits = gate(8, &s.spaces);
    let ghost = space("ghost");

    let _kept = allowed(
        "the first reserve of ghost/w, on the held gate",
        limits.reserve(&ghost, &w(), max(1), OnOverlap::Skip),
    );
    let error = refusal(
        "the second reserve of ghost/w",
        limits.reserve(&ghost, &w(), max(1), OnOverlap::Skip),
    );
    assert_eq!(
        error,
        OverlapError::Busy {
            space: ghost,
            workflow: w(),
            max_runs: max(1),
        }
    );
}

/// Case 41: a request that was served counts as holding.
#[tokio::test(flavor = "local")]
async fn case_41_a_request_that_was_served_counts_as_holding() {
    let s = spaces_s();
    let limits = open_gate(8, &s.spaces);
    let (r1, r2, one) = (run_w(1), run_w(2), wf(1));

    let mut first = pin!(limits.run(&r1, &one));
    let permit_1 = ready("R1", first.as_mut());
    let mut second = pin!(limits.run(&r2, &one));
    pending("R2", second.as_mut());

    drop(permit_1);
    assert_busy("reserve with Skip, R2 served and not polled", &limits, 1);
    let _queued = allowed(
        "reserve with Queue, R2 served and not polled",
        reserve_w(&limits, 1, OnOverlap::Queue),
    );
}

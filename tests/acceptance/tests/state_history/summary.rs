//! Cases 22 and 23: the status and the summary of a listed run (specification, HE7).

use pero_contracts::api::RunSummary;
use pero_contracts::state::{Actor, RunRequest, RunRequestKind, RunStatus};
use pero_state::RunStore;

use crate::scenes::mixed;
use crate::support::{
    Tmp, assert_summaries, clean, context, made, r, r_down, ready, shown, state, t0_plus, wf,
};

#[test]
fn case_22_the_history_lists_a_run_of_every_status_with_its_summary() {
    let tmp = Tmp::new();
    mixed(&tmp);

    let page = tmp.list(&wf(50));

    assert_eq!(shown(&page), clean(&r_down(5, 0), None));
    assert_summaries(
        &page,
        &[
            (r(5), RunStatus::Queued),
            (r(4), RunStatus::Cancelled),
            (r(3), RunStatus::NeedsAttention),
            (r(2), RunStatus::Failed),
            (r(1), RunStatus::Running),
            (r(0), RunStatus::Success),
        ],
    );
    let [first, second, ..] = page.answer.runs.as_slice() else {
        panic!("the page has fewer than two runs: {page:?}");
    };
    assert_eq!(first.ended_at, None);
    assert_eq!(second.ended_at, Some(t0_plus(4 + 7)));
}

#[test]
fn case_23_the_summary_says_that_a_cancel_was_requested() {
    let tmp = Tmp::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Running);
    let mut s = state(&r(0), RunStatus::Running);
    s.requests.push(RunRequest {
        kind: RunRequestKind::Cancel,
        by: Actor::User {
            name: "alice".to_owned(),
        },
        at: t0_plus(1),
    });
    ready(store.write_run_state(&s)).unwrap();

    let page = tmp.list(&wf(5));

    assert_eq!(shown(&page), clean(&[r(0)], None));
    let expected = RunSummary::new(&s, &context(&r(0)));
    assert!(expected.cancel_requested);
    assert_eq!(page.answer.runs, [expected]);
}

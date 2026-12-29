//! Cases 76 to 78: the call on a runtime, where the pass over the folders runs on a blocking
//! thread (specification, HT4 to HT6, HG3, section 5.3).

use std::error::Error;
use std::future::{Future, pending};
use std::pin::pin;
use std::task::{Context, Waker};

use pero_state::{HistoryStore, ListRunsError};

use crate::scenes::{
    anomalies, assert_first_page_of_case_55, assert_page_of_case_9, assert_page_of_case_24,
    assert_page_of_case_28, five, leftovers, mixed,
};
use crate::support::{QueryExt, Tmp, wf};

#[tokio::test(flavor = "local")]
async fn case_76_the_page_does_not_depend_on_whether_the_call_is_made_on_a_runtime() {
    let tmp = Tmp::new();
    five(&tmp);
    let page = tmp.store().list_runs(&wf(2)).await.unwrap();
    assert_page_of_case_9(&page);

    let tmp = Tmp::new();
    mixed(&tmp);
    let page = tmp.store().list_runs(&wf(50).active()).await.unwrap();
    assert_page_of_case_24(&page);

    let tmp = Tmp::new();
    anomalies(&tmp);
    let page = tmp.store().list_runs(&wf(50).active()).await.unwrap();
    assert_page_of_case_28(&tmp, &page);

    let tmp = Tmp::new();
    leftovers(&tmp);
    let page = tmp.store().list_runs(&wf(2)).await.unwrap();
    assert_first_page_of_case_55(&tmp, &page);
}

#[tokio::test(flavor = "local")]
async fn case_77_a_future_that_is_dropped_changes_nothing_and_harms_no_later_call() {
    let tmp = Tmp::new();
    five(&tmp);
    let store = tmp.store();
    let query = wf(2);
    let before = tmp.tree();

    {
        let mut future = pin!(store.list_runs(&query));
        let mut context = Context::from_waker(Waker::noop());
        // Whatever the poll gives, the future is dropped at the end of this block.
        let _ = future.as_mut().poll(&mut context);
    }

    assert_eq!(tmp.tree(), before);
    let page = store.list_runs(&query).await.unwrap();
    assert_page_of_case_9(&page);
    assert_eq!(tmp.tree(), before);
}

#[tokio::test(flavor = "local")]
async fn case_78_a_pass_that_did_not_finish_is_the_error_worker() {
    let task = tokio::task::spawn_local(pending::<()>());
    task.abort();
    let Err(source) = task.await else {
        panic!("a task that waits for ever finished");
    };
    assert!(source.is_cancelled());

    let error = ListRunsError::Worker { source };

    assert!(matches!(&error, ListRunsError::Worker { .. }));
    assert_eq!(error.to_string(), "the listing of the runs did not finish");
    let Some(cause) = error.source() else {
        panic!("the error has no source: {error:?}");
    };
    assert!(cause.is::<tokio::task::JoinError>(), "{cause:?}");
}

//! Case 27: a reader that does not know the member (specification, F3 and R2).
//!
//! `AttemptBefore` is a struct of the test. It stands for `Attempt` of a build from before
//! this task: strict, with the eight members that the type had. Three of the four parts of the
//! case read that struct and no product code (design review 1, finding 4): they keep the
//! decision D6 visible in the tests and hold nothing of the code of this task. The fourth
//! part reads `Attempt` itself.

use pero_contracts::Timestamp;
use pero_contracts::state::{Attempt, FailureReason, ProcessRef};
use serde::Deserialize;

use crate::examples::a0;
use crate::values::{A0, A0N, A1};

/// `Attempt` as a build from before this task has it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AttemptBefore {
    number: u32,
    started_at: Timestamp,
    #[serde(default)]
    ended_at: Option<Timestamp>,
    #[serde(default)]
    exit_code: Option<i32>,
    #[serde(default)]
    signal: Option<i32>,
    #[serde(default)]
    reason: Option<FailureReason>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    process: Option<ProcessRef>,
}

#[test]
fn case_27_a_strict_reader_without_the_member_refuses_a_document_that_has_it() {
    // A document without the member reads, as the value that it holds.
    let before: AttemptBefore = match serde_json::from_str(A0) {
        Ok(value) => value,
        Err(error) => panic!("the line of A0 was not read by the reader of before: {error}"),
    };
    let a0 = a0();
    assert_eq!(before.number, a0.number);
    assert_eq!(before.started_at, a0.started_at);
    assert_eq!(before.ended_at, a0.ended_at);
    assert_eq!(before.exit_code, a0.exit_code);
    assert_eq!(before.signal, a0.signal);
    assert_eq!(before.reason, a0.reason);
    assert_eq!(before.detail, a0.detail);
    assert_eq!(before.process, a0.process);

    // A document with the member does not, also when the member is `null`.
    for (name, line) in [("A1", A1), ("A0N", A0N)] {
        match serde_json::from_str::<AttemptBefore>(line) {
            Ok(value) => panic!("{name} was read by the reader of before as {value:?}"),
            Err(error) => assert!(
                error.to_string().contains("unknown field `log_stop`"),
                "{name}: {error}"
            ),
        }
    }

    // The type of this task reads `null` as no member.
    let now: Attempt = match serde_json::from_str(A0N) {
        Ok(value) => value,
        Err(error) => panic!("A0N was not read as an attempt: {error}"),
    };
    assert_eq!(now.log_stop, None);
}

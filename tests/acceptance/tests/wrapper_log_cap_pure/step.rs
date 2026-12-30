//! Case 22: the cap among the other calls that build a step, and what `Debug` shows of it
//! (specification, CK2, CK7, section 4.2). The step is only built, printed and cloned: it is
//! given to nothing that could start it.
//!
//! The case lists `.timeout(…)` among the calls. This test leaves that one call out: XC1 of
//! the specification says that no test of this task sets a timeout, and the two texts were
//! not brought together by this test (`notes.md`, “Acceptance tests”). The call `.grace(…)`
//! stands, on a step that is never started.

use std::collections::BTreeMap;
use std::fmt::Debug;

use pero_contracts::state::StepKey;
use pero_contracts::{Duration, RunId, StepId};
use pero_wrapper::StepStart;

use crate::support::t0;

/// Compiles only when the type has the four traits.
fn is_debug_clone_send_sync<T: Debug + Clone + Send + Sync>(_: &T) {}

#[test]
fn case_22_the_cap_stands_among_the_other_calls_and_debug_shows_no_value() {
    // `log_cap` takes a `u64` and returns a `StepStart`.
    let _: fn(StepStart, u64) -> StepStart = StepStart::log_cap;

    // The value is made up.
    let step = StepStart::new(
        RunId::new(t0(), 7),
        StepKey::Step(StepId::new("s").unwrap()),
        1,
        "true",
        "/w",
        "/x/attempt-1.result.json",
    )
    .env(BTreeMap::from([
        ("PATH".to_owned(), "/usr/bin:/bin".to_owned()),
        ("TOKEN".to_owned(), "tok-123-not-real".to_owned()),
    ]))
    .log_cap(65_536)
    .log_file("/x/attempt-1.log")
    .mask(["tok-123-not-real"])
    .log_cap(1_048_576)
    .grace(Duration::from_secs(10));

    is_debug_clone_send_sync(&step);
    let copy = step.clone();

    let texts = [
        format!("{step:?}"),
        format!("{step:#?}"),
        format!("{copy:?}"),
        format!("{copy:#?}"),
    ];
    for text in &texts {
        for value in ["tok-123", "/usr/bin"] {
            assert!(!text.contains(value), "{value:?} is in {text:?}");
        }
    }
}

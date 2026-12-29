//! Case 45: what `Debug` shows of a step, and the traits of `StepStart` (specification, I2,
//! section 4). The step is only built and printed: nothing is started.

use std::collections::BTreeMap;
use std::fmt::Debug;

use pero_contracts::state::StepKey;
use pero_contracts::{RunId, StepId};
use pero_wrapper::StepStart;

use crate::support::t0;

/// Compiles only when the type has the four traits.
fn is_debug_clone_send_sync<T: Debug + Clone + Send + Sync>(_: &T) {}

#[test]
fn case_045_debug_of_a_step_shows_no_value() {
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
        ("TOKEN".to_owned(), "tok-121-not-real".to_owned()),
    ]))
    .log_file("/x/attempt-1.log")
    .mask(["tok-121-not-real", "other-not-real"]);

    is_debug_clone_send_sync(&step);
    let copy = step.clone();

    let texts = [
        format!("{step:?}"),
        format!("{step:#?}"),
        format!("{copy:?}"),
        format!("{copy:#?}"),
    ];
    for text in &texts {
        for value in ["tok-121", "other-not-real", "/usr/bin"] {
            assert!(!text.contains(value), "{value:?} is in {text:?}");
        }
    }
}

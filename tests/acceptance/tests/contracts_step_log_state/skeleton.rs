//! Cases 1 to 3: the names, the member, the constants and the traits (specification, I1 to
//! I3, V1 and F1).

use std::any::type_name;
use std::fmt::Debug;
use std::hash::Hash;

use pero_contracts::state::{
    CommandList, Exit, LogStopCause, ReadError, StateFile, StepKey, StepResult, StopCause,
    WriteError,
};
use pero_contracts::{FormatVersion, StepId};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::examples::{c12, run, x1};
use crate::support::ts;

/// The two constants of a document, read through the trait.
fn constants<T: StateFile>() -> (&'static str, FormatVersion) {
    (T::KIND, T::FORMAT)
}

#[test]
fn case_01_the_state_module_has_the_enum_and_the_step_result_has_the_member() {
    // The value of X1 comes from the one struct literal of the target, in `examples.rs`,
    // which names the nine fields in the order of the specification. Each is read here.
    let value: StepResult = x1();

    assert_eq!(value.format, FormatVersion::V1);
    assert_eq!(value.run_id, run());
    assert_eq!(value.step, StepKey::Step(StepId::new("fetch").unwrap()));
    assert_eq!(value.attempt, 2);
    assert_eq!(value.started_at, ts("2026-12-10T03:01:05.300Z"));
    assert_eq!(value.ended_at, ts("2026-12-10T03:11:06Z"));
    assert_eq!(value.exit, Exit::Signaled { signal: 15 });
    assert_eq!(value.stop, Some(StopCause::Timeout));
    assert_eq!(value.log_stop, Some(LogStopCause::WriteFailed));

    // The member is a public field that a caller sets and clears.
    let mut changed = value.clone();
    changed.log_stop = None;
    assert_ne!(changed, value);
    changed.log_stop = Some(LogStopCause::WriteFailed);
    assert_eq!(changed, value);

    // The other names that the test cases import from the state module.
    assert_eq!(
        c12().step,
        StepKey::Entry {
            list: CommandList::NotifyFailed,
            index: 1,
        }
    );
    let names = [
        type_name::<LogStopCause>(),
        type_name::<ReadError>(),
        type_name::<WriteError>(),
    ];
    assert!(names.iter().all(|name| !name.is_empty()));
}

#[test]
fn case_02_the_step_result_keeps_its_kind_and_format_version_1() {
    assert_eq!(StepResult::KIND, "step result");
    assert_eq!(StepResult::FORMAT, FormatVersion::V1);
    assert_eq!(StepResult::FORMAT.get(), 1);
    assert_eq!(
        constants::<StepResult>(),
        ("step result", FormatVersion::V1)
    );

    assert_eq!(x1().format_version(), FormatVersion::V1);
}

#[test]
fn case_03_the_types_have_the_traits_and_as_str_is_const() {
    fn is_a_plain_enum<T>()
    where
        T: Debug
            + Clone
            + Copy
            + PartialEq
            + Eq
            + Hash
            + Send
            + Sync
            + Serialize
            + DeserializeOwned
            + JsonSchema,
    {
    }
    fn is_a_document<T: Debug + Clone + PartialEq + Eq + Send + Sync + JsonSchema>() {}

    is_a_plain_enum::<LogStopCause>();
    is_a_document::<StepResult>();

    const TEXT: &str = LogStopCause::WriteFailed.as_str();
    assert_eq!(TEXT, "write_failed");
}

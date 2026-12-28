//! Cases 1 and 2: the names of the state module and the constants of the nine documents
//! (specification, sections 4 and 5, F1).

use std::any::type_name;

use pero_contracts::FormatVersion;
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, ActiveRunMarker, Actor, Attempt, AuditEvent, AuditRecord,
    CommandList, Exit, FailureReason, Invocation, LastInterval, NotRunReason, PausedState,
    ProcessRef, ReadError, RunContext, RunRequest, RunRequestKind, RunState, RunStatus, StateFile,
    StepKey, StepKeyError, StepResult, StepState, StepStatus, StopCause, Trigger, WriteError,
};

use crate::examples::{Document, e5, for_each_document};
use crate::support::version;

/// The two constants of a document, read through the trait.
fn constants<T: StateFile>() -> (&'static str, FormatVersion) {
    (T::KIND, T::FORMAT)
}

#[test]
fn case_01_the_state_module_exports_the_names_of_the_specification() {
    let types = [
        type_name::<ReadError>(),
        type_name::<WriteError>(),
        type_name::<Actor>(),
        type_name::<Trigger>(),
        type_name::<CommandList>(),
        type_name::<StepKey>(),
        type_name::<StepKeyError>(),
        type_name::<RunStatus>(),
        type_name::<RunRequestKind>(),
        type_name::<RunRequest>(),
        type_name::<RunState>(),
        type_name::<RunContext>(),
        type_name::<ActiveRunMarker>(),
        type_name::<StepStatus>(),
        type_name::<FailureReason>(),
        type_name::<NotRunReason>(),
        type_name::<ProcessRef>(),
        type_name::<Invocation>(),
        type_name::<Attempt>(),
        type_name::<StepState>(),
        type_name::<Exit>(),
        type_name::<StopCause>(),
        type_name::<StepResult>(),
        type_name::<LastInterval>(),
        type_name::<PausedState>(),
        type_name::<AcceptedThrough>(),
        type_name::<AcceptedWorkflow>(),
        type_name::<AuditEvent>(),
        type_name::<AuditRecord>(),
    ];
    assert_eq!(types.len(), 29);
    assert!(types.iter().all(|name| !name.is_empty()));

    // `StateFile` is the thirtieth name: a trait, used here as a bound.
    assert_eq!(constants::<ActiveRunMarker>().0, "active run marker");
}

#[test]
fn case_02_the_nine_documents_have_their_kind_and_format_version_1() {
    let v1 = FormatVersion::V1;

    assert_eq!(constants::<RunState>(), ("run state", v1));
    assert_eq!(constants::<StepState>(), ("step state", v1));
    assert_eq!(constants::<StepResult>(), ("step result", v1));
    assert_eq!(constants::<RunContext>(), ("run context", v1));
    assert_eq!(constants::<ActiveRunMarker>(), ("active run marker", v1));
    assert_eq!(constants::<LastInterval>(), ("last interval", v1));
    assert_eq!(constants::<PausedState>(), ("paused state", v1));
    assert_eq!(constants::<AcceptedWorkflow>(), ("accepted workflow", v1));
    assert_eq!(constants::<AuditRecord>(), ("audit record", v1));

    fn the_example_carries_version_1<T: Document>() {
        assert_eq!(
            T::example().format_version(),
            FormatVersion::V1,
            "{}",
            T::KIND
        );
    }
    for_each_document!(the_example_carries_version_1);

    let mut marker = e5();
    marker.format = version(2);
    assert_eq!(marker.format_version().get(), 2);
}

//! Cases 50 and 51: no public function panics, and the traits of the types (specification,
//! P1, P2, F8 and the “Derives” list of section 5).

use std::fmt::Debug;
use std::hash::Hash;

use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, ActiveRunMarker, Actor, Attempt, AuditEvent, AuditRecord,
    CommandList, Exit, FailureReason, Invocation, LastInterval, NotRunReason, PausedState,
    ProcessRef, ReadError, RunContext, RunRequest, RunRequestKind, RunState, RunStatus, StepKey,
    StepKeyError, StepResult, StepState, StepStatus, StopCause, Trigger, WriteError,
};

use crate::examples::{Document, for_each_document};

#[test]
fn case_50_reading_hostile_bytes_returns_an_error_and_does_not_panic() {
    fn returns_an_error<T: Document>() {
        let mut inputs: Vec<Vec<u8>> = vec![
            vec![0],
            b"}".to_vec(),
            b"[".to_vec(),
            b"\"".to_vec(),
            b"nul".to_vec(),
            br#"{"format":"#.to_vec(),
            br#"{"format":1"#.to_vec(),
            br#"{"format":1,"#.to_vec(),
            vec![b'{'; 10_000],
            vec![b'['; 100_000],
        ];

        // Every prefix that is shorter than the text without its final line feed.
        let whole = match T::TEXT.strip_suffix('\n') {
            Some(whole) => whole.as_bytes(),
            None => panic!("the example of the {} has no final line feed", T::KIND),
        };
        for length in 0..whole.len() {
            inputs.push(whole[..length].to_vec());
        }

        for bytes in &inputs {
            assert!(
                T::from_json(bytes).is_err(),
                "the {} was read from the first {} bytes of an input",
                T::KIND,
                bytes.len()
            );
        }
    }
    for_each_document!(returns_an_error);
}

#[test]
fn case_51_the_types_have_the_traits_of_the_specification() {
    fn is_data<T: Debug + Clone + PartialEq + Eq + Send + Sync>() {}
    fn is_an_error<E: std::error::Error + Send + Sync + 'static>() {}
    fn is_a_plain_enum<T: Copy + Hash>() {}
    fn is_hashed<T: Hash>() {}
    fn is_ordered_and_hashed<T: Ord + Hash>() {}

    is_data::<Actor>();
    is_data::<Trigger>();
    is_data::<CommandList>();
    is_data::<StepKey>();
    is_data::<RunStatus>();
    is_data::<RunRequestKind>();
    is_data::<RunRequest>();
    is_data::<RunState>();
    is_data::<RunContext>();
    is_data::<ActiveRunMarker>();
    is_data::<StepStatus>();
    is_data::<FailureReason>();
    is_data::<NotRunReason>();
    is_data::<ProcessRef>();
    is_data::<Invocation>();
    is_data::<Attempt>();
    is_data::<StepState>();
    is_data::<Exit>();
    is_data::<StopCause>();
    is_data::<StepResult>();
    is_data::<LastInterval>();
    is_data::<PausedState>();
    is_data::<AcceptedThrough>();
    is_data::<AcceptedWorkflow>();
    is_data::<AuditEvent>();
    is_data::<AuditRecord>();

    is_an_error::<ReadError>();
    is_an_error::<WriteError>();
    is_an_error::<StepKeyError>();

    is_a_plain_enum::<RunStatus>();
    is_a_plain_enum::<RunRequestKind>();
    is_a_plain_enum::<StepStatus>();
    is_a_plain_enum::<FailureReason>();
    is_a_plain_enum::<StopCause>();
    is_a_plain_enum::<AcceptedThrough>();
    is_a_plain_enum::<CommandList>();

    is_hashed::<ProcessRef>();

    is_ordered_and_hashed::<StepKey>();
    is_ordered_and_hashed::<CommandList>();
}

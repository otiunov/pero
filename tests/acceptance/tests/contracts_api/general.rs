//! Cases 83 and 84: the traits of the types, and no function panics (specification, G2, G1).

use std::error::Error;
use std::fmt::Debug;
use std::hash::Hash;

use pero_contracts::api::{
    AccessLevel, ApiError, Caller, CommandInfo, ErrorBody, ErrorCode, LogBudget, LogItem,
    ResponseError, RunCancelRequest, RunDetail, RunListRequest, RunListResponse, RunLogRequest,
    RunLogResponse, RunRef, RunRerunRequest, RunResponse, RunResumeRequest, RunShowRequest,
    RunStartRequest, RunSummary, StepView, command, command_path, decode_response, log_entry_bytes,
    route,
};
use pero_contracts::state::{RunStatus, StepState};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::support::{EX11, ctx, ex12_text, gap, line, st, step_key, succeeded, wf};

fn shared_between_threads<T: Send + Sync + 'static>() {}
fn plain_data<T: Debug + Clone + PartialEq + Eq>() {}
fn with_a_json_form<T: Serialize + DeserializeOwned + JsonSchema>() {}
fn copied<T: Copy>() {}
fn hashed<T: Hash>() {}
fn ordered<T: Ord>() {}
fn with_a_default<T: Default>() {}
fn an_error<T: Error>() {}
fn shown_for_debugging<T: Debug>() {}

#[test]
fn case_83_the_types_have_the_traits_of_the_specification() {
    shared_between_threads::<ErrorCode>();
    shared_between_threads::<ApiError>();
    shared_between_threads::<ErrorBody>();
    shared_between_threads::<ResponseError>();
    shared_between_threads::<AccessLevel>();
    shared_between_threads::<Caller>();
    shared_between_threads::<CommandInfo>();
    shared_between_threads::<RunRef>();
    shared_between_threads::<RunSummary>();
    shared_between_threads::<StepView>();
    shared_between_threads::<RunDetail>();
    shared_between_threads::<RunStartRequest>();
    shared_between_threads::<RunRerunRequest>();
    shared_between_threads::<RunResumeRequest>();
    shared_between_threads::<RunCancelRequest>();
    shared_between_threads::<RunResponse>();
    shared_between_threads::<RunListRequest>();
    shared_between_threads::<RunListResponse>();
    shared_between_threads::<RunShowRequest>();
    shared_between_threads::<RunLogRequest>();
    shared_between_threads::<LogItem>();
    shared_between_threads::<RunLogResponse>();
    shared_between_threads::<LogBudget>();

    plain_data::<ErrorCode>();
    plain_data::<ApiError>();
    plain_data::<ErrorBody>();
    plain_data::<AccessLevel>();
    plain_data::<RunRef>();
    plain_data::<RunSummary>();
    plain_data::<StepView>();
    plain_data::<RunDetail>();
    plain_data::<RunStartRequest>();
    plain_data::<RunRerunRequest>();
    plain_data::<RunResumeRequest>();
    plain_data::<RunCancelRequest>();
    plain_data::<RunResponse>();
    plain_data::<RunListRequest>();
    plain_data::<RunListResponse>();
    plain_data::<RunShowRequest>();
    plain_data::<RunLogRequest>();
    plain_data::<LogItem>();
    plain_data::<RunLogResponse>();
    plain_data::<Caller>();
    plain_data::<LogBudget>();

    with_a_json_form::<ErrorCode>();
    with_a_json_form::<ApiError>();
    with_a_json_form::<ErrorBody>();
    with_a_json_form::<AccessLevel>();
    with_a_json_form::<RunRef>();
    with_a_json_form::<RunSummary>();
    with_a_json_form::<StepView>();
    with_a_json_form::<RunDetail>();
    with_a_json_form::<RunStartRequest>();
    with_a_json_form::<RunRerunRequest>();
    with_a_json_form::<RunResumeRequest>();
    with_a_json_form::<RunCancelRequest>();
    with_a_json_form::<RunResponse>();
    with_a_json_form::<RunListRequest>();
    with_a_json_form::<RunListResponse>();
    with_a_json_form::<RunShowRequest>();
    with_a_json_form::<RunLogRequest>();
    with_a_json_form::<LogItem>();
    with_a_json_form::<RunLogResponse>();

    copied::<ErrorCode>();
    copied::<AccessLevel>();
    copied::<CommandInfo>();

    hashed::<ErrorCode>();
    hashed::<AccessLevel>();
    hashed::<Caller>();
    hashed::<RunRef>();

    ordered::<AccessLevel>();

    with_a_default::<RunListRequest>();

    an_error::<ApiError>();
    an_error::<ResponseError>();

    shown_for_debugging::<ResponseError>();
    shown_for_debugging::<CommandInfo>();

    let default = RunListRequest::default();
    assert_eq!(default.space, None);
    assert_eq!(default.workflow, None);
    assert_eq!(default.active, None);
    assert_eq!(default.limit, None);
    assert_eq!(default.after, None);
}

#[test]
fn case_84_no_function_panics_whatever_it_is_given() {
    // The test looks at few of the values: every call has to return.
    let long = "a".repeat(10_000);
    let texts = ["", long.as_str(), "a\0b", "\u{202e}/v1/run_list"];
    for text in texts {
        assert!(route(text, text).is_err(), "{text:?}");
        let _ = command(text);
        let _ = command_path(text);
    }

    let success = ex12_text();
    let bodies: [&[u8]; 5] = [b"", b"{", b"\xFF", EX11.as_bytes(), success.as_bytes()];
    for status in [0, 199, 200, 201, 404, 599, 65_535] {
        for body in bodies {
            let _ = decode_response::<RunStartRequest>(status, body);
        }
    }

    let error = ApiError::new(ErrorCode::Internal, "é".repeat(1_000_000));
    assert_eq!(error.message.chars().count(), 512);
    assert_eq!(error.message, "é".repeat(512));

    // Documents that no daemon writes: a finished run without an end.
    let mut odd = st();
    odd.status = RunStatus::Success;
    odd.ended_at = None;
    let summary = RunSummary::new(&odd, &ctx());
    assert_eq!(summary.status, RunStatus::Success);
    assert_eq!(summary.ended_at, None);

    let states: Vec<StepState> = (0..1000)
        .map(|index| succeeded(&format!("on_failure.{index}")))
        .collect();
    let detail = RunDetail::new(&odd, &ctx(), &wf(), states);
    assert_eq!(detail.steps.len(), 1003);
    let Some(last) = detail.steps.last() else {
        panic!("the detail has no views");
    };
    assert_eq!(last.step, step_key("on_failure.999"));

    let entries = [line(&"a".repeat(1_000_000)), gap(u64::MAX, u64::MAX)];
    for entry in &entries {
        let _ = log_entry_bytes(entry);
        let mut budget = LogBudget::new(None, None);
        let _ = budget.take(entry);
        let _ = budget.take(entry);
    }
}

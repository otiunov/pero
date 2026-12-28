//! Case 1: the names and the constants of the module (specification, section 5, P1, Q6, L1).

use std::num::NonZeroU32;

use pero_contracts::api::{
    API_METHOD, API_PREFIX, AccessLevel, ApiError, COMMANDS, Caller, Command, CommandInfo,
    DEFAULT_LOG_BYTES, DEFAULT_LOG_LIMIT, DEFAULT_RUN_LIST_LIMIT, ErrorBody, ErrorCode, Handle,
    LogBudget, LogItem, MAX_LOG_BYTES, MAX_LOG_LIMIT, MAX_MESSAGE_CHARS, MAX_REQUEST_BYTES,
    MAX_RUN_LIST_LIMIT, ResponseError, RunBackend, RunCancelRequest, RunDetail, RunListRequest,
    RunListResponse, RunLogRequest, RunLogResponse, RunRef, RunRerunRequest, RunResponse,
    RunResumeRequest, RunShowRequest, RunStartRequest, RunSummary, STATUS_OK, StepView, command,
    command_path, decode_request, decode_response, encode_error, encode_response, log_entry_bytes,
    route,
};
use pero_contracts::state::{RunContext, RunState, StepState};
use pero_contracts::step_log::LogEntry;
use pero_contracts::workflow::Workflow;

/// Compiles only when `T` is a type that the import above brought in.
fn is_a_type<T>() {}

/// Compiles only when `Command` is a trait with the answer type `Response`.
fn is_a_command<C: Command<Response = R>, R>() {}

/// Compiles only when `Handle` is a trait with one type parameter that is a command.
fn handles<B: Handle<C>, C: Command>() {}

/// Compiles only when `RunBackend` is a trait that asks for `Handle` of a run command.
fn is_a_run_backend<B: RunBackend>() {
    handles::<B, RunStartRequest>();
    handles::<B, RunRerunRequest>();
    handles::<B, RunResumeRequest>();
    handles::<B, RunCancelRequest>();
    handles::<B, RunListRequest>();
    handles::<B, RunShowRequest>();
    handles::<B, RunLogRequest>();
}

/// Never called: it only has to compile.
#[allow(dead_code)]
fn the_traits_have_the_shape_of_the_specification<B: RunBackend>() {
    is_a_run_backend::<B>();
}

/// The signature of `encode_response` for the command `run_start` (specification, section
/// 5.4).
type EncodeResponse = fn(&Result<RunResponse, ApiError>) -> (u16, Vec<u8>);

#[test]
fn case_01_the_module_exports_its_names_and_its_constants() {
    is_a_type::<CommandInfo>();
    is_a_type::<ErrorCode>();
    is_a_type::<ApiError>();
    is_a_type::<ErrorBody>();
    is_a_type::<ResponseError>();
    is_a_type::<Caller>();
    is_a_type::<AccessLevel>();
    is_a_type::<RunRef>();
    is_a_type::<RunSummary>();
    is_a_type::<StepView>();
    is_a_type::<RunDetail>();
    is_a_type::<RunStartRequest>();
    is_a_type::<RunRerunRequest>();
    is_a_type::<RunResumeRequest>();
    is_a_type::<RunCancelRequest>();
    is_a_type::<RunResponse>();
    is_a_type::<RunListRequest>();
    is_a_type::<RunListResponse>();
    is_a_type::<RunShowRequest>();
    is_a_type::<RunLogRequest>();
    is_a_type::<LogItem>();
    is_a_type::<RunLogResponse>();
    is_a_type::<LogBudget>();

    is_a_command::<RunStartRequest, RunResponse>();
    is_a_command::<RunRerunRequest, RunResponse>();
    is_a_command::<RunResumeRequest, RunResponse>();
    is_a_command::<RunCancelRequest, RunResponse>();
    is_a_command::<RunListRequest, RunListResponse>();
    is_a_command::<RunShowRequest, RunDetail>();
    is_a_command::<RunLogRequest, RunLogResponse>();

    // The functions, with the signatures of section 5.
    let _: &[CommandInfo] = COMMANDS;
    let _: fn(&str) -> Option<&'static CommandInfo> = command;
    let _: fn(&str) -> String = command_path;
    let _: fn(&str, &str) -> Result<&'static CommandInfo, ApiError> = route;
    let _: fn(&[u8]) -> Result<RunStartRequest, ApiError> = decode_request::<RunStartRequest>;
    let _: EncodeResponse = encode_response::<RunStartRequest>;
    let _: fn(&ApiError) -> (u16, Vec<u8>) = encode_error;
    let _: fn(u16, &[u8]) -> Result<RunResponse, ResponseError> =
        decode_response::<RunStartRequest>;
    let _: fn(&LogEntry) -> u64 = log_entry_bytes;
    let _: fn(&RunState, &RunContext) -> RunSummary = RunSummary::new;
    let _: fn(&RunState, &RunContext, &Workflow, Vec<StepState>) -> RunDetail = RunDetail::new;
    let _: fn(Option<NonZeroU32>, Option<NonZeroU32>) -> LogBudget = LogBudget::new;
    let _: fn(&RunLogRequest) -> LogBudget = LogBudget::of;

    // The protocol (P1).
    let prefix: &str = API_PREFIX;
    let method: &str = API_METHOD;
    let ok: u16 = STATUS_OK;
    let request_bytes: usize = MAX_REQUEST_BYTES;
    let message_chars: usize = MAX_MESSAGE_CHARS;
    assert_eq!(prefix, "/v1/");
    assert_eq!(method, "POST");
    assert_eq!(ok, 200);
    assert_eq!(request_bytes, 1_048_576);
    assert_eq!(message_chars, 512);

    // The run list (Q6).
    let list_limits: [u32; 2] = [DEFAULT_RUN_LIST_LIMIT, MAX_RUN_LIST_LIMIT];
    assert_eq!(list_limits, [50, 500]);

    // The log (L1).
    let log_limits: [u32; 4] = [
        DEFAULT_LOG_LIMIT,
        MAX_LOG_LIMIT,
        DEFAULT_LOG_BYTES,
        MAX_LOG_BYTES,
    ];
    assert_eq!(log_limits, [200, 1000, 262_144, 1_048_576]);
}

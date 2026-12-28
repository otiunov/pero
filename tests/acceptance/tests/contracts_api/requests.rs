//! Cases 57 to 67: the requests of the run commands (specification, Q1 to Q9).

use std::fmt::Debug;
use std::num::NonZeroU32;

use pero_contracts::api::{
    ApiError, Command, ErrorCode, RunCancelRequest, RunListRequest, RunLogRequest, RunRerunRequest,
    RunResumeRequest, RunShowRequest, RunStartRequest,
};
use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::ParamValue;
use serde_json::{Value, json};

use crate::support::{
    EX3, EX4, EX5, EX6, EX7_DEFAULT, EX7_FULL, EX9_FULL, EX9_PLAIN, RUN, accepted, bad_request,
    ex3, ex4, ex5, ex6_cancel, ex6_resume, ex6_show, ex7_full, ex9_full, ex9_plain, param, pos,
    read, set, space, step_id, with_member, without, workflow, written,
};

/// The message of a `RunListRequest` with a workflow and without a space (statement Q6).
const WORKFLOW_NEEDS_SPACE: &str =
    "the request of run_list is not valid: the member workflow needs the member space";

/// The first message of statement Q7.
const AFTER_NEEDS_ATTEMPT: &str =
    "the request of run_log is not valid: the member after needs the member attempt";

/// The second message of statement Q7.
const SEARCH_IS_EMPTY: &str = "the request of run_log is not valid: the member search is empty";

/// The request is written as the text, and the text is read as the request, with
/// `serde_json::from_str` and with `decode_request`.
fn is_the_text_of<C: Command + Debug + PartialEq>(request: &C, text: &str) {
    assert_eq!(written(request), text, "{}", C::NAME);
    assert_eq!(read::<C>(text), *request, "{}", C::NAME);
    assert_eq!(accepted::<C>(text), *request, "{}", C::NAME);
}

#[test]
fn case_57_the_requests_are_written_and_read_as_the_examples() {
    is_the_text_of(&ex3(), EX3);
    is_the_text_of(&ex4(), EX4);
    is_the_text_of(&ex5(), EX5);
    is_the_text_of(&ex6_resume(), EX6);
    is_the_text_of(&ex6_cancel(), EX6);
    is_the_text_of(&ex6_show(), EX6);
    is_the_text_of(&RunListRequest::default(), EX7_DEFAULT);
    is_the_text_of(&ex7_full(), EX7_FULL);
    is_the_text_of(&ex9_plain(), EX9_PLAIN);
    is_the_text_of(&ex9_full(), EX9_FULL);
}

#[test]
fn case_58_null_is_left_out_for_an_option_and_refused_for_params() {
    let all_null: RunListRequest =
        accepted(r#"{"space":null,"workflow":null,"active":null,"limit":null,"after":null}"#);
    assert_eq!(all_null, RunListRequest::default());
    assert_eq!(written(&all_null), "{}");

    let mut log_text = EX9_PLAIN.to_string();
    for member in ["attempt", "after", "search", "limit", "max_bytes"] {
        log_text = set(&log_text, member, Value::Null);
    }
    assert_eq!(log_text.matches("null").count(), 5);
    let log: RunLogRequest = accepted(&log_text);
    assert_eq!(log, ex9_plain());

    // `params` is the one member in the optional form: empty is left out, `null` is refused.
    let empty_params: RunStartRequest = accepted(set(EX4, "params", json!({})));
    assert_eq!(empty_params, ex4());
    assert_eq!(written(&empty_params), EX4);
    bad_request::<RunStartRequest>(set(EX4, "params", Value::Null));

    let active_null: RunListRequest = accepted(r#"{"active":null}"#);
    assert_eq!(active_null, RunListRequest::default());
    assert_eq!(written(&active_null), "{}");

    let active_false: RunListRequest = accepted(r#"{"active":false}"#);
    assert_eq!(active_false.active, Some(false));
    assert_ne!(active_false, RunListRequest::default());
    assert_eq!(written(&active_false), r#"{"active":false}"#);

    let active_true: RunListRequest = accepted(r#"{"active":true}"#);
    assert_eq!(active_true.active, Some(true));
    assert_eq!(written(&active_true), r#"{"active":true}"#);

    bad_request::<RunListRequest>(r#"{"active":"true"}"#);
    bad_request::<RunListRequest>(r#"{"active":1}"#);
}

/// `Ex4` with `params` added in the text.
fn start_with(params: &str) -> String {
    with_member(EX4, "params", params)
}

#[test]
fn case_59_params_holds_scalars_by_parameter_name() {
    let refused = [
        r#"{"a":1,"a":2}"#.to_string(),
        r#"{"a":null}"#.to_string(),
        r#"{"a":[1]}"#.to_string(),
        r#"{"a":{"b":1}}"#.to_string(),
        r#"{"A":1}"#.to_string(),
        r#"{"1a":1}"#.to_string(),
        r#"{"":1}"#.to_string(),
        format!(r#"{{"{}":1}}"#, "a".repeat(65)),
    ];
    for params in &refused {
        bad_request::<RunStartRequest>(start_with(params));
    }
    let message = bad_request::<RunStartRequest>(start_with(&refused[0]));
    assert!(
        message.contains("the parameter a occurs twice"),
        "{message}"
    );

    // A whole number stays apart from a number with a fraction.
    let scalars = r#"{"a":3,"b":3.0,"c":"x","d":true,"e":-2.5}"#;
    let request: RunStartRequest = accepted(start_with(scalars));
    assert_eq!(request.params.len(), 5);
    assert_eq!(
        request.params.get(&param("c")),
        Some(&ParamValue::String("x".to_string()))
    );
    assert_eq!(
        request.params.get(&param("d")),
        Some(&ParamValue::Bool(true))
    );
    assert_ne!(
        request.params.get(&param("a")),
        request.params.get(&param("b"))
    );
    assert_eq!(written(&request), start_with(scalars));
    assert!(written(&request).contains(r#""params":{"a":3,"b":3.0,"c":"x","d":true,"e":-2.5}"#));

    // A name of 64 characters is a parameter name.
    let longest = "a".repeat(64);
    let request: RunStartRequest = accepted(start_with(&format!(r#"{{"{longest}":1}}"#)));
    assert_eq!(request.params.len(), 1);
    assert!(request.params.contains_key(&param(&longest)));

    // A number keeps its value and not its spelling.
    let request: RunStartRequest = accepted(start_with(r#"{"a":1e3,"b":1.50,"c":-0}"#));
    assert_eq!(
        written(&request),
        start_with(r#"{"a":1000.0,"b":1.5,"c":-0.0}"#)
    );
    assert!(written(&request).contains(r#""params":{"a":1000.0,"b":1.5,"c":-0.0}"#));
}

#[test]
fn case_60_the_limits_are_whole_numbers_from_1_and_the_attempt_from_0() {
    let refused_limits = ["0", "-1", "4294967296", "5.0", "1.5", r#""5""#, "true"];
    let read_limits = [(1_u32, "1"), (u32::MAX, "4294967295")];

    for text in refused_limits {
        bad_request::<RunListRequest>(with_member("{}", "limit", text));
        bad_request::<RunLogRequest>(with_member(EX9_PLAIN, "limit", text));
        bad_request::<RunLogRequest>(with_member(EX9_PLAIN, "max_bytes", text));
    }
    for (number, text) in read_limits {
        let list: RunListRequest = accepted(with_member("{}", "limit", text));
        assert_eq!(list.limit, NonZeroU32::new(number));

        let log: RunLogRequest = accepted(with_member(EX9_PLAIN, "limit", text));
        assert_eq!(log.limit, NonZeroU32::new(number));
        assert_eq!(log.max_bytes, None);

        let log: RunLogRequest = accepted(with_member(EX9_PLAIN, "max_bytes", text));
        assert_eq!(log.max_bytes, NonZeroU32::new(number));
        assert_eq!(log.limit, None);
    }

    for text in ["-1", "4294967296", "1.5", r#""1""#] {
        bad_request::<RunLogRequest>(with_member(EX9_PLAIN, "attempt", text));
    }
    for (number, text) in [(0_u32, "0"), (u32::MAX, "4294967295")] {
        let log: RunLogRequest = accepted(with_member(EX9_PLAIN, "attempt", text));
        assert_eq!(log.attempt, Some(number));
    }
}

/// A `RunListRequest` with these two members and no others.
fn list_of(space_name: Option<&str>, workflow_name: Option<&str>) -> RunListRequest {
    RunListRequest {
        space: space_name.map(space),
        workflow: workflow_name.map(workflow),
        ..RunListRequest::default()
    }
}

/// The result is an error with the code `BadRequest` and this message.
fn is_refused_with(result: Result<(), ApiError>, message: &str) {
    match result {
        Err(error) => {
            assert_eq!(error.code, ErrorCode::BadRequest);
            assert_eq!(error.status(), 400);
            assert_eq!(error.message, message);
        }
        Ok(()) => panic!("expected the error {message:?}"),
    }
}

#[test]
fn case_61_a_list_request_with_a_workflow_needs_a_space() {
    assert_eq!(list_of(None, None).validate(), Ok(()));
    assert_eq!(list_of(Some("team"), None).validate(), Ok(()));
    assert_eq!(list_of(Some("team"), Some("w")).validate(), Ok(()));

    is_refused_with(list_of(None, Some("w")).validate(), WORKFLOW_NEEDS_SPACE);
}

#[test]
fn case_62_decode_request_returns_the_error_of_the_list_request() {
    for text in [r#"{"workflow":"w"}"#, r#"{"workflow":"w","space":null}"#] {
        assert_eq!(
            bad_request::<RunListRequest>(text),
            WORKFLOW_NEEDS_SPACE,
            "{text}"
        );
    }
}

#[test]
fn case_63_the_effective_limit_and_active_only() {
    let with_limit = |limit: u32| RunListRequest {
        limit: NonZeroU32::new(limit),
        ..RunListRequest::default()
    };

    assert_eq!(RunListRequest::default().limit, None);
    assert_eq!(RunListRequest::default().effective_limit(), 50);
    assert_eq!(with_limit(1).effective_limit(), 1);
    assert_eq!(with_limit(50).effective_limit(), 50);
    assert_eq!(with_limit(500).effective_limit(), 500);
    assert_eq!(with_limit(501).effective_limit(), 500);
    assert_eq!(with_limit(4_294_967_295).effective_limit(), 500);

    let with_active = |active: Option<bool>| RunListRequest {
        active,
        ..RunListRequest::default()
    };
    assert!(!with_active(None).active_only());
    assert!(!with_active(Some(false)).active_only());
    assert!(with_active(Some(true)).active_only());
}

#[test]
fn case_64_a_log_request_with_a_position_needs_an_attempt_and_a_search_is_not_empty() {
    let after_alone = RunLogRequest {
        after: Some(pos(0)),
        ..ex9_plain()
    };
    let empty_search = RunLogRequest {
        search: Some(String::new()),
        ..ex9_plain()
    };
    let both = RunLogRequest {
        after: Some(pos(0)),
        search: Some(String::new()),
        ..ex9_plain()
    };
    let after_with_attempt = RunLogRequest {
        after: Some(pos(0)),
        attempt: Some(1),
        ..ex9_plain()
    };
    let search = RunLogRequest {
        search: Some("x".to_string()),
        ..ex9_plain()
    };
    let attempt_alone = RunLogRequest {
        attempt: Some(1),
        ..ex9_plain()
    };

    is_refused_with(after_alone.validate(), AFTER_NEEDS_ATTEMPT);
    is_refused_with(empty_search.validate(), SEARCH_IS_EMPTY);
    // The rule about `after` is checked first.
    is_refused_with(both.validate(), AFTER_NEEDS_ATTEMPT);
    assert_eq!(after_with_attempt.validate(), Ok(()));
    assert_eq!(search.validate(), Ok(()));
    assert_eq!(attempt_alone.validate(), Ok(()));

    let with_after = set(EX9_PLAIN, "after", json!("0"));
    assert_eq!(
        bad_request::<RunLogRequest>(&with_after),
        AFTER_NEEDS_ATTEMPT
    );
    assert_eq!(
        bad_request::<RunLogRequest>(set(&with_after, "attempt", Value::Null)),
        AFTER_NEEDS_ATTEMPT
    );
    assert_eq!(
        bad_request::<RunLogRequest>(set(EX9_PLAIN, "search", json!(""))),
        SEARCH_IS_EMPTY
    );
}

#[test]
fn case_65_a_log_request_names_a_step_key_and_a_rerun_request_a_step_id() {
    let hook: RunLogRequest = accepted(set(EX9_PLAIN, "step", json!("on_failure.0")));
    assert_eq!(
        hook.step,
        StepKey::Entry {
            list: CommandList::OnFailure,
            index: 0,
        }
    );

    let notification: RunLogRequest =
        accepted(set(EX9_PLAIN, "step", json!("notify_recovered.12")));
    assert_eq!(
        notification.step,
        StepKey::Entry {
            list: CommandList::NotifyRecovered,
            index: 12,
        }
    );

    let step: RunLogRequest = accepted(EX9_PLAIN);
    assert_eq!(step.step, StepKey::Step(step_id("fetch")));

    for key in ["fetch.0", "on_failure.", ""] {
        bad_request::<RunLogRequest>(set(EX9_PLAIN, "step", json!(key)));
    }

    bad_request::<RunRerunRequest>(set(EX5, "from_step", json!("on_failure.0")));
    let rerun: RunRerunRequest = accepted(set(EX5, "from_step", json!("fetch")));
    assert_eq!(rerun.from_step, step_id("fetch"));
}

/// The text with the member `name` set is refused, and the message names the member.
fn refuses_the_member<C: Command + Debug>(text: &str, name: &str, new: Value) {
    let message = bad_request::<C>(set(text, name, new));
    assert!(message.contains(name), "{}: {message}", C::NAME);
}

#[test]
fn case_66_a_request_rejects_a_member_that_its_table_does_not_list() {
    refuses_the_member::<RunStartRequest>(EX3, "colour", json!(1));
    refuses_the_member::<RunRerunRequest>(EX5, "colour", json!(1));
    refuses_the_member::<RunResumeRequest>(EX6, "colour", json!(1));
    refuses_the_member::<RunCancelRequest>(EX6, "colour", json!(1));
    refuses_the_member::<RunListRequest>(EX7_FULL, "colour", json!(1));
    refuses_the_member::<RunShowRequest>(EX6, "colour", json!(1));
    refuses_the_member::<RunLogRequest>(EX9_FULL, "colour", json!(1));

    // The members that a later wave may add.
    refuses_the_member::<RunStartRequest>(
        EX4,
        "interval",
        json!({"start": "2026-12-09T03:00:00Z", "end": "2026-12-10T03:00:00Z"}),
    );
    refuses_the_member::<RunStartRequest>(EX4, "run_id", json!(RUN));
    refuses_the_member::<RunRerunRequest>(EX5, "params", json!({}));
    refuses_the_member::<RunShowRequest>(EX6, "step", json!("fetch"));
}

/// The text without one of its required members is refused, and the message names the
/// member.
fn requires_the_members<C: Command + Debug>(text: &str, required: &[&str]) {
    accepted::<C>(text);
    for name in required {
        let message = bad_request::<C>(without(text, name));
        assert!(message.contains(name), "{}: {message}", C::NAME);
    }
}

#[test]
fn case_67_a_request_without_a_required_member_is_refused() {
    requires_the_members::<RunStartRequest>(EX3, &["space", "workflow"]);
    requires_the_members::<RunRerunRequest>(EX5, &["space", "workflow", "run_id", "from_step"]);
    requires_the_members::<RunResumeRequest>(EX6, &["space", "workflow", "run_id"]);
    requires_the_members::<RunCancelRequest>(EX6, &["space", "workflow", "run_id"]);
    requires_the_members::<RunShowRequest>(EX6, &["space", "workflow", "run_id"]);
    requires_the_members::<RunLogRequest>(EX9_FULL, &["space", "workflow", "run_id", "step"]);
}

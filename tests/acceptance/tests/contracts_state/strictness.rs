//! Cases 16 to 24 and 26 to 28: strict reading (specification, F6, F7, F9, F10, F12, F13,
//! V5 to V7, D1, D4 and P1). Case 25 is a unit test of the developer.

use pero_contracts::state::{
    AcceptedWorkflow, ActiveRunMarker, Attempt, AuditRecord, Exit, LastInterval, NotRunReason,
    PausedState, ProcessRef, RunContext, RunState, RunStatus, StateFile, StepResult, StepState,
};
use serde_json::{Value, json};

use crate::examples::{
    Document, c1, c4, c5, c7, c8, c9, c14, c20, e1, e2, e3, e4, e8, for_each_document, run,
};
use crate::support::{
    edit, invalid, invalid_source, read, rejected, replaced, set, ts, unsupported, without,
};
use crate::texts;

/// A step state with its first attempt changed.
fn with_first_attempt(mut state: StepState, change: impl FnOnce(&mut Attempt)) -> StepState {
    change(&mut state.attempts[0]);
    state
}

#[test]
fn case_16_an_unknown_member_of_the_document_is_rejected() {
    fn rejects_an_extra_member<T: Document>() {
        invalid::<T>(&set(T::TEXT, "extra", json!(1)));
    }
    for_each_document!(rejects_an_extra_member);
}

#[test]
fn case_17_an_unknown_member_inside_the_document_is_rejected() {
    invalid::<RunState>(&set(texts::E2, "requests[0].why", json!("x")));
    invalid::<RunState>(&set(texts::E2, "requests[0].by.uid", json!(1)));
    invalid::<PausedState>(&set(
        texts::E7,
        "changed_by",
        json!({"kind": "daemon", "name": "x"}),
    ));
    invalid::<RunContext>(&set(texts::E1, "started_by.name", json!("x")));
    invalid::<RunContext>(&set(texts::E1, "trigger.note", json!("x")));
    invalid::<RunContext>(&set(
        texts::C3,
        "trigger",
        json!({"kind": "manual", "scheduled_for": "2026-12-10T03:00:00Z"}),
    ));
    invalid::<RunContext>(&set(texts::E1, "interval.x", json!(1)));
    invalid::<StepState>(&set(texts::E3, "invocation.user", json!("x")));
    invalid::<StepState>(&set(texts::E3, "attempts[0].x", json!(1)));
    invalid::<StepState>(&set(texts::E3, "attempts[0].process.x", json!(1)));
    invalid::<StepState>(&set(texts::C5, "not_run.x", json!(1)));
    invalid::<StepState>(&set(
        texts::C6,
        "not_run",
        json!({"kind": "cancelled", "step": "fetch"}),
    ));
    invalid::<StepResult>(&set(
        texts::E4,
        "exit",
        json!({"kind": "signaled", "signal": 15, "code": 1}),
    ));
    invalid::<AuditRecord>(&set(texts::E9, "event.x", json!(1)));
    invalid::<AuditRecord>(&set(texts::C16, "event.trigger.x", json!(1)));
    invalid::<AuditRecord>(&set(texts::C18, "event.through", json!("apply")));
}

#[test]
fn case_18_a_missing_required_member_is_rejected() {
    fn requires_every_member<T: Document>() {
        let members: Vec<&str> = T::REQUIRED
            .iter()
            .copied()
            .filter(|member| *member != "format")
            .collect();
        assert_eq!(members.len() + 1, T::REQUIRED.len());

        for member in members {
            invalid::<T>(&without(T::TEXT, member));
        }
    }
    for_each_document!(requires_every_member);

    for path in [
        "requests[0].kind",
        "requests[0].by",
        "requests[0].at",
        "requests[0].by.name",
        "requests[0].by.kind",
    ] {
        invalid::<RunState>(&without(texts::E2, path));
    }

    for path in ["trigger.scheduled_for", "interval.start", "interval.end"] {
        invalid::<RunContext>(&without(texts::E1, path));
    }
    for path in ["trigger.based_on", "trigger.from_step"] {
        invalid::<RunContext>(&without(texts::C2, path));
    }

    for path in [
        "invocation.command",
        "invocation.workdir",
        "invocation.machine",
        "attempts[0].number",
        "attempts[0].started_at",
        "attempts[0].process.pid",
        "attempts[0].process.start",
    ] {
        invalid::<StepState>(&without(texts::E3, path));
    }
    invalid::<StepState>(&without(texts::C5, "not_run.step"));

    invalid::<StepResult>(&without(texts::E4, "exit.signal"));
    invalid::<StepResult>(&without(texts::C10, "exit.code"));
    invalid::<StepResult>(&without(texts::C11, "exit.error"));

    for path in ["event.version", "event.hash", "event.through"] {
        invalid::<AuditRecord>(&without(texts::E9, path));
    }
    for path in ["event.run_id", "event.trigger"] {
        invalid::<AuditRecord>(&without(texts::C16, path));
    }
    invalid::<AuditRecord>(&without(texts::C18, "event.version"));
}

#[test]
fn case_19_an_optional_member_reads_as_no_value_when_missing_and_when_null() {
    /// Reads `text` without the member and with the member set to `null`.
    fn has_no_value<T: Document>(text: &str, path: &str, expected: &T) {
        assert_eq!(&read::<T>(&without(text, path)), expected, "without {path}");
        assert_eq!(
            &read::<T>(&set(text, path, Value::Null)),
            expected,
            "with {path} set to null"
        );
    }

    has_no_value(
        texts::E2,
        "ended_at",
        &RunState {
            ended_at: None,
            ..e2()
        },
    );

    has_no_value(
        texts::E3,
        "retry_at",
        &StepState {
            retry_at: None,
            ..e3()
        },
    );
    has_no_value(
        texts::E3,
        "invocation",
        &StepState {
            invocation: None,
            ..e3()
        },
    );
    has_no_value(
        texts::E3,
        "attempts[0].ended_at",
        &with_first_attempt(e3(), |attempt| attempt.ended_at = None),
    );
    has_no_value(
        texts::E3,
        "attempts[0].exit_code",
        &with_first_attempt(e3(), |attempt| attempt.exit_code = None),
    );
    has_no_value(
        texts::E3,
        "attempts[0].reason",
        &with_first_attempt(e3(), |attempt| attempt.reason = None),
    );
    has_no_value(
        texts::E3,
        "attempts[0].process",
        &with_first_attempt(e3(), |attempt| attempt.process = None),
    );

    has_no_value(texts::E4, "stop", &StepResult { stop: None, ..e4() });

    has_no_value(
        texts::E8,
        "source_root",
        &AcceptedWorkflow {
            source_root: None,
            ..e8()
        },
    );
    has_no_value(
        texts::E8,
        "source_file",
        &AcceptedWorkflow {
            source_file: None,
            ..e8()
        },
    );

    has_no_value(
        texts::C5,
        "not_run",
        &StepState {
            not_run: None,
            ..c5()
        },
    );
    has_no_value(
        texts::C7,
        "reused_from",
        &StepState {
            reused_from: None,
            ..c7()
        },
    );
    has_no_value(
        texts::C8,
        "attempts[0].detail",
        &with_first_attempt(c8(), |attempt| attempt.detail = None),
    );
    has_no_value(
        texts::C20,
        "attempts[0].signal",
        &with_first_attempt(c20(), |attempt| attempt.signal = None),
    );

    // The members that E3 does not have, all four as `null`.
    let with_nulls = edit(texts::E3)
        .set("attempts[0].signal", Value::Null)
        .set("attempts[0].detail", Value::Null)
        .set("not_run", Value::Null)
        .set("reused_from", Value::Null)
        .bytes();
    assert_eq!(read::<StepState>(&with_nulls), e3());
}

#[test]
fn case_20_a_list_or_a_map_must_be_there_also_when_empty() {
    fn is_required<T: Document>(text: &str, path: &str) {
        invalid::<T>(&without(text, path));
        invalid::<T>(&set(text, path, Value::Null));
    }

    is_required::<RunState>(texts::E2, "requests");
    is_required::<StepState>(texts::E3, "attempts");
    is_required::<StepState>(texts::E3, "invocation.env");
    is_required::<RunContext>(texts::E1, "params");
    is_required::<RunContext>(texts::E1, "overridden");
    is_required::<RunContext>(texts::E1, "vars");
}

#[test]
fn case_21_a_value_of_the_wrong_json_type_is_rejected() {
    for paused in [json!("yes"), json!(1), Value::Null] {
        invalid::<PausedState>(&set(texts::E7, "paused", paused));
    }

    let in_e1 = [
        ("workflow_version", json!("7")),
        ("vars", json!({"X": 1})),
        ("overridden", json!("a")),
        ("overridden", json!([1])),
        ("params", json!([])),
        ("started_by", json!("alice")),
        ("trigger", json!("manual")),
        ("interval", json!("2026-12-09")),
    ];
    for (path, value) in in_e1 {
        invalid::<RunContext>(&set(texts::E1, path, value));
    }

    invalid::<RunState>(&set(texts::E2, "status", json!(5)));
    invalid::<RunState>(&set(texts::E2, "requests", json!({})));

    let in_e3 = [
        ("step", json!(5)),
        ("attempts", json!({})),
        ("invocation.command", json!(1)),
        ("attempts[0].process.start", json!(8_412_345)),
        ("attempts[0].process.start", Value::Null),
        ("attempts[0].process.pid", json!("4242")),
    ];
    for (path, value) in in_e3 {
        invalid::<StepState>(&set(texts::E3, path, value));
    }

    invalid::<StepResult>(&set(texts::E4, "exit", json!(0)));
    invalid::<StepResult>(&set(texts::E4, "stop", json!(true)));

    invalid::<AcceptedWorkflow>(&set(texts::E8, "source_root", json!(1)));
}

#[test]
fn case_22_numbers_are_read_within_the_range_of_their_type() {
    let smallest: ProcessRef = serde_json::from_str(r#"{"pid":0,"start":"x"}"#).unwrap();
    assert_eq!(
        smallest,
        ProcessRef {
            pid: 0,
            start: "x".to_string()
        }
    );
    let largest_text = r#"{"pid":4294967295,"start":"x"}"#;
    let largest: ProcessRef = serde_json::from_str(largest_text).unwrap();
    assert_eq!(
        largest,
        ProcessRef {
            pid: 4_294_967_295,
            start: "x".to_string()
        }
    );
    assert_eq!(serde_json::to_string(&largest).unwrap(), largest_text);
    for pid in ["4294967296", "-1", "1.5", "\"1\""] {
        rejected::<ProcessRef>(&format!(r#"{{"pid":{pid},"start":"x"}}"#));
    }

    let exited = |code: &str| format!(r#"{{"kind":"exited","code":{code}}}"#);
    assert_eq!(
        serde_json::from_str::<Exit>(&exited("-2147483648")).unwrap(),
        Exit::Exited { code: i32::MIN }
    );
    assert_eq!(
        serde_json::from_str::<Exit>(&exited("2147483647")).unwrap(),
        Exit::Exited { code: i32::MAX }
    );
    for code in ["2147483648", "-2147483649", "1.5", "\"0\""] {
        rejected::<Exit>(&exited(code));
    }

    assert_eq!(
        read::<AcceptedWorkflow>(&set(texts::E8, "version", json!(0))),
        AcceptedWorkflow { version: 0, ..e8() }
    );
    assert_eq!(
        read::<AcceptedWorkflow>(&set(texts::E8, "version", json!(4_294_967_295_u32))),
        AcceptedWorkflow {
            version: 4_294_967_295,
            ..e8()
        }
    );
    for version in [json!(-1), json!(4_294_967_296_u64), json!(1.0), json!("7")] {
        invalid::<AcceptedWorkflow>(&set(texts::E8, "version", version));
    }

    assert_eq!(
        read::<RunContext>(&set(texts::E1, "run_attempt", json!(0))),
        RunContext {
            run_attempt: 0,
            ..e1()
        }
    );
    assert_eq!(
        read::<StepState>(&set(texts::E3, "attempts[0].number", json!(0))),
        with_first_attempt(e3(), |attempt| attempt.number = 0)
    );
    assert_eq!(
        read::<StepState>(&set(texts::E3, "attempts[0].exit_code", json!(-1))),
        with_first_attempt(e3(), |attempt| attempt.exit_code = Some(-1))
    );
    invalid::<StepState>(&set(
        texts::E3,
        "attempts[0].signal",
        json!(2_147_483_648_u32),
    ));
}

#[test]
fn case_23_a_value_that_its_base_type_rejects_is_reported_with_the_text_of_that_error() {
    fn names_the_cause<T: Document>(bytes: &[u8], expected: &str) {
        let source = invalid_source::<T>(bytes);
        assert!(
            source.contains(expected),
            "the source {source:?} does not contain {expected:?}"
        );
    }

    names_the_cause::<ActiveRunMarker>(
        &set(texts::E5, "run_id", json!("2026-12-10T03:00:02Z_k7f2")),
        r#"run id "2026-12-10T03:00:02Z_k7f2" is malformed"#,
    );
    names_the_cause::<ActiveRunMarker>(
        &set(texts::E5, "space", json!("Team")),
        r#"the space name "Team" has the character 'T' at position 0"#,
    );
    names_the_cause::<ActiveRunMarker>(
        &set(texts::E5, "workflow", json!("")),
        "the workflow name is empty",
    );
    names_the_cause::<AcceptedWorkflow>(
        &set(texts::E8, "hash", json!("abc")),
        r#"content hash "abc" is malformed"#,
    );
    names_the_cause::<PausedState>(
        &set(texts::E7, "changed_at", json!("2026-12-10T09:30:00+00:00")),
        r#"timestamp "2026-12-10T09:30:00+00:00" is malformed"#,
    );
    names_the_cause::<LastInterval>(
        &edit(texts::E6)
            .set("interval.start", json!("2026-12-10T03:00:00.000Z"))
            .set("interval.end", json!("2026-12-09T03:00:00.000Z"))
            .bytes(),
        "interval ends at 2026-12-09T03:00:00.000Z, before it starts at 2026-12-10T03:00:00.000Z",
    );
    names_the_cause::<StepState>(
        &set(texts::E3, "step", json!("on_failure.x")),
        r#"step key "on_failure.x" is malformed"#,
    );
    names_the_cause::<StepState>(
        &set(texts::E3, "step", json!("Fetch")),
        r#"the step id "Fetch" has the character 'F' at position 0"#,
    );
    names_the_cause::<RunContext>(
        &set(texts::C2, "trigger.from_step", json!("on_failure.0")),
        r#"the step id "on_failure.0" has the character '.' at position 10"#,
    );
    names_the_cause::<StepState>(
        &set(texts::C7, "reused_from", json!("x")),
        r#"run id "x" is malformed"#,
    );
    names_the_cause::<StepState>(
        &set(texts::E3, "retry_at", json!("tomorrow")),
        r#"timestamp "tomorrow" is malformed"#,
    );
}

#[test]
fn case_24_a_member_of_a_struct_that_occurs_twice_is_rejected() {
    invalid::<ActiveRunMarker>(
        br#"{"format":1,"space":"team","space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2"}"#,
    );

    let twice = replaced(
        texts::C13,
        r#""name":"alice""#,
        r#""name":"alice","name":"bob""#,
    );
    invalid::<PausedState>(twice.as_bytes());
}

#[test]
fn case_26_a_parameter_value_is_any_json_value_and_is_kept_as_it_is() {
    let params = json!({
        "s": "eu",
        "i": 250,
        "neg": -3,
        "f": 0.5,
        "b": true,
        "n": null,
        "l": [1, "a", null],
        "o": {"k": {"a": [true], "z": 1}}
    });

    let context = read::<RunContext>(&set(texts::C3, "params", params.clone()));
    assert_eq!(context.params.len(), 8);
    assert_eq!(context.params["n"], Value::Null);
    assert_eq!(context.params["i"], json!(250));
    assert_eq!(context.params["f"].as_f64(), Some(0.5));

    let again = read::<RunContext>(&context.to_json().unwrap());
    assert_eq!(again, context);

    let as_json = serde_json::to_value(&context).unwrap();
    assert_eq!(as_json["params"], params);
}

#[test]
fn case_27_deep_nesting_and_numbers_out_of_range_give_an_error_and_no_overflow() {
    let brackets = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));

    let deep_param = replaced(
        texts::C3,
        r#""params":{}"#,
        &format!(r#""params":{{"a":{brackets}}}"#),
    );
    invalid::<RunContext>(deep_param.as_bytes());

    // The newer format is reported without looking at the rest of the document.
    unsupported::<ActiveRunMarker>(format!(r#"{{"format":2,"x":{brackets}}}"#).as_bytes());
    invalid::<ActiveRunMarker>(format!(r#"{{"format":1,"x":{brackets}}}"#).as_bytes());

    let too_large = replaced(texts::C3, r#""params":{}"#, r#""params":{"a":1e400}"#);
    invalid::<RunContext>(too_large.as_bytes());
}

#[test]
fn case_28_the_types_check_no_rule_across_members() {
    fn is_written_and_read<T: Document>(value: &T) {
        let bytes = value.to_json().unwrap();
        assert_eq!(&read::<T>(&bytes), value);
    }

    // A finished run without an end time.
    is_written_and_read(&RunState {
        status: RunStatus::Success,
        ..c1()
    });

    // A waiting step with the members of three other statuses.
    is_written_and_read(&StepState {
        not_run: Some(NotRunReason::Cancelled),
        reused_from: Some(run()),
        retry_at: Some(ts("2026-12-10T03:01:05Z")),
        ..c4()
    });

    // An attempt with both an exit code and a signal.
    let both = with_first_attempt(c9(), |attempt| {
        attempt.exit_code = Some(0);
        attempt.signal = Some(9);
    });
    is_written_and_read(&both);
    let line = serde_json::to_string(&both).unwrap();
    assert!(
        line.contains(r#""exit_code":0,"signal":9,"process""#),
        "{line}"
    );

    // A workflow version of 0.
    is_written_and_read(&AcceptedWorkflow {
        version: 0,
        ..c14()
    });
}

//! Cases 147 to 153: the requests of the twelve commands (specification, Q10 to Q16).

use std::fmt::Debug;

use pero_contracts::api::{
    Command, DaemonReloadRequest, DaemonStatusRequest, ErrorCode, MAX_REQUEST_BYTES,
    SecretNamesRequest, SpaceVarsRequest, WorkflowApplyRequest, WorkflowCheckRequest,
    WorkflowDeleteRequest, WorkflowListRequest, WorkflowPauseRequest, WorkflowResumeRequest,
    WorkflowSchemaRequest, WorkflowShowRequest,
};
use serde_json::json;

use crate::examples::{
    EX17_APPLY_FULL, EX17_CHECK_ROOT, EX17_DELETE, EX17_EMPTY, EX17_FILE, EX17_SPACE,
    EX17_WORKFLOW, YM2,
};
use crate::support::{accepted, bad_request, decode, fails_with, prefix, sp, wn, written};

/// The request is written as the text, and the text decodes to the request.
fn is_written_as<C: Command + PartialEq + Debug>(request: C, text: &str) {
    assert_eq!(written(&request), text, "{}", C::NAME);
    assert_eq!(accepted::<C>(text), request, "{}", C::NAME);
}

#[test]
fn case_147_the_requests_of_ex17_are_written_as_shown_and_read_back() {
    let team = sp("team");
    let sandbox = sp("sandbox");
    let portal_export = wn("portal-export");
    let root = Some("/home/bob/reports".to_string());

    // The two defaults and the two requests without members.
    assert_eq!(EX17_EMPTY, "{}");
    is_written_as(WorkflowListRequest::default(), EX17_EMPTY);
    is_written_as(DaemonReloadRequest::default(), EX17_EMPTY);
    is_written_as(WorkflowSchemaRequest {}, EX17_EMPTY);
    is_written_as(DaemonStatusRequest {}, EX17_EMPTY);
    is_written_as(WorkflowListRequest { space: None }, EX17_EMPTY);
    is_written_as(DaemonReloadRequest { space: None }, EX17_EMPTY);

    assert_eq!(EX17_SPACE, r#"{"space":"team"}"#);
    is_written_as(
        WorkflowListRequest {
            space: Some(team.clone()),
        },
        EX17_SPACE,
    );
    is_written_as(
        DaemonReloadRequest {
            space: Some(team.clone()),
        },
        EX17_SPACE,
    );
    is_written_as(
        SecretNamesRequest {
            space: team.clone(),
        },
        EX17_SPACE,
    );
    is_written_as(
        SpaceVarsRequest {
            space: team.clone(),
        },
        EX17_SPACE,
    );

    assert_eq!(
        EX17_WORKFLOW,
        r#"{"space":"team","workflow":"portal-export"}"#
    );
    is_written_as(
        WorkflowShowRequest {
            space: team.clone(),
            workflow: portal_export.clone(),
        },
        EX17_WORKFLOW,
    );
    is_written_as(
        WorkflowPauseRequest {
            space: team.clone(),
            workflow: portal_export.clone(),
        },
        EX17_WORKFLOW,
    );
    is_written_as(
        WorkflowResumeRequest {
            space: team,
            workflow: portal_export,
        },
        EX17_WORKFLOW,
    );

    assert_eq!(
        EX17_DELETE,
        r#"{"space":"sandbox","workflow":"adhoc-report"}"#
    );
    is_written_as(
        WorkflowDeleteRequest {
            space: sandbox.clone(),
            workflow: wn("adhoc-report"),
        },
        EX17_DELETE,
    );

    // The three long texts; the first is the check and the apply request alike.
    is_written_as(
        WorkflowCheckRequest {
            space: sandbox.clone(),
            yaml: YM2.to_string(),
            source_root: None,
        },
        EX17_FILE,
    );
    is_written_as(
        WorkflowApplyRequest {
            space: sandbox.clone(),
            yaml: YM2.to_string(),
            source_root: None,
            base_version: None,
        },
        EX17_FILE,
    );
    is_written_as(
        WorkflowCheckRequest {
            space: sandbox.clone(),
            yaml: YM2.to_string(),
            source_root: root.clone(),
        },
        EX17_CHECK_ROOT,
    );
    is_written_as(
        WorkflowApplyRequest {
            space: sandbox,
            yaml: YM2.to_string(),
            source_root: root,
            base_version: Some(2),
        },
        EX17_APPLY_FULL,
    );

    // A body of zero bytes is read as `{}`.
    assert_eq!(decode(""), Ok(WorkflowListRequest::default()));
    assert_eq!(decode(""), Ok(DaemonReloadRequest::default()));
    assert_eq!(decode(""), Ok(WorkflowSchemaRequest {}));
    assert_eq!(decode(""), Ok(DaemonStatusRequest {}));
}

#[test]
fn case_148_an_optional_member_may_be_null_and_the_file_is_any_text() {
    assert_eq!(
        decode(r#"{"space":null}"#),
        Ok(WorkflowListRequest::default())
    );
    assert_eq!(
        decode(r#"{"space":null}"#),
        Ok(DaemonReloadRequest::default())
    );

    let plain: WorkflowApplyRequest =
        accepted(r#"{"space":"team","yaml":"","source_root":null,"base_version":null}"#);
    assert_eq!(
        plain,
        WorkflowApplyRequest {
            space: sp("team"),
            yaml: String::new(),
            source_root: None,
            base_version: None,
        }
    );
    assert_eq!(plain.validate(), Ok(()));
    assert_eq!(written(&plain), r#"{"space":"team","yaml":""}"#);

    // Each of the two optional members on its own.
    let text = r#"{"space":"sandbox","yaml":"x","base_version":7}"#;
    let based: WorkflowApplyRequest = accepted(text);
    assert_eq!(based.base_version, Some(7));
    assert_eq!(based.source_root, None);
    assert_eq!(written(&based), text);

    let text = r#"{"space":"sandbox","yaml":"x","source_root":"/r"}"#;
    let rooted: WorkflowApplyRequest = accepted(text);
    assert_eq!(rooted.source_root.as_deref(), Some("/r"));
    assert_eq!(rooted.base_version, None);
    assert_eq!(written(&rooted), text);
    let checked: WorkflowCheckRequest = accepted(text);
    assert_eq!(checked.source_root.as_deref(), Some("/r"));
    assert_eq!(written(&checked), text);

    // The file is not read as YAML.
    let text = r#"{"space":"team","yaml":"not yaml: ["}"#;
    assert_eq!(accepted::<WorkflowApplyRequest>(text).yaml, "not yaml: [");
    assert_eq!(accepted::<WorkflowCheckRequest>(text).yaml, "not yaml: [");
    assert_eq!(accepted::<WorkflowCheckRequest>(text).space, sp("team"));

    let refused = [
        r#"{"space":"team","yaml":null}"#,
        r#"{"space":"team","yaml":["a"]}"#,
        r#"{"space":"team"}"#,
    ];
    for body in refused {
        bad_request::<WorkflowApplyRequest>(body);
        bad_request::<WorkflowCheckRequest>(body);
    }
}

/// The body of a request with the space `team`, the file `x` and this `source_root`.
fn with_root(root: &str) -> String {
    written(&json!({"space": "team", "yaml": "x", "source_root": root}))
}

#[test]
fn case_149_a_source_root_starts_with_a_slash() {
    let apply_message = "the request of workflow_apply is not valid: the member source_root is not an absolute path";
    let check_message = "the request of workflow_check is not valid: the member source_root is not an absolute path";

    for root in ["", "relative/path", "./x", "~/x", " /x", "C:\\x"] {
        let body = with_root(root);
        let error = fails_with(decode::<WorkflowApplyRequest>(&body), ErrorCode::BadRequest);
        assert_eq!(error.status(), 400);
        assert_eq!(error.message, apply_message, "{root:?}");
        let error = fails_with(decode::<WorkflowCheckRequest>(&body), ErrorCode::BadRequest);
        assert_eq!(error.status(), 400);
        assert_eq!(error.message, check_message, "{root:?}");
    }

    // Nothing else of the path is looked at, and nothing is normalized.
    for root in ["/", "/home/bob/reports", "/a/../b/", "//x", "/ü b"] {
        let body = with_root(root);
        let apply: WorkflowApplyRequest = accepted(&body);
        assert_eq!(apply.source_root.as_deref(), Some(root));
        let check: WorkflowCheckRequest = accepted(&body);
        assert_eq!(check.source_root.as_deref(), Some(root));
    }

    // The rule is the one of `validate`.
    let built = WorkflowApplyRequest {
        space: sp("team"),
        yaml: "x".to_string(),
        source_root: Some("rel".to_string()),
        base_version: None,
    };
    let error = fails_with(built.validate(), ErrorCode::BadRequest);
    assert_eq!(error.message, apply_message);

    let built = WorkflowCheckRequest {
        space: sp("team"),
        yaml: "x".to_string(),
        source_root: Some("rel".to_string()),
    };
    let error = fails_with(built.validate(), ErrorCode::BadRequest);
    assert_eq!(error.message, check_message);

    // Without a `source_root`, and with an absolute one, both are valid.
    let mut built = built;
    built.source_root = None;
    assert_eq!(built.validate(), Ok(()));
    built.source_root = Some("/".to_string());
    assert_eq!(built.validate(), Ok(()));
}

#[test]
fn case_150_a_base_version_is_a_whole_number_of_32_bits() {
    for refused in ["-1", "4294967296", "1.5", "2.0", "\"2\"", "true"] {
        let body = format!(r#"{{"space":"team","yaml":"x","base_version":{refused}}}"#);
        bad_request::<WorkflowApplyRequest>(&body);
    }

    let read = [("0", 0), ("7", 7), ("4294967295", u32::MAX)];
    for (text, expected) in read {
        let body = format!(r#"{{"space":"team","yaml":"x","base_version":{text}}}"#);
        let request: WorkflowApplyRequest = accepted(&body);
        assert_eq!(request.base_version, Some(expected));
        assert_eq!(request.source_root, None);
    }
}

#[test]
fn case_151_a_member_that_the_request_does_not_have_is_rejected() {
    let schema = bad_request::<WorkflowSchemaRequest>(r#"{"space":"team"}"#);
    assert_eq!(
        schema,
        "the request of workflow_schema is not valid: unknown field `space`, there are no fields at line 1 column 8"
    );
    bad_request::<DaemonStatusRequest>(r#"{"space":"team"}"#);
    bad_request::<WorkflowListRequest>(r#"{"limit":5}"#);

    let show = bad_request::<WorkflowShowRequest>(r#"{"space":"team","workflow":"w","version":7}"#);
    assert_eq!(
        show,
        "the request of workflow_show is not valid: unknown field `version`, expected `space` or `workflow` at line 1 column 40"
    );

    bad_request::<DaemonReloadRequest>(r#"{"workflow":"w"}"#);
    bad_request::<WorkflowDeleteRequest>(r#"{"space":"team","workflow":"w","base_version":1}"#);
    bad_request::<WorkflowApplyRequest>(r#"{"space":"team","yaml":"x","workflow":"w"}"#);
    bad_request::<WorkflowApplyRequest>(r#"{"space":"team","yaml":"x","draft":true}"#);
    bad_request::<WorkflowCheckRequest>(r#"{"space":"team","yaml":"x","probes":false}"#);
    bad_request::<WorkflowCheckRequest>(r#"{"space":"team","yaml":"x","base_version":1}"#);
    bad_request::<WorkflowCheckRequest>(r#"{"space":"team","workflow":"w"}"#);

    let until = r#"{"space":"team","workflow":"w","until":"2026-12-25T03:00:00.000Z"}"#;
    let pause = bad_request::<WorkflowPauseRequest>(until);
    assert_eq!(
        pause,
        "the request of workflow_pause is not valid: unknown field `until`, expected `space` or `workflow` at line 1 column 38"
    );
    bad_request::<WorkflowResumeRequest>(until);

    bad_request::<SecretNamesRequest>(r#"{"space":"team","values":true}"#);
    bad_request::<SpaceVarsRequest>(r#"{"space":"team","values":true}"#);

    // The message names the member.
    let list = bad_request::<WorkflowListRequest>(r#"{"limit":5}"#);
    assert!(list.contains("`limit`"), "{list}");
    let draft = bad_request::<WorkflowApplyRequest>(r#"{"space":"team","yaml":"x","draft":true}"#);
    assert!(draft.contains("`draft`"), "{draft}");
}

/// The body `{"space":"team","yaml":"…"}` with this file, as `serde_json` writes it.
fn with_file(file: &str) -> String {
    let body = format!(r#"{{"space":"team","yaml":{}}}"#, written(&file));
    assert!(body.starts_with(r#"{"space":"team","yaml":""#));
    body
}

#[test]
fn case_152_a_request_with_a_workflow_file_is_limited_like_any_other() {
    assert_eq!(MAX_REQUEST_BYTES, 1_048_576);

    // Exactly the limit: read.
    let file = "x".repeat(1_048_550);
    let body = with_file(&file);
    assert_eq!(body.len(), 1_048_576);
    let apply: WorkflowApplyRequest = accepted(&body);
    assert_eq!(apply.yaml.len(), 1_048_550);
    assert_eq!(apply.yaml, file);
    let check: WorkflowCheckRequest = accepted(&body);
    assert_eq!(check.yaml.len(), 1_048_550);

    // One byte more: too large.
    let body = with_file(&"x".repeat(1_048_551));
    assert_eq!(body.len(), 1_048_577);
    let error = fails_with(decode::<WorkflowApplyRequest>(&body), ErrorCode::TooLarge);
    assert_eq!(error.status(), 413);
    assert_eq!(
        error.message,
        "the request of workflow_apply has 1048577 bytes, more than the 1048576 that a request may have"
    );
    let error = fails_with(decode::<WorkflowCheckRequest>(&body), ErrorCode::TooLarge);
    assert_eq!(error.status(), 413);
    assert_eq!(
        error.message,
        "the request of workflow_check has 1048577 bytes, more than the 1048576 that a request may have"
    );

    // JSON writes a line feed as two bytes.
    let body = with_file(&"\n".repeat(524_275));
    assert_eq!(body.len(), 1_048_576);
    let apply: WorkflowApplyRequest = accepted(&body);
    assert_eq!(apply.yaml.len(), 524_275);
    assert!(apply.yaml.bytes().all(|byte| byte == b'\n'));

    let body = with_file(&"\n".repeat(524_276));
    assert_eq!(body.len(), 1_048_578);
    let error = fails_with(decode::<WorkflowApplyRequest>(&body), ErrorCode::TooLarge);
    assert_eq!(error.status(), 413);
}

#[test]
fn case_153_a_required_member_of_a_request_must_be_there() {
    bad_request::<SecretNamesRequest>("{}");
    bad_request::<SpaceVarsRequest>("{}");
    bad_request::<SpaceVarsRequest>(r#"{"space":null}"#);

    for body in [r#"{"space":"team"}"#, r#"{"workflow":"w"}"#] {
        bad_request::<WorkflowShowRequest>(body);
        bad_request::<WorkflowDeleteRequest>(body);
        bad_request::<WorkflowPauseRequest>(body);
        bad_request::<WorkflowResumeRequest>(body);
    }

    // A space name that its type refuses.
    bad_request::<WorkflowResumeRequest>(r#"{"space":"Team","workflow":"w"}"#);

    bad_request::<WorkflowCheckRequest>(r#"{"yaml":"x"}"#);
    bad_request::<WorkflowApplyRequest>(r#"{"yaml":"x"}"#);

    // The prefix names the command.
    let message = bad_request::<SecretNamesRequest>("{}");
    assert!(message.starts_with(&prefix("secret_names")), "{message}");
    assert!(message.contains("`space`"), "{message}");
}

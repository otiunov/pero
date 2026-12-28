//! Cases 103 to 108: the twelve commands and their entries in the table (specification, C8
//! to C13).

use std::fmt::Debug;

use pero_contracts::api::{
    AccessLevel, COMMANDS, CheckReport, Command, CommandInfo, DaemonReloadRequest,
    DaemonReloadResponse, DaemonStatus, DaemonStatusRequest, ErrorCode, SecretNamesRequest,
    SecretNamesResponse, SpaceVarsRequest, SpaceVarsResponse, WorkflowApplyRequest,
    WorkflowApplyResponse, WorkflowCheckRequest, WorkflowDeleteRequest, WorkflowDeleteResponse,
    WorkflowDetail, WorkflowListRequest, WorkflowListResponse, WorkflowPauseRequest,
    WorkflowResumeRequest, WorkflowSchemaRequest, WorkflowSchemaResponse, WorkflowShowRequest,
    WorkflowSummary, command, command_path, route,
};

use crate::examples::{
    EX17_APPLY_FULL, EX17_CHECK_ROOT, EX17_DELETE, EX17_EMPTY, EX17_FILE, EX17_SPACE, EX17_WORKFLOW,
};
use crate::support::{accepted, fails_with, schema_of, sp, wn};

/// The names of the twelve commands of this task, in the order of the table of section 5.1.
pub const NEW_COMMANDS: [&str; 12] = [
    "workflow_list",
    "workflow_show",
    "workflow_schema",
    "workflow_check",
    "workflow_apply",
    "workflow_delete",
    "workflow_pause",
    "workflow_resume",
    "daemon_status",
    "daemon_reload",
    "secret_names",
    "space_vars",
];

/// `READ_ONLY` and `LEVEL` of the twelve commands, in the same order.
const NEW_CONSTANTS: [(bool, AccessLevel); 12] = [
    (true, AccessLevel::Reader),
    (true, AccessLevel::Reader),
    (true, AccessLevel::Reader),
    (false, AccessLevel::Member),
    (false, AccessLevel::Member),
    (false, AccessLevel::Member),
    (false, AccessLevel::Member),
    (false, AccessLevel::Member),
    (true, AccessLevel::Reader),
    (false, AccessLevel::Member),
    (true, AccessLevel::Reader),
    (true, AccessLevel::Reader),
];

/// The command `C` answers with `R` and has these three constants.
fn is_the_command<C: Command<Response = R>, R>(name: &str, read_only: bool, level: AccessLevel) {
    assert_eq!(C::NAME, name);
    assert_eq!(C::READ_ONLY, read_only, "{name}");
    assert_eq!(C::LEVEL, level, "{name}");
}

#[test]
fn case_103_the_twelve_requests_are_the_commands_of_the_table() {
    let reader = AccessLevel::Reader;
    let member = AccessLevel::Member;

    is_the_command::<WorkflowListRequest, WorkflowListResponse>("workflow_list", true, reader);
    is_the_command::<WorkflowShowRequest, WorkflowDetail>("workflow_show", true, reader);
    is_the_command::<WorkflowSchemaRequest, WorkflowSchemaResponse>(
        "workflow_schema",
        true,
        reader,
    );
    // The check starts the probes of the file: it is not read-only.
    is_the_command::<WorkflowCheckRequest, CheckReport>("workflow_check", false, member);
    is_the_command::<WorkflowApplyRequest, WorkflowApplyResponse>("workflow_apply", false, member);
    is_the_command::<WorkflowDeleteRequest, WorkflowDeleteResponse>(
        "workflow_delete",
        false,
        member,
    );
    is_the_command::<WorkflowPauseRequest, WorkflowSummary>("workflow_pause", false, member);
    is_the_command::<WorkflowResumeRequest, WorkflowSummary>("workflow_resume", false, member);
    is_the_command::<DaemonStatusRequest, DaemonStatus>("daemon_status", true, reader);
    is_the_command::<DaemonReloadRequest, DaemonReloadResponse>("daemon_reload", false, member);
    is_the_command::<SecretNamesRequest, SecretNamesResponse>("secret_names", true, reader);
    is_the_command::<SpaceVarsRequest, SpaceVarsResponse>("space_vars", true, reader);

    let names = [
        WorkflowListRequest::NAME,
        WorkflowShowRequest::NAME,
        WorkflowSchemaRequest::NAME,
        WorkflowCheckRequest::NAME,
        WorkflowApplyRequest::NAME,
        WorkflowDeleteRequest::NAME,
        WorkflowPauseRequest::NAME,
        WorkflowResumeRequest::NAME,
        DaemonStatusRequest::NAME,
        DaemonReloadRequest::NAME,
        SecretNamesRequest::NAME,
        SpaceVarsRequest::NAME,
    ];
    assert_eq!(names, NEW_COMMANDS);
}

/// The space that the request of the command `C` in this body names.
fn space_of<C: Command + Debug>(body: &str) -> Option<String> {
    let request = accepted::<C>(body);
    request.space().map(|space| space.as_str().to_string())
}

#[test]
fn case_104_a_request_names_its_space_or_none() {
    assert_eq!(space_of::<WorkflowListRequest>(EX17_EMPTY), None);
    assert_eq!(space_of::<DaemonReloadRequest>(EX17_EMPTY), None);
    assert_eq!(space_of::<WorkflowSchemaRequest>(EX17_EMPTY), None);
    assert_eq!(space_of::<DaemonStatusRequest>(EX17_EMPTY), None);

    let team = Some("team".to_string());
    assert_eq!(space_of::<WorkflowListRequest>(EX17_SPACE), team);
    assert_eq!(space_of::<DaemonReloadRequest>(EX17_SPACE), team);
    assert_eq!(space_of::<SecretNamesRequest>(EX17_SPACE), team);
    assert_eq!(space_of::<SpaceVarsRequest>(EX17_SPACE), team);
    assert_eq!(space_of::<WorkflowShowRequest>(EX17_WORKFLOW), team);
    assert_eq!(space_of::<WorkflowPauseRequest>(EX17_WORKFLOW), team);
    assert_eq!(space_of::<WorkflowResumeRequest>(EX17_WORKFLOW), team);

    let sandbox = Some("sandbox".to_string());
    assert_eq!(space_of::<WorkflowDeleteRequest>(EX17_DELETE), sandbox);
    assert_eq!(space_of::<WorkflowCheckRequest>(EX17_FILE), sandbox);
    assert_eq!(space_of::<WorkflowCheckRequest>(EX17_CHECK_ROOT), sandbox);
    assert_eq!(space_of::<WorkflowApplyRequest>(EX17_FILE), sandbox);
    assert_eq!(space_of::<WorkflowApplyRequest>(EX17_APPLY_FULL), sandbox);

    // The method returns the member itself, and the two defaults name no space.
    let show = WorkflowShowRequest {
        space: sp("team"),
        workflow: wn("portal-export"),
    };
    assert_eq!(show.space(), Some(&show.space));
    let list = WorkflowListRequest {
        space: Some(sp("sandbox")),
    };
    assert_eq!(list.space(), list.space.as_ref());
    assert_eq!(WorkflowListRequest::default().space(), None);
    assert_eq!(DaemonReloadRequest::default().space(), None);
    assert_eq!(WorkflowSchemaRequest {}.space(), None);
    assert_eq!(DaemonStatusRequest {}.space(), None);
}

/// `info` is the entry of the command `C` (statement C10).
fn is_the_entry_of<C: Command>(info: &CommandInfo) {
    let of = CommandInfo::of::<C>();
    assert_eq!(info.name, C::NAME);
    assert_eq!(info.name, of.name);
    assert_eq!(info.read_only, C::READ_ONLY, "{}", C::NAME);
    assert_eq!(info.read_only, of.read_only, "{}", C::NAME);
    assert_eq!(info.level, C::LEVEL, "{}", C::NAME);
    assert_eq!(info.level, of.level, "{}", C::NAME);

    let request = serde_json::to_value((info.request_schema)()).unwrap();
    assert_eq!(request, schema_of::<C>(), "{}", C::NAME);
    let request_of = serde_json::to_value((of.request_schema)()).unwrap();
    assert_eq!(request, request_of, "{}", C::NAME);

    let response = serde_json::to_value((info.response_schema)()).unwrap();
    assert_eq!(response, schema_of::<C::Response>(), "{}", C::NAME);
    let response_of = serde_json::to_value((of.response_schema)()).unwrap();
    assert_eq!(response, response_of, "{}", C::NAME);
}

#[test]
fn case_105_the_table_holds_the_twelve_commands_after_the_seven() {
    assert!(
        COMMANDS.len() >= 19,
        "the table has {} entries",
        COMMANDS.len()
    );

    // Only the entries 7 to 18 are looked at: a later task may append to the table.
    let names: Vec<&str> = COMMANDS[7..19].iter().map(|info| info.name).collect();
    assert_eq!(names, NEW_COMMANDS);

    is_the_entry_of::<WorkflowListRequest>(&COMMANDS[7]);
    is_the_entry_of::<WorkflowShowRequest>(&COMMANDS[8]);
    is_the_entry_of::<WorkflowSchemaRequest>(&COMMANDS[9]);
    is_the_entry_of::<WorkflowCheckRequest>(&COMMANDS[10]);
    is_the_entry_of::<WorkflowApplyRequest>(&COMMANDS[11]);
    is_the_entry_of::<WorkflowDeleteRequest>(&COMMANDS[12]);
    is_the_entry_of::<WorkflowPauseRequest>(&COMMANDS[13]);
    is_the_entry_of::<WorkflowResumeRequest>(&COMMANDS[14]);
    is_the_entry_of::<DaemonStatusRequest>(&COMMANDS[15]);
    is_the_entry_of::<DaemonReloadRequest>(&COMMANDS[16]);
    is_the_entry_of::<SecretNamesRequest>(&COMMANDS[17]);
    is_the_entry_of::<SpaceVarsRequest>(&COMMANDS[18]);
}

#[test]
fn case_106_the_read_only_commands_are_nine_readers_and_the_other_ten_need_a_member() {
    assert!(
        COMMANDS.len() >= 19,
        "the table has {} entries",
        COMMANDS.len()
    );
    let first = &COMMANDS[..19];

    let read_only: Vec<&str> = first
        .iter()
        .filter(|info| info.read_only)
        .map(|info| info.name)
        .collect();
    assert_eq!(
        read_only,
        [
            "run_list",
            "run_show",
            "run_log",
            "workflow_list",
            "workflow_show",
            "workflow_schema",
            "daemon_status",
            "secret_names",
            "space_vars",
        ]
    );

    let mut readers = 0;
    let mut members = 0;
    for info in first {
        if info.read_only {
            assert_eq!(info.level, AccessLevel::Reader, "{}", info.name);
            readers += 1;
        } else {
            assert_eq!(info.level, AccessLevel::Member, "{}", info.name);
            members += 1;
        }
    }
    assert_eq!((readers, members), (9, 10));
}

#[test]
fn case_107_a_name_finds_its_command_and_another_text_finds_none() {
    for (name, (read_only, level)) in NEW_COMMANDS.into_iter().zip(NEW_CONSTANTS) {
        let Some(found) = command(name) else {
            panic!("command({name:?}) found nothing");
        };
        assert_eq!(found.name, name);
        assert_eq!(found.read_only, read_only, "{name}");
        assert_eq!(found.level, level, "{name}");

        let path = command_path(name);
        assert_eq!(path, format!("/v1/{name}"));
        let routed = match route("POST", &path) {
            Ok(routed) => routed,
            Err(error) => panic!("{name} was not routed: {error:?}"),
        };
        assert_eq!(routed.name, name);
        assert_eq!(routed.read_only, read_only, "{name}");
        assert_eq!(routed.level, level, "{name}");
    }

    let texts = [
        "workflow",
        "daemon",
        "secret",
        "space",
        "WORKFLOW_LIST",
        "workflow_list ",
        "/v1/workflow_list",
    ];
    for text in texts {
        assert!(command(text).is_none(), "{text:?}");
    }

    let error = fails_with(
        route("GET", "/v1/daemon_status"),
        ErrorCode::MethodNotAllowed,
    );
    assert_eq!(error.status(), 405);
}

#[test]
fn case_108_a_request_without_rules_of_its_own_is_valid() {
    assert_eq!(
        accepted::<WorkflowListRequest>(EX17_EMPTY).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<DaemonReloadRequest>(EX17_EMPTY).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<WorkflowSchemaRequest>(EX17_EMPTY).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<DaemonStatusRequest>(EX17_EMPTY).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<WorkflowListRequest>(EX17_SPACE).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<DaemonReloadRequest>(EX17_SPACE).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<SecretNamesRequest>(EX17_SPACE).validate(),
        Ok(())
    );
    assert_eq!(accepted::<SpaceVarsRequest>(EX17_SPACE).validate(), Ok(()));
    assert_eq!(
        accepted::<WorkflowShowRequest>(EX17_WORKFLOW).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<WorkflowPauseRequest>(EX17_WORKFLOW).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<WorkflowResumeRequest>(EX17_WORKFLOW).validate(),
        Ok(())
    );
    assert_eq!(
        accepted::<WorkflowDeleteRequest>(EX17_DELETE).validate(),
        Ok(())
    );

    // Built from their members, with the shortest names.
    let list = WorkflowListRequest {
        space: Some(sp("a")),
    };
    assert_eq!(list.validate(), Ok(()));
    let secrets = SecretNamesRequest { space: sp("a") };
    assert_eq!(secrets.validate(), Ok(()));
    let show = WorkflowShowRequest {
        space: sp("a"),
        workflow: wn("a"),
    };
    assert_eq!(show.validate(), Ok(()));
}

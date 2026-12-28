//! Cases 8 to 14: the commands and their table (specification, C1 to C7).

use pero_contracts::api::{
    AccessLevel, COMMANDS, Command, CommandInfo, RunCancelRequest, RunDetail, RunListRequest,
    RunListResponse, RunLogRequest, RunLogResponse, RunRerunRequest, RunResponse, RunResumeRequest,
    RunShowRequest, RunStartRequest, command, command_path, route,
};

use crate::support::{
    Plain, Probe, RUN_COMMANDS, ex3, ex4, ex5, ex6_cancel, ex6_resume, ex6_show, ex7_full,
    ex9_full, ex9_plain, schema_of, space,
};

/// The command `C` answers with `R` and has these three constants.
fn is_the_command<C: Command<Response = R>, R>(name: &str, read_only: bool, level: AccessLevel) {
    assert_eq!(C::NAME, name);
    assert_eq!(C::READ_ONLY, read_only, "{name}");
    assert_eq!(C::LEVEL, level, "{name}");
}

#[test]
fn case_08_the_seven_requests_are_the_commands_of_the_table() {
    is_the_command::<RunStartRequest, RunResponse>("run_start", false, AccessLevel::Member);
    is_the_command::<RunRerunRequest, RunResponse>("run_rerun", false, AccessLevel::Member);
    is_the_command::<RunResumeRequest, RunResponse>("run_resume", false, AccessLevel::Member);
    is_the_command::<RunCancelRequest, RunResponse>("run_cancel", false, AccessLevel::Member);
    is_the_command::<RunListRequest, RunListResponse>("run_list", true, AccessLevel::Reader);
    is_the_command::<RunShowRequest, RunDetail>("run_show", true, AccessLevel::Reader);
    is_the_command::<RunLogRequest, RunLogResponse>("run_log", true, AccessLevel::Reader);

    let names = [
        RunStartRequest::NAME,
        RunRerunRequest::NAME,
        RunResumeRequest::NAME,
        RunCancelRequest::NAME,
        RunListRequest::NAME,
        RunShowRequest::NAME,
        RunLogRequest::NAME,
    ];
    assert_eq!(names, RUN_COMMANDS);
}

#[test]
fn case_09_a_request_names_its_space() {
    let team = space("team");

    assert_eq!(ex3().space(), Some(&team));
    assert_eq!(ex5().space(), Some(&team));
    assert_eq!(ex6_resume().space(), Some(&team));
    assert_eq!(ex6_cancel().space(), Some(&team));
    assert_eq!(ex6_show().space(), Some(&team));
    assert_eq!(ex7_full().space(), Some(&team));
    assert_eq!(ex9_plain().space(), Some(&team));
    assert_eq!(ex9_full().space(), Some(&team));

    assert_eq!(RunListRequest::default().space(), None);
}

/// `info` is the entry of the command `C` (statement C3).
fn is_the_entry_of<C: Command>(info: &CommandInfo) {
    assert_eq!(info.name, C::NAME);
    assert_eq!(info.read_only, C::READ_ONLY, "{}", C::NAME);
    assert_eq!(info.level, C::LEVEL, "{}", C::NAME);

    let request = serde_json::to_value((info.request_schema)()).unwrap();
    assert_eq!(request, schema_of::<C>(), "{}", C::NAME);

    let response = serde_json::to_value((info.response_schema)()).unwrap();
    assert_eq!(response, schema_of::<C::Response>(), "{}", C::NAME);
}

/// `CommandInfo::of` is usable in a constant.
const SHOW: CommandInfo = CommandInfo::of::<RunShowRequest>();

/// Also for a command that is defined outside the crate.
const PROBE: CommandInfo = CommandInfo::of::<Probe>();

#[test]
fn case_10_the_entry_of_a_command_holds_its_constants_and_its_schemas() {
    is_the_entry_of::<RunStartRequest>(&CommandInfo::of::<RunStartRequest>());
    is_the_entry_of::<RunRerunRequest>(&CommandInfo::of::<RunRerunRequest>());
    is_the_entry_of::<RunResumeRequest>(&CommandInfo::of::<RunResumeRequest>());
    is_the_entry_of::<RunCancelRequest>(&CommandInfo::of::<RunCancelRequest>());
    is_the_entry_of::<RunListRequest>(&CommandInfo::of::<RunListRequest>());
    is_the_entry_of::<RunShowRequest>(&CommandInfo::of::<RunShowRequest>());
    is_the_entry_of::<RunLogRequest>(&CommandInfo::of::<RunLogRequest>());
    is_the_entry_of::<Probe>(&CommandInfo::of::<Probe>());
    is_the_entry_of::<Plain>(&CommandInfo::of::<Plain>());

    is_the_entry_of::<RunShowRequest>(&SHOW);
    is_the_entry_of::<Probe>(&PROBE);

    assert_eq!(
        (PROBE.name, PROBE.read_only, PROBE.level),
        ("probe", true, AccessLevel::Administrator)
    );
}

#[test]
fn case_11_the_table_starts_with_the_seven_run_commands() {
    assert!(
        COMMANDS.len() >= 7,
        "the table has {} entries",
        COMMANDS.len()
    );

    // Only the first seven entries are looked at: a later task appends to the table.
    let names: Vec<&str> = COMMANDS[..7].iter().map(|info| info.name).collect();
    assert_eq!(names, RUN_COMMANDS);

    is_the_entry_of::<RunStartRequest>(&COMMANDS[0]);
    is_the_entry_of::<RunRerunRequest>(&COMMANDS[1]);
    is_the_entry_of::<RunResumeRequest>(&COMMANDS[2]);
    is_the_entry_of::<RunCancelRequest>(&COMMANDS[3]);
    is_the_entry_of::<RunListRequest>(&COMMANDS[4]);
    is_the_entry_of::<RunShowRequest>(&COMMANDS[5]);
    is_the_entry_of::<RunLogRequest>(&COMMANDS[6]);
}

#[test]
fn case_12_every_entry_of_the_table_has_a_name_of_its_own_and_is_found_by_it() {
    for (index, info) in COMMANDS.iter().enumerate() {
        let name = info.name;

        let length = name.chars().count();
        assert!((1..=64).contains(&length), "{name:?}");
        assert!(
            name.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "{name:?}"
        );
        assert!(
            name.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
            "{name:?}"
        );

        for (other_index, other) in COMMANDS.iter().enumerate() {
            assert!(
                index == other_index || other.name != name,
                "the name {name} occurs twice"
            );
        }

        let Some(found) = command(name) else {
            panic!("command({name:?}) found nothing");
        };
        assert_eq!(found.name, name);
        assert_eq!(found.read_only, info.read_only, "{name}");
        assert_eq!(found.level, info.level, "{name}");

        let routed = match route("POST", &command_path(name)) {
            Ok(routed) => routed,
            Err(error) => panic!("{name} was not routed: {error:?}"),
        };
        assert_eq!(routed.name, name);
        assert_eq!(routed.read_only, info.read_only, "{name}");
        assert_eq!(routed.level, info.level, "{name}");
    }
}

#[test]
fn case_13_a_text_that_is_not_a_name_finds_no_command() {
    let texts = [
        "",
        "run",
        "RUN_START",
        "run_start ",
        " run_start",
        "/v1/run_start",
        "probe",
    ];
    for text in texts {
        assert!(command(text).is_none(), "{text:?}");
    }
}

#[test]
fn case_14_a_request_without_rules_of_its_own_is_valid() {
    assert_eq!(ex3().validate(), Ok(()));
    assert_eq!(ex4().validate(), Ok(()));
    assert_eq!(ex5().validate(), Ok(()));
    assert_eq!(ex6_resume().validate(), Ok(()));
    assert_eq!(ex6_cancel().validate(), Ok(()));
    assert_eq!(ex6_show().validate(), Ok(()));
    assert_eq!(Plain {}.validate(), Ok(()));
}

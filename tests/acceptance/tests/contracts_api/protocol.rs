//! Cases 3 to 7: the path of a command and the routing of a request (specification, P2 to
//! P5).

use pero_contracts::api::{ErrorCode, command_path, route};

use crate::support::{RUN_COMMANDS, fails_with};

/// The targets of case 5, which name no command.
const NO_COMMAND: [&str; 15] = [
    "/v1/nope",
    "/v1/run_start/",
    "/v1/run_start?x=1",
    "/v1/RUN_START",
    "/v1//run_start",
    "v1/run_start",
    "/v2/run_start",
    "/run_start",
    "/v1/",
    "/v1",
    "/",
    "",
    "/v1/run%5Fstart",
    " /v1/run_start",
    "/v1/run_start ",
];

/// The character U+10FFFF, which `{:?}` writes as ten characters.
const LAST: &str = "\u{10ffff}";

/// The ten characters that `{:?}` writes for U+10FFFF.
const LAST_ESCAPED: &str = "\\u{10ffff}";

#[test]
fn case_03_the_path_of_a_command_is_the_prefix_and_the_name() {
    assert_eq!(command_path("run_start"), "/v1/run_start");
    assert_eq!(command_path(""), "/v1/");
    assert_eq!(command_path("a b/ü"), "/v1/a b/ü");
}

#[test]
fn case_04_post_to_the_path_of_a_command_finds_the_command() {
    for name in RUN_COMMANDS {
        match route("POST", &command_path(name)) {
            Ok(info) => assert_eq!(info.name, name),
            Err(error) => panic!("{name} was not found: {error:?}"),
        }
    }
}

#[test]
fn case_05_a_target_that_is_not_the_path_of_a_command_is_an_unknown_command() {
    for target in NO_COMMAND {
        for method in ["POST", "GET"] {
            let error = fails_with(route(method, target), ErrorCode::UnknownCommand);
            assert_eq!(error.status(), 404, "{method} {target:?}");
            // Every one of these targets has fewer than 64 characters (P4).
            assert_eq!(
                error.message,
                format!("no command has the path {target:?}"),
                "{method} {target:?}"
            );
        }
    }

    let error = fails_with(route("POST", "/v1/nope"), ErrorCode::UnknownCommand);
    assert_eq!(error.message, "no command has the path \"/v1/nope\"");

    let error = fails_with(route("POST", ""), ErrorCode::UnknownCommand);
    assert_eq!(error.message, "no command has the path \"\"");
}

#[test]
fn case_06_the_message_of_an_unknown_command_holds_the_start_of_the_target() {
    // 200 × é: the message holds the first 64 characters of the target.
    let target = format!("/v1/{}", "é".repeat(200));
    let error = fails_with(route("POST", &target), ErrorCode::UnknownCommand);
    assert_eq!(
        error.message,
        format!("no command has the path \"/v1/{}\"", "é".repeat(60))
    );

    // A line feed is written as `{:?}` writes it: the two characters `\` and `n`.
    let error = fails_with(route("POST", "/v1/a\nb"), ErrorCode::UnknownCommand);
    assert_eq!(error.message, "no command has the path \"/v1/a\\nb\"");
    assert!(error.message.contains("a\\nb"));
    assert!(!error.message.contains('\n'));

    // 200 × U+10FFFF: the text has 630 characters, and `ApiError::new` keeps the first 512.
    let target = format!("/v1/{}", LAST.repeat(200));
    let error = fails_with(route("POST", &target), ErrorCode::UnknownCommand);
    let whole = format!(
        "no command has the path \"/v1/{}\"",
        LAST_ESCAPED.repeat(60)
    );
    assert_eq!(whole.chars().count(), 630);
    let first_512: String = whole.chars().take(512).collect();
    assert_eq!(error.message.chars().count(), 512);
    assert_eq!(error.message, first_512);
    assert!(
        error
            .message
            .starts_with("no command has the path \"/v1/\\u{10ffff}")
    );
    assert_eq!(error.message.matches(LAST_ESCAPED).count(), 48);
    assert!(error.message.ends_with("\\u{"));
}

#[test]
fn case_07_another_method_than_post_is_not_allowed() {
    let forty_x = "X".repeat(40);
    let forty_last = LAST.repeat(40);
    let methods = [
        "GET",
        "PUT",
        "HEAD",
        "post",
        "Post",
        "POST ",
        "",
        forty_x.as_str(),
        forty_last.as_str(),
    ];

    for method in methods {
        let error = fails_with(route(method, "/v1/run_show"), ErrorCode::MethodNotAllowed);
        assert_eq!(error.status(), 405, "{method:?}");

        // The first 16 characters of the method, in the form that `{:?}` writes (P5).
        let start: String = method.chars().take(16).collect();
        assert_eq!(
            error.message,
            format!("the command run_show is called with POST, not with {start:?}"),
            "{method:?}"
        );
    }

    let message = |method: &str| {
        fails_with(route(method, "/v1/run_show"), ErrorCode::MethodNotAllowed).message
    };

    assert_eq!(
        message("GET"),
        "the command run_show is called with POST, not with \"GET\""
    );
    assert!(message("").ends_with("not with \"\""));
    assert!(message(&forty_x).ends_with(&format!("not with \"{}\"", "X".repeat(16))));

    // The message for 40 × U+10FFFF is not cut.
    let longest = message(&forty_last);
    assert_eq!(longest.chars().count(), 213);
    assert!(longest.ends_with(&format!("not with \"{}\"", LAST_ESCAPED.repeat(16))));
}

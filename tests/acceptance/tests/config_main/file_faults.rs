//! Cases 21 to 26: the faults of the main file that the TOML reader finds (F2, F3, F4).
//! Every case loads with `[HOME]`, and every text holds at most one such fault: of several,
//! it is not fixed which one is reported.

use std::error::Error;

use pero_config::{Config, ConfigError};

use crate::support::{HOME, env, file, file_fault, has_control, load};

#[test]
fn case_21_an_unknown_key_is_reported_with_its_place_and_its_name() {
    let main_file = file("# c\n\nsockt = \"/x\"\n");
    let error = Config::load(Some(main_file.path()), &env(&[HOME])).unwrap_err();

    let text = error.to_string();
    let start = format!(
        "the configuration file {} is not valid at line 3, column 1: unknown field `sockt`",
        main_file.text()
    );
    assert!(
        text.starts_with(&start),
        "{text:?} does not start with {start:?}"
    );
    assert!(error.source().is_none());

    let fault = file_fault::<Config>(Err(error));
    assert_eq!(fault.file, main_file.text());
    assert_eq!((fault.line, fault.column), (3, 1));
    assert!(
        fault.message.starts_with("unknown field `sockt`"),
        "the message is {:?}",
        fault.message
    );
}

#[test]
fn case_22_the_keys_of_later_waves_and_keys_in_another_spelling_are_unknown() {
    // The text, the key, the line and the column.
    let cases = [
        ("port = 8080\n", "port", 1, 1),
        ("max_steps = 2\ntls = \"/x\"\n", "tls", 2, 1),
        ("[tokens]\na = \"b\"\n", "tokens", 1, 2),
        ("heartbeat = \"http://x\"\n", "heartbeat", 1, 1),
        ("Socket = \"/x\"\n", "Socket", 1, 1),
        ("max-steps = 2\n", "max-steps", 1, 1),
        ("  \"log level\" = \"info\"\n", "log level", 1, 3),
    ];
    for (text, key, line, column) in cases {
        let fault = file_fault(load(text, &[HOME]));
        let start = format!("unknown field `{key}`");
        assert!(
            fault.message.starts_with(&start),
            "the text {text:?}: the message is {:?}",
            fault.message
        );
        assert_eq!(
            (fault.line, fault.column),
            (line, column),
            "the text {text:?}"
        );
    }
}

#[test]
fn case_23_a_value_of_the_wrong_toml_type_is_reported_at_the_value() {
    // The text and the column of the value, on line 1.
    let cases = [
        ("socket = 5\n", 10),
        ("path = [\"/a\"]\n", 8),
        ("max_steps = \"8\"\n", 13),
        ("max_steps = 8.0\n", 13),
        ("max_steps = true\n", 13),
        ("keep_logs = 30\n", 13),
        ("log_level = 1\n", 13),
        ("max_size_mb = \"1\"\n", 15),
        ("spaces_root = { a = 1 }\n", 15),
        ("keep_runs = 1979-05-27\n", 13),
    ];
    for (text, column) in cases {
        let fault = file_fault(load(text, &[HOME]));
        assert_eq!(
            (fault.line, fault.column),
            (1, column),
            "the text {text:?}: the message is {:?}",
            fault.message
        );
    }

    // A setting that is written as a table: only the variant is fixed, not the place.
    file_fault(load("[socket]\nx = 1\n", &[HOME]));
}

#[test]
fn case_24_a_text_that_is_not_a_toml_document_is_reported_with_its_line() {
    // The text and the line. The column is not checked.
    let cases = [
        ("spaces_root = \n", 1),
        ("socket = \"/a\"\nsocket = \"/b\"\n", 2),
        ("max_steps = 2\nsocket = /x\n", 2),
        ("max_steps = 2\n\n= 1\n", 3),
        // The string is not closed.
        ("max_steps = 2\nsocket = \"/x\n", 2),
        ("max_steps 2\n", 1),
    ];
    for (text, line) in cases {
        let fault = file_fault(load(text, &[HOME]));
        assert_eq!(
            fault.line, line,
            "the text {text:?}: the message is {:?}",
            fault.message
        );
    }
}

#[test]
fn case_25_the_message_of_a_fault_holds_no_control_character() {
    // The key is a TOML string with the two escapes written out: `"a\nb\u0000c" = 1`.
    let fault = file_fault(load("\"a\\nb\\u0000c\" = 1\n", &[HOME]));
    assert!(
        !has_control(&fault.message),
        "the message is {:?}",
        fault.message
    );
    assert!(
        fault.message.starts_with("unknown field `a b c`"),
        "the message is {:?}",
        fault.message
    );
}

#[test]
fn case_26_an_integer_that_does_not_fit_64_bits_is_refused() {
    match load("max_steps = 99999999999999999999\n", &[HOME]) {
        // Which of the two reports it is not fixed.
        Err(ConfigError::File { .. } | ConfigError::Value { .. }) => {}
        other => panic!("expected ConfigError::File or ConfigError::Value, got {other:?}"),
    }
}

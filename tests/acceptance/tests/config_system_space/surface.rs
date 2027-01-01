//! The surface: the cases 1 and 2 (specification, section 4, and the statements L1 and C9).

use std::error::Error;
use std::fmt::Debug;

use pero_config::{Config, Spaces, SystemCommandError, SystemSpaceError, SystemValues};
use pero_contracts::SpaceName;
use pero_contracts::state::CommandList;
use pero_contracts::workflow::{Hook, VarName};

use crate::support::{assert_one_plain_line, chain, space_name, var};

/// The derives of `SystemValues`.
fn is_a_value<T: Debug + Clone + Default + PartialEq + Eq>() {}

/// The derives of an error type, and what an error of a library crate is.
fn is_an_error<T: Debug + Clone + PartialEq + Eq + Error + Send + Sync + 'static>() {}

/// `Command` with this list, this place and this source.
fn command(list: CommandList, place: usize, source: SystemCommandError) -> SystemSpaceError {
    SystemSpaceError::Command {
        list,
        place,
        source,
    }
}

#[test]
fn case_01_the_crate_root_exports_the_call_the_values_and_the_two_error_types() {
    // The method, with the signature of section 4.
    let add_system: fn(
        &mut Spaces,
        &SpaceName,
        &Config,
        &SystemValues,
    ) -> Result<(), SystemSpaceError> = Spaces::add_system;
    let _ = add_system;

    is_a_value::<SystemValues>();
    is_an_error::<SystemSpaceError>();
    is_an_error::<SystemCommandError>();

    // The three public fields, each with its type.
    let vars: Vec<(String, String)> = Vec::new();
    let notify_failed: Vec<Hook> = Vec::new();
    let notify_recovered: Vec<Hook> = Vec::new();
    let built = SystemValues {
        vars,
        notify_failed,
        notify_recovered,
    };

    let default = SystemValues::default();
    assert!(default.vars.is_empty(), "{:?}", default.vars);
    assert!(
        default.notify_failed.is_empty(),
        "{:?}",
        default.notify_failed
    );
    assert!(
        default.notify_recovered.is_empty(),
        "{:?}",
        default.notify_recovered
    );
    assert_eq!(default, built);
}

#[test]
fn case_02_every_error_prints_the_text_of_the_specification() {
    let bad = match VarName::new("bad") {
        Err(error) => error,
        Ok(name) => panic!("VarName::new took the text \"bad\" as the name {name}"),
    };
    let not_valid_failed = "the default notification command at place 0 of the list \
                            notify_failed of the system space is not valid";

    // Each value with its text and with the text of its source, when it has one.
    let values: Vec<(SystemSpaceError, &str, Option<String>)> = vec![
        (
            SystemSpaceError::NotSystem {
                name: space_name("ops"),
            },
            "the built-in space has the name system, and not ops",
            None,
        ),
        (
            SystemSpaceError::AlreadyAdded,
            "the spaces already hold the built-in space system",
            None,
        ),
        (
            SystemSpaceError::UnknownTimeZone {
                value: "Mars/Olympus".to_owned(),
            },
            "the setting timezone names the time zone \"Mars/Olympus\", which is not in the \
             time zone database of the system",
            None,
        ),
        (
            SystemSpaceError::VarKey {
                place: 1,
                source: bad.clone(),
            },
            "the key of the variable at place 1 of the system space is not a variable name",
            Some(bad.to_string()),
        ),
        (
            SystemSpaceError::VarTwice {
                key: var("A"),
                first: 0,
                place: 2,
            },
            "the variable A of the system space is given twice, at the places 0 and 2",
            None,
        ),
        (
            SystemSpaceError::VarValue {
                key: var("B"),
                place: 1,
                value: "x\ty".to_owned(),
            },
            "the value \"x\\ty\" of the variable B of the system space, at place 1, holds a \
             control character",
            None,
        ),
        (
            command(CommandList::NotifyFailed, 0, SystemCommandError::EmptyRun),
            not_valid_failed,
            Some("the command is empty".to_owned()),
        ),
        (
            command(
                CommandList::NotifyFailed,
                0,
                SystemCommandError::EmptyWorkdir,
            ),
            not_valid_failed,
            Some("the working directory is empty".to_owned()),
        ),
        (
            command(
                CommandList::NotifyFailed,
                0,
                SystemCommandError::WorkdirControlCharacter {
                    value: "a\nb".to_owned(),
                },
            ),
            not_valid_failed,
            Some("the working directory \"a\\nb\" holds a control character".to_owned()),
        ),
        (
            command(CommandList::NotifyFailed, 0, SystemCommandError::NoTimeout),
            not_valid_failed,
            Some("the command has no timeout".to_owned()),
        ),
        (
            command(
                CommandList::NotifyFailed,
                0,
                SystemCommandError::ZeroTimeout,
            ),
            not_valid_failed,
            Some("the timeout is zero".to_owned()),
        ),
        (
            command(
                CommandList::NotifyRecovered,
                3,
                SystemCommandError::NoTimeout,
            ),
            "the default notification command at place 3 of the list notify_recovered of the \
             system space is not valid",
            Some("the command has no timeout".to_owned()),
        ),
    ];

    for (error, text, source) in &values {
        assert_eq!(&error.to_string(), text, "{error:?}");
        assert_one_plain_line(&error.to_string());

        // The chain: the text alone, or the text, a colon, a space and the text of the
        // source.
        let expected = match source {
            Some(source) => format!("{text}: {source}"),
            None => (*text).to_owned(),
        };
        assert_eq!(chain(error), expected, "{error:?}");
        assert_one_plain_line(&chain(error));
    }

    // The five refusals of a command, as texts of their own.
    let sources: [(SystemCommandError, &str); 5] = [
        (SystemCommandError::EmptyRun, "the command is empty"),
        (
            SystemCommandError::EmptyWorkdir,
            "the working directory is empty",
        ),
        (
            SystemCommandError::WorkdirControlCharacter {
                value: "a\nb".to_owned(),
            },
            "the working directory \"a\\nb\" holds a control character",
        ),
        (SystemCommandError::NoTimeout, "the command has no timeout"),
        (SystemCommandError::ZeroTimeout, "the timeout is zero"),
    ];
    for (error, text) in &sources {
        assert_eq!(&error.to_string(), text, "{error:?}");
        assert_eq!(&chain(error), text, "{error:?}");
        assert_one_plain_line(&error.to_string());
    }

    // The chain of the `VarKey` value goes on with the text of the error of
    // `VarName::new("bad")`.
    let chain_of_the_key = chain(&values[3].0);
    assert!(
        chain_of_the_key.starts_with(
            "the key of the variable at place 1 of the system space is not a variable name: "
        ),
        "{chain_of_the_key:?}"
    );
    assert!(
        chain_of_the_key.ends_with(&bad.to_string()),
        "{chain_of_the_key:?}"
    );
}

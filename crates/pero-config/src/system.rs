//! The built-in system space: what the daemon gives it, the checks of those values and why
//! an addition is refused. The addition itself is `Spaces::add_system`.
//!
//! Nothing here reads a file, the environment or a clock: every function works on its
//! arguments alone.

use std::collections::BTreeMap;

use pero_contracts::SpaceName;
use pero_contracts::state::CommandList;
use pero_contracts::workflow::{EnvNameError, Hook, VarName};

/// What the daemon gives the built-in system space.
///
/// `SystemValues::default()` is no variable and no default notification command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemValues {
    /// The variables: the key of each, without `PERO_VAR_`, and its value.
    pub vars: Vec<(String, String)>,
    /// The default notification commands for a failure, in their order.
    pub notify_failed: Vec<Hook>,
    /// The default notification commands for a recovery, in their order.
    pub notify_recovered: Vec<Hook>,
}

/// Why the system space is not added. A place is counted from 0.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SystemSpaceError {
    /// The name is not `system`.
    #[error("the built-in space has the name system, and not {name}")]
    NotSystem {
        /// The name that was passed.
        name: SpaceName,
    },
    /// The spaces hold the system space already.
    #[error("the spaces already hold the built-in space system")]
    AlreadyAdded,
    /// The time zone of the configuration does not exist.
    #[error(
        "the setting timezone names the time zone {value:?}, which is not in the time zone database of the system"
    )]
    UnknownTimeZone {
        /// The whole value.
        value: String,
    },
    /// A key is no variable name.
    #[error("the key of the variable at place {place} of the system space is not a variable name")]
    VarKey {
        /// The place of the pair.
        place: usize,
        /// Why the key is no variable name: the error of `VarName::new`.
        #[source]
        source: EnvNameError,
    },
    /// A key comes a second time.
    #[error(
        "the variable {key} of the system space is given twice, at the places {first} and {place}"
    )]
    VarTwice {
        /// The key.
        key: VarName,
        /// The place of the first pair with the key.
        first: usize,
        /// The place of the pair that repeats it.
        place: usize,
    },
    /// A value holds a control character.
    #[error(
        "the value {value:?} of the variable {key} of the system space, at place {place}, holds a control character"
    )]
    VarValue {
        /// The key.
        key: VarName,
        /// The place of the pair.
        place: usize,
        /// The whole value.
        value: String,
    },
    /// A default notification command has not the form of one.
    #[error(
        "the default notification command at place {place} of the list {list} of the system space is not valid"
    )]
    Command {
        /// The list: `CommandList::NotifyFailed` or `CommandList::NotifyRecovered`.
        list: CommandList,
        /// The place of the command in its list.
        place: usize,
        /// Why the command is refused.
        #[source]
        source: SystemCommandError,
    },
}

/// Why a default notification command of the system space is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SystemCommandError {
    /// `run` is the empty text.
    #[error("the command is empty")]
    EmptyRun,
    /// `workdir` is the empty text.
    #[error("the working directory is empty")]
    EmptyWorkdir,
    /// `workdir` holds a control character.
    #[error("the working directory {value:?} holds a control character")]
    WorkdirControlCharacter {
        /// The whole value.
        value: String,
    },
    /// `timeout` is absent.
    #[error("the command has no timeout")]
    NoTimeout,
    /// `timeout` is a duration of zero.
    #[error("the timeout is zero")]
    ZeroTimeout,
}

/// The variables of the system space from the pairs that the daemon passes.
///
/// The pairs are checked in their order, and each in this order: the key is a variable name;
/// no earlier pair has the key; the value holds no control character. The empty text is a
/// value.
pub(crate) fn vars(
    pairs: &[(String, String)],
) -> Result<BTreeMap<VarName, String>, SystemSpaceError> {
    // The place of the first pair of every key, beside the values, for the refusal of a
    // repeated key.
    let mut places: BTreeMap<VarName, usize> = BTreeMap::new();
    let mut vars = BTreeMap::new();
    for (place, (key, value)) in pairs.iter().enumerate() {
        let key = VarName::new(key.as_str())
            .map_err(|source| SystemSpaceError::VarKey { place, source })?;
        if let Some(first) = places.get(&key) {
            return Err(SystemSpaceError::VarTwice {
                key,
                first: *first,
                place,
            });
        }
        if value.chars().any(char::is_control) {
            return Err(SystemSpaceError::VarValue {
                key,
                place,
                value: value.clone(),
            });
        }
        places.insert(key.clone(), place);
        vars.insert(key, value.clone());
    }
    Ok(vars)
}

/// Checks the commands of one list in their order, each for the form that a command of the
/// configuration has. The place of a refused command is its place in this list.
pub(crate) fn check_commands(list: CommandList, commands: &[Hook]) -> Result<(), SystemSpaceError> {
    for (place, command) in commands.iter().enumerate() {
        check_command(command).map_err(|source| SystemSpaceError::Command {
            list,
            place,
            source,
        })?;
    }
    Ok(())
}

/// The first fault of a command, in the order `run`, `workdir`, `timeout`. Nothing else of a
/// command is looked at: not what `run` holds, not where `workdir` points and not the
/// secrets that it names.
fn check_command(command: &Hook) -> Result<(), SystemCommandError> {
    if command.run.is_empty() {
        return Err(SystemCommandError::EmptyRun);
    }
    if let Some(workdir) = &command.workdir {
        if workdir.is_empty() {
            return Err(SystemCommandError::EmptyWorkdir);
        }
        if workdir.chars().any(char::is_control) {
            return Err(SystemCommandError::WorkdirControlCharacter {
                value: workdir.clone(),
            });
        }
    }
    match command.timeout {
        None => Err(SystemCommandError::NoTimeout),
        Some(timeout) if timeout.is_zero() => Err(SystemCommandError::ZeroTimeout),
        Some(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use pero_contracts::Duration;
    use pero_contracts::workflow::SecretName;

    use super::*;

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    fn name(text: &str) -> VarName {
        VarName::new(text).unwrap()
    }

    fn hook(run: &str) -> Hook {
        Hook {
            workdir: None,
            run: run.to_owned(),
            timeout: Some(Duration::from_secs(60)),
            secrets: Vec::new(),
        }
    }

    /// The message of an error and of every source behind it.
    fn chain(error: &dyn Error) -> String {
        let mut text = error.to_string();
        let mut source = error.source();
        while let Some(cause) = source {
            text.push_str(": ");
            text.push_str(&cause.to_string());
            source = cause.source();
        }
        text
    }

    #[test]
    fn the_default_values_are_empty() {
        let values = SystemValues::default();
        assert!(values.vars.is_empty());
        assert!(values.notify_failed.is_empty());
        assert!(values.notify_recovered.is_empty());
    }

    #[test]
    fn the_pairs_become_one_entry_each_whatever_their_order() {
        let forward = pairs(&[("A", ""), ("B", " x $y 'z' "), ("C_1", "ü→/a b")]);
        let mut backward = forward.clone();
        backward.reverse();
        let expected = BTreeMap::from([
            (name("A"), String::new()),
            (name("B"), " x $y 'z' ".to_owned()),
            (name("C_1"), "ü→/a b".to_owned()),
        ]);
        assert_eq!(vars(&forward), Ok(expected.clone()));
        assert_eq!(vars(&backward), Ok(expected));
        assert_eq!(vars(&[]), Ok(BTreeMap::new()));
    }

    #[test]
    fn a_pair_is_checked_for_its_key_then_for_a_repeat_then_for_its_value() {
        // The key first: a refused key with a refused value.
        assert_eq!(
            vars(&pairs(&[("OK", "1"), ("bad", "a\nb")])),
            Err(SystemSpaceError::VarKey {
                place: 1,
                source: VarName::new("bad").unwrap_err(),
            })
        );
        // The repeat in front of the value.
        assert_eq!(
            vars(&pairs(&[("A", "1"), ("B", "2"), ("A", "a\nb")])),
            Err(SystemSpaceError::VarTwice {
                key: name("A"),
                first: 0,
                place: 2,
            })
        );
        // Equal values are a repeat too, and the second pair is the one reported.
        assert_eq!(
            vars(&pairs(&[("A", "1"), ("A", "1"), ("A", "1")])),
            Err(SystemSpaceError::VarTwice {
                key: name("A"),
                first: 0,
                place: 1,
            })
        );
        // The pairs in their order: a value in front of a later key.
        assert_eq!(
            vars(&pairs(&[("A", "x\ty"), ("bad", "")])),
            Err(SystemSpaceError::VarValue {
                key: name("A"),
                place: 0,
                value: "x\ty".to_owned(),
            })
        );
    }

    #[test]
    fn every_control_character_of_a_value_is_refused() {
        for value in ["a\tb", "a\nb", "\r", "\u{0}", "\u{7f}", "\u{85}"] {
            assert_eq!(
                vars(&pairs(&[("A", "1"), ("B", value)])),
                Err(SystemSpaceError::VarValue {
                    key: name("B"),
                    place: 1,
                    value: value.to_owned(),
                }),
                "{value:?}"
            );
        }
        assert!(vars(&pairs(&[("A", ""), ("B", " "), ("C", "ü")])).is_ok());
    }

    // Test case 39.
    #[test]
    fn a_thousand_pairs_pass_and_one_more_that_repeats_the_first_key_is_refused() {
        let mut many: Vec<(String, String)> = (0..1000)
            .map(|number| (format!("K{number}"), number.to_string()))
            .collect();
        let passed = vars(&many).unwrap();
        assert_eq!(passed.len(), 1000);
        assert_eq!(passed.get(&name("K999")).map(String::as_str), Some("999"));

        many.push(("K0".to_owned(), "again".to_owned()));
        assert_eq!(
            vars(&many),
            Err(SystemSpaceError::VarTwice {
                key: name("K0"),
                first: 0,
                place: 1000,
            })
        );
    }

    #[test]
    fn a_command_is_checked_for_run_then_workdir_then_timeout() {
        let with = |run: &str, workdir: Option<&str>, timeout: Option<u64>| Hook {
            workdir: workdir.map(str::to_owned),
            run: run.to_owned(),
            timeout: timeout.map(Duration::from_secs),
            secrets: Vec::new(),
        };
        for (command, expected) in [
            (with("", Some(""), None), SystemCommandError::EmptyRun),
            (with("x", Some(""), None), SystemCommandError::EmptyWorkdir),
            (
                with("x", Some("a\nb"), Some(0)),
                SystemCommandError::WorkdirControlCharacter {
                    value: "a\nb".to_owned(),
                },
            ),
            (with("x", Some("w"), None), SystemCommandError::NoTimeout),
            (with("x", None, Some(0)), SystemCommandError::ZeroTimeout),
        ] {
            assert_eq!(check_command(&command), Err(expected), "{command:?}");
        }
    }

    #[test]
    fn nothing_else_of_a_command_is_looked_at() {
        let secret = |text: &str| SecretName::new(text).unwrap();
        let commands = [
            hook("a\n\tb"),
            Hook {
                workdir: Some("./x y".to_owned()),
                ..hook("x")
            },
            Hook {
                workdir: Some("/abs".to_owned()),
                ..hook("x")
            },
            Hook {
                secrets: vec![secret("B_TOKEN"), secret("A_TOKEN"), secret("B_TOKEN")],
                ..hook("x")
            },
            Hook {
                timeout: Some(Duration::from_secs(1)),
                ..hook("x")
            },
        ];
        assert_eq!(check_commands(CommandList::NotifyFailed, &commands), Ok(()));
        assert_eq!(check_commands(CommandList::NotifyRecovered, &[]), Ok(()));
    }

    #[test]
    fn a_refused_command_is_named_by_its_list_and_its_place_in_that_list() {
        let faulty = Hook {
            timeout: None,
            ..hook("x")
        };
        let commands = [hook("ok"), faulty, hook("")];
        for list in [CommandList::NotifyFailed, CommandList::NotifyRecovered] {
            assert_eq!(
                check_commands(list, &commands),
                Err(SystemSpaceError::Command {
                    list,
                    place: 1,
                    source: SystemCommandError::NoTimeout,
                })
            );
        }
    }

    #[test]
    fn the_chain_of_a_refusal_is_one_line_in_the_words_of_the_specification() {
        let twice = vars(&pairs(&[("A", "1"), ("B", "2"), ("A", "3")])).unwrap_err();
        assert_eq!(
            chain(&twice),
            "the variable A of the system space is given twice, at the places 0 and 2"
        );
        let value = vars(&pairs(&[("A", "1"), ("B", "x\ty")])).unwrap_err();
        assert_eq!(
            chain(&value),
            "the value \"x\\ty\" of the variable B of the system space, at place 1, holds a control character"
        );
        let command = check_commands(
            CommandList::NotifyFailed,
            &[Hook {
                timeout: None,
                ..hook("x")
            }],
        )
        .unwrap_err();
        assert_eq!(
            chain(&command),
            "the default notification command at place 0 of the list notify_failed of the system space is not valid: the command has no timeout"
        );
        let workdir = check_commands(
            CommandList::NotifyRecovered,
            &[Hook {
                workdir: Some("a\nb".to_owned()),
                ..hook("x")
            }],
        )
        .unwrap_err();
        assert_eq!(
            chain(&workdir),
            "the default notification command at place 0 of the list notify_recovered of the system space is not valid: the working directory \"a\\nb\" holds a control character"
        );
        let key = vars(&pairs(&[("OK", "1"), ("A\nB", "v")])).unwrap_err();
        let text = chain(&key);
        assert!(
            text.starts_with(
                "the key of the variable at place 1 of the system space is not a variable name: "
            ),
            "{text}"
        );
        assert!(!text.chars().any(char::is_control), "{text:?}");
    }

    // Test case 40.
    #[test]
    fn no_text_makes_a_check_panic() {
        let long = "A".repeat(10_000);
        let texts = [
            "",
            " ",
            "A",
            "a",
            "1A",
            "A-B",
            "ü→",
            "a\nb",
            "\u{0}",
            "\u{7f}",
            "\u{85}",
            "\u{feff}",
            "\u{202e}x",
            "./w",
            "/abs",
            "$HOME \"q\" 'r' \\ *",
            long.as_str(),
        ];
        let mut passed = 0;
        let mut refused = 0;
        for key in texts {
            for value in texts {
                let result = vars(&pairs(&[(key, value), ("Z", "1"), (key, value)]));
                match &result {
                    Ok(_) => passed += 1,
                    Err(error) => {
                        refused += 1;
                        let text = chain(error);
                        assert!(!text.chars().any(char::is_control), "{text:?}");
                    }
                }
                let single = vars(&pairs(&[(key, value)]));
                assert_eq!(
                    single.is_ok(),
                    VarName::new(key).is_ok() && !value.chars().any(char::is_control),
                    "{key:?} {value:?}"
                );
            }
        }
        // Every call with a valid key repeats it, so none of the first kind passes.
        assert_eq!(passed, 0);
        assert_eq!(refused, texts.len() * texts.len());

        for run in texts {
            for workdir in texts {
                for timeout in [None, Some(0), Some(1)] {
                    let command = Hook {
                        workdir: Some(workdir.to_owned()),
                        run: run.to_owned(),
                        timeout: timeout.map(Duration::from_secs),
                        secrets: Vec::new(),
                    };
                    let expected = !run.is_empty()
                        && !workdir.is_empty()
                        && !workdir.chars().any(char::is_control)
                        && timeout == Some(1);
                    let result = check_commands(CommandList::NotifyFailed, &[command]);
                    assert_eq!(result.is_ok(), expected, "{run:?} {workdir:?} {timeout:?}");
                    if let Err(error) = result {
                        let text = chain(&error);
                        assert!(!text.chars().any(char::is_control), "{text:?}");
                    }
                }
            }
        }
    }
}

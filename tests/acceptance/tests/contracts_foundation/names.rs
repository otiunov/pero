//! Cases 10 to 19: workflow names, step ids and space names (specification, N1 to N4,
//! G1 to G3 and G5).
//!
//! Cases 10 to 13 and 15 to 18 run once for each of the three types, in a module of
//! their own. Case 17 names `StepId` only; it runs for all three because G3 asks every
//! name type to work as a map key.

use pero_contracts::{NameError, StepId, check_name};

macro_rules! name_cases {
    ($module:ident, $name:ident, $what:literal) => {
        mod $module {
            use std::borrow::Borrow;
            use std::collections::BTreeMap;

            use pero_contracts::{NameError, $name};
            use schemars::JsonSchema;

            use crate::support::{json_error, keywords, schema_root};

            const WHAT: &str = $what;

            fn name(value: &str) -> $name {
                $name::new(value).unwrap()
            }

            #[test]
            fn case_10_accepts_valid_names_and_keeps_the_text() {
                let longest = "a".repeat(64);
                let inputs = [
                    "portal-export",
                    "a",
                    "0",
                    "a_b-c",
                    "9lives",
                    "system",
                    &longest,
                ];

                for input in inputs {
                    let made = $name::new(input);
                    assert_eq!(made.as_ref().map($name::as_str), Ok(input));
                    assert_eq!(input.parse::<$name>(), made);
                }
                assert_eq!($name::new(longest.clone()).unwrap().as_str(), longest);
            }

            #[test]
            fn case_11_rejects_the_empty_name() {
                let expected = Err(NameError::Empty { what: WHAT });

                assert_eq!($name::new(""), expected);
                assert_eq!("".parse::<$name>(), expected);
            }

            #[test]
            fn case_12_counts_the_length_in_characters_and_checks_it_first() {
                for input in ["a".repeat(65), "A".repeat(65), "é".repeat(65)] {
                    let expected = Err(NameError::TooLong {
                        what: WHAT,
                        value: input.clone(),
                    });
                    assert_eq!($name::new(input.as_str()), expected);
                    assert_eq!(input.parse::<$name>(), expected);
                }

                // 66 bytes, but 33 characters: not too long.
                let input = "é".repeat(33);
                let expected = Err(NameError::InvalidCharacter {
                    what: WHAT,
                    value: input.clone(),
                    character: 'é',
                    position: 0,
                });
                assert_eq!($name::new(input.as_str()), expected);
                assert_eq!(input.parse::<$name>(), expected);
            }

            #[test]
            fn case_13_reports_the_first_character_that_breaks_the_rule() {
                let cases = [
                    ("Fetch", 'F', 0),
                    ("-a", '-', 0),
                    ("_a", '_', 0),
                    ("a.b", '.', 1),
                    ("a b", ' ', 1),
                    ("a/b", '/', 1),
                    ("abé", 'é', 2),
                    ("portal export", ' ', 6),
                    ("..", '.', 0),
                    ("a\n", '\n', 1),
                ];

                for (input, character, position) in cases {
                    let expected = Err(NameError::InvalidCharacter {
                        what: WHAT,
                        value: input.to_string(),
                        character,
                        position,
                    });
                    assert_eq!($name::new(input), expected);
                    assert_eq!(input.parse::<$name>(), expected);
                }
            }

            #[test]
            fn case_15_gives_its_text_back_and_orders_as_text() {
                let n = name("portal-export");

                assert_eq!(n.to_string(), "portal-export");
                assert_eq!("portal-export".parse::<$name>(), Ok(n.clone()));
                let as_ref: &str = n.as_ref();
                assert_eq!(as_ref, "portal-export");
                let borrowed: &str = n.borrow();
                assert_eq!(borrowed, "portal-export");
                assert_eq!(n.as_str(), "portal-export");
                assert_eq!(n.clone().into_string(), "portal-export");

                assert!(name("a") < name("b"));
                assert!(name("a") < name("a-"));
                assert_eq!(name("a"), name("a"));
            }

            #[test]
            fn case_16_json_writes_and_reads_one_checked_string() {
                let n = name("portal-export");

                assert_eq!(serde_json::to_string(&n).unwrap(), "\"portal-export\"");
                assert_eq!(
                    serde_json::from_str::<$name>("\"portal-export\"").unwrap(),
                    n
                );

                let message = json_error::<$name>("\"Bad\"");
                let expected = NameError::InvalidCharacter {
                    what: WHAT,
                    value: "Bad".to_string(),
                    character: 'B',
                    position: 0,
                }
                .to_string();
                assert!(message.contains(&expected), "{message}");

                for json in ["5", "true", "null", "[]", "{}"] {
                    assert!(
                        serde_json::from_str::<$name>(json).is_err(),
                        "{json} must not be read as a {WHAT}"
                    );
                }
            }

            #[test]
            fn case_17_works_as_a_map_key_in_json_and_yaml() {
                let mut map = BTreeMap::new();
                map.insert(name("fetch"), 1_u8);
                map.insert(name("decide"), 2_u8);

                let json = serde_json::to_string(&map).unwrap();
                assert_eq!(json, r#"{"decide":2,"fetch":1}"#);

                let read: BTreeMap<$name, u8> = serde_json::from_str(&json).unwrap();
                assert_eq!(read, map);
                assert_eq!(read.get("fetch"), Some(&1));

                assert!(serde_json::from_str::<BTreeMap<$name, u8>>(r#"{"Fetch":1}"#).is_err());

                let from_yaml: BTreeMap<$name, u8> =
                    serde_saphyr::from_str("fetch: 1\ndecide: 2\n").unwrap();
                assert_eq!(from_yaml, map);
            }

            #[test]
            fn case_18_the_schema_is_a_string_with_the_name_pattern() {
                let root = schema_root::<$name>();

                assert_eq!(keywords(&root), ["pattern", "title", "type"]);
                assert_eq!(root["type"], "string");
                assert_eq!(root["pattern"], "^[a-z0-9][a-z0-9_-]{0,63}$");
                assert_eq!(root["title"], stringify!($name));

                assert!($name::inline_schema());
            }
        }
    };
}

name_cases!(workflow_name, WorkflowName, "workflow name");
name_cases!(step_id, StepId, "step id");
name_cases!(space_name, SpaceName, "space name");

#[test]
fn case_14_check_name_uses_the_kind_of_name_it_is_given() {
    assert_eq!(
        check_name("pool name", ""),
        Err(NameError::Empty { what: "pool name" })
    );
    assert_eq!(check_name("pool name", "browsers"), Ok(()));
    assert_eq!(
        check_name("pool name", "Browsers"),
        Err(NameError::InvalidCharacter {
            what: "pool name",
            value: "Browsers".to_string(),
            character: 'B',
            position: 0,
        })
    );
}

#[test]
fn case_19_the_message_names_the_value_the_character_and_the_rule() {
    assert_eq!(
        StepId::new("Fetch").unwrap_err().to_string(),
        "the step id \"Fetch\" has the character 'F' at position 0: a name is made of \
         a to z, 0 to 9, '-' and '_', and starts with a letter or a digit"
    );
}

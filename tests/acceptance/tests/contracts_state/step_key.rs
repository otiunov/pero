//! Cases 34 to 43: the step key (specification, K1 to K8 and P1).

use std::collections::{BTreeMap, HashSet};

use pero_contracts::state::{CommandList, StepKey, StepKeyError};
use pero_contracts::{NameError, StepId};

use crate::examples::step_id;
use crate::support::rejected;

/// The texts of case 34: each is a step id.
fn step_texts() -> Vec<String> {
    vec![
        "fetch".to_string(),
        "a".to_string(),
        "0".to_string(),
        "on_failure".to_string(),
        "always".to_string(),
        "notify_failed".to_string(),
        "a".repeat(64),
    ]
}

/// The texts of case 35 with the list and the position each names.
const ENTRIES: [(&str, CommandList, u32); 7] = [
    ("on_success.0", CommandList::OnSuccess, 0),
    ("on_failure.0", CommandList::OnFailure, 0),
    ("always.7", CommandList::Always, 7),
    ("notify_failed.1", CommandList::NotifyFailed, 1),
    ("notify_recovered.12", CommandList::NotifyRecovered, 12),
    (
        "on_failure.1000000000",
        CommandList::OnFailure,
        1_000_000_000,
    ),
    ("always.4294967295", CommandList::Always, 4_294_967_295),
];

/// The first text of case 38.
const FETCH_MESSAGE: &str = "the step id \"Fetch\" has the character 'F' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit";

/// The second text of case 38.
const MALFORMED_MESSAGE: &str = "step key \"on_failure.x\" is malformed: expected a step id, or one of on_success, on_failure, always, notify_failed and notify_recovered followed by a dot and a position, such as on_failure.0";

fn key(text: &str) -> StepKey {
    match text.parse::<StepKey>() {
        Ok(key) => key,
        Err(error) => panic!("{text:?} is not a step key: {error}"),
    }
}

/// The ten keys of case 40, in the order that K6 gives them.
const SORTED: [&str; 10] = [
    "alpha",
    "always",
    "on_failure",
    "zeta",
    "on_success.1",
    "on_failure.2",
    "on_failure.10",
    "always.0",
    "notify_failed.0",
    "notify_recovered.0",
];

#[test]
fn case_34_a_text_without_a_dot_is_a_step() {
    for input in step_texts() {
        let parsed = input.parse::<StepKey>();
        match &parsed {
            Ok(StepKey::Step(id)) => assert_eq!(id.as_str(), input),
            other => panic!("{input:?} gave {other:?}, expected a step"),
        }

        let key = key(&input);
        assert_eq!(key.to_string(), input);
        assert_eq!(key.as_step().map(StepId::as_str), Some(input.as_str()));
    }
}

#[test]
fn case_35_a_list_a_dot_and_a_position_is_an_entry() {
    for (input, list, index) in ENTRIES {
        let parsed = input.parse::<StepKey>();
        assert_eq!(parsed, Ok(StepKey::Entry { list, index }), "{input}");

        let key = key(input);
        assert_eq!(key.to_string(), input);
        assert_eq!(key.as_step(), None);
    }
}

#[test]
fn case_36_a_text_without_a_dot_that_is_no_step_id_gives_the_name_error() {
    assert_eq!(
        "".parse::<StepKey>(),
        Err(StepKeyError::Step(NameError::Empty { what: "step id" }))
    );
    assert_eq!(
        "Fetch".parse::<StepKey>(),
        Err(StepKeyError::Step(NameError::InvalidCharacter {
            what: "step id",
            value: "Fetch".to_string(),
            character: 'F',
            position: 0,
        }))
    );

    let too_long = "a".repeat(65);
    assert_eq!(
        too_long.parse::<StepKey>(),
        Err(StepKeyError::Step(NameError::TooLong {
            what: "step id",
            value: too_long.clone(),
        }))
    );

    assert_eq!(
        "a b".parse::<StepKey>(),
        Err(StepKeyError::Step(NameError::InvalidCharacter {
            what: "step id",
            value: "a b".to_string(),
            character: ' ',
            position: 1,
        }))
    );
    assert_eq!(
        "-a".parse::<StepKey>(),
        Err(StepKeyError::Step(NameError::InvalidCharacter {
            what: "step id",
            value: "-a".to_string(),
            character: '-',
            position: 0,
        }))
    );
}

#[test]
fn case_37_a_text_with_a_dot_that_is_no_entry_is_malformed() {
    let inputs = [
        "on_failure.",
        "on_failure.01",
        "on_failure.00",
        "on_failure.4294967296",
        "always.9999999999",
        "always.0000000001",
        "on_failure.-1",
        "on_failure.+1",
        "on_failure.x",
        "on_failure.1.2",
        "on_failure. 1",
        "on_failure.0 ",
        "fetch.0",
        ".0",
        "a.b",
        "ON_FAILURE.0",
        "notify.failed.0",
        // A full-width digit one, U+FF11.
        "on_failure.\u{FF11}",
    ];

    for input in inputs {
        assert_eq!(
            input.parse::<StepKey>(),
            Err(StepKeyError::Malformed {
                value: input.to_string()
            }),
            "{input:?}"
        );
    }
}

#[test]
fn case_38_the_errors_print_as_the_specification_says() {
    let not_a_step_id = "Fetch".parse::<StepKey>().unwrap_err();
    assert_eq!(not_a_step_id.to_string(), FETCH_MESSAGE);

    let malformed = "on_failure.x".parse::<StepKey>().unwrap_err();
    assert_eq!(malformed.to_string(), MALFORMED_MESSAGE);
}

#[test]
fn case_39_a_key_converts_from_a_step_id_and_parses_back_from_its_text() {
    let id = step_id("fetch");
    let converted = StepKey::from(id.clone());
    let built = StepKey::Step(id);
    let parsed = key("fetch");

    assert_eq!(converted, built);
    assert_eq!(converted, parsed);

    let set: HashSet<StepKey> = [converted, built, parsed].into_iter().collect();
    assert_eq!(set.len(), 1);

    for input in step_texts() {
        let original = key(&input);
        assert_eq!(original.to_string().parse::<StepKey>(), Ok(original));
    }
    for (input, _, _) in ENTRIES {
        let original = key(input);
        assert_eq!(original.to_string().parse::<StepKey>(), Ok(original));
    }
}

#[test]
fn case_40_steps_order_before_entries_and_entries_by_list_and_position() {
    let mut keys: Vec<StepKey> = [
        "notify_recovered.0",
        "on_failure.10",
        "on_failure.2",
        "zeta",
        "always.0",
        "alpha",
        "on_success.1",
        "notify_failed.0",
        "always",
        "on_failure",
    ]
    .into_iter()
    .map(key)
    .collect();

    keys.sort();

    let sorted: Vec<String> = keys.iter().map(StepKey::to_string).collect();
    assert_eq!(sorted, SORTED);
}

#[test]
fn case_41_json_writes_and_reads_one_checked_string() {
    assert_eq!(serde_json::to_string(&key("fetch")).unwrap(), "\"fetch\"");
    assert_eq!(
        serde_json::to_string(&key("on_failure.0")).unwrap(),
        "\"on_failure.0\""
    );

    assert_eq!(
        serde_json::from_str::<StepKey>("\"fetch\"").unwrap(),
        StepKey::Step(step_id("fetch"))
    );
    assert_eq!(
        serde_json::from_str::<StepKey>("\"on_failure.0\"").unwrap(),
        StepKey::Entry {
            list: CommandList::OnFailure,
            index: 0
        }
    );

    let message = serde_json::from_str::<StepKey>("\"Fetch\"")
        .unwrap_err()
        .to_string();
    assert!(message.contains(FETCH_MESSAGE), "{message}");

    let message = serde_json::from_str::<StepKey>("\"on_failure.x\"")
        .unwrap_err()
        .to_string();
    assert!(message.contains(MALFORMED_MESSAGE), "{message}");

    for json in ["5", "true", "null", r#"["fetch"]"#, r#"{"fetch":1}"#] {
        rejected::<StepKey>(json);
    }
}

#[test]
fn case_42_a_key_works_as_a_map_key_in_the_order_of_the_keys() {
    let mut map: BTreeMap<StepKey, u8> = BTreeMap::new();
    for (value, text) in (0_u8..).zip(SORTED) {
        map.insert(key(text), value);
    }

    let json = serde_json::to_string(&map).unwrap();
    assert_eq!(
        json,
        r#"{"alpha":0,"always":1,"on_failure":2,"zeta":3,"on_success.1":4,"on_failure.2":5,"on_failure.10":6,"always.0":7,"notify_failed.0":8,"notify_recovered.0":9}"#
    );

    let read: BTreeMap<StepKey, u8> = serde_json::from_str(&json).unwrap();
    assert_eq!(read, map);

    rejected::<BTreeMap<StepKey, u8>>(r#"{"Fetch":1}"#);
    rejected::<BTreeMap<StepKey, u8>>(r#"{"on_failure.01":1}"#);
}

#[test]
fn case_43_parsing_hostile_text_returns_an_error_and_does_not_panic() {
    let inputs = [
        "\0".to_string(),
        "a".repeat(10_000),
        "é.0".to_string(),
        "on_failure.é".to_string(),
        format!("on_failure.{}", "9".repeat(10_000)),
        "....".to_string(),
        "on_failure.0.".to_string(),
        ".on_failure.0".to_string(),
        "always.".to_string(),
        "𝟙.𝟘".to_string(),
    ];

    for input in &inputs {
        assert!(input.parse::<StepKey>().is_err(), "StepKey from {input:?}");
    }
}

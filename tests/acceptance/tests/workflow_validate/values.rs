//! Test cases, section 12: the texts of values that are built by hand (cases 140 to 150).

use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::{ParamType, ParamValue};
use pero_workflow::{TextField, ValidationError};

use crate::support::{
    NO_STEPS, NOC, TMF, ZD, bp, br, check_fault, cn, cy, dc, dn, ds, dup_id, dv, entry, id, key,
    nc, nch, nd, nt, nul, param, secret, sn, tmc, tms, un, var, wt, zt,
};

/// A value, its `Display` text and its key.
pub type Value = (ValidationError, String, Option<StepKey>);

/// A value without a key.
fn plain(value: ValidationError, text: impl Into<String>) -> Value {
    (value, text.into(), None)
}

/// A value with a key.
fn keyed(value: ValidationError, text: impl Into<String>, key: StepKey) -> Value {
    (value, text.into(), Some(key))
}

/// The value of case 140.
pub fn values_140() -> Vec<Value> {
    vec![plain(
        ValidationError::DuplicateVar { name: var("A") },
        dv("A"),
    )]
}

/// The values of case 141.
pub fn values_141() -> Vec<Value> {
    vec![
        plain(
            ValidationError::ChoicesNotAllowed {
                param: param("p"),
                kind: ParamType::Bool,
            },
            cn("bool"),
        ),
        plain(ValidationError::NoChoices { param: param("p") }, NOC),
    ]
}

/// The values of case 142. `\0` is a NUL in the value and the two characters `\` and `0` in
/// the text.
pub fn values_142() -> Vec<Value> {
    vec![
        plain(
            ValidationError::NulInChoice {
                param: param("p"),
                choice: "b\0c".to_string(),
            },
            nch(r#""b\0c""#),
        ),
        plain(
            ValidationError::DuplicateChoice {
                param: param("p"),
                choice: "eu".to_string(),
            },
            dc(r#""eu""#),
        ),
        plain(
            ValidationError::NulInDefault {
                param: param("p"),
                default: "a\0".to_string(),
            },
            nd(r#""a\0""#),
        ),
        plain(
            ValidationError::DefaultNotAChoice {
                param: param("p"),
                default: "us".to_string(),
            },
            nc(r#""us""#),
        ),
    ]
}

/// The values of case 143.
pub fn values_143() -> Vec<Value> {
    let wrong = |expected: ParamType, default: ParamValue| ValidationError::DefaultWrongType {
        param: param("p"),
        expected,
        default,
    };
    vec![
        plain(
            wrong(
                ParamType::String,
                ParamValue::Number(serde_json::Number::from(3)),
            ),
            wt("the number 3", "string"),
        ),
        plain(
            wrong(ParamType::Bool, ParamValue::String("yes".to_string())),
            wt(r#"the text "yes""#, "bool"),
        ),
        plain(
            wrong(ParamType::Number, ParamValue::Bool(false)),
            wt("the boolean false", "number"),
        ),
        plain(
            wrong(ParamType::Choice, ParamValue::Bool(true)),
            wt("the boolean true", "choice"),
        ),
    ]
}

/// The values of case 144.
pub fn values_144() -> Vec<Value> {
    vec![
        plain(ValidationError::ZeroDefaultTimeout, ZD),
        plain(ValidationError::NoSteps, NO_STEPS),
        plain(ValidationError::TooManySteps { count: 1001 }, tms(1001)),
        plain(
            ValidationError::DuplicateStepId {
                id: id("a"),
                count: 2,
            },
            dup_id("a", 2),
        ),
        plain(ValidationError::TooManyFaults, TMF),
    ]
}

/// The values of case 145.
pub fn values_145() -> Vec<Value> {
    let cycle = |steps: &[&str]| ValidationError::Cycle {
        steps: steps.iter().map(|step| id(step)).collect(),
    };
    vec![
        plain(cycle(&["a", "b"]), cy(2, "a -> b -> a")),
        plain(cycle(&["a", "c", "b"]), cy(3, "a -> c -> b -> a")),
        plain(
            cycle(&["a", "b", "c", "d"]),
            cy(4, "a -> b -> c -> ... -> a"),
        ),
    ]
}

/// The five lists with the path that a message gives each: L of M1.
pub const LISTS: [(CommandList, &str); 5] = [
    (CommandList::OnSuccess, "on_success"),
    (CommandList::OnFailure, "on_failure"),
    (CommandList::Always, "always"),
    (CommandList::NotifyFailed, "notify.failed"),
    (CommandList::NotifyRecovered, "notify.recovered"),
];

/// The values of case 146.
pub fn values_146() -> Vec<Value> {
    LISTS
        .iter()
        .map(|(list, path)| {
            plain(
                ValidationError::TooManyCommands {
                    list: *list,
                    count: 101,
                },
                tmc(path),
            )
        })
        .collect()
}

/// The values of case 147.
pub fn values_147() -> Vec<Value> {
    vec![
        keyed(
            ValidationError::SelfNeed { step: id("a") },
            sn("a"),
            key("a"),
        ),
        keyed(
            ValidationError::UnknownNeed {
                step: id("a"),
                need: id("b"),
            },
            un("a", "b"),
            key("a"),
        ),
        keyed(
            ValidationError::DuplicateNeed {
                step: id("b"),
                need: id("a"),
            },
            dn("b", "a"),
            key("b"),
        ),
        keyed(
            ValidationError::BlankProbe { step: id("a") },
            bp("a"),
            key("a"),
        ),
    ]
}

/// The five fields with their texts.
pub const FIELDS: [(TextField, &str); 5] = [
    (TextField::Workdir, "workdir"),
    (TextField::Run, "run"),
    (TextField::Probe, "probe"),
    (TextField::CheckFile, "check.file"),
    (TextField::CheckSchema, "check.schema"),
];

/// The values of case 148.
pub fn values_148() -> Vec<Value> {
    let mut values: Vec<Value> = FIELDS
        .iter()
        .map(|(field, text)| {
            keyed(
                ValidationError::NulCharacter {
                    step: key("a"),
                    field: *field,
                },
                nul("a", text),
                key("a"),
            )
        })
        .collect();
    let always = entry(CommandList::Always, 2);
    values.push(keyed(
        ValidationError::NulCharacter {
            step: always.clone(),
            field: TextField::Run,
        },
        nul("always.2", "run"),
        always,
    ));
    values
}

/// The values of case 149.
pub fn values_149() -> Vec<Value> {
    let recovered = entry(CommandList::NotifyRecovered, 10);
    let failure = entry(CommandList::OnFailure, 0);
    vec![
        keyed(
            ValidationError::BlankRun {
                step: recovered.clone(),
            },
            br("notify_recovered.10"),
            recovered,
        ),
        keyed(
            ValidationError::MissingTimeout { step: key("fetch") },
            nt("fetch"),
            key("fetch"),
        ),
        keyed(
            ValidationError::ZeroTimeout {
                step: failure.clone(),
            },
            zt("on_failure.0"),
            failure,
        ),
        keyed(
            ValidationError::DuplicateSecret {
                step: key("a"),
                name: secret("TOKEN"),
            },
            ds("a", "TOKEN"),
            key("a"),
        ),
    ]
}

/// Every value of the cases 140 to 149, in their order.
pub fn built_by_hand() -> Vec<Value> {
    [
        values_140(),
        values_141(),
        values_142(),
        values_143(),
        values_144(),
        values_145(),
        values_146(),
        values_147(),
        values_148(),
        values_149(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What section 12 compares for each value: `to_string()` with the text, `message()` with the
/// text without the key and the two characters after it, and `step()` with the key. The
/// message rules hold for a value built by hand too.
fn assert_values(values: Vec<Value>) {
    assert!(!values.is_empty());
    for (value, text, key) in values {
        assert_eq!(value.to_string(), text, "{value:?}");
        let message = match &key {
            None => text.clone(),
            Some(key) => match text.strip_prefix(&format!("{key}: ")) {
                Some(message) => message.to_string(),
                None => panic!("the text {text:?} does not start with the key {key}"),
            },
        };
        assert_eq!(value.message(), message, "{value:?}");
        assert_eq!(value.step(), key, "{value:?}");
        check_fault(&value);
    }
}

#[test]
fn case_140_the_text_of_a_duplicate_variable() {
    assert_values(values_140());
}

#[test]
fn case_141_the_texts_of_choices_that_are_not_allowed_and_of_no_choices() {
    assert_values(values_141());
}

#[test]
fn case_142_the_texts_of_the_faults_that_quote_a_choice_or_a_default() {
    assert_values(values_142());
}

#[test]
fn case_143_the_texts_of_a_default_of_the_wrong_type() {
    assert_values(values_143());
}

#[test]
fn case_144_the_texts_of_the_faults_of_the_whole_workflow() {
    assert_values(values_144());
}

#[test]
fn case_145_the_text_of_a_cycle_shows_at_most_three_ids() {
    assert_values(values_145());
}

#[test]
fn case_146_the_text_of_too_many_commands_names_the_path_of_the_list() {
    assert_values(values_146());
}

#[test]
fn case_147_the_faults_that_hold_a_step_id_have_the_key_of_that_step() {
    assert_values(values_147());
}

#[test]
fn case_148_the_text_of_a_nul_character_names_the_field() {
    assert_values(values_148());
}

#[test]
fn case_149_the_faults_that_hold_a_key_start_with_it() {
    assert_values(values_149());
}

#[test]
fn case_150_a_text_field_has_its_name_as_text_and_as_display() {
    for (field, text) in FIELDS {
        assert_eq!(field.as_str(), text);
        assert_eq!(field.to_string(), text);
    }
}

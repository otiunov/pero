//! Cases 18 to 32: parameter types, parameter values and parameter definitions
//! (specification, P1 to P9).

use pero_contracts::workflow::{ParamDef, ParamType, ParamValue, ParamValueError};
use schemars::JsonSchema;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::{Error as ValueError, F64Deserializer};
use serde_json::{Number, json};

use crate::support::{
    EXPECTING, assert_fails_with, json_error, num, read, schema_of, sorted_strings, t, text,
    valid_documents, validator, yaml_error,
};

/// `Number(n.into())` of the test cases.
fn whole(number: impl Into<Number>) -> ParamValue {
    ParamValue::Number(number.into())
}

/// `def(t, c)` of the test cases.
fn def(kind: ParamType, choices: &[&str]) -> ParamDef {
    ParamDef {
        kind,
        choices: choices.iter().map(ToString::to_string).collect(),
        default: ParamValue::Bool(false),
        description: None,
    }
}

/// What `ParamValue::deserialize` gives for a value of `serde::de::value`.
fn from_value<'de, T>(value: T) -> Result<ParamValue, ValueError>
where
    T: IntoDeserializer<'de, ValueError>,
{
    ParamValue::deserialize(value.into_deserializer())
}

fn assert_expecting(result: Result<ParamValue, ValueError>, what: &str) {
    match result {
        Ok(value) => panic!("{what} was read as {value:?}, expected an error"),
        Err(error) => {
            let message = error.to_string();
            assert!(message.contains(EXPECTING), "{what}: {message}");
        }
    }
}

#[test]
fn case_18_a_parameter_type_is_written_in_four_ways_and_no_other() {
    let cases = [
        (ParamType::String, "string"),
        (ParamType::Number, "number"),
        (ParamType::Bool, "bool"),
        (ParamType::Choice, "choice"),
    ];

    for (kind, written) in cases {
        assert_eq!(kind.to_string(), written);
        let json = serde_json::to_string(&kind).unwrap();
        assert_eq!(json, format!("\"{written}\""));
        assert_eq!(serde_json::from_str::<ParamType>(&json).unwrap(), kind);
    }

    for json in ["\"boolean\"", "\"String\"", "\"\"", "1", "null"] {
        assert!(
            serde_json::from_str::<ParamType>(json).is_err(),
            "{json} must not be read as a parameter type"
        );
    }
}

#[test]
fn case_19_a_value_is_written_as_a_json_scalar_and_reads_back_equal() {
    let cases = [
        (text("eu"), "\"eu\""),
        (text(""), "\"\""),
        (text("3"), "\"3\""),
        (ParamValue::Bool(true), "true"),
        (ParamValue::Bool(false), "false"),
        (whole(3), "3"),
        (num("-3"), "-3"),
        (num("0.5"), "0.5"),
        (num("3.0"), "3.0"),
        (whole(u64::MAX), "18446744073709551615"),
        (whole(i64::MIN), "-9223372036854775808"),
    ];

    for (value, written) in cases {
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, written, "{value:?}");
        assert_eq!(
            serde_json::from_str::<ParamValue>(&json).unwrap(),
            value,
            "{written}"
        );
    }
}

#[test]
fn case_20_values_are_equal_when_kind_and_content_are() {
    assert_ne!(num("3"), num("3.0"));
    assert_ne!(text("3"), num("3"));
    assert_ne!(text("true"), ParamValue::Bool(true));

    assert_eq!(
        num("0.5"),
        ParamValue::Number(Number::from_f64(0.5).unwrap())
    );
}

#[test]
fn case_21_json_rejects_null_lists_and_maps_as_a_value() {
    for json in ["null", "[]", "[1]", "{}", "{\"a\":1}"] {
        let message = json_error::<ParamValue>(json);
        assert!(message.contains(EXPECTING), "{json}: {message}");
    }
}

#[test]
fn case_22_yaml_plain_scalars_read_as_booleans_numbers_and_text() {
    let cases = [
        ("true", ParamValue::Bool(true)),
        ("false", ParamValue::Bool(false)),
        ("3", whole(3)),
        ("-3", num("-3")),
        ("0", num("0")),
        ("0.5", num("0.5")),
        ("-2.25", num("-2.25")),
        ("eu", text("eu")),
        ("hello world", text("hello world")),
        ("2026-12-25", text("2026-12-25")),
        ("10m", text("10m")),
        ("18446744073709551615", whole(u64::MAX)),
        ("-9223372036854775808", whole(i64::MIN)),
    ];

    for (yaml, expected) in cases {
        assert_eq!(
            serde_saphyr::from_str::<ParamValue>(yaml).unwrap(),
            expected,
            "{yaml}"
        );
    }
}

#[test]
fn case_23_yaml_quoted_scalars_always_read_as_text() {
    let cases = [
        ("\"3\"", text("3")),
        ("'true'", text("true")),
        ("\"\"", text("")),
        ("\"null\"", text("null")),
    ];

    for (yaml, expected) in cases {
        assert_eq!(
            serde_saphyr::from_str::<ParamValue>(yaml).unwrap(),
            expected,
            "{yaml}"
        );
    }
}

#[test]
fn case_24_yaml_rejects_null_lists_maps_and_numbers_out_of_range() {
    let documents = [
        "null",
        "~",
        "[1, 2]",
        "{a: 1}",
        "18446744073709551616",
        "-9223372036854775809",
    ];

    for yaml in documents {
        let message = yaml_error::<ParamValue>(yaml);
        assert!(message.contains(EXPECTING), "{yaml}: {message}");
    }
}

#[test]
fn case_25_a_floating_point_number_must_be_finite() {
    for (number, what) in [
        (f64::NAN, "not a number"),
        (f64::INFINITY, "infinity"),
        (f64::NEG_INFINITY, "negative infinity"),
    ] {
        let deserializer: F64Deserializer<ValueError> = number.into_deserializer();
        assert_expecting(ParamValue::deserialize(deserializer), what);
    }

    let deserializer: F64Deserializer<ValueError> = 1.5_f64.into_deserializer();
    assert_eq!(ParamValue::deserialize(deserializer), Ok(num("1.5")));
}

#[test]
fn case_26_a_value_reads_from_every_kind_of_number_a_reader_delivers() {
    assert_eq!(from_value(7_i128), Ok(num("7")));
    assert_eq!(from_value(-7_i128), Ok(num("-7")));
    assert_eq!(from_value(u128::from(u64::MAX)), Ok(whole(u64::MAX)));
    assert_expecting(from_value(u128::from(u64::MAX) + 1), "u64::MAX + 1");
    assert_expecting(from_value(i128::from(i64::MIN) - 1), "i64::MIN - 1");
    assert_eq!(from_value(7_u32), Ok(num("7")));
    assert_eq!(from_value(-7_i8), Ok(num("-7")));
    assert_eq!(from_value(0.5_f32), Ok(num("0.5")));
    assert_expecting(from_value(()), "the unit value");
}

#[test]
fn case_27_check_value_accepts_a_value_of_the_kind_of_the_type() {
    let string = def(ParamType::String, &[]);
    for value in [text("eu"), text(""), text("3")] {
        assert_eq!(string.check_value(&value), Ok(()), "{value:?}");
    }

    let number = def(ParamType::Number, &[]);
    for value in [whole(3), num("0.5"), num("-3")] {
        assert_eq!(number.check_value(&value), Ok(()), "{value:?}");
    }

    let boolean = def(ParamType::Bool, &[]);
    for value in [ParamValue::Bool(true), ParamValue::Bool(false)] {
        assert_eq!(boolean.check_value(&value), Ok(()), "{value:?}");
    }

    let choice = def(ParamType::Choice, &["eu", "us"]);
    for value in [text("eu"), text("us")] {
        assert_eq!(choice.check_value(&value), Ok(()), "{value:?}");
    }

    // `choices` is looked at only for `choice`.
    assert_eq!(
        def(ParamType::String, &["eu"]).check_value(&text("asia")),
        Ok(())
    );
    assert_eq!(
        def(ParamType::Number, &["eu"]).check_value(&whole(3)),
        Ok(())
    );
}

#[test]
fn case_28_check_value_rejects_a_value_of_another_kind() {
    let cases = [
        (ParamType::String, whole(3)),
        (ParamType::String, ParamValue::Bool(true)),
        (ParamType::Number, text("eu")),
        (ParamType::Number, text("3")),
        (ParamType::Number, ParamValue::Bool(true)),
        (ParamType::Bool, text("true")),
        (ParamType::Bool, whole(3)),
        (ParamType::Choice, whole(3)),
        (ParamType::Choice, ParamValue::Bool(true)),
    ];

    for (kind, value) in cases {
        assert_eq!(
            def(kind, &["eu", "us"]).check_value(&value),
            Err(ParamValueError::WrongType {
                expected: kind,
                value: value.clone(),
            }),
            "{kind} with {value:?}"
        );
    }
}

#[test]
fn case_29_check_value_rejects_text_that_is_not_one_of_the_choices() {
    let choice = def(ParamType::Choice, &["eu", "us"]);
    for value in ["asia", "EU", ""] {
        assert_eq!(
            choice.check_value(&text(value)),
            Err(ParamValueError::NotAChoice {
                value: value.to_string(),
                choices: vec!["eu".to_string(), "us".to_string()],
            }),
            "{value:?}"
        );
    }

    assert_eq!(
        def(ParamType::Choice, &[]).check_value(&text("eu")),
        Err(ParamValueError::NotAChoice {
            value: "eu".to_string(),
            choices: Vec::new(),
        })
    );
}

#[test]
fn case_30_the_messages_of_a_parameter_value_error() {
    let wrong_type = |expected: ParamType, value: ParamValue| {
        ParamValueError::WrongType { expected, value }.to_string()
    };

    assert_eq!(
        wrong_type(ParamType::Number, text("eu")),
        "the value \"eu\" does not match the parameter type number"
    );
    assert_eq!(
        wrong_type(ParamType::String, whole(3)),
        "the value 3 does not match the parameter type string"
    );
    assert_eq!(
        wrong_type(ParamType::Choice, ParamValue::Bool(true)),
        "the value true does not match the parameter type choice"
    );
    assert_eq!(
        wrong_type(ParamType::Bool, num("0.5")),
        "the value 0.5 does not match the parameter type bool"
    );

    assert_eq!(
        ParamValueError::NotAChoice {
            value: "asia".to_string(),
            choices: vec!["eu".to_string(), "us".to_string()],
        }
        .to_string(),
        "the value \"asia\" is not one of the choices [\"eu\",\"us\"]"
    );
    assert_eq!(
        ParamValueError::NotAChoice {
            value: "a\"b".to_string(),
            choices: Vec::new(),
        }
        .to_string(),
        "the value \"a\\\"b\" is not one of the choices []"
    );
}

#[test]
fn case_31_the_schema_of_a_value_is_a_string_a_number_or_a_boolean() {
    let schema = schema_of::<ParamValue>();

    assert_eq!(
        sorted_strings(&schema["type"]),
        ["boolean", "number", "string"]
    );
    assert_eq!(schema["title"], "ParamValue");
    let description = schema["description"].as_str().unwrap();
    assert!(!description.trim().is_empty());

    assert!(!ParamValue::inline_schema());

    let validator = validator(&schema);
    for valid in [json!("eu"), json!(3), json!(0.5), json!(true)] {
        assert!(validator.is_valid(&valid), "{valid} must be valid");
    }
    for invalid in [json!(null), json!([1]), json!({})] {
        assert!(!validator.is_valid(&invalid), "{invalid} must not be valid");
    }
}

#[test]
fn case_32_a_parameter_reads_its_four_fields_and_any_scalar_as_its_default() {
    let w = read(&valid_documents()[9]);

    let keys: Vec<&str> = w.params.keys().map(|name| name.as_str()).collect();
    assert_eq!(keys, ["dry", "label", "limit", "ratio"]);
    assert_eq!(
        w.params["limit"],
        ParamDef {
            kind: ParamType::Number,
            choices: Vec::new(),
            default: whole(100),
            description: None,
        }
    );
    assert_eq!(w.params["ratio"].default, num("0.5"));
    assert_eq!(w.params["label"].default, text("2026"));
    assert_eq!(
        w.params["dry"],
        ParamDef {
            kind: ParamType::Bool,
            choices: Vec::new(),
            default: ParamValue::Bool(true),
            description: Some("Change nothing".to_string()),
        }
    );

    assert_fails_with(&t(&["params: {p: {type: string, default: }}"]), EXPECTING);
    assert_fails_with(&t(&["params: {p: {type: string, default: ~}}"]), EXPECTING);
    assert_fails_with(
        &t(&["params: {p: {type: string, default: [a]}}"]),
        EXPECTING,
    );
    assert_fails_with(
        &t(&["params: {p: {type: string, default: {a: b}}}"]),
        EXPECTING,
    );
}

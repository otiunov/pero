//! Cases 4 to 17: pool names, parameter names, variable names and secret names
//! (specification, N1 to N9).

use std::borrow::Borrow;
use std::collections::BTreeMap;

use pero_contracts::NameError;
use pero_contracts::workflow::{
    EnvNameError, ParamName, ParamNameError, PoolName, SecretName, VarName,
};
use schemars::JsonSchema;

use crate::support::{json_error, param, pool, schema_of, secret, sorted_keys, var};

const POOL: &str = "pool name";
const VARIABLE: &str = "variable name";
const SECRET: &str = "secret name";

#[test]
fn case_04_a_pool_name_follows_the_base_name_rule_and_keeps_its_text() {
    let longest = "a".repeat(64);
    let inputs = ["browsers", "a", "0", "a_b-c", "9lives", &longest];

    for input in inputs {
        let made = PoolName::new(input);
        assert_eq!(made.as_ref().map(PoolName::as_str), Ok(input));
        assert_eq!(input.parse::<PoolName>(), made);
    }
}

#[test]
fn case_05_a_pool_name_fails_with_a_name_error_that_says_pool_name() {
    assert_eq!(PoolName::new(""), Err(NameError::Empty { what: POOL }));

    let long = "a".repeat(65);
    assert_eq!(
        PoolName::new(long.as_str()),
        Err(NameError::TooLong {
            what: POOL,
            value: long.clone(),
        })
    );

    assert_eq!(
        "Browsers".parse::<PoolName>(),
        Err(NameError::InvalidCharacter {
            what: POOL,
            value: "Browsers".to_string(),
            character: 'B',
            position: 0,
        })
    );

    assert_eq!(
        PoolName::new("-a"),
        Err(NameError::InvalidCharacter {
            what: POOL,
            value: "-a".to_string(),
            character: '-',
            position: 0,
        })
    );
}

#[test]
fn case_06_a_parameter_name_accepts_lower_case_digits_and_underscores() {
    let longest = "x".repeat(64);
    let inputs = ["region", "full_refresh", "a", "a9", "a_", "a__b", &longest];

    for input in inputs {
        let made = ParamName::new(input);
        assert_eq!(made.as_ref().map(ParamName::as_str), Ok(input));
        assert_eq!(input.parse::<ParamName>(), made);
    }
}

#[test]
fn case_07_a_parameter_name_checks_empty_then_length_in_characters() {
    assert_eq!(ParamName::new(""), Err(ParamNameError::Empty));

    for input in ["a".repeat(65), "A".repeat(65), "é".repeat(65)] {
        assert_eq!(
            ParamName::new(input.as_str()),
            Err(ParamNameError::TooLong {
                value: input.clone(),
            })
        );
    }

    // 66 bytes, but 33 characters: not too long.
    let input = "é".repeat(33);
    assert_eq!(
        ParamName::new(input.as_str()),
        Err(ParamNameError::InvalidCharacter {
            value: input.clone(),
            character: 'é',
            position: 0,
        })
    );
}

#[test]
fn case_08_a_parameter_name_reports_the_first_character_that_breaks_the_rule() {
    let cases = [
        ("Region", 'R', 0),
        ("9lives", '9', 0),
        ("_a", '_', 0),
        ("full-refresh", '-', 4),
        ("a.b", '.', 1),
        ("a b", ' ', 1),
        ("abé", 'é', 2),
        ("aB", 'B', 1),
        ("a\n", '\n', 1),
    ];

    for (input, character, position) in cases {
        let expected = Err(ParamNameError::InvalidCharacter {
            value: input.to_string(),
            character,
            position,
        });
        assert_eq!(ParamName::new(input), expected);
        assert_eq!(input.parse::<ParamName>(), expected);
    }
}

#[test]
fn case_09_the_messages_of_a_parameter_name_error() {
    assert_eq!(
        ParamNameError::Empty.to_string(),
        "the parameter name is empty"
    );
    assert_eq!(
        ParamNameError::TooLong {
            value: "x".to_string(),
        }
        .to_string(),
        "the parameter name \"x\" is longer than 64 characters"
    );
    assert_eq!(
        ParamName::new("Region").unwrap_err().to_string(),
        "the parameter name \"Region\" has the character 'R' at position 0: a parameter name \
         is made of a to z, 0 to 9 and '_', and starts with a letter"
    );
}

#[test]
fn case_10_variable_and_secret_names_accept_upper_case_digits_and_underscores() {
    let longest = "X".repeat(64);
    let inputs = ["PORTAL_API_URL", "A", "A9", "A_", "A__B", &longest];

    for input in inputs {
        let made = VarName::new(input);
        assert_eq!(made.as_ref().map(VarName::as_str), Ok(input));
        assert_eq!(input.parse::<VarName>(), made);

        let made = SecretName::new(input);
        assert_eq!(made.as_ref().map(SecretName::as_str), Ok(input));
        assert_eq!(input.parse::<SecretName>(), made);
    }
}

#[test]
fn case_11_variable_and_secret_names_check_empty_then_length_and_say_what_they_are() {
    assert_eq!(
        VarName::new(""),
        Err(EnvNameError::Empty { what: VARIABLE })
    );
    assert_eq!(
        SecretName::new(""),
        Err(EnvNameError::Empty { what: SECRET })
    );

    let long = "A".repeat(65);
    assert_eq!(
        VarName::new(long.as_str()),
        Err(EnvNameError::TooLong {
            what: VARIABLE,
            value: long.clone(),
        })
    );

    let long = "a".repeat(65);
    assert_eq!(
        SecretName::new(long.as_str()),
        Err(EnvNameError::TooLong {
            what: SECRET,
            value: long.clone(),
        })
    );

    // 66 bytes, but 33 characters: not too long.
    let input = "É".repeat(33);
    assert_eq!(
        VarName::new(input.as_str()),
        Err(EnvNameError::InvalidCharacter {
            what: VARIABLE,
            value: input.clone(),
            character: 'É',
            position: 0,
        })
    );
}

#[test]
fn case_12_variable_and_secret_names_report_the_first_character_that_breaks_the_rule() {
    let cases = [
        ("portal", 'p', 0),
        ("Portal", 'o', 1),
        ("9LIVES", '9', 0),
        ("_A", '_', 0),
        ("A-B", '-', 1),
        ("A.B", '.', 1),
        ("A B", ' ', 1),
        ("AÉ", 'É', 1),
        ("A=B", '=', 1),
        ("A\n", '\n', 1),
    ];

    for (input, character, position) in cases {
        let expected = Err(EnvNameError::InvalidCharacter {
            what: VARIABLE,
            value: input.to_string(),
            character,
            position,
        });
        assert_eq!(VarName::new(input), expected);
        assert_eq!(input.parse::<VarName>(), expected);

        let expected = Err(EnvNameError::InvalidCharacter {
            what: SECRET,
            value: input.to_string(),
            character,
            position,
        });
        assert_eq!(SecretName::new(input), expected);
        assert_eq!(input.parse::<SecretName>(), expected);
    }
}

#[test]
fn case_13_the_messages_of_a_variable_or_secret_name_error() {
    assert_eq!(
        EnvNameError::Empty { what: VARIABLE }.to_string(),
        "the variable name is empty"
    );
    assert_eq!(
        EnvNameError::TooLong {
            what: SECRET,
            value: "X".to_string(),
        }
        .to_string(),
        "the secret name \"X\" is longer than 64 characters"
    );
    assert_eq!(
        SecretName::new("portal").unwrap_err().to_string(),
        "the secret name \"portal\" has the character 'p' at position 0: such a name is made \
         of A to Z, 0 to 9 and '_', and starts with a letter"
    );
}

/// The five ways a name gives its text back, and the round trip through `Display`.
macro_rules! gives_its_text_back {
    ($name:ident, $text:literal) => {{
        let name = $name::new($text).unwrap();

        assert_eq!(name.to_string(), $text);
        let as_ref: &str = name.as_ref();
        assert_eq!(as_ref, $text);
        let borrowed: &str = name.borrow();
        assert_eq!(borrowed, $text);
        assert_eq!(name.as_str(), $text);
        assert_eq!(name.clone().into_string(), $text);
        assert_eq!(name.to_string().parse::<$name>(), Ok(name));
    }};
}

#[test]
fn case_14_a_name_gives_its_text_back_and_orders_as_text() {
    gives_its_text_back!(PoolName, "browsers");
    gives_its_text_back!(ParamName, "full_refresh");
    gives_its_text_back!(VarName, "PORTAL_API_URL");
    gives_its_text_back!(SecretName, "PORTAL_TOKEN");

    assert!(pool("a") < pool("b"));
    assert!(param("a") < param("a_"));
    assert!(var("A") < var("B"));
    assert!(secret("A") < secret("A_"));
}

#[test]
fn case_15_json_writes_and_reads_one_checked_string() {
    assert_eq!(
        serde_json::to_string(&pool("browsers")).unwrap(),
        "\"browsers\""
    );
    assert_eq!(
        serde_json::to_string(&param("region")).unwrap(),
        "\"region\""
    );
    assert_eq!(serde_json::to_string(&var("BUCKET")).unwrap(), "\"BUCKET\"");
    assert_eq!(
        serde_json::to_string(&secret("TOKEN")).unwrap(),
        "\"TOKEN\""
    );

    assert_eq!(
        serde_json::from_str::<PoolName>("\"browsers\"").unwrap(),
        pool("browsers")
    );
    assert_eq!(
        serde_json::from_str::<ParamName>("\"region\"").unwrap(),
        param("region")
    );
    assert_eq!(
        serde_json::from_str::<VarName>("\"BUCKET\"").unwrap(),
        var("BUCKET")
    );
    assert_eq!(
        serde_json::from_str::<SecretName>("\"TOKEN\"").unwrap(),
        secret("TOKEN")
    );

    let message = json_error::<PoolName>("\"Browsers\"");
    let expected = NameError::InvalidCharacter {
        what: POOL,
        value: "Browsers".to_string(),
        character: 'B',
        position: 0,
    }
    .to_string();
    assert!(message.contains(&expected), "{message}");

    let message = json_error::<ParamName>("\"Region\"");
    let expected = ParamNameError::InvalidCharacter {
        value: "Region".to_string(),
        character: 'R',
        position: 0,
    }
    .to_string();
    assert!(message.contains(&expected), "{message}");

    let message = json_error::<VarName>("\"bucket\"");
    let expected = EnvNameError::InvalidCharacter {
        what: VARIABLE,
        value: "bucket".to_string(),
        character: 'b',
        position: 0,
    }
    .to_string();
    assert!(message.contains(&expected), "{message}");

    let message = json_error::<SecretName>("\"\"");
    let expected = EnvNameError::Empty { what: SECRET }.to_string();
    assert!(message.contains(&expected), "{message}");

    for json in ["5", "true", "null", "[]", "{}"] {
        assert!(
            serde_json::from_str::<PoolName>(json).is_err(),
            "{json} must not be read as a pool name"
        );
        assert!(
            serde_json::from_str::<ParamName>(json).is_err(),
            "{json} must not be read as a parameter name"
        );
        assert!(
            serde_json::from_str::<VarName>(json).is_err(),
            "{json} must not be read as a variable name"
        );
        assert!(
            serde_json::from_str::<SecretName>(json).is_err(),
            "{json} must not be read as a secret name"
        );
    }
}

#[test]
fn case_16_a_name_works_as_a_map_key_in_json_and_yaml() {
    let mut params = BTreeMap::new();
    params.insert(param("region"), 1_u8);
    params.insert(param("full_refresh"), 2_u8);

    let json = serde_json::to_string(&params).unwrap();
    assert_eq!(json, r#"{"full_refresh":2,"region":1}"#);
    let back: BTreeMap<ParamName, u8> = serde_json::from_str(&json).unwrap();
    assert_eq!(back, params);
    assert_eq!(params.get("region"), Some(&1));
    assert!(serde_json::from_str::<BTreeMap<ParamName, u8>>(r#"{"Region":1}"#).is_err());
    let from_yaml: BTreeMap<ParamName, u8> =
        serde_saphyr::from_str("region: 1\nfull_refresh: 2\n").unwrap();
    assert_eq!(from_yaml, params);

    let mut vars = BTreeMap::new();
    vars.insert(var("BUCKET"), "b".to_string());
    assert_eq!(serde_json::to_string(&vars).unwrap(), r#"{"BUCKET":"b"}"#);
    assert_eq!(vars.get("BUCKET").map(String::as_str), Some("b"));
    assert!(serde_json::from_str::<BTreeMap<VarName, String>>(r#"{"bucket":"b"}"#).is_err());

    let mut pools = BTreeMap::new();
    pools.insert(pool("browsers"), 2_u8);
    assert_eq!(pools.get("browsers"), Some(&2));

    let mut secrets = BTreeMap::new();
    secrets.insert(secret("TOKEN"), 1_u8);
    assert_eq!(secrets.get("TOKEN"), Some(&1));
}

#[test]
fn case_17_the_schema_of_a_name_is_a_string_with_its_pattern() {
    let schemas = [
        (
            schema_of::<PoolName>(),
            "PoolName",
            "^[a-z0-9][a-z0-9_-]{0,63}$",
        ),
        (
            schema_of::<ParamName>(),
            "ParamName",
            "^[a-z][a-z0-9_]{0,63}$",
        ),
        (schema_of::<VarName>(), "VarName", "^[A-Z][A-Z0-9_]{0,63}$"),
        (
            schema_of::<SecretName>(),
            "SecretName",
            "^[A-Z][A-Z0-9_]{0,63}$",
        ),
    ];

    for (schema, title, pattern) in &schemas {
        assert_eq!(
            sorted_keys(schema),
            ["$schema", "pattern", "title", "type"],
            "{title}"
        );
        assert_eq!(schema["title"], *title);
        assert_eq!(schema["type"], "string", "{title}");
        assert_eq!(schema["pattern"], *pattern, "{title}");
    }

    assert!(PoolName::inline_schema());
    assert!(ParamName::inline_schema());
    assert!(VarName::inline_schema());
    assert!(SecretName::inline_schema());
}

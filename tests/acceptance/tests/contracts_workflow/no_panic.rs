//! Case 75: no public function panics (specification, G3).

use pero_contracts::workflow::{
    ParamDef, ParamName, ParamType, ParamValue, ParamValueError, PoolName, SecretName, VarName,
    Workflow, later_field,
};

use crate::support::text;

#[test]
fn case_75_hostile_text_returns_from_every_function_and_never_reads_as_a_workflow() {
    let nested = format!("{}1{}", "[".repeat(200), "]".repeat(200));
    let inputs = [
        String::new(),
        "\0".to_string(),
        "a".repeat(10_000),
        "A".repeat(10_000),
        "é".repeat(65),
        "𝟙𝟘m".to_string(),
        "A\n".to_string(),
        "a\n".to_string(),
        "{".to_string(),
        "}".to_string(),
        "[".to_string(),
        ":".to_string(),
        "- ".to_string(),
        "? ".to_string(),
        "&a *a".to_string(),
        "!!binary x".to_string(),
        nested,
        "\u{feff}".to_string(),
        "\t".to_string(),
    ];
    // The first three inputs and 65 times `é`.
    let never_a_name = [0, 1, 2, 4];

    for (index, input) in inputs.iter().enumerate() {
        let pool = (PoolName::new(input.as_str()), input.parse::<PoolName>());
        let param = (ParamName::new(input.as_str()), input.parse::<ParamName>());
        let var = (VarName::new(input.as_str()), input.parse::<VarName>());
        let secret = (SecretName::new(input.as_str()), input.parse::<SecretName>());
        assert_eq!(pool.0, pool.1, "PoolName from {input:?}");
        assert_eq!(param.0, param.1, "ParamName from {input:?}");
        assert_eq!(var.0, var.1, "VarName from {input:?}");
        assert_eq!(secret.0, secret.1, "SecretName from {input:?}");
        if never_a_name.contains(&index) {
            assert!(param.0.is_err(), "ParamName from {input:?}");
            assert!(var.0.is_err(), "VarName from {input:?}");
            assert!(secret.0.is_err(), "SecretName from {input:?}");
        }

        let _ = later_field(input);

        assert!(
            serde_saphyr::from_str::<Workflow>(input).is_err(),
            "YAML read {input:?} as a workflow"
        );
        assert!(
            serde_json::from_str::<Workflow>(input).is_err(),
            "JSON read {input:?} as a workflow"
        );
        let _ = serde_saphyr::from_str::<ParamValue>(input);
        let _ = serde_json::from_str::<ParamValue>(input);

        let choice = ParamDef {
            kind: ParamType::Choice,
            choices: vec![input.clone()],
            default: ParamValue::Bool(false),
            description: None,
        };
        assert_eq!(choice.check_value(&text(input)), Ok(()), "{input:?}");

        let not_a_choice = ParamValueError::NotAChoice {
            value: input.clone(),
            choices: vec![input.clone()],
        };
        assert!(!not_a_choice.to_string().is_empty());
        let wrong_type = ParamValueError::WrongType {
            expected: ParamType::Bool,
            value: text(input),
        };
        assert!(!wrong_type.to_string().is_empty());
    }
}

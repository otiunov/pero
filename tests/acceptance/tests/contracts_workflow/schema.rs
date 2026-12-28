//! Cases 66 to 74: the workflow schema (specification, S1 to S12).

use pero_contracts::workflow::{Workflow, later_field, workflow_schema};
use serde_json::{Map, Value, json};

use crate::support::{
    invalid_documents, json_value, read, read_error, schema, schema_errors, schema_of, sorted_keys,
    sorted_strings, valid_documents, validator, workflow_validator,
};

/// “Walk” of the test cases: every JSON object inside `value`, at any depth.
fn walk<'a>(value: &'a Value, objects: &mut Vec<&'a Map<String, Value>>) {
    match value {
        Value::Object(object) => {
            objects.push(object);
            for child in object.values() {
                walk(child, objects);
            }
        }
        Value::Array(items) => {
            for item in items {
                walk(item, objects);
            }
        }
        _ => {}
    }
}

/// Whether `value` is a string with a character that is not white space.
fn is_text(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}

#[test]
fn case_66_the_schema_is_what_schemars_generates_for_a_workflow() {
    assert_eq!(schema(), schema_of::<Workflow>());
    assert_eq!(workflow_schema(), workflow_schema());
}

#[test]
fn case_67_the_root_describes_an_object_with_the_thirteen_fields() {
    let schema = schema();

    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(schema["title"], "Workflow");
    assert_eq!(schema["type"], "object");
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        sorted_strings(&schema["required"]),
        ["format", "name", "steps"]
    );
    assert_eq!(
        sorted_keys(&schema["properties"]),
        [
            "always",
            "concurrency",
            "defaults",
            "description",
            "format",
            "name",
            "notify",
            "on_failure",
            "on_success",
            "params",
            "schedule",
            "steps",
            "vars",
        ]
    );
}

#[test]
fn case_68_the_bounds_the_definitions_and_the_enum_values() {
    let schema = schema();

    let format = &schema["properties"]["format"];
    assert_eq!(format["type"], "integer");
    assert_eq!(format["minimum"].as_f64(), Some(1.0));
    assert_eq!(format["maximum"].as_f64(), Some(1.0));

    let definitions = &schema["$defs"];
    assert_eq!(
        sorted_keys(definitions),
        [
            "Concurrency",
            "Defaults",
            "Hook",
            "Notify",
            "NotifyMode",
            "OnOverlap",
            "ParamDef",
            "ParamType",
            "ParamValue",
            "ResultCheck",
            "Retries",
            "Schedule",
            "Step",
        ]
    );

    let bounded = [
        ("Concurrency", "max_runs"),
        ("Retries", "attempts"),
        ("Retries", "backoff"),
    ];
    for (definition, property) in bounded {
        let property_schema = &definitions[definition]["properties"][property];
        assert_eq!(
            property_schema["minimum"].as_f64(),
            Some(1.0),
            "{definition}.{property}"
        );
        assert_eq!(
            property_schema["maximum"].as_f64(),
            Some(4_294_967_295.0),
            "{definition}.{property}"
        );
    }

    let params = &schema["properties"]["params"];
    assert_eq!(params["type"], "object");
    assert_eq!(params["additionalProperties"], false);
    assert_eq!(
        sorted_keys(&params["patternProperties"]),
        ["^[a-z][a-z0-9_]{0,63}$"]
    );

    let enums = [
        ("OnOverlap", vec!["skip", "queue"]),
        ("NotifyMode", vec!["extend", "replace"]),
        ("ParamType", vec!["string", "number", "bool", "choice"]),
    ];
    for (name, accepted) in enums {
        let reference = json!({
            "$ref": format!("#/$defs/{name}"),
            "$defs": definitions,
        });
        let validator = validator(&reference);

        for value in accepted {
            assert!(
                validator.is_valid(&json!(value)),
                "{name} must accept {value:?}"
            );
        }
        for value in [
            json!(""),
            json!("Skip"),
            json!("boolean"),
            json!("wait"),
            json!(1),
        ] {
            assert!(!validator.is_valid(&value), "{name} must reject {value}");
        }
    }
}

#[test]
fn case_69_every_file_type_is_closed_and_every_property_is_described() {
    let schema = schema();
    let mut objects = Vec::new();
    walk(&schema, &mut objects);

    let mut file_types = 0;
    let mut properties = 0;
    for object in objects {
        let Some(Value::Object(own)) = object.get("properties") else {
            continue;
        };
        file_types += 1;
        assert_eq!(
            object.get("additionalProperties"),
            Some(&Value::Bool(false)),
            "the object with the properties {:?}",
            own.keys().collect::<Vec<_>>()
        );

        for (name, property) in own {
            properties += 1;
            assert!(
                is_text(property.get("description")),
                "the property {name} has no description: {property}"
            );
            assert_eq!(later_field(name), None, "the property {name}");
        }
    }

    assert_eq!(file_types, 10);
    assert_eq!(properties, 48);
}

#[test]
fn case_70_the_root_and_every_definition_are_described() {
    let schema = schema();

    assert!(is_text(schema.get("description")), "the root");

    let definitions = schema["$defs"].as_object().unwrap();
    assert_eq!(definitions.len(), 13);
    for (name, definition) in definitions {
        assert!(
            is_text(definition.get("description")),
            "the definition {name} has no description: {definition}"
        );
    }
}

#[test]
fn case_71_every_reference_is_local_and_the_only_url_names_the_draft() {
    let schema = schema();
    let mut objects = Vec::new();
    walk(&schema, &mut objects);

    let references: Vec<&Value> = objects
        .iter()
        .filter_map(|object| object.get("$ref"))
        .collect();
    assert!(!references.is_empty());
    for reference in references {
        let target = reference.as_str().unwrap();
        assert!(target.starts_with("#/$defs/"), "{target}");
    }

    let text = serde_json::to_string(&schema).unwrap();
    assert_eq!(text.matches("http://").count(), 0);
    assert_eq!(text.matches("https://").count(), 1);
}

#[test]
fn case_72_every_valid_document_reads_and_passes_the_schema_as_does_its_json_form() {
    let documents = valid_documents();
    assert_eq!(documents.len(), 17);

    let validator = workflow_validator();
    for (index, document) in documents.iter().enumerate() {
        let number = index + 1;
        let workflow = read(document);

        let value = json_value(document);
        assert!(
            validator.is_valid(&value),
            "VALID {number} does not pass the schema: {:?}\n{document}",
            schema_errors(&validator, &value)
        );

        let form = serde_json::to_value(&workflow).unwrap();
        assert!(
            validator.is_valid(&form),
            "the JSON form of VALID {number} does not pass the schema: {:?}\n{form}\n{document}",
            schema_errors(&validator, &form)
        );
    }
}

#[test]
fn case_73_every_invalid_document_fails_to_read_and_fails_the_schema() {
    let documents = invalid_documents();
    assert_eq!(documents.len(), 63);

    let validator = workflow_validator();
    for (index, document) in documents.iter().enumerate() {
        let number = index + 1;
        read_error(document);

        let value = json_value(document);
        assert!(
            !validator.is_valid(&value),
            "INVALID {number} passes the schema:\n{document}"
        );
    }
}

#[test]
fn case_74_the_known_differences_between_the_types_and_the_schema() {
    let validator = workflow_validator();

    // Row a: a text field written as a plain scalar that YAML takes for a number or a boolean.
    let read_only = [
        "{format: 1, name: w, steps: [{id: 123, run: echo}]}",
        "{format: 1, name: w, steps: [{id: a, run: true}]}",
        "{format: 1, name: 2026, steps: []}",
    ];
    for document in read_only {
        read(document);
        assert!(
            !validator.is_valid(&json_value(document)),
            "the schema accepts {document}"
        );
    }

    // Row b: a number with a zero fraction where a whole number is expected.
    // Row c: a duration of more than `u64::MAX` seconds.
    let schema_only = [
        "{format: 1.0, name: w, steps: []}",
        "{format: 1, name: w, steps: [], concurrency: {max_runs: 2.0}}",
        "{format: 1, name: w, steps: [{id: a, run: x, timeout: 18446744073709551616s}]}",
    ];
    for document in schema_only {
        read_error(document);
        let value = json_value(document);
        assert!(
            validator.is_valid(&value),
            "the schema rejects {document}: {:?}",
            schema_errors(&validator, &value)
        );
    }
}

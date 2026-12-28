//! The published schema of a workflow file.

use super::definition::Workflow;

/// The JSON Schema of a workflow file, format 1.
///
/// It is what `schemars` generates for [`Workflow`], unchanged. Pero itself validates a file
/// by reading it into the types; the schema describes the same format for people, editors
/// and agents.
pub fn workflow_schema() -> schemars::Schema {
    schemars::schema_for!(Workflow)
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::super::later::later_field;
    use super::*;

    fn schema() -> Value {
        serde_json::to_value(workflow_schema()).unwrap()
    }

    fn walk<'a>(value: &'a Value, objects: &mut Vec<&'a serde_json::Map<String, Value>>) {
        match value {
            Value::Object(object) => {
                objects.push(object);
                object.values().for_each(|child| walk(child, objects));
            }
            Value::Array(items) => items.iter().for_each(|item| walk(item, objects)),
            _ => {}
        }
    }

    #[test]
    fn the_root_is_a_closed_object_with_three_required_fields() {
        let schema = schema();
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert_eq!(schema["title"], "Workflow");
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(
            schema["required"],
            serde_json::json!(["format", "name", "steps"])
        );
        assert_eq!(schema["properties"].as_object().unwrap().len(), 13);
        assert_eq!(schema["$defs"].as_object().unwrap().len(), 13);
    }

    #[test]
    fn whole_numbers_have_both_bounds() {
        let schema = schema();
        let format = &schema["properties"]["format"];
        assert_eq!(format["type"], "integer");
        assert_eq!(format["minimum"], 1);
        assert_eq!(format["maximum"], 1);
        for (definition, property) in [
            ("Concurrency", "max_runs"),
            ("Retries", "attempts"),
            ("Retries", "backoff"),
        ] {
            let bounded = &schema["$defs"][definition]["properties"][property];
            assert_eq!(bounded["minimum"], 1, "{property}");
            assert_eq!(bounded["maximum"], u32::MAX, "{property}");
        }
    }

    #[test]
    fn params_is_a_map_keyed_by_the_parameter_name_pattern() {
        let schema = schema();
        let params = &schema["properties"]["params"];
        assert_eq!(params["type"], "object");
        assert_eq!(params["additionalProperties"], false);
        let patterns = params["patternProperties"].as_object().unwrap();
        assert_eq!(
            patterns.keys().collect::<Vec<_>>(),
            ["^[a-z][a-z0-9_]{0,63}$"]
        );
    }

    #[test]
    fn every_file_type_is_closed_and_every_property_is_described() {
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
                Some(&Value::Bool(false))
            );
            for (name, property) in own {
                properties += 1;
                let description = property["description"].as_str().unwrap_or_default();
                assert!(!description.trim().is_empty(), "{name}");
                assert_eq!(later_field(name), None, "{name}");
            }
        }
        assert_eq!(file_types, 10);
        assert_eq!(properties, 48);

        assert!(schema["description"].is_string());
        for (name, definition) in schema["$defs"].as_object().unwrap() {
            assert!(definition["description"].is_string(), "{name}");
        }
    }

    #[test]
    fn every_reference_is_local() {
        let schema = schema();
        let mut objects = Vec::new();
        walk(&schema, &mut objects);
        for object in objects {
            if let Some(reference) = object.get("$ref") {
                assert!(reference.as_str().unwrap().starts_with("#/$defs/"));
            }
        }
        let text = serde_json::to_string(&schema).unwrap();
        assert_eq!(text.matches("://").count(), 1);
    }
}

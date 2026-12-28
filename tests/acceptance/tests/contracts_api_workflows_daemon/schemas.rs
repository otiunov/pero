//! Cases 154 to 158: the schemas of the requests and of the answers (specification, K7 to
//! K11).
//!
//! A schema is taken with `schemars::schema_for!` and turned into a `serde_json::Value`.
//! “Valid against the schema of `T`” means that `jsonschema::validator_for` of that value
//! accepts the document.

use std::collections::BTreeSet;
use std::fmt::Debug;

use pero_contracts::api::{
    AcceptedVersion, ApplyOutcome, CheckFinding, CheckLayer, CheckReport, CheckedCommand, Command,
    DaemonReloadRequest, DaemonReloadResponse, DaemonStatus, DaemonStatusRequest, ManagedBy,
    PauseChange, ReloadOutcome, ReloadedFile, ScheduleStatus, SecretNamesRequest,
    SecretNamesResponse, SpaceStatus, SpaceVarsRequest, SpaceVarsResponse, StepLoad,
    WorkflowApplyRequest, WorkflowApplyResponse, WorkflowCheckRequest, WorkflowDeleteRequest,
    WorkflowDeleteResponse, WorkflowDetail, WorkflowListRequest, WorkflowListResponse,
    WorkflowPauseRequest, WorkflowResumeRequest, WorkflowSchemaRequest, WorkflowSchemaResponse,
    WorkflowShowRequest, WorkflowSummary,
};
use pero_contracts::workflow::workflow_schema;
use schemars::JsonSchema;
use serde_json::{Value, json};

use crate::examples::{
    EX15_1, EX15_2, EX15_3, EX15_4, EX16_1, EX16_2, EX17_APPLY_FULL, EX17_CHECK_ROOT, EX17_DELETE,
    EX17_EMPTY, EX17_FILE, EX17_SPACE, EX17_WORKFLOW, EX18_EMPTY, EX18_THREE, EX19_1, EX19_2,
    EX19_3, EX19_4, EX20_1, EX20_2, EX20_3, EX21, EX22_1, EX22_2, EX23_1, EX23_2, EX24, EX27,
};
use crate::support::{
    accepted, bad_request, is_not_valid, is_valid, read, schema_of, validator_of, written,
};

/// The strings of a list of strings, as a set. No string occurs twice.
fn string_set(list: &Value) -> BTreeSet<String> {
    let Some(items) = list.as_array() else {
        panic!("{list} is not a list");
    };
    let strings: BTreeSet<String> = items
        .iter()
        .map(|item| match item.as_str() {
            Some(text) => text.to_string(),
            None => panic!("{item} is not a string"),
        })
        .collect();
    assert_eq!(strings.len(), items.len(), "{list} names a string twice");
    strings
}

fn set_of(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// The `required` list of a schema holds exactly these names. For no names the list may be
/// missing.
fn requires_exactly(schema: &Value, required: &[&str]) {
    match schema.get("required") {
        Some(list) => assert_eq!(string_set(list), set_of(required), "{schema}"),
        None => assert!(required.is_empty(), "{schema} has no required list"),
    }
}

/// The value is a string with at least one character.
fn is_a_text(description: Option<&Value>, what: &str) {
    match description.and_then(Value::as_str) {
        Some(text) => assert!(!text.is_empty(), "the description of {what} is empty"),
        None => panic!("{what} has no description that is a string"),
    }
}

/// Statement K7 for the request type `C`, with the members of the table of Q10.
fn is_the_schema_of_a_request<C: Command>(required: &[&str], optional: &[&str]) {
    let schema = schema_of::<C>();
    let name = C::NAME;

    assert_eq!(schema["type"], "object", "{name}");
    assert_eq!(schema["additionalProperties"], false, "{name}");
    is_a_text(schema.get("description"), name);

    let mut expected = set_of(required);
    expected.extend(set_of(optional));

    // For a type without members `properties` is missing or empty.
    let names: BTreeSet<String> = match schema.get("properties") {
        Some(Value::Object(properties)) => {
            for (member, property) in properties {
                is_a_text(property.get("description"), &format!("{name}.{member}"));
            }
            properties.keys().cloned().collect()
        }
        Some(other) => panic!("the properties of {name} are not an object: {other}"),
        None => BTreeSet::new(),
    };
    assert_eq!(names, expected, "{name}");

    requires_exactly(&schema, required);
}

#[test]
fn case_154_the_schema_of_a_request_is_a_closed_object_with_descriptions() {
    is_the_schema_of_a_request::<WorkflowListRequest>(&[], &["space"]);
    is_the_schema_of_a_request::<DaemonReloadRequest>(&[], &["space"]);
    is_the_schema_of_a_request::<WorkflowSchemaRequest>(&[], &[]);
    is_the_schema_of_a_request::<DaemonStatusRequest>(&[], &[]);

    is_the_schema_of_a_request::<SecretNamesRequest>(&["space"], &[]);
    is_the_schema_of_a_request::<SpaceVarsRequest>(&["space"], &[]);

    is_the_schema_of_a_request::<WorkflowShowRequest>(&["space", "workflow"], &[]);
    is_the_schema_of_a_request::<WorkflowDeleteRequest>(&["space", "workflow"], &[]);
    is_the_schema_of_a_request::<WorkflowPauseRequest>(&["space", "workflow"], &[]);
    is_the_schema_of_a_request::<WorkflowResumeRequest>(&["space", "workflow"], &[]);

    is_the_schema_of_a_request::<WorkflowCheckRequest>(&["space", "yaml"], &["source_root"]);
    is_the_schema_of_a_request::<WorkflowApplyRequest>(
        &["space", "yaml"],
        &["source_root", "base_version"],
    );
}

#[test]
fn case_155_the_schemas_carry_the_pattern_of_a_root_and_the_bounds_of_a_version() {
    let check = schema_of::<WorkflowCheckRequest>();
    let apply = schema_of::<WorkflowApplyRequest>();

    assert_eq!(check["properties"]["source_root"]["pattern"], "^/");
    assert_eq!(apply["properties"]["source_root"]["pattern"], "^/");

    let base_version = &apply["properties"]["base_version"];
    assert_eq!(
        base_version["minimum"].as_f64(),
        Some(0.0),
        "{base_version}"
    );
    assert_eq!(
        base_version["maximum"].as_f64(),
        Some(4_294_967_295.0),
        "{base_version}"
    );
}

/// `{"space":"sandbox","yaml":""}` with one more member, written as given.
fn apply_with(member: &str) -> String {
    format!(r#"{{"space":"sandbox","yaml":"",{member}}}"#)
}

#[test]
fn case_156_the_schema_of_a_request_accepts_the_examples_and_refuses_what_the_reader_refuses() {
    let list = validator_of::<WorkflowListRequest>();
    let reload = validator_of::<DaemonReloadRequest>();
    let schema = validator_of::<WorkflowSchemaRequest>();
    let status = validator_of::<DaemonStatusRequest>();
    let secrets = validator_of::<SecretNamesRequest>();
    let vars = validator_of::<SpaceVarsRequest>();
    let show = validator_of::<WorkflowShowRequest>();
    let pause = validator_of::<WorkflowPauseRequest>();
    let resume = validator_of::<WorkflowResumeRequest>();
    let delete = validator_of::<WorkflowDeleteRequest>();
    let check = validator_of::<WorkflowCheckRequest>();
    let apply = validator_of::<WorkflowApplyRequest>();

    // The texts of `Ex17`, each against every type that the example names for it.
    is_valid(&list, EX17_EMPTY);
    is_valid(&reload, EX17_EMPTY);
    is_valid(&schema, EX17_EMPTY);
    is_valid(&status, EX17_EMPTY);
    is_valid(&list, EX17_SPACE);
    is_valid(&reload, EX17_SPACE);
    is_valid(&secrets, EX17_SPACE);
    is_valid(&vars, EX17_SPACE);
    is_valid(&show, EX17_WORKFLOW);
    is_valid(&pause, EX17_WORKFLOW);
    is_valid(&resume, EX17_WORKFLOW);
    is_valid(&delete, EX17_DELETE);
    is_valid(&check, EX17_FILE);
    is_valid(&apply, EX17_FILE);
    is_valid(&check, EX17_CHECK_ROOT);
    is_valid(&apply, EX17_APPLY_FULL);

    is_valid(&list, r#"{"space":null}"#);
    is_valid(&reload, r#"{"space":null}"#);
    is_valid(&apply, r#"{"space":"sandbox","yaml":""}"#);
    is_valid(
        &apply,
        r#"{"space":"sandbox","yaml":"","source_root":null,"base_version":null}"#,
    );

    // What is not valid.
    is_not_valid(&list, r#"{"space":"Team"}"#);
    is_not_valid(&list, r#"{"limit":5}"#);
    is_not_valid(&schema, r#"{"space":"team"}"#);
    is_not_valid(&status, r#"{"x":1}"#);
    is_not_valid(&show, r#"{"space":"team"}"#);
    is_not_valid(&secrets, "{}");

    is_not_valid(&apply, r#"{"space":"sandbox"}"#);
    is_not_valid(&apply, &apply_with(r#""workflow":"w""#));
    is_not_valid(&apply, &apply_with(r#""draft":true"#));
    is_not_valid(&apply, &apply_with(r#""source_root":"rel""#));
    is_not_valid(&apply, &apply_with(r#""source_root":"""#));
    is_not_valid(&apply, &apply_with(r#""base_version":-1"#));
    is_not_valid(&apply, &apply_with(r#""base_version":4294967296"#));
    is_not_valid(&apply, &apply_with(r#""base_version":"2""#));

    is_not_valid(&check, &apply_with(r#""base_version":1"#));
    is_not_valid(&check, &apply_with(r#""source_root":"./x""#));

    // The same texts with a member that the schema takes are valid: each of the texts above
    // is refused for the member it adds.
    is_valid(&apply, &apply_with(r#""source_root":"/r""#));
    is_valid(&apply, &apply_with(r#""base_version":1"#));
    is_valid(&check, &apply_with(r#""source_root":"/x""#));
}

/// The body decodes as a request of `C` and is valid against the schema of `C`.
fn is_read_and_valid<C: Command + Debug>(body: &str) {
    let _: C = accepted(body);
    is_valid(&validator_of::<C>(), body);
}

#[test]
fn case_157_a_body_that_decodes_is_valid_and_one_case_is_wider() {
    // The texts of `Ex17`.
    is_read_and_valid::<WorkflowListRequest>(EX17_EMPTY);
    is_read_and_valid::<DaemonReloadRequest>(EX17_EMPTY);
    is_read_and_valid::<WorkflowSchemaRequest>(EX17_EMPTY);
    is_read_and_valid::<DaemonStatusRequest>(EX17_EMPTY);
    is_read_and_valid::<WorkflowListRequest>(EX17_SPACE);
    is_read_and_valid::<DaemonReloadRequest>(EX17_SPACE);
    is_read_and_valid::<SecretNamesRequest>(EX17_SPACE);
    is_read_and_valid::<SpaceVarsRequest>(EX17_SPACE);
    is_read_and_valid::<WorkflowShowRequest>(EX17_WORKFLOW);
    is_read_and_valid::<WorkflowPauseRequest>(EX17_WORKFLOW);
    is_read_and_valid::<WorkflowResumeRequest>(EX17_WORKFLOW);
    is_read_and_valid::<WorkflowDeleteRequest>(EX17_DELETE);
    is_read_and_valid::<WorkflowCheckRequest>(EX17_FILE);
    is_read_and_valid::<WorkflowApplyRequest>(EX17_FILE);
    is_read_and_valid::<WorkflowCheckRequest>(EX17_CHECK_ROOT);
    is_read_and_valid::<WorkflowApplyRequest>(EX17_APPLY_FULL);

    // The accepted bodies of case 148.
    is_read_and_valid::<WorkflowListRequest>(r#"{"space":null}"#);
    is_read_and_valid::<DaemonReloadRequest>(r#"{"space":null}"#);
    let bodies = [
        r#"{"space":"team","yaml":"","source_root":null,"base_version":null}"#,
        r#"{"space":"sandbox","yaml":"x","base_version":7}"#,
        r#"{"space":"sandbox","yaml":"x","source_root":"/r"}"#,
        r#"{"space":"team","yaml":"not yaml: ["}"#,
    ];
    for body in bodies {
        is_read_and_valid::<WorkflowApplyRequest>(body);
    }
    is_read_and_valid::<WorkflowCheckRequest>(bodies[2]);
    is_read_and_valid::<WorkflowCheckRequest>(bodies[3]);

    // The accepted bodies of case 149.
    for root in ["/", "/home/bob/reports", "/a/../b/", "//x", "/ü b"] {
        let body = written(&json!({"space": "team", "yaml": "x", "source_root": root}));
        is_read_and_valid::<WorkflowApplyRequest>(&body);
        is_read_and_valid::<WorkflowCheckRequest>(&body);
    }

    // The accepted bodies of case 150.
    for version in ["0", "7", "4294967295"] {
        let body = format!(r#"{{"space":"team","yaml":"x","base_version":{version}}}"#);
        is_read_and_valid::<WorkflowApplyRequest>(&body);
    }

    // The one more case in which the schema is wider than the reader: a whole number
    // written with a zero fraction.
    let wider = r#"{"space":"sandbox","yaml":"","base_version":2.0}"#;
    is_valid(&validator_of::<WorkflowApplyRequest>(), wider);
    bad_request::<WorkflowApplyRequest>(wider);
}

/// Statement K11 for the root of the schema of `T`.
fn is_a_closed_object<T: JsonSchema>(required: &[&str]) {
    let schema = schema_of::<T>();
    assert_eq!(schema["type"], "object", "{schema}");
    assert_eq!(schema["additionalProperties"], false, "{schema}");
    assert!(schema.get("required").is_some(), "{schema}");
    requires_exactly(&schema, required);
}

/// The document is valid against the schema of `T`, and with a member `x` at the top it is
/// not.
fn is_a_value_of<T: JsonSchema>(document: &str) {
    let validator = validator_of::<T>();
    is_valid(&validator, document);
    let mut wider: Value = read(document);
    match wider.as_object_mut() {
        Some(members) => members.insert("x".to_string(), json!(1)),
        None => panic!("{document} is not an object"),
    };
    assert!(!validator.is_valid(&wider), "{wider} is valid");
}

/// The schema of `T` names exactly these texts, each once, in one of the two shapes of
/// statement S4 of 012: a root with `"type": "string"` and an `enum` list, or a root with a
/// `oneOf` list whose entries each have `"type": "string"` and an `enum` list or a `const`.
fn names_the_texts<T: JsonSchema>(texts: &[&str]) {
    let root = schema_of::<T>();
    let entries: Vec<&Value> = match root.get("oneOf") {
        Some(Value::Array(entries)) => entries.iter().collect(),
        Some(other) => panic!("oneOf is not a list: {other}"),
        None => vec![&root],
    };

    let mut found: Vec<String> = Vec::new();
    for entry in entries {
        assert_eq!(entry["type"], "string", "{root}");
        assert!(
            entry.get("enum").is_some() || entry.get("const").is_some(),
            "{entry} has neither enum nor const"
        );
        if let Some(list) = entry.get("enum") {
            let Some(items) = list.as_array() else {
                panic!("enum is not a list: {list}");
            };
            for item in items {
                match item.as_str() {
                    Some(text) => found.push(text.to_string()),
                    None => panic!("{item} is not a string"),
                }
            }
        }
        if let Some(constant) = entry.get("const") {
            match constant.as_str() {
                Some(text) => found.push(text.to_string()),
                None => panic!("{constant} is not a string"),
            }
        }
    }
    found.sort();

    let mut expected: Vec<String> = texts.iter().map(|text| (*text).to_string()).collect();
    expected.sort();
    assert_eq!(found, expected, "{root}");

    // The schema, written as text, holds each text in quotes.
    let text = written(&root);
    for expected in texts {
        assert!(text.contains(&format!("\"{expected}\"")), "{text}");
    }
}

#[test]
fn case_158_the_schemas_of_the_answers_are_closed_objects_and_accept_the_examples() {
    // The nineteen types of the table of J1.
    is_a_closed_object::<AcceptedVersion>(&[
        "version",
        "hash",
        "accepted_at",
        "accepted_by",
        "through",
    ]);
    is_a_closed_object::<PauseChange>(&["at", "by"]);
    is_a_closed_object::<ScheduleStatus>(&["paused", "active"]);
    is_a_closed_object::<WorkflowSummary>(&["space", "workflow", "accepted", "schedule"]);
    is_a_closed_object::<WorkflowDetail>(&["summary", "definition", "yaml"]);
    is_a_closed_object::<WorkflowListResponse>(&["workflows"]);
    is_a_closed_object::<WorkflowSchemaResponse>(&["schema"]);
    is_a_closed_object::<CheckFinding>(&["layer", "message"]);
    is_a_closed_object::<CheckedCommand>(&["step"]);
    is_a_closed_object::<CheckReport>(&["layers", "findings", "commands"]);
    is_a_closed_object::<WorkflowApplyResponse>(&["space", "workflow", "outcome", "accepted"]);
    is_a_closed_object::<WorkflowDeleteResponse>(&["space", "workflow", "deleted"]);
    is_a_closed_object::<StepLoad>(&["limit", "running", "waiting"]);
    is_a_closed_object::<SpaceStatus>(&[
        "space",
        "level",
        "managed_by",
        "timezone",
        "schedules_on",
        "pools",
    ]);
    is_a_closed_object::<DaemonStatus>(&["version", "steps", "spaces"]);
    is_a_closed_object::<ReloadedFile>(&["space", "file", "outcome", "findings"]);
    is_a_closed_object::<DaemonReloadResponse>(&["files"]);
    is_a_closed_object::<SecretNamesResponse>(&["space", "secrets"]);
    is_a_closed_object::<SpaceVarsResponse>(&["space", "vars"]);

    // The examples: `Ex15`, `Ex16`, `Ex18` to `Ex25` and `Ex27`.
    for text in [EX15_1, EX15_2, EX15_3, EX15_4] {
        is_a_value_of::<WorkflowSummary>(text);
    }
    is_a_value_of::<WorkflowDetail>(EX16_1);
    is_a_value_of::<WorkflowDetail>(EX16_2);
    is_a_value_of::<WorkflowListResponse>(EX18_EMPTY);
    is_a_value_of::<WorkflowListResponse>(EX18_THREE);
    for text in [EX19_1, EX19_2, EX19_3, EX19_4] {
        is_a_value_of::<CheckReport>(text);
    }
    for text in [EX20_1, EX20_2, EX20_3] {
        is_a_value_of::<WorkflowApplyResponse>(text);
    }
    is_a_value_of::<WorkflowDeleteResponse>(EX21);
    is_a_value_of::<DaemonStatus>(EX22_1);
    is_a_value_of::<DaemonStatus>(EX22_2);
    is_a_value_of::<DaemonReloadResponse>(EX23_1);
    is_a_value_of::<DaemonReloadResponse>(EX23_2);
    is_a_value_of::<SecretNamesResponse>(EX24[0]);
    is_a_value_of::<SecretNamesResponse>(EX24[1]);
    is_a_value_of::<SpaceVarsResponse>(EX24[2]);
    is_a_value_of::<SpaceVarsResponse>(EX24[3]);
    let ex25 = written(&WorkflowSchemaResponse {
        schema: workflow_schema(),
    });
    is_a_value_of::<WorkflowSchemaResponse>(&ex25);
    is_a_value_of::<DaemonReloadResponse>(EX27);

    // What is not valid.
    is_not_valid(&validator_of::<WorkflowListResponse>(), "{}");
    is_not_valid(
        &validator_of::<WorkflowSchemaResponse>(),
        r#"{"schema":"x"}"#,
    );

    let report = validator_of::<CheckReport>();
    is_not_valid(
        &report,
        r#"{"layers":["syntax"],"findings":[],"commands":[]}"#,
    );
    is_not_valid(&report, r#"{"layers":[],"findings":[]}"#);
    is_valid(
        &report,
        r#"{"layers":["file"],"findings":[],"commands":[]}"#,
    );

    let status = validator_of::<DaemonStatus>();
    assert_eq!(EX22_1.matches(r#""api""#).count(), 1);
    is_not_valid(&status, &EX22_1.replace(r#""api""#, r#""git""#));
    assert_eq!(EX22_1.matches(r#""browsers""#).count(), 2);
    is_not_valid(&status, &EX22_1.replace(r#""browsers""#, r#""Browsers""#));

    let secrets = validator_of::<SecretNamesResponse>();
    is_not_valid(&secrets, r#"{"space":"team","secrets":["token"]}"#);
    let vars = validator_of::<SpaceVarsResponse>();
    is_not_valid(&vars, r#"{"space":"team","vars":{"bucket":"exports"}}"#);

    // The one case in which a schema is narrower than the reader: a name twice.
    let twice = r#"{"space":"team","secrets":["A","A"]}"#;
    is_not_valid(&secrets, twice);
    let read_once: SecretNamesResponse = read(twice);
    assert_eq!(read_once.secrets.len(), 1);
    assert_eq!(written(&read_once), r#"{"space":"team","secrets":["A"]}"#);

    // The four enums.
    names_the_texts::<CheckLayer>(&["file", "environment", "probe"]);
    names_the_texts::<ApplyOutcome>(&["created", "replaced", "unchanged"]);
    names_the_texts::<ManagedBy>(&["folder", "api"]);
    names_the_texts::<ReloadOutcome>(&["accepted", "rejected", "removed"]);
}

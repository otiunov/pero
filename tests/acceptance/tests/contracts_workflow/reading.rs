//! Cases 33 to 47: reading a workflow (specification, R1 to R15 and G4).

use pero_contracts::workflow::{
    Concurrency, Defaults, EnvNameError, Hook, Notify, NotifyMode, OnOverlap, ParamDef,
    ParamNameError, ParamType, ParamValue, ParamValueError, ResultCheck, Retries, Schedule, Step,
    WORKFLOW_FORMAT, Workflow,
};
use pero_contracts::{Duration, FormatVersion, FormatVersionError, NameError};

use crate::support::{
    EXAMPLE, MIN, NULLS, assert_fails_with, json_error, json_value, minv, nz, pool, read,
    read_error, s, schema_errors, secret, secs, step, step_id, t, text, unchecked_documents,
    valid_documents, var, workflow_name, workflow_validator,
};

/// `{format: F, name: w, steps: []}` of case 39.
fn with_format(format: &str) -> String {
    format!("{{format: {format}, name: w, steps: []}}")
}

#[test]
fn case_33_the_smallest_document_reads_with_every_other_field_absent() {
    assert_eq!(read(MIN), minv());
    assert_eq!(
        read("{format: 1, name: w, steps: [{id: a, run: echo}]}"),
        minv()
    );
}

#[test]
fn case_34_the_example_reads_and_every_field_holds_what_the_file_says() {
    let w = read(EXAMPLE);

    assert_eq!(w.format, FormatVersion::V1);
    assert_eq!(w.name, workflow_name("portal-export"));
    assert_eq!(
        w.description.as_deref(),
        Some("Daily data export from the portal")
    );
    assert_eq!(w.vars, [var("PORTAL_API_URL")]);

    assert_eq!(w.params.len(), 2);
    assert_eq!(
        w.params["full_refresh"],
        ParamDef {
            kind: ParamType::Bool,
            choices: Vec::new(),
            default: ParamValue::Bool(false),
            description: Some("Reload all data".to_string()),
        }
    );
    assert_eq!(
        w.params["region"],
        ParamDef {
            kind: ParamType::Choice,
            choices: vec!["eu".to_string(), "us".to_string()],
            default: text("eu"),
            description: None,
        }
    );

    assert_eq!(
        w.schedule,
        Some(Schedule {
            cron: "0 3 * * *".to_string(),
            timezone: Some("Europe/Warsaw".to_string()),
            enabled: Some(true),
        })
    );
    assert_eq!(
        w.concurrency,
        Some(Concurrency {
            max_runs: Some(nz(1)),
            on_overlap: Some(OnOverlap::Skip),
        })
    );
    assert_eq!(
        w.defaults,
        Some(Defaults {
            timeout: Some(secs(600)),
            retries: Some(Retries {
                attempts: Some(nz(3)),
                delay: Some(secs(30)),
                backoff: Some(nz(2)),
            }),
        })
    );

    let fetch = Step {
        id: step_id("fetch"),
        needs: Vec::new(),
        workdir: Some("tasks/portal".to_string()),
        run: "uv run fetch.py".to_string(),
        timeout: None,
        retries: None,
        grace: None,
        secrets: vec![secret("PORTAL_TOKEN")],
        pool: None,
        probe: Some("uv run fetch.py --check".to_string()),
        check: Some(ResultCheck {
            file: "result.json".to_string(),
            schema: "schemas/fetch.schema.json".to_string(),
        }),
        safe_to_restart: None,
    };
    let decide = Step {
        id: step_id("decide"),
        needs: vec![step_id("fetch")],
        workdir: Some("tasks/portal".to_string()),
        run: "uv run decide.py".to_string(),
        timeout: Some(secs(60)),
        retries: None,
        grace: None,
        secrets: Vec::new(),
        pool: None,
        probe: None,
        check: None,
        safe_to_restart: None,
    };
    let scrape = Step {
        id: step_id("scrape"),
        needs: vec![step_id("decide")],
        workdir: Some("tasks/agent".to_string()),
        run: "npx scrape-agent".to_string(),
        timeout: Some(secs(1800)),
        retries: Some(Retries {
            attempts: Some(nz(1)),
            delay: None,
            backoff: None,
        }),
        grace: Some(secs(120)),
        secrets: Vec::new(),
        pool: Some(pool("browsers")),
        probe: None,
        check: None,
        safe_to_restart: Some(false),
    };
    let publish = Step {
        id: step_id("publish"),
        needs: vec![step_id("scrape")],
        workdir: Some("./publish".to_string()),
        run: "uv run publish.py --region $PERO_PARAM_REGION".to_string(),
        timeout: None,
        retries: None,
        grace: None,
        secrets: Vec::new(),
        pool: None,
        probe: None,
        check: None,
        safe_to_restart: None,
    };
    assert_eq!(w.steps.len(), 4);
    assert_eq!(w.steps[0], fetch);
    assert_eq!(w.steps[1], decide);
    assert_eq!(w.steps[2], scrape);
    assert_eq!(w.steps[3], publish);

    assert_eq!(
        w.on_success,
        [Hook {
            workdir: None,
            run: "./archive_files.sh".to_string(),
            timeout: None,
            secrets: Vec::new(),
        }]
    );
    assert_eq!(
        w.on_failure,
        [Hook {
            workdir: None,
            run: "./quarantine_files.sh".to_string(),
            timeout: None,
            secrets: Vec::new(),
        }]
    );
    assert_eq!(
        w.always,
        [Hook {
            workdir: None,
            run: "./cleanup.sh".to_string(),
            timeout: Some(secs(300)),
            secrets: Vec::new(),
        }]
    );

    let slack = Hook {
        workdir: Some("hooks".to_string()),
        run: "./notify_slack.sh".to_string(),
        timeout: None,
        secrets: vec![secret("SLACK_WEBHOOK")],
    };
    assert_eq!(
        w.notify,
        Some(Notify {
            mode: Some(NotifyMode::Extend),
            failed: vec![
                slack.clone(),
                Hook {
                    workdir: None,
                    run: "./start_investigation_agent.sh".to_string(),
                    timeout: None,
                    secrets: Vec::new(),
                },
            ],
            recovered: vec![slack],
        })
    );
}

#[test]
fn case_35_an_unknown_field_fails_in_each_of_the_ten_file_types() {
    let cases = [
        (t(&["timout: 1m"]), "timout"),
        (t(&["version: 3"]), "version"),
        (t(&["timeout: 1m"]), "timeout"),
        (s(&["timout: 1m"]), "timout"),
        (s(&["description: Fetch"]), "description"),
        (t(&["schedule: {cron: x, zone: UTC}"]), "zone"),
        (t(&["concurrency: {max: 1}"]), "max"),
        (t(&["defaults: {workdir: x}"]), "workdir"),
        (t(&["defaults: {grace: 1m}"]), "grace"),
        (t(&["defaults: {retries: {tries: 3}}"]), "tries"),
        (s(&["retries: {tries: 3}"]), "tries"),
        (s(&["check: {file: a, schema: b, mode: x}"]), "mode"),
        (
            t(&["on_success: [{run: x, retries: {attempts: 2}}]"]),
            "retries",
        ),
        (t(&["on_failure: [{run: x, id: h}]"]), "id"),
        (t(&["always: [{run: x, pool: p}]"]), "pool"),
        (t(&["notify: {on_failure: [{run: x}]}"]), "on_failure"),
        (t(&["notify: {failed: [{run: x, needs: [a]}]}"]), "needs"),
        (
            t(&["params: {p: {type: string, default: x, required: true}}"]),
            "required",
        ),
    ];

    for (document, name) in &cases {
        assert_fails_with(document, &format!("unknown field `{name}`"));
    }
}

#[test]
fn case_36_a_missing_required_field_fails_and_is_named() {
    let cases = [
        ("{name: w, steps: []}".to_string(), "format"),
        ("{format: 1, steps: []}".to_string(), "name"),
        ("{format: 1, name: w}".to_string(), "steps"),
        (
            "{format: 1, name: w, steps: [{run: echo}]}".to_string(),
            "id",
        ),
        ("{format: 1, name: w, steps: [{id: a}]}".to_string(), "run"),
        (t(&["schedule: {enabled: true}"]), "cron"),
        (t(&["on_success: [{workdir: hooks}]"]), "run"),
        (t(&["notify: {failed: [{timeout: 1m}]}"]), "run"),
        (s(&["check: {schema: s.json}"]), "file"),
        (s(&["check: {file: r.json}"]), "schema"),
        (t(&["params: {p: {default: x}}"]), "type"),
        (t(&["params: {p: {type: string}}"]), "default"),
    ];

    for (document, name) in &cases {
        assert_fails_with(document, &format!("missing field `{name}`"));
    }
}

#[test]
fn case_37_null_means_absent_for_an_optional_scalar_or_block() {
    assert_eq!(read(NULLS), minv());

    let a = read(&t(&[
        "schedule: {cron: x, timezone: ~, enabled: ~}",
        "concurrency: {max_runs: ~, on_overlap: ~}",
        "defaults: {timeout: ~, retries: {attempts: ~, delay: ~, backoff: ~}}",
        "notify: {mode: ~}",
        "params: {p: {type: string, default: x, description: ~}}",
        "on_success: [{run: x, workdir: ~, timeout: ~}]",
    ]));
    assert_eq!(
        a.schedule,
        Some(Schedule {
            cron: "x".to_string(),
            timezone: None,
            enabled: None,
        })
    );
    assert_eq!(
        a.concurrency,
        Some(Concurrency {
            max_runs: None,
            on_overlap: None,
        })
    );
    assert_eq!(
        a.defaults,
        Some(Defaults {
            timeout: None,
            retries: Some(Retries {
                attempts: None,
                delay: None,
                backoff: None,
            }),
        })
    );
    assert_eq!(
        a.notify,
        Some(Notify {
            mode: None,
            failed: Vec::new(),
            recovered: Vec::new(),
        })
    );
    assert_eq!(a.params["p"].description, None);
    assert_eq!(
        a.on_success,
        [Hook {
            workdir: None,
            run: "x".to_string(),
            timeout: None,
            secrets: Vec::new(),
        }]
    );

    // An empty block is `Some` with every field absent, which is not `None`.
    let b = read(&valid_documents()[5]);
    assert_eq!(
        b.concurrency,
        Some(Concurrency {
            max_runs: None,
            on_overlap: None,
        })
    );
    assert_eq!(
        b.defaults,
        Some(Defaults {
            timeout: None,
            retries: None,
        })
    );
    assert_eq!(
        b.notify,
        Some(Notify {
            mode: None,
            failed: Vec::new(),
            recovered: Vec::new(),
        })
    );
    assert_ne!(b, minv());
}

#[test]
fn case_38_an_empty_list_or_map_reads_as_empty_and_null_or_a_scalar_in_its_place_fails() {
    assert_eq!(read(&valid_documents()[4]), minv());
    assert_eq!(read(&s(&["needs: []", "secrets: []"])), minv());

    let c = read(&t(&[
        "notify: {failed: [], recovered: []}",
        "params: {p: {type: choice, choices: [], default: x}}",
    ]));
    assert_eq!(
        c.notify,
        Some(Notify {
            mode: None,
            failed: Vec::new(),
            recovered: Vec::new(),
        })
    );
    assert!(c.params["p"].choices.is_empty());

    let failing = [
        t(&["vars:"]),
        t(&["vars: ~"]),
        t(&["params:"]),
        t(&["on_success:"]),
        t(&["on_failure: null"]),
        t(&["always: ~"]),
        t(&["notify: {failed: ~}"]),
        t(&["notify: {recovered: ~}"]),
        s(&["needs:"]),
        s(&["secrets: ~"]),
        t(&["params: {p: {type: choice, default: x, choices: ~}}"]),
        "{format: 1, name: w, steps: ~}".to_string(),
        t(&["vars: PORTAL"]),
        s(&["needs: b"]),
        s(&["secrets: TOKEN"]),
        t(&["on_success: ./a.sh"]),
        t(&["params: {p: {type: choice, default: x, choices: x}}"]),
    ];
    for document in &failing {
        read_error(document);
    }
}

#[test]
fn case_39_only_format_1_reads() {
    let newer = FormatVersionError::Unsupported {
        found: 2,
        newest: 1,
    }
    .to_string();
    assert_eq!(
        newer,
        "format version 2 is newer than this version of Pero reads (up to 1)"
    );
    assert_fails_with(&with_format("2"), &newer);
    assert_fails_with(
        &with_format("4294967295"),
        "format version 4294967295 is newer than this version of Pero reads (up to 1)",
    );
    assert_fails_with(
        &with_format("0"),
        "format version 0 is not valid: versions start at 1",
    );

    for format in ["\"1\"", "1.0", "v1", "-1", "4294967296", "~", "[1]"] {
        read_error(&with_format(format));
    }

    assert_eq!(read(&with_format("1")).format, WORKFLOW_FORMAT);

    let message = json_error::<Workflow>(r#"{"format":2,"name":"w","steps":[]}"#);
    assert!(message.contains(&newer), "{message}");
    json_error::<Workflow>(r#"{"format":"1","name":"w","steps":[]}"#);
    json_error::<Workflow>(r#"{"format":1.0,"name":"w","steps":[]}"#);
}

#[test]
fn case_40_max_runs_attempts_and_backoff_read_a_whole_number_from_1() {
    for value in ["0", "-1", "1.5", "\"3\"", "three", "4294967296", "[3]"] {
        read_error(&s(&[&format!("retries: {{attempts: {value}}}")]));
        read_error(&s(&[&format!("retries: {{backoff: {value}}}")]));
        read_error(&t(&[&format!(
            "defaults: {{retries: {{attempts: {value}}}}}"
        )]));
        read_error(&t(&[&format!(
            "defaults: {{retries: {{backoff: {value}}}}}"
        )]));
        read_error(&t(&[&format!("concurrency: {{max_runs: {value}}}")]));
    }

    let d = read(&t(&[
        "concurrency: {max_runs: 4294967295}",
        "defaults: {retries: {attempts: 4294967295, backoff: 4294967295}}",
    ]));
    assert_eq!(d.concurrency.unwrap().max_runs, Some(nz(u32::MAX)));
    assert_eq!(
        d.defaults.unwrap().retries,
        Some(Retries {
            attempts: Some(nz(u32::MAX)),
            delay: None,
            backoff: Some(nz(u32::MAX)),
        })
    );

    let e = read(&s(&["retries: {attempts: 1, backoff: 1}"]));
    assert_eq!(
        e.steps[0].retries,
        Some(Retries {
            attempts: Some(nz(1)),
            delay: None,
            backoff: Some(nz(1)),
        })
    );
}

#[test]
fn case_41_an_enum_field_reads_its_values_in_lower_case_only() {
    for value in ["wait", "Skip"] {
        assert_fails_with(
            &t(&[&format!("concurrency: {{on_overlap: {value}}}")]),
            &format!("unknown variant `{value}`"),
        );
    }
    for (value, expected) in [("skip", OnOverlap::Skip), ("queue", OnOverlap::Queue)] {
        let w = read(&t(&[&format!("concurrency: {{on_overlap: {value}}}")]));
        assert_eq!(w.concurrency.unwrap().on_overlap, Some(expected));
    }
    read_error(&t(&["concurrency: {on_overlap: [skip]}"]));

    for value in ["append", "EXTEND"] {
        assert_fails_with(
            &t(&[&format!("notify: {{mode: {value}}}")]),
            &format!("unknown variant `{value}`"),
        );
    }
    for (value, expected) in [
        ("extend", NotifyMode::Extend),
        ("replace", NotifyMode::Replace),
    ] {
        let w = read(&t(&[&format!("notify: {{mode: {value}}}")]));
        assert_eq!(w.notify.unwrap().mode, Some(expected));
    }
    read_error(&t(&["notify: {mode: {extend: 1}}"]));

    assert_fails_with(
        &t(&["params: {p: {type: boolean, default: true}}"]),
        "unknown variant `boolean`",
    );
    assert_fails_with(
        &t(&["params: {p: {type: integer, default: 1}}"]),
        "unknown variant `integer`",
    );
    assert_fails_with(
        &t(&["params: {p: {type: String, default: x}}"]),
        "unknown variant `String`",
    );
    for (value, expected) in [
        ("string", ParamType::String),
        ("number", ParamType::Number),
        ("bool", ParamType::Bool),
        ("choice", ParamType::Choice),
    ] {
        let w = read(&t(&[&format!(
            "params: {{p: {{type: {value}, default: x}}}}"
        )]));
        assert_eq!(w.params["p"].kind, expected);
    }
}

#[test]
fn case_42_a_duration_field_reads_the_text_form_of_a_duration() {
    let cases = [
        (s(&["timeout: 30"]), "duration \"30\" is malformed"),
        (s(&["timeout: 1h30m"]), "duration \"1h30m\" is malformed"),
        (s(&["grace: 5 s"]), "duration \"5 s\" is malformed"),
        (
            t(&["defaults: {timeout: ten}"]),
            "duration \"ten\" is malformed",
        ),
        (
            t(&["defaults: {retries: {delay: 0.5s}}"]),
            "duration \"0.5s\" is malformed",
        ),
        (
            s(&["retries: {delay: 500ms}"]),
            "duration \"500ms\" is malformed",
        ),
        (
            t(&["on_success: [{run: x, timeout: 1w}]"]),
            "duration \"1w\" is malformed",
        ),
        (
            s(&["timeout: 18446744073709551616s"]),
            "duration \"18446744073709551616s\" is too large",
        ),
    ];
    for (document, expected) in &cases {
        assert_fails_with(document, expected);
    }

    let f = read(&s(&["timeout: 0s", "grace: 0s", "retries: {delay: 1d}"]));
    assert_eq!(f.steps[0].timeout, Some(Duration::ZERO));
    assert_eq!(f.steps[0].grace, Some(Duration::ZERO));
    assert_eq!(f.steps[0].retries.unwrap().delay, Some(secs(86_400)));

    let g = read(&t(&["defaults: {timeout: 90m}"]));
    assert_eq!(g.defaults.unwrap().timeout, Some(secs(5400)));
}

#[test]
fn case_43_a_name_that_breaks_its_rule_fails_with_the_text_of_the_typed_error() {
    let name_error = |what: &'static str, value: &str, character: char, position: usize| {
        NameError::InvalidCharacter {
            what,
            value: value.to_string(),
            character,
            position,
        }
        .to_string()
    };
    let env_error = |what: &'static str, value: &str, character: char, position: usize| {
        EnvNameError::InvalidCharacter {
            what,
            value: value.to_string(),
            character,
            position,
        }
        .to_string()
    };
    let param_error = |value: &str, character: char, position: usize| {
        ParamNameError::InvalidCharacter {
            value: value.to_string(),
            character,
            position,
        }
        .to_string()
    };

    let cases = [
        (
            "{format: 1, name: Portal, steps: []}".to_string(),
            name_error("workflow name", "Portal", 'P', 0),
        ),
        (
            "{format: 1, name: w, steps: [{id: Fetch data, run: echo}]}".to_string(),
            name_error("step id", "Fetch data", 'F', 0),
        ),
        (s(&["needs: [a.b]"]), name_error("step id", "a.b", '.', 1)),
        (
            s(&["pool: Browsers"]),
            name_error("pool name", "Browsers", 'B', 0),
        ),
        (
            s(&["pool: \"\""]),
            NameError::Empty { what: "pool name" }.to_string(),
        ),
        (
            s(&["secrets: [portal_token]"]),
            env_error("secret name", "portal_token", 'p', 0),
        ),
        (
            t(&["on_success: [{run: x, secrets: [A-B]}]"]),
            env_error("secret name", "A-B", '-', 1),
        ),
        (
            t(&["vars: [PORTAL_API_URL, 9LIVES]"]),
            env_error("variable name", "9LIVES", '9', 0),
        ),
        (
            t(&["params: {Region: {type: string, default: x}}"]),
            param_error("Region", 'R', 0),
        ),
        (
            t(&["params: {full-refresh: {type: bool, default: true}}"]),
            param_error("full-refresh", '-', 4),
        ),
    ];

    for (document, expected) in &cases {
        assert_fails_with(document, expected);
    }
}

#[test]
fn case_44_a_value_of_the_wrong_shape_fails() {
    let failing = [
        s(&["retries: [3, 30s, 2]"]),
        s(&["retries: 3"]),
        s(&["check: [a, b]"]),
        s(&["check: result.json"]),
        t(&["schedule: \"0 3 * * *\""]),
        t(&["concurrency: 1"]),
        t(&["defaults: 10m"]),
        t(&["on_success: [./a.sh]"]),
        t(&["on_success: {run: ./a.sh}"]),
        t(&["notify: [{run: x}]"]),
        t(&["params: [{name: p}]"]),
        t(&["params: {p: string}"]),
        "{format: 1, name: w, steps: {a: {run: echo}}}".to_string(),
        "{format: 1, name: w, steps: [a]}".to_string(),
        "{format: 1, name: w, steps: [[a]]}".to_string(),
        "{format: 1, name: w, steps: [{id: a, run: [echo, a]}]}".to_string(),
        "{format: 1, name: w, steps: [{id: {a: b}, run: echo}]}".to_string(),
        s(&["workdir: [x]"]),
        "{format: 1, name: [w], steps: []}".to_string(),
    ];

    for document in &failing {
        read_error(document);
    }
}

#[test]
fn case_45_a_document_whose_root_is_not_a_mapping_fails() {
    for document in ["- a\n- b\n", "hello\n", "", "~\n", "[]\n", "42\n"] {
        read_error(document);
    }
}

#[test]
fn case_46_json_reads_a_workflow_with_the_differences_of_json() {
    let reading = [
        r#"{"format":1,"name":"w","steps":[{"id":"a","run":"echo"}]}"#,
        r#"{"format":1,"name":"w","description":null,"vars":[],"steps":[{"id":"a","run":"echo","timeout":null,"needs":[]}]}"#,
    ];
    for json in reading {
        assert_eq!(
            serde_json::from_str::<Workflow>(json).unwrap(),
            minv(),
            "{json}"
        );
    }

    let failing_with = [
        (
            r#"{"format":1,"name":"w","name":"v","steps":[]}"#,
            "duplicate field `name`",
        ),
        (
            r#"{"format":1,"name":"w","steps":[{"id":"a","run":"x","run":"y"}]}"#,
            "duplicate field `run`",
        ),
        (
            r#"{"format":1,"name":"w","steps":[{"id":"a","run":"x","when":{}}]}"#,
            "unknown field `when`",
        ),
        (
            r#"{"format":1,"name":"w","steps":[],"timout":"1m"}"#,
            "unknown field `timout`",
        ),
        (r#"{"format":1,"name":"w"}"#, "missing field `steps`"),
    ];
    for (json, expected) in failing_with {
        let message = json_error::<Workflow>(json);
        assert!(message.contains(expected), "{json}: {message}");
    }

    let failing = [
        r#"{"format":1,"name":"w","steps":[{"id":7,"run":"x"}]}"#,
        r#"{"format":1,"name":"w","steps":[{"id":"a","run":7}]}"#,
        r#"{"format":1,"name":"w","steps":[{"id":"a","run":true}]}"#,
        r#"{"format":1,"name":"w","steps":[{"id":"a","run":"x","timeout":30}]}"#,
        r#"{"format":1,"name":"w","steps":[{"id":"a","run":"x","needs":null}]}"#,
        r#"{"format":1,"name":"w","steps":[{"id":"a","run":"x","safe_to_restart":"true"}]}"#,
        r#"{"format":1,"name":"w","steps":[{"id":"a","run":"x","retries":{"attempts":"3"}}]}"#,
        r#"{"format":1,"name":7,"steps":[]}"#,
        r#"{"format":1,"name":"w","steps":[],"description":12}"#,
        r#"{"format":1,"name":"w","steps":null}"#,
    ];
    for json in failing {
        json_error::<Workflow>(json);
    }
}

#[test]
fn case_47_reading_leaves_the_checks_of_other_tasks_undone() {
    let documents = unchecked_documents();
    assert_eq!(documents.len(), 24);

    let validator = workflow_validator();
    for (index, document) in documents.iter().enumerate() {
        let number = index + 1;
        read(document);
        let value = json_value(document);
        assert!(
            validator.is_valid(&value),
            "UNCHECKED {number} does not pass the schema: {:?}\n{document}",
            schema_errors(&validator, &value)
        );
    }

    let u18 = read(&documents[17]);
    let p = &u18.params["p"];
    assert_eq!(
        p.check_value(&p.default),
        Err(ParamValueError::WrongType {
            expected: ParamType::Bool,
            value: text("eu"),
        })
    );

    let u20 = read(&documents[19]);
    let p = &u20.params["p"];
    assert_eq!(
        p.check_value(&p.default),
        Err(ParamValueError::NotAChoice {
            value: "a".to_string(),
            choices: Vec::new(),
        })
    );

    let twice = read(&documents[1]).steps;
    assert_eq!(twice, [step("a", "echo"), step("a", "echo")]);

    let needs = &read(&documents[4]).steps[0].needs;
    assert_eq!(*needs, [step_id("b"), step_id("b")]);
}

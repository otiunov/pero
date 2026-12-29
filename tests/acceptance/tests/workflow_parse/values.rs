//! Cases 131 to 172: values (V1 to V9). Case 154 is left out on purpose: see `main.rs`.

use pero_contracts::workflow::{
    Concurrency, Defaults, Notify, OnOverlap, ParamName, ParamValue, PoolName, Retries, SecretName,
    VarName,
};
use pero_contracts::{Duration, StepId, WorkflowName};
use pero_workflow::Place;

use crate::support::{
    A_LIST, A_MAPPING, A_SINGLE_VALUE, NULL_TEXT, assert_invalid, assert_reads_as, at,
    contract_message, invalid_message, reads, w,
};
use crate::support011::{num, nz, param, secs, text};

/// The message of V5 for `type`.
fn not_a_type(quoted: &str) -> String {
    format!("{quoted} is not one of string, number, bool, choice")
}

/// The message of V5 for `on_overlap`.
fn not_an_overlap(quoted: &str) -> String {
    format!("{quoted} is not one of skip, queue")
}

/// The file of case 142: `enabled` with this value, on line 5 from column 12.
fn enabled_file(value: &str) -> String {
    w(&format!("schedule:\n  cron: x\n  enabled: {value}\n"), "")
}

/// The file of case 146: `attempts` with this value, on line 5 from column 15.
fn attempts_file(value: &str) -> String {
    w(
        &format!("defaults:\n  retries:\n    attempts: {value}\n"),
        "",
    )
}

/// The file of case 151: `on_overlap` with this value, on line 4 from column 15.
fn overlap_file(value: &str) -> String {
    w(&format!("concurrency:\n  on_overlap: {value}\n"), "")
}

/// The file of case 163: the `default` of the parameter `a` with this value, on line 6 from
/// column 14.
fn default_file(value: &str) -> String {
    w(
        &format!("params:\n  a:\n    type: string\n    default: {value}\n"),
        "",
    )
}

/// The `default` that the file of case 163 reads to.
fn default_of(value: &str) -> ParamValue {
    let workflow = reads(default_file(value));
    match workflow.params.get(&param("a")) {
        Some(definition) => definition.default.clone(),
        None => panic!("the parameter a is absent for the default {value:?}"),
    }
}

#[test]
fn case_131_a_null_optional_scalar_or_block_is_absent() {
    assert_reads_as(
        "format: 1\nname: w\ndescription:\nschedule: ~\nconcurrency: null\nsteps:\n  - id: a\n    run: echo\n    timeout: ~\n    pool:\n    check:\n",
        w("", ""),
    );
}

#[test]
fn case_132_every_optional_field_of_a_step_and_of_a_command_may_be_null() {
    assert_reads_as(w("notify:\n", ""), w("", ""));
    assert_reads_as(w("defaults: NULL\n", ""), w("", ""));
    assert_reads_as(
        w(
            "",
            "    workdir:\n    timeout:\n    retries:\n    grace: Null\n    pool:\n    probe:\n    check:\n    safe_to_restart:\n",
        ),
        w("", ""),
    );
    assert_reads_as(
        w(
            "on_success:\n  - run: echo\n    workdir:\n    timeout:\n",
            "",
        ),
        w("on_success:\n  - run: echo\n", ""),
    );
}

#[test]
fn case_133_a_null_field_inside_a_block_is_absent_and_the_block_stays() {
    let schedule = w("schedule:\n  cron: x\n  timezone:\n  enabled: ~\n", "");
    assert_reads_as(&schedule, w("schedule:\n  cron: x\n", ""));
    let Some(found) = reads(&schedule).schedule else {
        panic!("the schedule is absent");
    };
    assert_eq!(found.cron, "x");
    assert_eq!(found.timezone, None);
    assert_eq!(found.enabled, None);

    let concurrency = w("concurrency:\n  max_runs: ~\n  on_overlap:\n", "");
    assert_reads_as(&concurrency, w("concurrency: {}\n", ""));
    assert_eq!(
        reads(&concurrency).concurrency,
        Some(Concurrency {
            max_runs: None,
            on_overlap: None,
        })
    );

    let defaults = w("defaults:\n  timeout:\n  retries:\n", "");
    assert_reads_as(&defaults, w("defaults: {}\n", ""));
    assert_eq!(
        reads(&defaults).defaults,
        Some(Defaults {
            timeout: None,
            retries: None,
        })
    );

    let retries = w(
        "defaults:\n  retries:\n    attempts:\n    delay: ~\n    backoff: null\n",
        "",
    );
    assert_reads_as(&retries, w("defaults:\n  retries: {}\n", ""));
    assert_eq!(
        reads(&retries).defaults,
        Some(Defaults {
            timeout: None,
            retries: Some(Retries {
                attempts: None,
                delay: None,
                backoff: None,
            }),
        })
    );

    let notify = w("notify:\n  mode:\n", "");
    assert_reads_as(&notify, w("notify: {}\n", ""));
    assert_eq!(
        reads(&notify).notify,
        Some(Notify {
            mode: None,
            failed: Vec::new(),
            recovered: Vec::new(),
        })
    );

    let parameter = w(
        "params:\n  a: {type: string, default: x, description: ~}\n",
        "",
    );
    assert_reads_as(
        &parameter,
        w("params:\n  a: {type: string, default: x}\n", ""),
    );
    let workflow = reads(&parameter);
    let Some(definition) = workflow.params.get(&param("a")) else {
        panic!("the parameter a is absent");
    };
    assert_eq!(definition.description, None);
    assert_eq!(definition.default, text("x"));
}

#[test]
fn case_134_a_null_required_text_fails() {
    for null in ["~", "null", "Null", "NULL"] {
        assert_invalid(
            format!("format: 1\nname: {null}\nsteps: []\n"),
            at(2, 7),
            NULL_TEXT,
        );
    }
}

#[test]
fn case_135_a_required_text_with_nothing_after_the_colon_fails_at_the_colon() {
    let files: [(String, Place); 5] = [
        ("format: 1\nname:\nsteps: []\n".to_string(), at(2, 5)),
        (
            "format: 1\nname: w\nsteps:\n  - id: a\n    run:\n".to_string(),
            at(5, 8),
        ),
        (w("schedule:\n  cron:\n", ""), at(4, 7)),
        (
            "format: 1\nname: w\nsteps:\n  - id:\n    run: echo\n".to_string(),
            at(4, 7),
        ),
        (
            w("", "    check:\n      file:\n      schema: s\n"),
            at(7, 11),
        ),
    ];
    for (file, place) in files {
        assert_invalid(file, place, NULL_TEXT);
    }
}

#[test]
fn case_136_a_null_item_of_a_list_of_texts_fails() {
    let files = [
        (w("", "    needs: [~]\n"), at(6, 13)),
        (w("", "    secrets: [null]\n"), at(6, 15)),
        (w("vars: [~]\n", ""), at(3, 8)),
        (
            w(
                "params:\n  a: {type: choice, choices: [~], default: x}\n",
                "",
            ),
            at(4, 31),
        ),
        (w("", "    needs:\n      -\n"), at(7, 8)),
    ];
    for (file, place) in files {
        assert_invalid(file, place, NULL_TEXT);
    }
}

#[test]
fn case_137_a_null_list_fails() {
    let files = [
        ("format: 1\nname: w\nsteps:\n".to_string(), at(3, 6)),
        (w("", "    needs:\n"), at(6, 10)),
        (w("", "    secrets: ~\n"), at(6, 14)),
        (w("vars:\n", ""), at(3, 5)),
        (w("on_success:\n", ""), at(3, 11)),
        (w("always: null\n", ""), at(3, 9)),
        (w("notify:\n  failed:\n", ""), at(4, 9)),
        (
            w("on_success:\n  - run: echo\n    secrets:\n", ""),
            at(5, 12),
        ),
    ];
    for (file, place) in files {
        assert_invalid(file, place, A_LIST);
    }
}

#[test]
fn case_138_a_null_map_parameter_step_or_command_fails() {
    let files = [
        (w("params:\n", ""), at(3, 7)),
        (w("params:\n  a:\n", ""), at(4, 4)),
        ("format: 1\nname: w\nsteps:\n  -\n".to_string(), at(4, 4)),
        (w("on_success: [~]\n", ""), at(3, 14)),
    ];
    for (file, place) in files {
        assert_invalid(file, place, A_MAPPING);
    }
}

#[test]
fn case_139_a_null_type_fails_as_a_word_that_is_not_allowed() {
    assert_invalid(
        w("params:\n  a: {type: ~, default: x}\n", ""),
        at(4, 13),
        &not_a_type("\"~\""),
    );
    assert_invalid(
        w("params:\n  a: {type: null, default: x}\n", ""),
        at(4, 13),
        &not_a_type("\"null\""),
    );
    assert_invalid(
        w("params:\n  a:\n    type:\n    default: x\n", ""),
        at(5, 9),
        &not_a_type("\"~\""),
    );
}

#[test]
fn case_140_null_and_the_empty_text_in_quotes_are_text() {
    let quoted = reads("format: 1\nname: \"null\"\ndescription: \"~\"\nsteps: []\n");
    assert_eq!(quoted.name.as_str(), "null");
    assert_eq!(quoted.description.as_deref(), Some("~"));

    let empty = reads("format: 1\nname: w\ndescription: \"\"\nsteps: []\n");
    assert_eq!(empty.description.as_deref(), Some(""));
}

#[test]
fn case_141_a_text_field_takes_every_scalar_as_its_text() {
    let workflow = reads(
        "format: 1\nname: 123\ndescription: true\nsteps:\n  - id: 007\n    run: 1.50\n    workdir: 2026-12-25\n    probe: yes\n",
    );
    assert_eq!(workflow.name.as_str(), "123");
    assert_eq!(workflow.description.as_deref(), Some("true"));
    assert_eq!(workflow.steps.len(), 1);
    let step = &workflow.steps[0];
    assert_eq!(step.id.as_str(), "007");
    assert_eq!(step.run, "1.50");
    assert_eq!(step.workdir.as_deref(), Some("2026-12-25"));
    assert_eq!(step.probe.as_deref(), Some("yes"));
}

#[test]
fn case_142_a_boolean_is_true_or_false_in_three_spellings() {
    let values = [
        ("true", true),
        ("True", true),
        ("TRUE", true),
        ("false", false),
        ("False", false),
        ("FALSE", false),
    ];
    for (value, expected) in values {
        let Some(schedule) = reads(enabled_file(value)).schedule else {
            panic!("the schedule is absent for {value}");
        };
        assert_eq!(schedule.enabled, Some(expected), "{value}");
    }
}

#[test]
fn case_143_another_scalar_is_not_a_boolean() {
    for value in ["yes", "no", "on", "off", "y", "n", "Yes", "tRuE", "1", "0"] {
        assert_invalid(
            enabled_file(value),
            at(5, 12),
            &format!("true or false is expected here, not \"{value}\""),
        );
    }
}

#[test]
fn case_144_a_boolean_in_quotes_fails() {
    let message = "true or false is expected here, written without quotes";
    assert_invalid(enabled_file("\"true\""), at(5, 12), message);
    assert_invalid(enabled_file("'false'"), at(5, 12), message);
    assert_invalid(w("", "    safe_to_restart: \"true\"\n"), at(6, 22), message);
}

#[test]
fn case_145_a_list_and_a_block_scalar_are_no_boolean() {
    assert_invalid(enabled_file("[true]"), at(5, 12), A_SINGLE_VALUE);
    assert_invalid(
        w("schedule:\n  cron: x\n  enabled: |\n    true\n", ""),
        at(6, 5),
        "true or false is expected here, not \"true\\n\"",
    );
}

#[test]
fn case_146_a_whole_number_in_the_forms_that_the_library_takes() {
    let values = [
        ("1", 1),
        ("+3", 3),
        ("0x10", 16),
        ("0X10", 16),
        ("0o17", 15),
        ("0b11", 3),
        ("4294967295", 4_294_967_295),
    ];
    for (value, expected) in values {
        assert_eq!(
            reads(attempts_file(value)).defaults,
            Some(Defaults {
                timeout: None,
                retries: Some(Retries {
                    attempts: Some(nz(expected)),
                    delay: None,
                    backoff: None,
                }),
            }),
            "{value}"
        );
    }
}

#[test]
fn case_147_another_scalar_is_not_a_whole_number() {
    let values = [
        "-1",
        "1.0",
        "1.5",
        "1e2",
        "010",
        "00",
        "1_000",
        "4294967296",
        "-0",
        "abc",
        "true",
    ];
    for value in values {
        assert_invalid(
            attempts_file(value),
            at(5, 15),
            &format!("a whole number is expected here, not \"{value}\""),
        );
    }
}

#[test]
fn case_148_a_whole_number_in_quotes_fails() {
    for value in ["\"3\"", "'3'"] {
        assert_invalid(
            attempts_file(value),
            at(5, 15),
            "a whole number is expected here, written without quotes",
        );
    }
}

#[test]
fn case_149_zero_fails_at_the_key() {
    let message = "a whole number from 1 is expected here, not 0";
    for value in ["0", "+0", "0x0"] {
        assert_invalid(attempts_file(value), at(5, 5), message);
    }
    assert_invalid(w("concurrency:\n  max_runs: 0\n", ""), at(4, 3), message);
    assert_invalid(
        w("defaults:\n  retries:\n    backoff: 0\n", ""),
        at(5, 5),
        message,
    );
    assert_invalid(w("concurrency: {max_runs: 0}\n", ""), at(3, 15), message);
}

#[test]
fn case_150_max_runs_and_backoff_are_whole_numbers() {
    assert_invalid(
        w("concurrency:\n  max_runs: many\n", ""),
        at(4, 13),
        "a whole number is expected here, not \"many\"",
    );
    assert_eq!(
        reads(w("concurrency:\n  max_runs: 0x10\n", "")).concurrency,
        Some(Concurrency {
            max_runs: Some(nz(16)),
            on_overlap: None,
        })
    );
    assert_invalid(
        w("defaults:\n  retries:\n    backoff: 2.5\n", ""),
        at(5, 14),
        "a whole number is expected here, not \"2.5\"",
    );
}

#[test]
fn case_151_on_overlap_is_one_of_its_words_with_or_without_quotes() {
    let values = [
        ("skip", OnOverlap::Skip),
        ("queue", OnOverlap::Queue),
        ("\"queue\"", OnOverlap::Queue),
    ];
    for (value, expected) in values {
        assert_eq!(
            reads(overlap_file(value)).concurrency,
            Some(Concurrency {
                max_runs: None,
                on_overlap: Some(expected),
            }),
            "{value}"
        );
    }
}

#[test]
fn case_152_another_scalar_is_not_a_word_of_on_overlap() {
    for value in ["wait", "Skip", "SKIP", "1", "true"] {
        assert_invalid(
            overlap_file(value),
            at(4, 15),
            &not_an_overlap(&format!("\"{value}\"")),
        );
    }
}

#[test]
fn case_153_a_list_and_a_mapping_that_is_not_one_word_are_no_word() {
    assert_invalid(overlap_file("[skip]"), at(4, 15), A_SINGLE_VALUE);
    assert_invalid(overlap_file("{skip: 1}"), at(4, 22), A_SINGLE_VALUE);
    assert_invalid(
        overlap_file("{wait: ~}"),
        at(4, 16),
        &not_an_overlap("\"wait\""),
    );
}

#[test]
fn case_155_mode_and_type_are_one_of_their_words() {
    assert_invalid(
        w("notify:\n  mode: merge\n", ""),
        at(4, 9),
        "\"merge\" is not one of extend, replace",
    );
    assert_invalid(
        w("params:\n  a: {type: text, default: x}\n", ""),
        at(4, 13),
        &not_a_type("\"text\""),
    );
    assert_invalid(
        w("params:\n  a: {type: boolean, default: x}\n", ""),
        at(4, 13),
        &not_a_type("\"boolean\""),
    );
}

#[test]
fn case_156_a_duration_without_a_unit_fails_with_the_text_of_the_contracts() {
    let message = "duration \"30\" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d";
    assert_eq!(contract_message::<Duration>("30"), message);
    assert_invalid(w("", "    timeout: 30\n"), at(6, 14), message);
}

#[test]
fn case_157_a_name_that_breaks_its_rule_fails_with_the_text_of_the_contracts() {
    let message = "the workflow name \"My Workflow\" has the character 'M' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit";
    assert_eq!(contract_message::<WorkflowName>("My Workflow"), message);
    assert_invalid(
        "format: 1\nname: My Workflow\nsteps: []\n",
        at(2, 7),
        message,
    );
}

#[test]
fn case_158_every_name_and_duration_fails_with_the_text_of_its_contract_type() {
    let files = [
        (
            w("", "    pool: A\n"),
            at(6, 11),
            contract_message::<PoolName>("A"),
        ),
        (
            w("", "    needs: [A]\n"),
            at(6, 13),
            contract_message::<StepId>("A"),
        ),
        (
            w("", "    secrets: [a b]\n"),
            at(6, 15),
            contract_message::<SecretName>("a b"),
        ),
        (
            w("vars: [a-b]\n", ""),
            at(3, 8),
            contract_message::<VarName>("a-b"),
        ),
        (
            w("params:\n  A: {type: string, default: x}\n", ""),
            at(4, 3),
            contract_message::<ParamName>("A"),
        ),
        (
            w("", "    grace: soon\n"),
            at(6, 12),
            contract_message::<Duration>("soon"),
        ),
        (
            w("defaults:\n  retries:\n    delay: 1.5s\n", ""),
            at(5, 12),
            contract_message::<Duration>("1.5s"),
        ),
    ];
    for (file, place, message) in files {
        assert!(!message.is_empty(), "{file}");
        assert_invalid(file, place, &message);
    }
}

#[test]
fn case_159_a_duration_in_quotes_and_a_timeout_of_zero_read() {
    let quoted = reads(w("", "    timeout: \"1m\"\n"));
    assert_eq!(quoted.steps[0].timeout, Some(secs(60)));
    let zero = reads(w("", "    timeout: 0s\n"));
    assert_eq!(zero.steps[0].timeout, Some(secs(0)));
}

#[test]
fn case_160_a_scalar_or_a_mapping_where_a_list_is_expected_fails() {
    let files = [
        ("format: 1\nname: w\nsteps: none\n".to_string(), at(3, 8)),
        (w("", "    needs: b\n"), at(6, 12)),
        (w("vars: {a: b}\n", ""), at(3, 7)),
        (w("on_failure: {run: echo}\n", ""), at(3, 13)),
        (
            "format: 1\nname: w\nsteps:\n  a:\n    run: echo\n".to_string(),
            at(4, 3),
        ),
    ];
    for (file, place) in files {
        assert_invalid(file, place, A_LIST);
    }
}

#[test]
fn case_161_a_scalar_or_a_list_where_a_mapping_is_expected_fails() {
    let files = [
        (w("schedule: \"0 3 * * *\"\n", ""), at(3, 11)),
        (w("params: [a]\n", ""), at(3, 9)),
        (w("params:\n  a: string\n", ""), at(4, 6)),
        (w("defaults: [a]\n", ""), at(3, 11)),
        (w("", "    check: out.json\n"), at(6, 12)),
        (w("", "    retries: 3\n"), at(6, 14)),
        (w("notify: [a]\n", ""), at(3, 9)),
        (
            "format: 1\nname: w\nsteps:\n  - echo\n".to_string(),
            at(4, 5),
        ),
        (w("on_failure:\n  - echo\n", ""), at(4, 5)),
    ];
    for (file, place) in files {
        assert_invalid(file, place, A_MAPPING);
    }
}

#[test]
fn case_162_a_list_or_a_mapping_where_a_single_value_is_expected_fails() {
    let files = [
        (
            "format: 1\nname: w\nsteps:\n  - id: a\n    run: [echo, a]\n".to_string(),
            at(5, 10),
        ),
        (w("description: {a: b}\n", ""), at(3, 14)),
        (w("", "    needs: [{a: b}]\n"), at(6, 13)),
        (w("", "    workdir:\n      a: b\n"), at(7, 7)),
    ];
    for (file, place) in files {
        assert_invalid(file, place, A_SINGLE_VALUE);
    }
}

#[test]
fn case_163_a_default_written_as_a_boolean_is_a_boolean() {
    let values = [("true", true), ("True", true), ("FALSE", false)];
    for (value, expected) in values {
        assert_eq!(default_of(value), ParamValue::Bool(expected), "{value}");
    }
}

#[test]
fn case_164_a_default_written_as_a_whole_number_is_a_whole_number() {
    let values = [
        ("3", "3"),
        ("-3", "-3"),
        ("+1", "1"),
        ("0", "0"),
        ("0x10", "16"),
        ("0o17", "15"),
        ("0b11", "3"),
        ("18446744073709551615", "18446744073709551615"),
        ("-9223372036854775808", "-9223372036854775808"),
    ];
    for (value, json) in values {
        let default = default_of(value);
        assert_eq!(default, num(json), "{value}");
        let ParamValue::Number(number) = &default else {
            panic!("{value} is not a number: {default:?}");
        };
        assert!(number.is_i64() || number.is_u64(), "{value}: {number}");
    }
}

#[test]
fn case_165_a_default_with_a_fraction_or_an_exponent_is_a_number_with_a_fraction() {
    let values = [("0.5", "0.5"), ("1.50", "1.5"), ("1e3", "1000.0")];
    for (value, json) in values {
        let default = default_of(value);
        assert_eq!(default, num(json), "{value}");
        let ParamValue::Number(number) = &default else {
            panic!("{value} is not a number: {default:?}");
        };
        assert!(number.is_f64(), "{value}: {number}");
        let written = match serde_json::to_string(&default) {
            Ok(written) => written,
            Err(error) => panic!("{value} has no JSON form: {error}"),
        };
        assert_eq!(written, json, "{value}");
    }
}

#[test]
fn case_166_every_other_default_is_text() {
    let values = [
        ("yes", "yes"),
        ("no", "no"),
        ("on", "on"),
        ("010", "010"),
        ("1_000", "1_000"),
        ("eu", "eu"),
        ("2026-12-25", "2026-12-25"),
        ("12:30", "12:30"),
        ("10m", "10m"),
        ("NaN", "NaN"),
        ("inf", "inf"),
        ("\"3\"", "3"),
        ("'true'", "true"),
        ("\"\"", ""),
    ];
    for (value, expected) in values {
        assert_eq!(default_of(value), text(expected), "{value}");
    }
}

#[test]
fn case_167_a_default_that_is_not_finite_fails() {
    for value in [".inf", "-.inf", ".nan", "1e400"] {
        assert_invalid(
            default_file(value),
            at(6, 14),
            &format!("the number \"{value}\" is not finite"),
        );
    }
}

#[test]
fn case_168_a_default_that_is_null_or_a_list_fails_at_the_key() {
    let not_null = "expected a parameter value: a string, a number or a boolean, not null";
    assert_invalid(default_file("~"), at(6, 5), not_null);
    assert_invalid(
        w("params:\n  a:\n    type: string\n    default:\n", ""),
        at(6, 5),
        not_null,
    );
    assert_invalid(
        default_file("[a]"),
        at(6, 5),
        "expected a parameter value: a string, a number or a boolean, not a list",
    );
    assert_invalid(
        w("params:\n  a: {type: string, default: ~}\n", ""),
        at(4, 21),
        not_null,
    );
}

#[test]
fn case_169_a_default_that_is_a_mapping_fails_at_the_value() {
    assert_invalid(
        default_file("{a: b}"),
        at(6, 14),
        "expected a parameter value: a string, a number or a boolean, not a mapping",
    );
}

#[test]
fn case_170_a_whole_number_outside_the_range_of_a_default_fails() {
    for value in ["18446744073709551616", "-9223372036854775809"] {
        // The words belong to the library and are not compared.
        let message = invalid_message(default_file(value), at(6, 14));
        assert!(!message.is_empty(), "{value}");
    }
}

#[test]
fn case_171_a_fault_that_the_reader_has_no_words_for_keeps_the_text_of_the_library() {
    let files = [
        (
            w("concurrency:\n  on_overlap: {skip: ~, queue: ~}\n", ""),
            at(4, 25),
        ),
        (w("concurrency:\n  on_overlap: {}\n", ""), at(4, 16)),
    ];
    for (file, place) in files {
        // What follows the start belongs to the library and is not compared.
        let message = invalid_message(&file, place);
        let Some(rest) = message.strip_prefix("not valid here: ") else {
            panic!("{message:?} does not start with \"not valid here: \"\n{file}");
        };
        assert!(!rest.is_empty(), "{file}");
    }
}

#[test]
fn case_172_the_faults_of_validation_and_of_the_schedule_read() {
    let files = [
        "format: 1\nname: w\nsteps: []\n".to_string(),
        "format: 1\nname: w\nsteps:\n  - {id: a, run: x}\n  - {id: a, run: y}\n".to_string(),
        w("", "    needs: [zzz, a, a]\n"),
        "format: 1\nname: w\nsteps:\n  - {id: a, run: \"\"}\n".to_string(),
        w("params:\n  a: {type: number, default: abc}\n", ""),
        w(
            "params:\n  a: {type: string, choices: [x, x], default: y}\n",
            "",
        ),
        w(
            "schedule:\n  cron: not a cron\n  timezone: Mars/Olympus\n",
            "",
        ),
    ];
    for file in files {
        reads(file);
    }
}

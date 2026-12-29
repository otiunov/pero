//! Cases 49 to 87: the YAML stage (Y1 to Y10).

use pero_contracts::workflow::ParamName;
use pero_workflow::ParseError;

use crate::support::{
    A_SINGLE_VALUE, HEAD, HELLO, ST, WF, assert_fault, assert_fault_text, assert_invalid,
    assert_reads_as, assert_syntax, at, contract_message, reads, tag, unknown, w,
};

/// The messages of Y7.
const ROOT_IS_A_LIST: &str = "a workflow file is a mapping of fields, and this one is a list";
const ROOT_IS_A_SINGLE_VALUE: &str =
    "a workflow file is a mapping of fields, and this one is a single value";

/// The file of cases 84 and 85: a description of `depth` flow lists inside each other.
fn nested_description(depth: usize) -> String {
    format!(
        "format: 1\nname: w\ndescription: {}1{}\nsteps: []\n",
        "[".repeat(depth),
        "]".repeat(depth)
    )
}

#[test]
fn case_49_a_file_without_content_is_empty() {
    let files = [
        "",
        "  \n\n",
        "# nothing\n",
        "\u{feff}",
        "...\n",
        "---\n",
        "--- # c\n",
        "%YAML 1.2\n---\n",
        "---\n---\n",
    ];
    for file in files {
        assert_fault_text(
            file,
            &ParseError::Empty,
            "the workflow file is empty: it has no fields",
        );
    }
}

#[test]
fn case_50_a_quote_that_is_not_closed_is_a_fault_of_the_syntax() {
    assert_syntax("format: 1\nname: \"w\nsteps: []\n", at(2, 7));
}

#[test]
fn case_51_a_tab_as_indentation_is_a_fault_of_the_syntax() {
    assert_syntax("format: 1\nname: w\nsteps:\n\t- id: a\n", at(4, 2));
}

#[test]
fn case_52_a_line_indented_less_than_its_list_is_a_fault_of_the_syntax() {
    assert_syntax(
        "format: 1\nname: w\nsteps:\n  - id: a\n   run: echo\n",
        at(5, 4),
    );
}

#[test]
fn case_53_a_second_colon_in_a_plain_value_is_a_fault_of_the_syntax() {
    assert_syntax(
        "format: 1\nname: w\ndescription: a: b\nsteps: []\n",
        at(3, 15),
    );
}

#[test]
fn case_54_a_bracket_that_is_not_closed_is_a_fault_of_the_syntax() {
    assert_syntax("format: 1\nname: w\nsteps: [\n", at(3, 8));
}

#[test]
fn case_55_a_control_character_in_a_plain_value_is_a_fault_of_the_syntax() {
    let characters = [
        '\u{7}', '\u{b}', '\u{c}', '\u{1b}', '\u{7f}', '\u{80}', '\u{9f}', '\u{fffe}', '\u{ffff}',
    ];
    for character in characters {
        assert_syntax(
            format!("format: 1\nname: w\ndescription: a{character}b\nsteps: []\n"),
            at(3, 14),
        );
    }
}

#[test]
fn case_56_a_control_character_inside_quotes_and_in_a_comment_is_a_fault_of_the_syntax() {
    let characters = ['\u{0}', '\u{7}', '\u{1b}', '\u{7f}', '\u{9f}'];
    for character in characters {
        assert_syntax(
            format!("format: 1\nname: w\ndescription: \"a{character}b\"\nsteps: []\n"),
            at(3, 16),
        );
        assert_syntax(
            format!("format: 1\nname: w\n# a{character}b\nsteps: []\n"),
            at(3, 4),
        );
    }
}

#[test]
fn case_57_the_directive_yaml_2_0_is_a_fault_of_the_syntax() {
    assert_syntax("%YAML 2.0\n---\nformat: 1\nname: w\nsteps: []\n", at(1, 1));
}

#[test]
fn case_58_a_value_that_starts_with_a_reserved_character_is_a_fault_of_the_syntax() {
    for value in ["%x", "@x", "`x`"] {
        assert_syntax(w("", &format!("    workdir: {value}\n")), at(6, 14));
    }
}

#[test]
fn case_59_a_key_of_more_than_1024_characters_is_a_fault_of_the_syntax() {
    let too_long = "k".repeat(1_100);
    assert_syntax(w(&format!("{too_long}: 1\n"), ""), at(3, 1));

    let longest = "k".repeat(1_024);
    assert_fault(
        w(&format!("{longest}: 1\n"), ""),
        &unknown(at(3, 1), &longest, &WF),
    );
}

#[test]
fn case_60_a_second_document_fails_where_it_starts() {
    let expected = ParseError::SeveralDocuments { place: at(7, 1) };
    let text =
        "line 7, column 1: a second YAML document starts here, and a workflow file holds one";
    assert_fault_text(format!("{HELLO}---\n{HELLO}"), &expected, text);
    assert_fault_text(format!("{HELLO}---\n"), &expected, text);
}

#[test]
fn case_61_a_second_document_after_the_end_marker_fails_at_its_first_line() {
    assert_fault(
        "format: 1\nname: w\nsteps: []\n...\nformat: 1\n",
        &ParseError::SeveralDocuments { place: at(5, 1) },
    );
}

#[test]
fn case_62_a_second_document_comes_before_an_unknown_field_of_the_first() {
    assert_fault(
        "format: 1\nname: w\ncolor: 1\nsteps: []\n---\nformat: 1\n",
        &ParseError::SeveralDocuments { place: at(5, 1) },
    );
}

#[test]
fn case_63_an_anchor_on_a_value_fails_at_its_ampersand() {
    assert_fault_text(
        w("", "    workdir: &dir tasks\n"),
        &ParseError::Anchor { place: at(6, 14) },
        "line 6, column 14: a value that starts with & must be in quotes: a workflow file has no anchors",
    );
}

#[test]
fn case_64_an_anchor_on_a_mapping_on_a_key_and_on_a_list_fails() {
    assert_fault(
        w("defaults: &d\n  timeout: 1m\n", "    retries: *d\n"),
        &ParseError::Anchor { place: at(3, 11) },
    );
    assert_fault(
        w("&k description: x\n", ""),
        &ParseError::Anchor { place: at(3, 1) },
    );
    assert_fault(
        w("", "    needs: &n [a]\n"),
        &ParseError::Anchor { place: at(6, 12) },
    );
}

#[test]
fn case_65_an_ampersand_that_starts_a_value_fails_as_an_anchor() {
    let expected = ParseError::Anchor { place: at(6, 12) };
    assert_fault(w("", "    probe: & echo\n"), &expected);
    assert_fault(w("", "    probe: &\n"), &expected);
}

#[test]
fn case_66_an_alias_fails_at_its_star() {
    assert_fault_text(
        w("", "    workdir: *dir\n"),
        &ParseError::Alias { place: at(6, 14) },
        "line 6, column 14: a value that starts with * must be in quotes: a workflow file has no aliases",
    );
}

#[test]
fn case_67_a_cron_expression_without_quotes_that_starts_with_a_star_fails_as_an_alias() {
    let expected = ParseError::Alias { place: at(4, 9) };
    assert_fault(w("schedule:\n  cron: * * * * *\n", ""), &expected);
    assert_fault(w("schedule:\n  cron: */5 * * * *\n", ""), &expected);
}

#[test]
fn case_68_a_star_that_starts_a_value_fails_as_an_alias_whatever_follows() {
    assert_fault(
        "format: 1\nname: w\nsteps:\n  - id: a\n    run: *.txt\n",
        &ParseError::Alias { place: at(5, 10) },
    );
    assert_fault(
        w("", "    probe: *\n"),
        &ParseError::Alias { place: at(6, 12) },
    );
    assert_fault(
        w("", "    probe: * x\n"),
        &ParseError::Alias { place: at(6, 12) },
    );
    assert_fault(
        w("", "    needs: [*a]\n"),
        &ParseError::Alias { place: at(6, 13) },
    );
}

#[test]
fn case_69_a_tag_on_a_value_fails_with_the_tag_as_written() {
    assert_fault_text(
        w("", "    workdir: !!str 1\n"),
        &tag(at(6, 14), "!!str"),
        "line 6, column 14: the tag \"!!str\" is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes",
    );
    let others = [
        ("!env x", "!env"),
        ("! x", "!"),
        ("!", "!"),
        ("!<tag:example.com,2000:x> y", "!<tag:example.com,2000:x>"),
        ("!important echo", "!important"),
    ];
    for (value, written) in others {
        assert_fault(
            w("", &format!("    workdir: {value}\n")),
            &tag(at(6, 14), written),
        );
    }
}

#[test]
fn case_70_a_tag_on_a_key_on_a_list_and_on_a_mapping_fails() {
    assert_fault(w("", "    !!str workdir: x\n"), &tag(at(6, 5), "!!str"));
    assert_fault(w("", "    needs: !!seq [a]\n"), &tag(at(6, 12), "!!seq"));
    assert_fault(
        w("defaults: !!map {timeout: 1m}\n", ""),
        &tag(at(3, 11), "!!map"),
    );
}

#[test]
fn case_71_a_tag_that_the_parser_refuses_is_a_fault_of_the_syntax() {
    assert_syntax(w("", "    workdir: !e!tag x\n"), at(6, 14));
    assert_syntax(w("", "    workdir: !!\n"), at(6, 14));
}

#[test]
fn case_72_a_root_that_is_a_list_fails() {
    assert_invalid("- a\n- b\n", at(1, 1), ROOT_IS_A_LIST);
    assert_invalid("[]\n", at(1, 1), ROOT_IS_A_LIST);
}

#[test]
fn case_73_a_root_that_is_a_single_value_fails() {
    for file in ["hello\n", "~\n", "format\n", "\"format: 1\"\n"] {
        assert_invalid(file, at(1, 1), ROOT_IS_A_SINGLE_VALUE);
    }
}

#[test]
fn case_74_the_three_characters_inside_a_plain_value_are_characters_of_the_value() {
    let workflow =
        reads("format: 1\nname: w\nsteps:\n  - id: a\n    run: ls *.txt && echo !done &\n");
    assert_eq!(workflow.steps[0].run, "ls *.txt && echo !done &");
}

#[test]
fn case_75_the_three_characters_in_a_block_in_quotes_and_in_a_comment_are_no_faults() {
    let block = reads("format: 1\nname: w\nsteps:\n  - id: a\n    run: |\n      *x &y !z\n");
    assert_eq!(block.steps[0].run, "*x &y !z\n");

    let quoted = reads(w("", "    workdir: \"!x\"\n"));
    assert_eq!(quoted.steps[0].workdir.as_deref(), Some("!x"));

    let cron = reads(w("schedule:\n  cron: \"*/5 * * * *\"\n", ""));
    let Some(schedule) = cron.schedule else {
        panic!("the schedule is absent");
    };
    assert_eq!(schedule.cron, "*/5 * * * *");

    let comment = reads("format: 1\nname: w # &a *b !c\nsteps: []\n");
    assert_eq!(comment.name.as_str(), "w");
}

#[test]
fn case_76_directives_and_document_markers_change_nothing() {
    assert_reads_as(format!("%YAML 1.2\n---\n{HELLO}...\n"), HELLO);
    assert_reads_as(
        format!("%TAG !e! tag:example.com,2000:\n---\n{HELLO}"),
        HELLO,
    );
    assert_reads_as(format!("%FOO bar\n---\n{HELLO}"), HELLO);
    assert_reads_as(format!("{HELLO}...\n# done\n"), HELLO);
}

#[test]
fn case_77_the_directive_yaml_1_1_does_not_make_yes_a_boolean() {
    let file = format!(
        "%YAML 1.1\n---\n{}",
        w("schedule:\n  cron: x\n  enabled: yes\n", "")
    );
    assert_invalid(
        file,
        at(7, 12),
        "true or false is expected here, not \"yes\"",
    );
}

#[test]
fn case_78_flow_style_and_quoted_keys_read() {
    assert_reads_as(
        "{format: 1, name: w, steps: [{id: a, run: echo}]}\n",
        w("", ""),
    );
    assert_reads_as(
        "\"format\": 1\n'name': w\nsteps:\n  - \"id\": a\n    run: echo\n",
        w("", ""),
    );
}

#[test]
fn case_79_a_tab_after_a_colon_before_a_comment_and_inside_a_value_is_no_fault() {
    assert_reads_as("format:\t1\nname:\tw\nsteps: []\n", HEAD);
    assert_reads_as("format: 1\t# c\nname: w\nsteps: []\n", HEAD);
    let inside = reads("format: 1\nname: w\ndescription: a\tb\nsteps: []\n");
    assert_eq!(inside.description.as_deref(), Some("a\tb"));
}

#[test]
fn case_80_the_characters_85_2028_and_2029_end_no_line() {
    assert_fault(
        "format: 1\nname: w\ndescription: \"a\u{85}b\u{2028}c\u{2029}d\"\ncolor: blue\nsteps: []\n",
        &unknown(at(4, 1), "color", &WF),
    );
    let workflow =
        reads("format: 1\nname: w\ndescription: \"a\u{85}b\u{2028}c\u{2029}d\"\nsteps: []\n");
    assert_eq!(
        workflow.description.as_deref(),
        Some("a\u{85}b\u{2028}c\u{2029}d")
    );
}

#[test]
fn case_81_a_merge_key_in_a_step_fails() {
    assert_fault_text(
        w("", "    <<: {timeout: 1m}\n"),
        &ParseError::MergeKey { place: at(6, 5) },
        "line 6, column 5: the merge key << is not allowed: a workflow file has no merge keys",
    );
}

#[test]
fn case_82_a_merge_key_at_the_root_in_a_block_and_in_params_fails() {
    assert_fault(
        w("<<: {description: x}\n", ""),
        &ParseError::MergeKey { place: at(3, 1) },
    );
    assert_fault(
        w("schedule:\n  <<: {cron: x}\n", ""),
        &ParseError::MergeKey { place: at(4, 3) },
    );
    assert_fault(
        w("params:\n  <<: {type: string, default: x}\n", ""),
        &ParseError::MergeKey { place: at(4, 3) },
    );
}

#[test]
fn case_83_a_merge_key_in_quotes_is_an_ordinary_key() {
    assert_fault(w("", "    \"<<\": 1\n"), &unknown(at(6, 5), "<<", &ST));
    assert_invalid(
        w("params:\n  \"<<\": {type: string, default: x}\n", ""),
        at(4, 3),
        &contract_message::<ParamName>("<<"),
    );
}

#[test]
fn case_84_a_value_nested_deeper_than_the_format_fails_where_it_leaves_the_format() {
    for depth in [4, 20, 255] {
        assert_invalid(nested_description(depth), at(3, 14), A_SINGLE_VALUE);
    }
}

#[test]
fn case_85_more_than_255_flow_collections_inside_each_other_are_a_fault_of_the_syntax() {
    for depth in [256, 300] {
        assert_syntax(nested_description(depth), at(3, 269));
    }
}

#[test]
fn case_86_more_than_255_block_collections_inside_each_other_are_a_fault_of_the_syntax() {
    let mut file = HEAD.to_string();
    for line in 1..=300 {
        file.push_str(&" ".repeat(line - 1));
        file.push_str("a:\n");
    }
    assert_syntax(file, at(259, 256));
}

#[test]
fn case_87_a_deep_value_under_an_unknown_field_fails_as_the_unknown_field() {
    let file = format!(
        "format: 1\nname: w\ncolor: {}1{}\nsteps: []\n",
        "[".repeat(20),
        "]".repeat(20)
    );
    assert_fault(file, &unknown(at(3, 1), "color", &WF));
}

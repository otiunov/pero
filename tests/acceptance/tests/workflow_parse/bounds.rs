//! Cases 186 to 194: every file within the size limit gives a result (L1). Every file of this
//! module has at most 262,144 bytes. No time is measured: that a read ends at all is the test.

use pero_contracts::WorkflowName;
use pero_workflow::{MAX_WORKFLOW_BYTES, ParseError};

use crate::support::{
    HEAD, assert_fault, assert_invalid, assert_reads_as, assert_syntax, assert_syntax_somewhere,
    at, contract_message, filled, filled_up_to, reads,
};

/// Checks that a file of this module is within the size limit.
fn within_the_limit(file: &str) {
    assert!(file.len() <= MAX_WORKFLOW_BYTES, "{} bytes", file.len());
}

#[test]
fn case_186_collections_nested_up_to_the_size_limit_are_a_fault_of_the_syntax() {
    let files = [
        filled(&format!("{HEAD}description: "), "["),
        filled(&format!("{HEAD}description: "), "{"),
        filled(&format!("{HEAD}x:\n"), "- "),
        filled(HEAD, "? "),
    ];
    for file in files {
        assert!(file.len() >= MAX_WORKFLOW_BYTES - 1, "{} bytes", file.len());
        assert_syntax_somewhere(file);
    }
}

#[test]
fn case_187_lines_indented_one_blank_more_each_are_a_fault_of_the_syntax() {
    let mut file = HEAD.to_string();
    let mut blanks = 0;
    loop {
        let line = format!("{}a:\n", " ".repeat(blanks));
        if file.len() + line.len() > MAX_WORKFLOW_BYTES {
            break;
        }
        file.push_str(&line);
        blanks += 1;
    }
    assert!(blanks > 255, "{blanks} lines");
    assert_syntax(file, at(259, 256));
}

#[test]
fn case_188_one_long_key_and_one_quote_that_is_not_closed_are_faults_of_the_syntax() {
    let long = "k".repeat(262_000);

    let key = format!("{HEAD}{long}: 1\n");
    within_the_limit(&key);
    assert_syntax_somewhere(key);

    let quote = format!("{HEAD}description: \"{long}");
    within_the_limit(&quote);
    assert_syntax_somewhere(quote);
}

#[test]
fn case_189_one_long_value_and_a_file_of_comments_read() {
    let value = format!("{HEAD}description: {}\n", "k".repeat(262_000));
    within_the_limit(&value);
    let workflow = reads(&value);
    let Some(description) = workflow.description else {
        panic!("the description is absent");
    };
    assert_eq!(description.chars().count(), 262_000);
    assert!(description.chars().all(|character| character == 'k'));

    assert_reads_as(filled(HEAD, "#\n"), HEAD);
}

#[test]
fn case_190_as_many_steps_as_the_size_limit_holds_read() {
    let (lines, repeats) = filled_up_to(
        "format: 1\nname: w\nsteps:\n",
        "- {id: a, run: b}\n",
        MAX_WORKFLOW_BYTES,
    );
    assert!(repeats > 14_000, "{repeats} steps");
    assert_eq!(reads(lines).steps.len(), repeats);

    let (mut flow, repeats) = filled_up_to(
        "format: 1\nname: w\nsteps: [",
        "{id: a,run: b},",
        MAX_WORKFLOW_BYTES - 2,
    );
    flow.push_str("]\n");
    within_the_limit(&flow);
    assert!(repeats > 17_000, "{repeats} steps");
    assert_eq!(reads(flow).steps.len(), repeats);
}

#[test]
fn case_191_seven_thousand_parameters_read() {
    let mut file = format!("{HEAD}params:\n");
    for index in 0..7_000 {
        file.push_str(&format!("  p{index}: {{type: string, default: x}}\n"));
    }
    within_the_limit(&file);
    assert_eq!(reads(file).params.len(), 7_000);
}

#[test]
fn case_192_a_document_marker_on_every_line_fails_at_the_second_document() {
    assert_fault(
        filled(HEAD, "---\n"),
        &ParseError::SeveralDocuments { place: at(4, 1) },
    );
}

#[test]
fn case_193_aliases_nested_thirty_levels_deep_fail_at_the_first_anchor() {
    let mut file = format!("{HEAD}a0: &a0 [x,x,x,x,x,x,x,x,x]\n");
    for level in 1..=29 {
        let alias = format!("*a{}", level - 1);
        file.push_str(&format!(
            "a{level}: &a{level} [{}]\n",
            [alias.as_str(); 9].join(",")
        ));
    }
    within_the_limit(&file);
    assert_fault(file, &ParseError::Anchor { place: at(4, 5) });
}

#[test]
fn case_194_a_name_as_long_as_the_size_limit_holds_fails_with_a_cut_message() {
    let name = "A".repeat(262_000);
    let file = format!("format: 1\nsteps: []\nname: {name}\n");
    within_the_limit(&file);
    let message = contract_message::<WorkflowName>(&name);
    assert_eq!(message.chars().count(), 303);
    assert_invalid(file, at(3, 7), &message);
}

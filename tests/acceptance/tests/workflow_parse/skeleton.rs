//! Cases 195 to 197: the workflow files of the skeleton of 020 (S1).

use crate::support::{WF, assert_fault, at, reads, unknown};

#[test]
fn case_195_the_workflow_files_of_the_skeleton_read() {
    let files = [
        ("fail", "boom", "sh -c 'exit 3'", "sh -c 'exit 3'"),
        ("env", "show", "env > env.txt", "env > env.txt"),
        (
            "ps",
            "who",
            "ps -o pgid= -p $$ > pgid.txt; echo $PPID > ppid.txt; ps -o args= -p $PPID > parent.txt",
            "ps -o pgid= -p $$ > pgid.txt; echo $PPID > ppid.txt; ps -o args= -p $PPID > parent.txt",
        ),
        ("noop", "noop", "\"true\"", "true"),
    ];
    for (name, step, written, command) in files {
        let workflow = reads(format!(
            "format: 1\nname: {name}\nsteps:\n  - id: {step}\n    run: {written}\n    timeout: 1m\n"
        ));
        assert_eq!(workflow.name.as_str(), name);
        assert_eq!(workflow.steps.len(), 1, "{name}");
        assert_eq!(workflow.steps[0].id.as_str(), step);
        assert_eq!(workflow.steps[0].run, command);
    }
}

#[test]
fn case_196_the_file_bad_of_the_skeleton_fails_with_its_unknown_field() {
    assert_fault(
        "format: 1\nname: bad\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\ncolor: blue\n",
        &unknown(at(7, 1), "color", &WF),
    );
}

#[test]
fn case_197_a_step_without_a_timeout_reads() {
    let workflow = reads("format: 1\nname: notimeout\nsteps:\n  - id: a\n    run: \"true\"\n");
    assert_eq!(workflow.steps.len(), 1);
    assert_eq!(workflow.steps[0].run, "true");
    assert_eq!(workflow.steps[0].timeout, None);
}

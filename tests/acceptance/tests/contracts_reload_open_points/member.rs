//! Cases 1 to 8: the member `file` of a `ReloadedFile` (specification, I1 to I3, W1 to W3 and
//! R1 to R5).

use pero_contracts::api::{DaemonReloadRequest, DaemonReloadResponse, ReloadOutcome, ReloadedFile};
use serde_json::{Value, json};

use crate::support::{
    entry, member_names, read, rejected, removed, set_of, sp, value_of, with, without, wn, written,
};
use crate::values::{T1, T1N, T2, T2_FILE, T3, T4};

#[test]
fn case_1_an_entry_is_built_with_and_without_a_file() {
    // Three struct expressions that name all six members.
    let without_a_file = ReloadedFile {
        space: sp("team"),
        file: None,
        workflow: Some(wn("nightly")),
        outcome: ReloadOutcome::Removed,
        version: Some(2),
        findings: vec![],
    };
    let with_a_file = ReloadedFile {
        space: sp("team"),
        file: Some(String::from("/x.yaml")),
        workflow: Some(wn("nightly")),
        outcome: ReloadOutcome::Removed,
        version: Some(2),
        findings: vec![],
    };
    let with_the_empty_text = ReloadedFile {
        space: sp("team"),
        file: Some(String::new()),
        workflow: Some(wn("nightly")),
        outcome: ReloadOutcome::Removed,
        version: Some(2),
        findings: vec![],
    };

    // The three values are unequal, each to each, and a clone of the first equals it.
    assert_ne!(without_a_file, with_a_file);
    assert_ne!(without_a_file, with_the_empty_text);
    assert_ne!(with_a_file, with_the_empty_text);
    assert_eq!(without_a_file.clone(), without_a_file);

    assert_eq!(without_a_file.file, None);
    assert_eq!(with_a_file.file.as_deref(), Some("/x.yaml"));

    // The request, the answer and the signature of `new` are those of main.
    let request = DaemonReloadRequest {
        space: Some(sp("team")),
    };
    assert_eq!(request.space, Some(sp("team")));
    let new: fn(Vec<ReloadedFile>) -> DaemonReloadResponse = DaemonReloadResponse::new;
    let answer: DaemonReloadResponse = new(vec![without_a_file.clone()]);
    assert_eq!(answer.files, [without_a_file]);
}

#[test]
fn case_2_an_entry_without_a_file_is_written_without_the_member() {
    let entry = removed("team", None, "nightly", 2);

    assert_eq!(written(&entry), T1);

    // No member `file`, also not with `null`.
    let object = value_of(&entry);
    assert!(object.get("file").is_none(), "{object}");
    assert_eq!(
        member_names(&object),
        set_of(&["space", "workflow", "outcome", "version", "findings"]),
        "{object}"
    );
}

#[test]
fn case_3_an_entry_with_a_file_is_written_with_the_file_as_its_second_member() {
    let entry = removed("team", Some(T2_FILE), "nightly", 2);

    let text = written(&entry);
    assert_eq!(text, T2);
    assert!(text.starts_with(r#"{"space":"team","file":""#), "{text}");
}

#[test]
fn case_4_a_text_without_the_member_and_one_with_null_read_as_an_entry_without_a_file() {
    let absent: ReloadedFile = read(T1);
    assert_eq!(absent, removed("team", None, "nightly", 2));
    assert_eq!(absent.file, None);

    let null: ReloadedFile = read(T1N);
    assert_eq!(null, absent);
    assert_eq!(written(&null), T1);
}

#[test]
fn case_5_a_file_that_is_a_text_is_kept_as_it_is_also_the_empty_text() {
    let without_a_file: ReloadedFile = read(T1);

    let with_a_file: ReloadedFile = read(T2);
    assert_eq!(with_a_file.file.as_deref(), Some(T2_FILE));
    assert_eq!(written(&with_a_file), T2);
    assert_ne!(with_a_file, without_a_file);

    let with_the_empty_text: ReloadedFile = read(T4);
    assert_eq!(with_the_empty_text.file.as_deref(), Some(""));
    assert_eq!(written(&with_the_empty_text), T4);
    assert_ne!(with_the_empty_text, without_a_file);
}

#[test]
fn case_6_a_file_that_is_no_text_is_rejected() {
    // The text itself reads: what is rejected below is the value of the member.
    let _: ReloadedFile = read(T2);

    let no_texts: [Value; 4] = [
        json!(7),
        json!(true),
        json!(["/a.yaml"]),
        json!({"path": "/a.yaml"}),
    ];
    for no_text in no_texts {
        rejected::<ReloadedFile>(&written(&with(T2, "file", no_text)));
    }
}

#[test]
fn case_7_every_other_member_reads_as_before() {
    // An unknown member.
    rejected::<ReloadedFile>(&written(&with(T1, "path", json!("/a.yaml"))));

    // The required members.
    rejected::<ReloadedFile>(&written(&without(T1, "space")));
    rejected::<ReloadedFile>(&written(&without(T1, "outcome")));
    rejected::<ReloadedFile>(&written(&without(T1, "findings")));
    rejected::<ReloadedFile>(&written(&with(T1, "findings", Value::Null)));

    // The two other optional members.
    let no_workflow: ReloadedFile = read(&written(&without(T1, "workflow")));
    assert_eq!(no_workflow.workflow, None);
    assert_eq!(
        no_workflow,
        entry("team", None, None, ReloadOutcome::Removed, Some(2))
    );

    let no_version: ReloadedFile = read(&written(&without(T1, "version")));
    assert_eq!(no_version.version, None);
    assert_eq!(
        no_version,
        entry("team", None, Some("nightly"), ReloadOutcome::Removed, None)
    );
}

#[test]
fn case_8_the_type_checks_no_rule_between_its_members() {
    // An `accepted` entry without a file, a workflow and a version.
    let least: ReloadedFile = read(T3);

    assert_eq!(
        least,
        entry("team", None, None, ReloadOutcome::Accepted, None)
    );
    assert_eq!(written(&least), T3);
}

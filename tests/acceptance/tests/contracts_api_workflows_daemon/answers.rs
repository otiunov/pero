//! Cases 127 to 132: the answers of the workflow commands (specification, O1 to O5).

use pero_contracts::api::{
    AcceptedVersion, ApplyOutcome, WorkflowApplyResponse, WorkflowDeleteResponse,
    WorkflowListResponse, WorkflowSchemaResponse, WorkflowSummary,
};
use pero_contracts::workflow::workflow_schema;

use crate::examples::{EX18_EMPTY, EX18_THREE, EX20_1, EX20_2, EX20_3, EX21};
use crate::support::{
    aa, asys, aw, pp, read, rejected, sp, summary_of, ts, user, v1, v2, v3, value, value_of, ver,
    wf, wf2, wf3, wn, written, written_pretty,
};

/// The space, the workflow and the accepted version of every entry of a list.
fn keys(list: &WorkflowListResponse) -> Vec<(&str, &str, u32)> {
    list.workflows
        .iter()
        .map(|summary| {
            (
                summary.space.as_str(),
                summary.workflow.as_str(),
                summary.accepted.version,
            )
        })
        .collect()
}

#[test]
fn case_127_a_workflow_list_is_ordered_by_space_and_then_by_name() {
    let list = vec![
        summary_of("b", "a", 1),
        summary_of("a", "z", 8),
        summary_of("a", "a_b", 3),
        summary_of("a", "a0", 4),
        summary_of("10", "w", 5),
        summary_of("a", "a-b", 6),
        summary_of("9", "w", 7),
        summary_of("a", "z", 2),
        summary_of("a", "b", 9),
    ];
    let given = list.clone();

    let answer = WorkflowListResponse::new(list);

    // The space comes before the workflow; both are compared as texts, byte by byte, and
    // not as numbers; the two entries of `a`/`z` keep the order they were given in, the
    // version 8 before the version 2.
    assert_eq!(
        keys(&answer),
        [
            ("10", "w", 5),
            ("9", "w", 7),
            ("a", "a-b", 6),
            ("a", "a0", 4),
            ("a", "a_b", 3),
            ("a", "b", 9),
            ("a", "z", 8),
            ("a", "z", 2),
            ("b", "a", 1),
        ]
    );

    // Every summary is held as it was given: none added, dropped or merged.
    assert_eq!(answer.workflows.len(), given.len());
    for summary in &given {
        let held = answer
            .workflows
            .iter()
            .filter(|other| *other == summary)
            .count();
        assert_eq!(held, 1, "{summary:?}");
    }

    // Two summaries of one key that differ in every other member keep the order they
    // were given in, whichever it is: no other member breaks the tie, in either direction.
    let mut record = aw();
    record.space = sp("a");
    record.workflow = wn("z");
    record.version = 2;
    let low = WorkflowSummary::new(&record, &wf(), Some(&pp()), false);
    let high = summary_of("a", "z", 8);
    assert_ne!(low.accepted.hash, high.accepted.hash);
    assert_ne!(low.description, high.description);
    for pair in [[low.clone(), high.clone()], [high, low]] {
        let answer = WorkflowListResponse::new(pair.to_vec());
        assert_eq!(answer.workflows, pair);
    }
}

#[test]
fn case_128_a_workflow_list_holds_the_summaries_as_they_were_given() {
    let mut first_record = aa();
    first_record.space = sp("a");
    first_record.workflow = wn("b");
    first_record.version = 9;
    let first = WorkflowSummary::new(&first_record, &wf2(), None, true);

    let mut second_record = aw();
    second_record.space = sp("a");
    second_record.workflow = wn("a");
    second_record.version = 1;
    let second = WorkflowSummary::new(&second_record, &wf(), Some(&pp()), true);

    let answer = WorkflowListResponse::new(vec![first.clone(), second.clone()]);
    assert_eq!(answer.workflows, [second.clone(), first.clone()]);
    assert_eq!(keys(&answer), [("a", "a", 1), ("a", "b", 9)]);
    assert_eq!(
        answer.workflows[0].description.as_deref(),
        Some("Daily data export from the portal")
    );
    assert!(answer.workflows[0].schedule.changed.is_some());
    assert_eq!(answer.workflows[1].description, None);
    assert_eq!(answer.workflows[1].schedule.changed, None);

    // The lists of `Ex18`.
    let empty = WorkflowListResponse::new(vec![]);
    assert!(empty.workflows.is_empty());
    assert_eq!(written(&empty), EX18_EMPTY);
    assert_eq!(written(&empty), r#"{"workflows":[]}"#);
    assert_eq!(read::<WorkflowListResponse>(EX18_EMPTY), empty);

    // The first, the third and the second value of `Ex15`, in this order.
    let summaries = [
        WorkflowSummary::new(&aw(), &wf(), Some(&pp()), true),
        WorkflowSummary::new(&asys(), &wf3(), None, true),
        WorkflowSummary::new(&aa(), &wf2(), None, false),
    ];
    let three = WorkflowListResponse::new(summaries.to_vec());
    assert_eq!(written(&three), EX18_THREE);
    assert_eq!(read::<WorkflowListResponse>(EX18_THREE), three);
    let spaces: Vec<&str> = three
        .workflows
        .iter()
        .map(|summary| summary.space.as_str())
        .collect();
    assert_eq!(spaces, ["sandbox", "system", "team"]);
    assert_eq!(
        three.workflows,
        [
            summaries[2].clone(),
            summaries[1].clone(),
            summaries[0].clone()
        ]
    );
}

/// `new` of case 129: the answer of an apply of `adhoc-report` in `sandbox`.
fn applied(previous: Option<AcceptedVersion>, accepted: AcceptedVersion) -> WorkflowApplyResponse {
    WorkflowApplyResponse::new(sp("sandbox"), wn("adhoc-report"), previous, accepted)
}

#[test]
fn case_129_the_outcome_of_an_apply_follows_from_the_two_version_numbers() {
    let outcomes = [
        (ApplyOutcome::Created, "created"),
        (ApplyOutcome::Replaced, "replaced"),
        (ApplyOutcome::Unchanged, "unchanged"),
    ];
    for (outcome, text) in outcomes {
        assert_eq!(outcome.as_str(), text);
        assert_eq!(outcome.to_string(), text);
        assert_eq!(value_of(&outcome), serde_json::Value::from(text));
        assert_eq!(read::<ApplyOutcome>(&format!("\"{text}\"")), outcome);
    }
    rejected::<ApplyOutcome>(r#""Created""#);
    rejected::<ApplyOutcome>(r#""updated""#);

    let outcome_of = |previous: Option<AcceptedVersion>, accepted: AcceptedVersion| {
        applied(previous, accepted).outcome
    };

    // No version before: created, whatever the number is.
    assert_eq!(outcome_of(None, ver(1, b"a", None)), ApplyOutcome::Created);
    assert_eq!(outcome_of(None, ver(9, b"a", None)), ApplyOutcome::Created);
    // Another number: replaced.
    assert_eq!(
        outcome_of(Some(ver(7, b"a", None)), ver(8, b"b", None)),
        ApplyOutcome::Replaced
    );
    // The same number: unchanged, whatever the roots and the hashes are.
    assert_eq!(
        outcome_of(Some(ver(7, b"a", None)), ver(7, b"a", None)),
        ApplyOutcome::Unchanged
    );
    assert_eq!(
        outcome_of(Some(ver(7, b"a", Some("/x"))), ver(7, b"a", Some("/y"))),
        ApplyOutcome::Unchanged
    );
    assert_eq!(
        outcome_of(Some(ver(7, b"a", None)), ver(7, b"b", None)),
        ApplyOutcome::Unchanged
    );
    // Another number and the same hash: replaced. A number that goes down: replaced.
    assert_eq!(
        outcome_of(Some(ver(7, b"a", None)), ver(8, b"a", None)),
        ApplyOutcome::Replaced
    );
    assert_eq!(
        outcome_of(Some(ver(7, b"a", None)), ver(1, b"b", None)),
        ApplyOutcome::Replaced
    );

    // The four values are held as they were given.
    let third = applied(Some(ver(7, b"a", None)), ver(8, b"b", None));
    assert_eq!(third.space, sp("sandbox"));
    assert_eq!(third.workflow, wn("adhoc-report"));
    assert_eq!(third.previous, Some(ver(7, b"a", None)));
    assert_eq!(third.accepted, ver(8, b"b", None));

    let moved = applied(Some(ver(7, b"a", Some("/x"))), ver(7, b"a", Some("/y")));
    assert_eq!(moved.previous, Some(ver(7, b"a", Some("/x"))));
    assert_eq!(moved.accepted, ver(7, b"a", Some("/y")));

    let other = WorkflowApplyResponse::new(sp("team"), wn("nightly"), None, ver(1, b"a", None));
    assert_eq!(other.space, sp("team"));
    assert_eq!(other.workflow, wn("nightly"));
    assert_eq!(other.previous, None);
}

#[test]
fn case_130_the_answers_of_apply_and_delete_are_written_as_shown() {
    let space = sp("sandbox");
    let workflow = wn("adhoc-report");
    let mut v3b = v3();
    v3b.source_root = Some("/home/bob/reports-2".to_string());

    let first = WorkflowApplyResponse::new(space.clone(), workflow.clone(), Some(v2()), v3());
    let second = WorkflowApplyResponse::new(space.clone(), workflow.clone(), None, v1());
    let third = WorkflowApplyResponse::new(space.clone(), workflow.clone(), Some(v3()), v3b);
    let deleted = WorkflowDeleteResponse {
        space,
        workflow,
        deleted: v3(),
    };

    assert_eq!(written_pretty(&first), EX20_1);
    assert_eq!(written(&second), EX20_2);
    assert_eq!(written(&third), EX20_3);
    assert_eq!(written(&deleted), EX21);

    assert_eq!(read::<WorkflowApplyResponse>(EX20_1), first);
    assert_eq!(read::<WorkflowApplyResponse>(EX20_2), second);
    assert_eq!(read::<WorkflowApplyResponse>(EX20_3), third);
    assert_eq!(read::<WorkflowDeleteResponse>(EX21), deleted);

    // The first: version 3 by `bob` replaced version 2 by `carol`.
    assert_eq!(first.outcome, ApplyOutcome::Replaced);
    assert_eq!(first.accepted.version, 3);
    assert_eq!(first.accepted.accepted_by, user("bob"));
    let Some(previous) = &first.previous else {
        panic!("the first answer has no previous version");
    };
    assert_eq!(previous.version, 2);
    assert_eq!(previous.accepted_by, user("carol"));
    assert_eq!(previous.accepted_at, ts("2026-12-08T16:40:00.000Z"));

    // The second: created, and no `previous` in the text.
    assert_eq!(second.outcome, ApplyOutcome::Created);
    assert_eq!(second.previous, None);
    assert!(value(EX20_2).get("previous").is_none());

    // The third: unchanged; `accepted` and `previous` differ in `source_root` only.
    assert_eq!(third.outcome, ApplyOutcome::Unchanged);
    let Some(previous) = &third.previous else {
        panic!("the third answer has no previous version");
    };
    assert_ne!(&third.accepted, previous);
    assert_eq!(previous.source_root.as_deref(), Some("/home/bob/reports"));
    assert_eq!(
        third.accepted.source_root.as_deref(),
        Some("/home/bob/reports-2")
    );
    let mut same_root = third.accepted.clone();
    same_root.source_root = previous.source_root.clone();
    assert_eq!(&same_root, previous);

    assert_eq!(deleted.deleted, AcceptedVersion::new(&aa()));
}

#[test]
fn case_131_the_answer_of_the_workflow_schema_holds_the_schema_as_it_is_written() {
    let answer = WorkflowSchemaResponse {
        schema: workflow_schema(),
    };

    let text = written(&answer);
    assert_eq!(
        text,
        format!("{{\"schema\":{}}}", written(&workflow_schema()))
    );
    assert!(text.starts_with(r#"{"schema":{"#), "{}", &text[..40]);

    let back: WorkflowSchemaResponse = read(&text);
    assert_eq!(back, answer);
    assert_eq!(back.schema, workflow_schema());

    // An object or a boolean is a schema.
    let empty: WorkflowSchemaResponse = read(r#"{"schema":{}}"#);
    assert_eq!(written(&empty), r#"{"schema":{}}"#);
    let anything: WorkflowSchemaResponse = read(r#"{"schema":true}"#);
    assert_eq!(written(&anything), r#"{"schema":true}"#);
    assert_ne!(empty, answer);
}

#[test]
fn case_132_what_is_not_a_schema_answer_is_rejected() {
    let texts = [
        "{}",
        r#"{"schema":null}"#,
        r#"{"schema":"x"}"#,
        r#"{"schema":[]}"#,
        r#"{"schema":5}"#,
        r#"{"schema":{},"format":1}"#,
    ];
    for text in texts {
        rejected::<WorkflowSchemaResponse>(text);
    }
}

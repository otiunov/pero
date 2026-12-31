//! Cases 170 to 173: lists that are long enough to show that a sort is stable, and two
//! entries of one file (specification, O1, M2, M4, M5).
//!
//! A list of nine entries cannot show that a sort is stable: an unstable sort of the standard
//! library keeps the order of equal elements in a short list and moves them in a long one.

use pero_contracts::api::{
    CheckLayer, DaemonReloadResponse, DaemonStatus, ReloadOutcome, ReloadedFile, SpaceStatus,
    StepLoad, WorkflowListResponse,
};

use crate::examples::EX27;
use crate::support::{
    elements, long_input, long_order, read, reloaded, space_status, summary_of, wn, written_pretty,
};

/// `numbered_space(name, n)` of the test cases: `space_status(name)` with the decimal text
/// of `n` as its `timezone`.
fn numbered_space(name: &str, number: u32) -> SpaceStatus {
    let mut status = space_status(name);
    status.timezone = number.to_string();
    status
}

#[test]
fn cases_170_to_172_the_long_order_is_the_one_of_the_test_cases() {
    // The helpers of cases 170 to 172, checked against the numbers that the test cases name.
    let input = long_input();
    assert_eq!(input.len(), 60);
    assert_eq!(
        input[..5],
        [("d", 100), ("b", 99), ("a", 98), ("c", 97), ("d", 96)]
    );
    assert_eq!(input[59], ("c", 41));

    let order = long_order();
    assert_eq!(order.len(), 60);
    assert_eq!(order[0], ("a", 98));
    assert_eq!(order[1], ("a", 94));
    assert_eq!(order[14], ("a", 42));
    assert_eq!(order[15], ("b", 99));
    assert_eq!(order[29], ("b", 43));
    assert_eq!(order[30], ("c", 97));
    assert_eq!(order[44], ("c", 41));
    assert_eq!(order[45], ("d", 100));
    assert_eq!(order[59], ("d", 44));

    // It holds the entries that were given, each once.
    let mut given = input;
    given.sort();
    let mut expected = order;
    expected.sort();
    assert_eq!(given, expected);
}

#[test]
fn case_170_a_long_workflow_list_keeps_the_order_of_equal_keys() {
    let list: Vec<_> = long_input()
        .into_iter()
        .map(|(workflow, version)| summary_of("s", workflow, version))
        .collect();

    let answer = WorkflowListResponse::new(list);

    let held: Vec<(&str, u32)> = answer
        .workflows
        .iter()
        .map(|summary| (summary.workflow.as_str(), summary.accepted.version))
        .collect();
    assert_eq!(held, long_order());
    assert!(
        answer
            .workflows
            .iter()
            .all(|summary| summary.space.as_str() == "s")
    );
}

#[test]
fn case_171_a_long_list_of_spaces_keeps_the_order_of_equal_names() {
    let list: Vec<SpaceStatus> = long_input()
        .into_iter()
        .map(|(space, number)| numbered_space(space, number))
        .collect();
    let load = StepLoad {
        limit: 1,
        running: 0,
        waiting: 0,
    };

    let status = DaemonStatus::new("v", load, list);

    let held: Vec<(&str, &str)> = status
        .spaces
        .iter()
        .map(|space| (space.space.as_str(), space.timezone.as_str()))
        .collect();
    let expected: Vec<(&str, String)> = long_order()
        .into_iter()
        .map(|(space, number)| (space, number.to_string()))
        .collect();
    let expected: Vec<(&str, &str)> = expected
        .iter()
        .map(|(space, number)| (*space, number.as_str()))
        .collect();
    assert_eq!(held, expected);
    assert_eq!(status.version, "v");
    assert_eq!(status.steps, load);
}

#[test]
fn case_172_a_long_reload_answer_keeps_the_order_of_equal_files() {
    let list: Vec<ReloadedFile> = long_input()
        .into_iter()
        .map(|(name, version)| reloaded("s", &format!("/{name}.yaml"), version))
        .collect();
    assert_eq!(list[0].file.as_deref(), Some("/d.yaml"));
    assert_eq!(list[1].file.as_deref(), Some("/b.yaml"));
    assert_eq!(list[2].file.as_deref(), Some("/a.yaml"));
    assert_eq!(list[3].file.as_deref(), Some("/c.yaml"));

    let answer = DaemonReloadResponse::new(list);

    let held: Vec<(&str, Option<u32>)> = answer
        .files
        .iter()
        .map(|file| (file.file.as_deref().unwrap_or(""), file.version))
        .collect();
    let expected: Vec<(String, Option<u32>)> = long_order()
        .into_iter()
        .map(|(name, version)| (format!("/{name}.yaml"), Some(version)))
        .collect();
    let expected: Vec<(&str, Option<u32>)> = expected
        .iter()
        .map(|(file, version)| (file.as_str(), *version))
        .collect();
    assert_eq!(held, expected);
}

#[test]
fn case_173_two_entries_of_one_file_keep_the_order_they_were_given_in() {
    let entries: Vec<ReloadedFile> = elements(EX27, "files");
    assert_eq!(entries.len(), 4);
    let rejected_billing = entries[0].clone();
    let rejected_portal = entries[1].clone();
    let accepted = entries[2].clone();
    let removed = entries[3].clone();

    // The entries, member by member.
    let file = "/srv/pero/spaces/team/portal/pero/portal-export.yaml";
    assert_eq!(accepted.file.as_deref(), Some(file));
    assert_eq!(accepted.outcome, ReloadOutcome::Accepted);
    assert_eq!(accepted.workflow, Some(wn("portal-export-eu")));
    assert_eq!(accepted.version, Some(1));
    assert!(accepted.findings.is_empty());
    assert_eq!(removed.file.as_deref(), Some(file));
    assert_eq!(removed.outcome, ReloadOutcome::Removed);
    assert_eq!(removed.workflow, Some(wn("portal-export")));
    assert_eq!(removed.version, Some(7));
    assert!(removed.findings.is_empty());
    assert_eq!(accepted.space, removed.space);

    assert_eq!(
        rejected_billing.file.as_deref(),
        Some("/srv/pero/spaces/team/billing/pero/nightly.yaml")
    );
    assert_eq!(
        rejected_portal.file.as_deref(),
        Some("/srv/pero/spaces/team/portal/pero/nightly.yaml")
    );
    for (rejected, other) in [
        (&rejected_billing, &rejected_portal),
        (&rejected_portal, &rejected_billing),
    ] {
        assert_eq!(rejected.outcome, ReloadOutcome::Rejected);
        assert_eq!(rejected.workflow, Some(wn("nightly")));
        assert_eq!(rejected.version, Some(2));
        assert_eq!(rejected.findings.len(), 1);
        assert_eq!(rejected.findings[0].layer, CheckLayer::Environment);
        assert_eq!(rejected.findings[0].step, None);
        // Each finding names the other file.
        assert_eq!(
            rejected.findings[0].message,
            format!(
                "the workflow nightly is also defined in {}",
                other.file.as_deref().unwrap_or("")
            )
        );
    }

    // The order that the example names: the rejected file of `portal`, `accepted`,
    // `removed`, the rejected file of `billing`.
    let answer = DaemonReloadResponse::new(vec![
        rejected_portal.clone(),
        accepted.clone(),
        removed.clone(),
        rejected_billing.clone(),
    ]);
    assert_eq!(written_pretty(&answer), EX27);
    assert_eq!(read::<DaemonReloadResponse>(EX27), answer);
    assert_eq!(
        answer.files,
        [
            rejected_billing,
            rejected_portal,
            accepted.clone(),
            removed.clone()
        ]
    );

    // The function keeps the order that the backend gave, and does not know the rule that
    // puts the entry of the file first.
    let in_order = DaemonReloadResponse::new(vec![accepted.clone(), removed.clone()]);
    assert_eq!(in_order.files, [accepted.clone(), removed.clone()]);
    let turned = DaemonReloadResponse::new(vec![removed.clone(), accepted.clone()]);
    assert_eq!(turned.files, [removed, accepted]);
}

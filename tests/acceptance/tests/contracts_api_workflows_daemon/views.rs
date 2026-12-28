//! Cases 113 to 120: the workflow views (specification, F1 to F5).

use pero_contracts::ContentHash;
use pero_contracts::api::{
    AcceptedVersion, PauseChange, ScheduleStatus, WorkflowDetail, WorkflowSummary,
};
use pero_contracts::state::{AcceptedThrough, Actor, PausedState};
use pero_contracts::workflow::{Schedule, Workflow};

use crate::examples::{
    EX13, EX14, EX15_1, EX15_2, EX15_3, EX15_4, EX16_1, EX16_2, YM2, YM2_JSON, YM3, YM3_JSON, YML,
    YML_JSON,
};
use crate::support::{
    aa, asys, aw, pp, pr, read, sched, sp, ts, user, value, wf, wf2, wf3, wn, written,
    written_pretty,
};

#[test]
fn case_113_an_accepted_version_is_the_record_without_its_address() {
    let mut without_root = aw();
    without_root.source_root = None;

    let views = [
        AcceptedVersion::new(&aw()),
        AcceptedVersion::new(&aa()),
        AcceptedVersion::new(&asys()),
        AcceptedVersion::new(&without_root),
    ];
    for (view, text) in views.iter().zip(EX13) {
        assert_eq!(written(view), text);
        assert_eq!(&read::<AcceptedVersion>(text), view);
    }

    // The first has a root and a file, the second a root only, the third neither, the
    // fourth a file only: each of the two paths is taken on its own.
    let root = "/srv/pero/spaces/team/portal";
    let file = "/srv/pero/spaces/team/portal/pero/portal-export.yaml";
    assert_eq!(views[0].source_root.as_deref(), Some(root));
    assert_eq!(views[0].source_file.as_deref(), Some(file));
    assert_eq!(views[1].source_root.as_deref(), Some("/home/bob/reports"));
    assert_eq!(views[1].source_file, None);
    assert_eq!(views[2].source_root, None);
    assert_eq!(views[2].source_file, None);
    assert_eq!(views[3].source_root, None);
    assert_eq!(views[3].source_file.as_deref(), Some(file));

    // Every member is the one of the record.
    let record = aw();
    assert_eq!(views[0].version, 7);
    assert_eq!(views[0].hash, record.hash);
    assert_eq!(views[0].accepted_at, ts("2026-12-08T14:00:00.000Z"));
    assert_eq!(views[0].accepted_by, user("alice"));
    assert_eq!(views[0].through, AcceptedThrough::Reload);
    assert_eq!(views[1].version, 3);
    assert_eq!(views[1].accepted_by, user("bob"));
    assert_eq!(views[1].through, AcceptedThrough::Apply);
    assert_eq!(views[2].version, 1);
    assert_eq!(views[2].accepted_by, Actor::Daemon);
    assert_eq!(views[2].through, AcceptedThrough::BuiltIn);
    assert!(EX13[2].contains(r#""accepted_by":{"kind":"daemon"}"#));
    assert!(EX13[2].contains(r#""through":"built_in""#));

    // The space and the workflow of the record are not looked at.
    let mut elsewhere = aw();
    elsewhere.space = sp("zzz");
    elsewhere.workflow = wn("other");
    assert_eq!(
        AcceptedVersion::new(&elsewhere),
        AcceptedVersion::new(&aw())
    );
}

/// The four schedules of case 114, with whether the file leaves its schedule on.
fn schedules() -> [(Option<Schedule>, bool); 4] {
    [
        (None, false),
        (Some(sched(None)), true),
        (Some(sched(Some(true))), true),
        (Some(sched(Some(false))), false),
    ]
}

/// A row of the table of case 114: whether the file has a schedule that is on, the paused
/// state, and `paused` and `active` for `schedules_on` true and then false.
type Row = (bool, Option<PausedState>, [(bool, bool); 2]);

#[test]
fn case_114_the_status_of_a_schedule_for_the_24_combinations() {
    // The table of F2, as `paused` / `active`, for `schedules_on` true and then false. A row
    // for a schedule that is on stands for `enabled` absent and for `Some(true)`, and a row
    // for one that is not stands for no schedule and for `enabled` `Some(false)`.
    let table: [Row; 6] = [
        (false, None, [(false, false), (true, false)]),
        (false, Some(pp()), [(true, false), (true, false)]),
        (false, Some(pr()), [(false, false), (false, false)]),
        (true, None, [(false, true), (true, false)]),
        (true, Some(pp()), [(true, false), (true, false)]),
        (true, Some(pr()), [(false, true), (false, true)]),
    ];

    let mut combinations = 0;
    let mut active = Vec::new();
    for (schedule, on_in_file) in schedules() {
        for (row_on, state, expected) in &table {
            if *row_on != on_in_file {
                continue;
            }
            for (schedules_on, (paused, is_active)) in [true, false].into_iter().zip(*expected) {
                let status = ScheduleStatus::new(schedule.as_ref(), state.as_ref(), schedules_on);
                let what = format!("{schedule:?}, {state:?}, {schedules_on}");

                // The definition is the schedule that was given, with its `enabled` as it was.
                assert_eq!(status.definition, schedule, "{what}");
                assert_eq!(status.paused, paused, "{what}");
                assert_eq!(status.active, is_active, "{what}");

                // `changed` is present exactly with a state, and holds its time and its actor.
                let changed = state.as_ref().map(|state| PauseChange {
                    at: state.changed_at,
                    by: state.changed_by.clone(),
                });
                assert_eq!(status.changed, changed, "{what}");

                combinations += 1;
                if status.active {
                    active.push((
                        schedule.as_ref().and_then(|schedule| schedule.enabled),
                        state.as_ref().map(|state| state.paused),
                        schedules_on,
                    ));
                }
            }
        }
    }
    assert_eq!(combinations, 24);

    // Exactly six are active: a schedule that the file leaves on, with no state and
    // schedules on by default, and with a resume whatever the default is.
    assert_eq!(
        active,
        [
            (None, None, true),
            (None, Some(false), true),
            (None, Some(false), false),
            (Some(true), None, true),
            (Some(true), Some(false), true),
            (Some(true), Some(false), false),
        ]
    );

    // A state wins over the default of the space.
    let on = sched(None);
    let resumed = ScheduleStatus::new(Some(&on), Some(&pr()), false);
    assert!(!resumed.paused);
    assert!(resumed.active);
    let paused = ScheduleStatus::new(Some(&on), Some(&pp()), true);
    assert!(paused.paused);
    assert!(!paused.active);
    // Without a state the default decides, also for a workflow without a schedule.
    assert!(ScheduleStatus::new(None, None, false).paused);
    assert!(!ScheduleStatus::new(None, None, true).paused);
}

#[test]
fn case_115_the_statuses_of_ex14_are_written_as_shown() {
    let s = match wf().schedule {
        Some(schedule) => schedule,
        None => panic!("WF has no schedule"),
    };
    assert_eq!(s.cron, "0 3 * * *");
    assert_eq!(s.timezone.as_deref(), Some("Europe/Warsaw"));
    assert_eq!(s.enabled, None);
    let s_on = sched(Some(true));
    let s_off = sched(Some(false));
    let (pp, pr) = (pp(), pr());

    let rows = [
        ScheduleStatus::new(Some(&s), Some(&pp), true),
        ScheduleStatus::new(Some(&s), Some(&pr), false),
        ScheduleStatus::new(Some(&s), None, true),
        ScheduleStatus::new(Some(&s_on), Some(&pp), false),
        ScheduleStatus::new(Some(&s_off), Some(&pr), true),
        ScheduleStatus::new(None, Some(&pr), true),
        ScheduleStatus::new(None, None, true),
        ScheduleStatus::new(None, None, false),
    ];
    for (index, (row, text)) in rows.iter().zip(EX14).enumerate() {
        assert_eq!(written(row), text, "row {}", index + 1);
        assert_eq!(&read::<ScheduleStatus>(text), row, "row {}", index + 1);
    }

    // Nothing of the definition is changed: an `enabled` that is `Some(true)` is written.
    assert!(written(&rows[3]).contains(r#""enabled":true"#));
    assert!(!written(&rows[2]).contains("enabled"));
    assert_eq!(rows[3].definition, Some(s_on));
    assert_eq!(rows[4].definition, Some(s_off));

    // `changed` holds the time and the actor of the state; its space and its workflow are
    // not looked at.
    let expected = PauseChange {
        at: ts("2026-12-10T09:30:00.000Z"),
        by: user("carol"),
    };
    assert_eq!(
        ScheduleStatus::new(None, Some(&pp), false).changed,
        Some(expected.clone())
    );
    let mut elsewhere = pp.clone();
    elsewhere.space = sp("zzz");
    elsewhere.workflow = wn("other");
    assert_eq!(
        ScheduleStatus::new(None, Some(&elsewhere), false).changed,
        Some(expected)
    );
    // The resume was given by another user at another time.
    let resumed = PauseChange {
        at: ts("2026-12-11T08:00:00.000Z"),
        by: user("alice"),
    };
    assert_eq!(rows[5].changed, Some(resumed));
}

#[test]
fn case_116_a_summary_takes_each_member_from_one_document_and_compares_nothing() {
    // The record is of `portal-export` in `team`, the definition is named `adhoc-report`,
    // and the state is of `sandbox`.
    let first = WorkflowSummary::new(&aw(), &wf2(), Some(&pr()), true);
    assert_eq!(first.space, sp("team"));
    assert_eq!(first.workflow, wn("portal-export"));
    assert_eq!(first.description, None);
    assert_eq!(first.accepted, AcceptedVersion::new(&aw()));
    assert_eq!(first.schedule.definition, None);
    assert!(!first.schedule.paused);
    assert_eq!(
        first.schedule.changed,
        Some(PauseChange {
            at: ts("2026-12-11T08:00:00.000Z"),
            by: user("alice"),
        })
    );
    assert!(!first.schedule.active);
    assert_eq!(first.schedule, ScheduleStatus::new(None, Some(&pr()), true));

    let second = WorkflowSummary::new(&asys(), &wf3(), None, true);
    assert_eq!(second.space, sp("system"));
    assert_eq!(second.workflow, wn("prune"));
    assert_eq!(
        second.description.as_deref(),
        Some("Deletes old runs and logs")
    );
    assert_eq!(second.accepted, AcceptedVersion::new(&asys()));
    assert_eq!(second.accepted.accepted_by, Actor::Daemon);
    assert_eq!(second.accepted.through, AcceptedThrough::BuiltIn);
    assert!(!second.schedule.paused);
    assert_eq!(second.schedule.changed, None);
    assert!(second.schedule.active);
    assert_eq!(
        second.schedule,
        ScheduleStatus::new(wf3().schedule.as_ref(), None, true)
    );

    // The default of the space reaches the status.
    let off = WorkflowSummary::new(&asys(), &wf3(), None, false);
    assert!(off.schedule.paused);
    assert!(!off.schedule.active);
}

#[test]
fn case_117_a_detail_keeps_the_text_as_it_is() {
    let from_str = WorkflowDetail::new(&aw(), &wf(), "not yaml: [", None, true);
    let from_string = WorkflowDetail::new(&aw(), &wf(), String::from("not yaml: ["), None, true);
    assert_eq!(from_str, from_string);

    assert_eq!(from_str.yaml, "not yaml: [");
    assert_eq!(from_str.definition, wf());
    assert_eq!(
        from_str.summary,
        WorkflowSummary::new(&aw(), &wf(), None, true)
    );
    assert!(from_str.summary.schedule.active);

    // The paused state and the default of the space reach the summary.
    let paused = WorkflowDetail::new(&aw(), &wf(), YML, Some(&pp()), false);
    assert_eq!(
        paused.summary,
        WorkflowSummary::new(&aw(), &wf(), Some(&pp()), false)
    );
    assert_eq!(paused.yaml, YML);
    let off = WorkflowDetail::new(&aa(), &wf2(), YM2, None, false);
    assert!(off.summary.schedule.paused);
}

#[test]
fn case_118_the_summaries_of_ex15_are_written_as_shown() {
    let first = WorkflowSummary::new(&aw(), &wf(), Some(&pp()), true);
    let second = WorkflowSummary::new(&aa(), &wf2(), None, false);
    let third = WorkflowSummary::new(&asys(), &wf3(), None, true);
    let fourth = WorkflowSummary::new(&aa(), &wf2(), Some(&pr()), false);

    assert_eq!(written_pretty(&first), EX15_1);
    assert_eq!(written(&second), EX15_2);
    assert_eq!(written(&third), EX15_3);
    assert_eq!(written(&fourth), EX15_4);

    assert_eq!(read::<WorkflowSummary>(EX15_1), first);
    assert_eq!(read::<WorkflowSummary>(EX15_2), second);
    assert_eq!(read::<WorkflowSummary>(EX15_3), third);
    assert_eq!(read::<WorkflowSummary>(EX15_4), fourth);

    // The first: paused by `carol`, accepted by `alice`.
    let Some(changed) = &first.schedule.changed else {
        panic!("the first summary has no change");
    };
    assert_eq!(changed.by, user("carol"));
    assert_eq!(first.accepted.accepted_by, user("alice"));
    assert_eq!(
        first.description.as_deref(),
        Some("Daily data export from the portal")
    );
    assert!(first.schedule.paused);
    assert!(!first.schedule.active);

    // The second: no description, no schedule, paused by the default of the space.
    assert_eq!(second.description, None);
    assert_eq!(second.schedule.definition, None);
    assert!(second.schedule.paused);
    assert_eq!(second.schedule.changed, None);
    assert!(!second.schedule.active);
    let text = value(EX15_2);
    assert!(text.get("description").is_none());
    assert!(text["schedule"].get("definition").is_none());
    assert!(text["schedule"].get("changed").is_none());

    // The third: active.
    assert!(third.schedule.active);
    assert!(!third.schedule.paused);

    // The fourth: resumed, and not active because the file has no schedule.
    assert!(fourth.schedule.changed.is_some());
    assert!(!fourth.schedule.paused);
    assert!(!fourth.schedule.active);
}

#[test]
fn case_119_the_details_of_ex16_are_written_as_shown() {
    let first = WorkflowDetail::new(&aw(), &wf(), YML, Some(&pp()), true);
    let second = WorkflowDetail::new(&aa(), &wf2(), YM2, None, false);

    assert_eq!(written_pretty(&first), EX16_1);
    assert_eq!(written(&second), EX16_2);
    assert_eq!(read::<WorkflowDetail>(EX16_1), first);
    assert_eq!(read::<WorkflowDetail>(EX16_2), second);

    // The definition keeps the forms of a workflow file inside the answer.
    let text = value(EX16_1);
    let definition = &text["definition"];
    assert!(
        definition["params"]["full_refresh"]
            .get("choices")
            .is_none()
    );
    assert_eq!(
        definition["params"]["region"]["choices"],
        value(r#"["eu","us"]"#)
    );
    assert!(definition["steps"][0].get("needs").is_none());
    assert_eq!(definition["steps"][1]["needs"], value(r#"["fetch"]"#));

    // `yaml` is the JSON string of the file.
    assert_eq!(read::<String>(YML_JSON), YML);
    assert_eq!(text["yaml"], value(YML_JSON));
    assert!(EX16_1.ends_with(&format!("  \"yaml\": {YML_JSON}\n}}")));

    let text = value(EX16_2);
    let definition = &text["definition"];
    assert!(definition.get("params").is_none());
    assert!(definition.get("schedule").is_none());
    assert!(definition.get("description").is_none());
    assert_eq!(text["yaml"], value(YM2_JSON));
}

#[test]
fn case_120_the_inputs_agree_with_each_other() {
    assert_eq!(ContentHash::of(YML.as_bytes()), aw().hash);
    assert_eq!(ContentHash::of(YM2.as_bytes()), aa().hash);
    assert_eq!(ContentHash::of(YM3.as_bytes()), asys().hash);

    let files = [(YML, wf()), (YM2, wf2()), (YM3, wf3())];
    for (text, expected) in files {
        match serde_saphyr::from_str::<Workflow>(text) {
            Ok(workflow) => assert_eq!(workflow, expected),
            Err(error) => panic!("the file was not read as a workflow: {error}\n{text}"),
        }
    }

    assert_eq!(YML.len(), 593);
    assert_eq!(YM2.len(), 93);
    assert_eq!(YM3.len(), 149);

    // Each file ends with a line feed, and its JSON string holds the same text.
    for (file, json) in [(YML, YML_JSON), (YM2, YM2_JSON), (YM3, YM3_JSON)] {
        assert!(file.ends_with('\n'));
        assert_eq!(read::<String>(json), file);
    }
}

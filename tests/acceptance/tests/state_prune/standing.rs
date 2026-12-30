//! Cases 17 to 24 and 86: how a run stands (specification, PS1 to PS8, PK1, PK2, PN2, PN3).

use pero_contracts::Timestamp;
use pero_contracts::state::{ReadError, RunState, RunStatus, StateFile};
use pero_state::{BlockReason, LogsRemoval, RunRemoval, RunStanding};

use crate::scenes::{InTheWay, five, in_the_way, standings, standings_expected};
use crate::support::{
    Out, Tmp, blocked, context, exists, finished, folder, json, later, link, made, marker_name, r,
    read, rr, start, state, write,
};

#[test]
fn case_17_the_eight_standings() {
    let tmp = Tmp::new();
    standings(&tmp);
    let before = tmp.seen();

    for (run, expected) in standings_expected(&tmp) {
        assert_eq!(tmp.standing(&run), expected, "{run:?}");
    }

    tmp.assert_unchanged(&before, "run_standing");
}

#[test]
fn case_18_a_run_without_a_folder_is_absent() {
    let tmp = Tmp::new();
    five(&tmp);

    assert_eq!(tmp.standing(&r(9)), RunStanding::Absent);
    assert_eq!(tmp.standing(&rr("team", "billing", 0)), RunStanding::Absent);
    assert_eq!(
        tmp.standing(&rr("other", "portal-export", 0)),
        RunStanding::Absent
    );
}

#[test]
fn case_19_anything_at_the_place_of_the_marker_makes_the_run_marked() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Running);
    made(&store, &r(1), RunStatus::Queued);
    made(&store, &r(2), RunStatus::Success);
    tmp.hand_marker(&r(2));
    tmp.empty(&r(3));
    tmp.hand_marker(&r(3));
    tmp.hand(&r(4), RunStatus::Success);
    folder(&tmp.marker(&r(4)));
    tmp.hand(&r(5), RunStatus::Success);
    let file_outside = format!("{}/marker.json", out.path());
    write(&file_outside, b"outside");
    link(&file_outside, &tmp.marker(&r(5)));
    tmp.hand(&r(6), RunStatus::Failed);
    write(&tmp.marker(&r(6)), &read(&tmp.marker(&r(0))));

    let outside = out.picture();
    let before = tmp.seen();

    for n in 0..=6 {
        assert_eq!(tmp.standing(&r(n)), RunStanding::Marked, "r({n})");
    }

    tmp.assert_unchanged(&before, "run_standing");
    out.assert_unchanged(&outside);
}

#[test]
fn case_20_the_status_and_the_times_of_a_run_state_are_answered_as_they_are_written() {
    let tmp = Tmp::new();
    let statuses = [
        RunStatus::Success,
        RunStatus::Failed,
        RunStatus::Cancelled,
        RunStatus::Queued,
        RunStatus::Running,
        RunStatus::NeedsAttention,
    ];
    for (n, status) in (0..).zip(statuses) {
        tmp.hand(&r(n), status);
    }
    let mut without_end = state(&r(6), RunStatus::Failed);
    without_end.ended_at = None;
    write(&tmp.run(&r(6)), &json(&without_end));
    assert!(!exists(&tmp.active()), "the case has no folder `active`");

    for (n, status) in (0..).zip(statuses) {
        let expected = if n <= 2 {
            finished(n, status)
        } else {
            RunStanding::Unfinished { status }
        };
        assert_eq!(tmp.standing(&r(n)), expected, "r({n})");
    }
    assert_eq!(
        tmp.standing(&r(6)),
        RunStanding::Finished {
            status: RunStatus::Failed,
            started_at: start(6),
            ended_at: None,
        }
    );
}

#[test]
fn case_21_a_run_state_that_is_not_valid_makes_the_run_damaged() {
    let tmp = Tmp::new();
    let whole = json(&state(&r(1), RunStatus::Success));
    let mut with_extra: serde_json::Value =
        serde_json::from_slice(&json(&state(&r(3), RunStatus::Success))).unwrap();
    with_extra
        .as_object_mut()
        .unwrap()
        .insert("extra".to_owned(), serde_json::json!(1));
    let contents: [Vec<u8>; 5] = [
        Vec::new(),
        whole[..whole.len() / 2].to_vec(),
        b"not json".to_vec(),
        serde_json::to_vec_pretty(&with_extra).unwrap(),
        json(&context(&r(4))),
    ];
    for (n, bytes) in (0..).zip(&contents) {
        assert!(
            matches!(RunState::from_json(bytes), Err(ReadError::Invalid { .. })),
            "the fixture of r({n}) is a run state that reads"
        );
        write(&tmp.run(&r(n)), bytes);
    }

    for n in 0..=4 {
        assert_eq!(
            tmp.standing(&r(n)),
            RunStanding::Damaged {
                path: tmp.run(&r(n)),
            },
            "r({n})"
        );
    }
}

/// One of the five tests of case 22.
fn case_22(way: InTheWay) {
    let scene = in_the_way(way);
    let outside = scene.out.picture();
    let before = scene.tmp.seen();

    assert_eq!(
        scene.tmp.standing(&r(0)),
        blocked(scene.path.clone(), BlockReason::NotAFolder)
    );

    scene.tmp.assert_unchanged(&before, "run_standing");
    scene.out.assert_unchanged(&outside);
}

#[test]
fn case_22_a_a_link_at_runs_blocks_the_run() {
    case_22(InTheWay::RunsLink);
}

#[test]
fn case_22_b_a_link_at_the_space_folder_blocks_the_run() {
    case_22(InTheWay::SpaceLink);
}

#[test]
fn case_22_c_a_link_at_the_workflow_folder_blocks_the_run() {
    case_22(InTheWay::WorkflowLink);
}

#[test]
fn case_22_d_a_link_at_the_run_folder_blocks_the_run() {
    case_22(InTheWay::RunLink);
}

#[test]
fn case_22_e_a_regular_file_at_the_run_folder_blocks_the_run() {
    case_22(InTheWay::RunFile);
}

/// The calls of case 23, after its start state is made: the run is blocked by what lies at
/// `ACTIVE`, for the standing and for both removals.
fn case_23(tmp: &Tmp) {
    let before = tmp.seen();
    let expected = blocked(tmp.active(), BlockReason::NotAFolder);

    assert_eq!(tmp.standing(&r(0)), expected);
    assert_eq!(
        tmp.remove(&r(0), later()),
        RunRemoval::Kept(expected.clone())
    );
    assert_eq!(tmp.remove_logs(&r(0)), LogsRemoval::Kept(expected));

    tmp.assert_unchanged(&before, "the calls of case 23");
}

#[test]
fn case_23_a_a_regular_file_at_active_blocks_the_run() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Success);
    write(&tmp.active(), b"a plain file");

    case_23(&tmp);
}

#[test]
fn case_23_b_a_link_at_active_blocks_the_run_and_is_not_gone_through() {
    let tmp = Tmp::new();
    let out = Out::new();
    tmp.hand(&r(0), RunStatus::Success);
    let active_outside = format!("{}/active", out.path());
    write(&format!("{active_outside}/{}", marker_name(&r(0))), b"");
    link(&active_outside, &tmp.active());
    let outside = out.picture();

    case_23(&tmp);

    out.assert_unchanged(&outside);
}

#[test]
fn case_24_a_link_at_the_place_of_the_run_state_blocks_the_run() {
    let tmp = Tmp::new();
    let out = Out::new();
    tmp.hand(&r(0), RunStatus::Success);
    let out_run = out.run(&r(1));
    link(&format!("{out_run}/run.json"), &tmp.run(&r(1)));
    let outside = out.picture();
    let before = tmp.seen();

    assert_eq!(
        tmp.standing(&r(1)),
        blocked(tmp.run(&r(1)), BlockReason::NotAFile)
    );

    tmp.assert_unchanged(&before, "run_standing");
    out.assert_unchanged(&outside);
}

#[test]
fn case_86_a_run_state_of_another_space_or_workflow_blocks_the_run() {
    let tmp = Tmp::new();
    write(
        &tmp.run(&r(0)),
        &json(&state(&rr("other", "portal-export", 0), RunStatus::Success)),
    );
    write(
        &tmp.run(&r(1)),
        &json(&state(&rr("team", "billing", 1), RunStatus::Success)),
    );
    let before = tmp.seen();

    for n in 0..=1 {
        let expected = blocked(tmp.run(&r(n)), BlockReason::Misplaced);
        assert_eq!(tmp.standing(&r(n)), expected, "r({n})");
        assert_eq!(
            tmp.remove(&r(n), Timestamp::MAX),
            RunRemoval::Kept(expected.clone()),
            "r({n})"
        );
        assert_eq!(
            tmp.remove_logs(&r(n)),
            LogsRemoval::Kept(expected),
            "r({n})"
        );
    }

    tmp.assert_unchanged(&before, "the calls of case 86");
}

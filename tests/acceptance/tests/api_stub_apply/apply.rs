//! Cases 16 to 27: `workflow_apply` (specification, AP1 to AP10, with GE3 and GE4).
//!
//! An answer of an apply that succeeds is a value of the contract, and it is compared with the
//! value that the test cases give (`CREATED`, `REPLACED`, `SAME`) or member by member. A
//! `conflict` is checked for its code and for what its message names, and never compared with
//! a text or with another answer. The error of an apply that fails the check is compared with
//! `refusal()` of a report: of `L1(text)`, which the test computes, or of the report that
//! `workflow_check` gave for the same space, text and source root (016, B29).
//!
//! After an apply that changed the state, a case reads the record, the text and the paused
//! state through the readers of the snapshot; it never compares the whole snapshot (F4).

use pero_contracts::state::AcceptedWorkflow;
use serde_json::{Value, json};

use crate::support::{
    ALICE, BASE_WORKFLOWS, BOB, CAROL, ROOT, assert_conflict_naming, assert_is, assert_json, base,
    big, json as value_of, l1, listed, no_workflow, ok_json, paused, rec, record, refusal,
    report_of, show, start, t, two, ver,
};
use crate::values::{
    AA, AS, CREATED, FAULTS, INVALID, NEVER, NIGHTLY, NOZONE, PA, REPLACED, SAME, UNREAD, YM2,
    YM2B, YM3B,
};

/// The definition that `pero_workflow::parse` reads from a text, as JSON.
#[track_caller]
fn definition_of(text: &str) -> Value {
    let read = match pero_workflow::parse(text) {
        Ok(read) => read,
        Err(error) => panic!("the text does not read: {error}"),
    };
    match serde_json::to_value(&read) {
        Ok(value) => value,
        Err(error) => panic!("the definition is not written: {error}"),
    }
}

/// `{"kind":"user","name":…}`.
fn user(name: &str) -> Value {
    json!({"kind": "user", "name": name})
}

// ---------------------------------------------------------------------------------------
// A new version, and the same file
// ---------------------------------------------------------------------------------------

#[test]
fn case_16_an_apply_creates_a_workflow_that_the_commands_of_154_then_answer_for() {
    let started = start(base());
    started.at(100);

    assert_is(
        "workflow_show before the apply",
        &started.show(BOB, "sandbox", "nightly-load"),
        &no_workflow("nightly-load", "sandbox"),
    );

    assert_json(
        "the apply of NIGHTLY",
        &started.apply(BOB, "sandbox", NIGHTLY, Some(ROOT), None),
        &value_of(CREATED),
    );

    // The state, through the readers of the snapshot.
    assert_eq!(
        started.accepted("sandbox", "nightly-load"),
        Some(rec(
            "sandbox",
            "nightly-load",
            1,
            NIGHTLY,
            t(100),
            "bob",
            Some(ROOT)
        ))
    );
    assert_eq!(
        started.yaml("sandbox", "nightly-load").as_deref(),
        Some(NIGHTLY)
    );
    assert_eq!(started.paused_state("sandbox", "nightly-load"), None);
    started.assert_rest_as_seeded(&BASE_WORKFLOWS, ("sandbox", "nightly-load"));

    // The eight commands of 154 answer for it as for a seeded workflow.
    let answer = started.show(BOB, "sandbox", "nightly-load");
    let detail = ok_json("workflow_show after the apply", &answer);
    assert_eq!(detail["yaml"], NIGHTLY, "{}", show(&answer));
    assert_eq!(detail["summary"]["accepted"], value_of(CREATED)["accepted"]);
    assert_eq!(detail["summary"]["workflow"], "nightly-load");
    // Schedules are off in `sandbox`, and nobody paused or resumed the workflow.
    assert_eq!(
        detail["summary"]["schedule"],
        json!({"paused": true, "active": false})
    );
    assert_eq!(detail["definition"], definition_of(NIGHTLY));

    assert_eq!(
        listed(
            "workflow_list of sandbox",
            &started.list(BOB, Some("sandbox"))
        ),
        [
            ("sandbox".to_owned(), "adhoc-report".to_owned()),
            ("sandbox".to_owned(), "nightly-load".to_owned()),
        ]
    );

    let answer = started.pause(BOB, "sandbox", "nightly-load");
    assert_eq!(answer.0, 200, "workflow_pause: {}", show(&answer));
    let answer = started.resume(BOB, "sandbox", "nightly-load");
    let resumed = ok_json("workflow_resume", &answer);
    assert_eq!(resumed["schedule"]["paused"], false, "{}", show(&answer));
}

#[test]
fn case_17_an_apply_of_other_bytes_replaces_the_accepted_version() {
    let started = start(base());
    started.at(100);

    assert_json(
        "the apply of YM2B",
        &started.apply(CAROL, "sandbox", YM2B, None, None),
        &value_of(REPLACED),
    );

    assert_eq!(
        started.accepted("sandbox", "adhoc-report"),
        Some(rec(
            "sandbox",
            "adhoc-report",
            4,
            YM2B,
            t(100),
            "carol",
            None
        ))
    );
    assert_eq!(
        started.yaml("sandbox", "adhoc-report").as_deref(),
        Some(YM2B)
    );
    started.assert_rest_as_seeded(&BASE_WORKFLOWS, ("sandbox", "adhoc-report"));
}

#[test]
fn case_18_an_apply_of_the_accepted_bytes_keeps_the_version_and_takes_the_source_root() {
    let started = start(base());
    started.at(100);

    assert_json(
        "the apply of YM2 from another clone",
        &started.apply(CAROL, "sandbox", YM2, Some("/home/bob/reports-2"), None),
        &value_of(SAME),
    );

    let expected = AcceptedWorkflow {
        source_root: Some("/home/bob/reports-2".to_owned()),
        ..record(AA)
    };
    assert_eq!(started.accepted("sandbox", "adhoc-report"), Some(expected));
    assert_eq!(
        started.yaml("sandbox", "adhoc-report").as_deref(),
        Some(YM2)
    );
    started.assert_rest_as_seeded(&BASE_WORKFLOWS, ("sandbox", "adhoc-report"));
}

#[test]
fn case_19_an_apply_of_the_accepted_bytes_changes_nothing_but_the_source_root() {
    let started = start(base());
    started.at(100);
    let accepted = ver(&record(AA));

    // The source root of the record: nothing changes.
    let answer = started.apply(BOB, "sandbox", YM2, Some("/home/bob/reports"), None);
    let applied = ok_json("the apply with the source root of the record", &answer);
    assert_eq!(applied["outcome"], "unchanged", "{}", show(&answer));
    assert_eq!(applied["accepted"], accepted, "{}", show(&answer));
    assert_eq!(applied["previous"], accepted, "{}", show(&answer));
    started.assert_unchanged();

    // No source root: the record loses its own.
    let without_root = AcceptedWorkflow {
        source_root: None,
        ..record(AA)
    };
    let answer = started.apply(BOB, "sandbox", YM2, None, None);
    let applied = ok_json("the apply without a source root", &answer);
    assert_eq!(applied["outcome"], "unchanged", "{}", show(&answer));
    assert_eq!(applied["previous"], accepted, "{}", show(&answer));
    assert_eq!(applied["accepted"], ver(&without_root), "{}", show(&answer));
    assert!(
        applied["accepted"].get("source_root").is_none(),
        "{}",
        show(&answer)
    );
    assert_eq!(
        started.accepted("sandbox", "adhoc-report"),
        Some(without_root)
    );

    // The same request again: nothing changes.
    let before = started.snapshot();
    let answer = started.apply(BOB, "sandbox", YM2, None, None);
    let applied = ok_json("the same apply again", &answer);
    assert_eq!(
        applied["accepted"],
        applied["previous"],
        "{}",
        show(&answer)
    );
    assert!(applied.get("previous").is_some(), "{}", show(&answer));
    started.assert_state(&before);
}

// ---------------------------------------------------------------------------------------
// The refusals, in their order
// ---------------------------------------------------------------------------------------

#[test]
fn case_20_an_apply_in_a_folder_managed_space_is_a_conflict_that_names_the_space() {
    let started = start(base());

    // The text is not read and no workflow is looked for. Each answer is checked for its code
    // and for the space that its message names; no answer is compared with another.
    assert_conflict_naming(
        "the apply of YM2 in team",
        &started.apply(ALICE, "team", YM2, None, None),
        &["team"],
    );
    assert_conflict_naming(
        "the apply of a text with faults in team",
        &started.apply(ALICE, "team", UNREAD, None, None),
        &["team"],
    );
    assert_conflict_naming(
        "the apply in team with a base version",
        &started.apply(ALICE, "team", YM2, None, Some(99)),
        &["team"],
    );
    assert_conflict_naming(
        "the apply in team of a workflow that the space does not have",
        &started.apply(CAROL, "team", NIGHTLY, Some(ROOT), None),
        &["team"],
    );
    assert_conflict_naming(
        "the apply of YM2 in archive",
        &started.apply(BOB, "archive", YM2, None, None),
        &["archive"],
    );

    started.assert_unchanged();
}

#[test]
fn case_21_a_text_that_fails_layer_1_is_invalid_whatever_the_base_version_is() {
    let started = start(base());
    let big = big();

    for text in [UNREAD, INVALID, NEVER, NOZONE, "", big.as_str()] {
        let expected = refusal("L1 of the text", &l1(text));

        assert_is(
            "the apply of a text with faults",
            &started.apply(BOB, "sandbox", text, None, None),
            &expected,
        );
        // The check with the same members gives every finding of it (016, B29).
        let report = report_of(
            "the check of the same text",
            &started.check(BOB, "sandbox", text, None),
        );
        assert_eq!(refusal("the report of the check", &report), expected);

        // A file with faults is `invalid` whatever `base_version` is (016, B30): 3 is the
        // accepted version of `adhoc-report`, which three of the texts name, and 99 is not.
        for base_version in [3, 99] {
            assert_is(
                &format!("the apply of a text with faults and the base version {base_version}"),
                &started.apply(BOB, "sandbox", text, None, Some(base_version)),
                &expected,
            );
        }
    }

    started.assert_unchanged();
}

#[test]
fn case_22_a_text_that_fails_layer_2_is_refused_with_the_report_of_the_check() {
    let started = start(base());

    // The report first, and then the apply of the same space, text and source root.
    let report = report_of(
        "the check of FAULTS",
        &started.check(BOB, "sandbox", FAULTS, Some(ROOT)),
    );
    let expected = refusal("the report of the check of FAULTS", &report);
    assert_is(
        "the apply of FAULTS",
        &started.apply(BOB, "sandbox", FAULTS, Some(ROOT), None),
        &expected,
    );
    assert_is(
        "the apply of FAULTS with a base version",
        &started.apply(BOB, "sandbox", FAULTS, Some(ROOT), Some(1)),
        &expected,
    );
    started.assert_unchanged();

    // The bytes of the text are the accepted ones of `env-faults`: `invalid` all the same.
    let started = start(two());
    let report = report_of(
        "the check of FAULTS without a source root",
        &started.check(BOB, "sandbox", FAULTS, None),
    );
    assert_is(
        "the apply of the accepted bytes of env-faults",
        &started.apply(BOB, "sandbox", FAULTS, None, None),
        &refusal("the report of the check of FAULTS", &report),
    );
    started.assert_unchanged();
}

#[test]
fn case_23_a_base_version_that_is_not_the_accepted_one_is_a_conflict() {
    let started = start(two());

    // `adhoc-report` of `system` is at the version 57.
    assert_conflict_naming(
        "the apply of YM2B on the version 41",
        &started.apply(CAROL, "system", YM2B, None, Some(41)),
        &["adhoc-report", "41", "57"],
    );
    assert_conflict_naming(
        "the apply of YM2B on the version 0",
        &started.apply(CAROL, "system", YM2B, None, Some(0)),
        &["adhoc-report", "57"],
    );
    assert_conflict_naming(
        "the apply of the accepted bytes on the version 41",
        &started.apply(CAROL, "system", YM2, None, Some(41)),
        &["41", "57"],
    );

    // A workflow that does not exist is at no version.
    for base_version in [0, 1, 41] {
        let answer = started.apply(BOB, "sandbox", NIGHTLY, Some(ROOT), Some(base_version));
        let what = format!("the apply of NIGHTLY on the version {base_version}");
        assert_conflict_naming(&what, &answer, &["nightly-load"]);
        if base_version == 41 {
            assert_conflict_naming(&what, &answer, &["41"]);
        }
    }

    started.assert_unchanged();
}

#[test]
fn case_24_a_base_version_guards_a_change_and_an_earlier_text_is_a_new_version() {
    let started = start(base());

    // An agent reads the version and bases its change on it (016, the note for 153).
    let answer = started.show(BOB, "sandbox", "adhoc-report");
    let detail = ok_json("workflow_show", &answer);
    let Some(version) = detail["summary"]["accepted"]["version"].as_u64() else {
        panic!("the detail has no version: {}", show(&answer));
    };
    assert_eq!(version, 3);
    let version = u32::try_from(version).unwrap();

    started.at(100);
    let answer = started.apply(BOB, "sandbox", YM2B, None, Some(version));
    let applied = ok_json("the apply of YM2B on the version 3", &answer);
    assert_eq!(applied["outcome"], "replaced", "{}", show(&answer));
    assert_eq!(applied["accepted"]["version"], 4, "{}", show(&answer));

    started.at(200);
    let before = started.snapshot();
    assert_conflict_naming(
        "the apply of YM2 on the version 3, which is no longer the accepted one",
        &started.apply(CAROL, "sandbox", YM2, None, Some(3)),
        &["adhoc-report", "3", "4"],
    );
    started.assert_state(&before);

    // A text that was accepted before is a new version: only the accepted hash counts.
    let answer = started.apply(CAROL, "sandbox", YM2, None, Some(4));
    let applied = ok_json("the apply of YM2 on the version 4", &answer);
    assert_eq!(applied["outcome"], "replaced", "{}", show(&answer));
    assert_eq!(
        applied["accepted"],
        ver(&rec(
            "sandbox",
            "adhoc-report",
            5,
            YM2,
            t(200),
            "carol",
            None
        )),
        "{}",
        show(&answer)
    );
    assert_eq!(
        applied["previous"],
        ver(&rec(
            "sandbox",
            "adhoc-report",
            4,
            YM2B,
            t(100),
            "bob",
            None
        )),
        "{}",
        show(&answer)
    );

    // The same file: the record keeps who accepted it and when.
    started.at(300);
    let answer = started.apply(BOB, "sandbox", YM2, None, Some(5));
    let applied = ok_json("the apply of YM2 on the version 5", &answer);
    assert_eq!(applied["outcome"], "unchanged", "{}", show(&answer));
    assert_eq!(
        applied["accepted"]["accepted_at"],
        t(200).to_string(),
        "{}",
        show(&answer)
    );
    assert_eq!(
        applied["accepted"]["accepted_by"],
        user("carol"),
        "{}",
        show(&answer)
    );
}

// ---------------------------------------------------------------------------------------
// What an apply touches
// ---------------------------------------------------------------------------------------

#[test]
fn case_25_the_workflow_of_an_apply_is_the_one_of_its_space_with_the_name_of_the_file() {
    let started = start(base());
    started.at(100);

    // `system` has no `adhoc-report`; `sandbox` has one, which the apply does not touch.
    let answer = started.apply(CAROL, "system", YM2, None, None);
    let applied = ok_json("the apply of YM2 in system", &answer);
    assert_eq!(applied["space"], "system", "{}", show(&answer));
    assert_eq!(applied["workflow"], "adhoc-report", "{}", show(&answer));
    assert_eq!(applied["outcome"], "created", "{}", show(&answer));
    assert_eq!(applied["accepted"]["version"], 1, "{}", show(&answer));

    assert_eq!(
        started.accepted("system", "adhoc-report"),
        Some(rec("system", "adhoc-report", 1, YM2, t(100), "carol", None))
    );
    assert_eq!(
        started.accepted("sandbox", "adhoc-report"),
        Some(record(AA))
    );
    started.assert_rest_as_seeded(&BASE_WORKFLOWS, ("system", "adhoc-report"));
}

#[test]
fn case_26_a_built_in_workflow_is_replaced_like_any_other() {
    let started = start(base());
    started.at(100);

    let answer = started.apply(CAROL, "system", YM3B, None, None);
    let applied = ok_json("the apply of YM3B in system", &answer);
    assert_eq!(applied["outcome"], "replaced", "{}", show(&answer));
    assert_eq!(applied["accepted"]["version"], 2, "{}", show(&answer));
    assert_eq!(applied["previous"], ver(&record(AS)), "{}", show(&answer));
    assert_eq!(applied["previous"]["through"], "built_in");
    assert_eq!(
        applied["previous"]["accepted_by"],
        json!({"kind": "daemon"})
    );
}

#[test]
fn case_27_a_workflow_that_is_replaced_keeps_its_paused_state() {
    let started = start(base().paused(paused(PA)));
    started.at(100);

    let answer = started.apply(BOB, "sandbox", YM2B, None, None);
    let applied = ok_json("the apply of YM2B", &answer);
    assert_eq!(applied["outcome"], "replaced", "{}", show(&answer));

    assert_eq!(
        started.paused_state("sandbox", "adhoc-report"),
        Some(paused(PA))
    );
    let answer = started.list(BOB, Some("sandbox"));
    let list = ok_json("workflow_list of sandbox", &answer);
    assert_eq!(
        list["workflows"].as_array().map(Vec::len),
        Some(1),
        "{}",
        show(&answer)
    );
    assert_eq!(
        list["workflows"][0]["schedule"],
        json!({
            "paused": false,
            "changed": {
                "at": "2026-12-10T09:45:00.000Z",
                "by": {"kind": "user", "name": "carol"}
            },
            "active": false
        }),
        "{}",
        show(&answer)
    );

    // The same file from another clone: still the paused state of the seed.
    let answer = started.apply(BOB, "sandbox", YM2B, Some("/srv/x"), None);
    let applied = ok_json("the apply of YM2B from another clone", &answer);
    assert_eq!(applied["outcome"], "unchanged", "{}", show(&answer));
    assert_eq!(
        started.paused_state("sandbox", "adhoc-report"),
        Some(paused(PA))
    );
}

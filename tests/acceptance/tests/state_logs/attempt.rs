//! Cases 2 to 14: the step state and the choice of the attempt (specification, AT1 to AT4,
//! GA1, GA6).

use pero_contracts::state::{RunStatus, StepState, StepStatus};
use pero_state::{LogStore, RunStore};

use crate::support::{
    Expected, RequestExt, Said, Scene, StateSaid, Tmp, assert_read, att, case_2, e1, e1_items, e2,
    e2_items, e3, e3_items, e4, e5, e6, entries, exists, file_e1, file_e2, file_e3, g3, hook, json,
    made, no_attempt, not_a_position, ready, req, req_of, run, run_in, said, state, state_said,
    step, step_named, step_state, steps, want, write, write_step,
};

#[test]
fn case_02_the_log_of_the_one_attempt_is_read_to_its_end() {
    let scene = Scene::one(&file_e2());
    assert_eq!(run().run_id.to_string(), "2026-12-10T03-00-00Z_0000");

    let read = scene.got(&req());

    assert_read(
        "case 2",
        &read,
        &want(entries![e1@0, e2@45, e3@97, e4@131, e5@176], 214),
    );
    assert_eq!(read.answer.attempt, 1);
    assert!(!read.answer.ended);
    assert!(!read.answer.more);
    assert!(!read.cut);
    assert_eq!(read.damaged, Default::default());
}

#[test]
fn case_03_an_attempt_that_has_ended_is_said_to_have_ended() {
    let scene = Scene::one_ended(&file_e2());
    let ended = case_2().ended(true);

    scene.expect("case 3, without the attempt", &req(), &ended);
    scene.expect("case 3, with the attempt", &req().attempt(1), &ended);
}

#[test]
fn case_04_the_last_attempt_is_read_unless_the_request_names_one() {
    let scene = Scene::three();

    let third = want(e2_items(), 214).attempt(3);
    scene.expect("case 4, no attempt", &req(), &third);
    scene.expect("case 4, attempt 3", &req().attempt(3), &third);
    scene.expect(
        "case 4, attempt 1",
        &req().attempt(1),
        &want(entries![e1@0, e2@45, e3@97], 131)
            .attempt(1)
            .ended(true),
    );
    scene.expect(
        "case 4, attempt 2",
        &req().attempt(2),
        &want(entries![e1@0, g3@45, e4@131, e5@176, e6@214], 244)
            .attempt(2)
            .ended(true),
    );
}

#[test]
fn case_05_an_attempt_that_the_step_does_not_have_is_refused_whatever_lies_at_its_path() {
    let scene = Scene::three();
    scene.put(4, &file_e1());

    scene.expect_refused("case 5, attempt 0", &req().attempt(0), &no_attempt(Some(0)));
    scene.expect_refused("case 5, attempt 4", &req().attempt(4), &no_attempt(Some(4)));
    scene.expect_refused(
        "case 5, attempt 4 with a position",
        &req().attempt(4).after(0),
        &no_attempt(Some(4)),
    );
}

#[test]
fn case_06_a_step_without_attempts_has_no_log() {
    let scene = Scene::new(&[]);
    scene.put(1, &file_e1());

    scene.expect_refused("case 6, no attempt", &req(), &no_attempt(None));
    scene.expect_refused("case 6, attempt 1", &req().attempt(1), &no_attempt(Some(1)));
    scene.expect_refused("case 6, a search", &req().search("page"), &no_attempt(None));
}

#[test]
fn case_07_a_command_without_a_state_is_refused_with_the_place_of_the_state() {
    // (a) The data root does not exist, and the call does not create it.
    let tmp = Tmp::new();
    let error = tmp.read(&req()).unwrap_err();
    assert_eq!(
        said(&error),
        Said::NoStepState {
            path: tmp.state_of(&run(), &step())
        },
        "case 7 (a)"
    );
    assert!(tmp.state_of(&run(), &step()).ends_with("/state.json"));
    assert!(!exists(tmp.root()), "case 7 (a): the data root was created");

    // (b) The run exists and the step has no state.
    let tmp = Tmp::new();
    let store = tmp.store();
    made(&store, &run());
    let error = tmp.read(&req()).unwrap_err();
    assert_eq!(
        said(&error),
        Said::NoStepState {
            path: format!("{}/state.json", store.step_files(&run(), &step()).dir)
        },
        "case 7 (b)"
    );

    // (c) The step has a state and a log; another run, another command and another step
    // have none.
    let scene = Scene::one(&file_e2());
    let other_run = run_in("team", 1);
    assert_eq!(other_run.run_id.to_string(), "2026-12-10T03-01-00Z_0000");
    let asked = [
        ("another run", other_run, step()),
        ("the hook", run(), hook()),
        ("the step other", run(), step_named("other")),
    ];
    for (name, r, key) in asked {
        let want = Said::NoStepState {
            path: format!("{}/state.json", scene.tmp.step_dir_of(&r, &key)),
        };
        scene.expect_refused(&format!("case 7 (c), {name}"), &req_of(&r, &key), &want);
    }
}

#[test]
fn case_08_a_step_state_that_cannot_be_read_fails_the_call_as_it_fails_step_state() {
    // (a) The state is not a document.
    let scene = Scene::one(&file_e2());
    write(&scene.state_path(), b"{");
    let error = scene.refused(&req());
    let Said::State(from_log) = said(&error) else {
        panic!("case 8 (a): {error:?}");
    };
    assert!(
        matches!(&from_log, StateSaid::Document { path, .. } if *path == scene.state_path()),
        "case 8 (a): {from_log:?}"
    );
    let from_store = ready(scene.tmp.store().step_state(&run(), &step())).unwrap_err();
    assert_eq!(from_log, state_said(&from_store), "case 8 (a)");

    // (b) The state is whole and is the one of another step.
    let scene = Scene::one(&file_e2());
    let other = step_state(&run(), &step_named("other"), &[att(1, false)]);
    write(&scene.state_path(), &json(&other));
    let error = scene.refused(&req());
    assert_eq!(
        said(&error),
        Said::State(StateSaid::Misplaced {
            path: scene.state_path(),
            kind: "step state",
        }),
        "case 8 (b)"
    );
    let from_store = ready(scene.tmp.store().step_state(&run(), &step())).unwrap_err();
    assert_eq!(
        state_said(&from_store),
        StateSaid::Misplaced {
            path: scene.state_path(),
            kind: "step state",
        },
        "case 8 (b)"
    );
}

#[test]
fn case_09_of_two_attempts_with_one_number_the_last_one_is_read() {
    let scene = Scene::new(&[att(1, true), att(2, true), att(2, false)]);
    scene.put(2, &file_e2());

    let second = want(e2_items(), 214).attempt(2);
    scene.expect("case 9, attempt 2", &req().attempt(2), &second);
    scene.expect("case 9, no attempt", &req(), &second);
}

#[test]
fn case_10_a_position_without_an_attempt_is_one_of_the_last_attempt() {
    let scene = Scene::three();

    scene.expect(
        "case 10, no attempt",
        &req().after(97),
        &want(entries![e3@97, e4@131, e5@176], 214).attempt(3),
    );
    scene.expect(
        "case 10, attempt 1",
        &req().attempt(1).after(97),
        &want(entries![e3@97], 131).attempt(1).ended(true),
    );
    scene.expect_refused(
        "case 10, beyond the end of attempt 1",
        &req().attempt(1).after(214),
        &not_a_position(scene.log(1), 214),
    );
}

#[test]
fn case_11_the_log_of_a_hook_is_read_by_its_key() {
    let scene = Scene::one(&file_e2());
    steps(&scene.store, &run(), &hook(), &[att(1, true)]);
    write(&scene.tmp.log_of(&run(), &hook(), 1), &file_e1());

    scene.expect(
        "case 11, the hook",
        &req_of(&run(), &hook()),
        &want(e1_items(), 131).ended(true),
    );
    scene.expect("case 11, the step", &req(), &case_2());
}

#[test]
fn case_12_the_space_of_the_request_decides_which_log_is_read() {
    let scene = Scene::one(&file_e1());
    let sandbox = run_in("sandbox", 0);
    assert_eq!(sandbox.run_id, run().run_id);
    made(&scene.store, &sandbox);
    steps(&scene.store, &sandbox, &step(), &[att(1, true)]);
    write(&scene.tmp.log_of(&sandbox, &step(), 1), &file_e3());

    scene.expect(
        "case 12, the space sandbox",
        &req_of(&sandbox, &step()),
        &want(e3_items(), 244).ended(true),
    );
    scene.expect("case 12, the space team", &req(), &want(e1_items(), 131));
}

#[test]
fn case_13_a_step_that_reuses_an_earlier_run_has_no_log_in_its_run() {
    let scene = Scene::one(&file_e2());
    let r2 = run_in("team", 5);
    assert_eq!(r2.run_id.to_string(), "2026-12-10T03-05-00Z_0000");
    made(&scene.store, &r2);
    let reused = StepState {
        status: StepStatus::Reused,
        reused_from: Some(run().run_id),
        ..step_state(&r2, &step(), &[])
    };
    write_step(&scene.store, &r2, &reused);

    let none = |attempt| Said::NoAttempt {
        run: r2.clone(),
        step: step(),
        attempt,
    };
    scene.expect_refused("case 13, no attempt", &req_of(&r2, &step()), &none(None));
    scene.expect_refused(
        "case 13, attempt 1",
        &req_of(&r2, &step()).attempt(1),
        &none(Some(1)),
    );
}

#[test]
fn case_14_the_log_of_a_finished_run_is_read_without_its_marker() {
    let scene = Scene::one_ended(&file_e2());
    let a = &scene.store;
    ready(a.write_run_state(&state(&run(), RunStatus::Success))).unwrap();
    // The marker of the run is gone: no run is active.
    assert_eq!(ready(a.active_runs()).unwrap(), Vec::new());

    let ended = case_2().ended(true);
    let read = ready(a.read_log(&req())).unwrap();
    assert_read("case 14, the store value that wrote the run", &read, &ended);
    scene.expect("case 14, a new store value", &req(), &ended);
}

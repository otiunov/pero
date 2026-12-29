//! Cases 63 to 66: a read changes nothing and keeps nothing, the call on a runtime, and the
//! messages of the errors (specification, GA3, GA5, TH1, TH4, ER4, section 5.3).

use pero_state::{LogStore, RunStore};

use crate::support::{
    Expected, RequestExt, Said, Scene, Tmp, assert_read, att, case_2, changed, e1, e4, e5, e6,
    entries, file_d1, file_d2, file_e1, file_e2, file_e3, folder, g3, joined, line_of, made,
    not_a_position, outcome, ready, remove, req, run, said, step, want, write,
};

#[test]
fn case_63_no_read_changes_anything_below_the_data_root() {
    let scene = Scene::three();
    remove(&scene.log(2));
    folder(&scene.log(2));
    write(&scene.log(5), b"");

    let before = scene.tmp.tree();
    let store = scene.tmp.store();
    let requests = [
        req(),
        req().search("page"),
        req().attempt(1).after(45).limit(1),
        req().attempt(1).after(1),
        req().attempt(2),
        req().attempt(7),
    ];
    for request in &requests {
        // Whatever the call returns, an answer or an error.
        let _ = ready(store.read_log(request));
    }
    let after = scene.tmp.tree();

    assert!(
        before == after,
        "case 63: the reads changed {:?}",
        changed(&before, &after)
    );
}

#[test]
fn case_64_two_calls_with_equal_requests_give_equal_results() {
    let scene = Scene::one(&file_d2());

    let requests = [
        req(),
        req().attempt(1).after(45).search("e"),
        req().attempt(1).after(1),
    ];
    let kept = scene.tmp.store();
    for (index, request) in requests.iter().enumerate() {
        let first = outcome(ready(kept.read_log(request)));
        let second = outcome(ready(kept.read_log(request)));
        let third = outcome(ready(scene.tmp.store().read_log(request)));
        let label = format!("case 64, request {}", index + 1);

        assert_eq!(first, second, "{label}: twice with one store value");
        assert_eq!(first, third, "{label}: with a new store value");
        // The third request is refused, and the two others are answered.
        assert_eq!(first.is_err(), index == 2, "{label}: {first:?}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_65_the_result_does_not_depend_on_whether_the_call_is_made_on_a_runtime() {
    // The state of case 2.
    let scene = Scene::one(&file_e2());
    let read = scene.tmp.store().read_log(&req()).await.unwrap();
    assert_read("case 65, the state of case 2", &read, &case_2());
    let error = scene
        .tmp
        .store()
        .read_log(&req().attempt(1).after(1))
        .await
        .unwrap_err();
    assert_eq!(
        said(&error),
        not_a_position(scene.log(1), 1),
        "case 65, the state of case 2"
    );

    // The state of case 38.
    let scene = Scene::one(&file_e3());
    let read = scene
        .tmp
        .store()
        .read_log(&req().attempt(1).after(97))
        .await
        .unwrap();
    assert_read(
        "case 65, the state of case 38",
        &read,
        &want(entries![g3@45, e4@131, e5@176, e6@214], 244),
    );

    // The state of case 48.
    let scene = Scene::one(&file_e3());
    let read = scene
        .tmp
        .store()
        .read_log(&req().search("bye"))
        .await
        .unwrap();
    assert_read(
        "case 65, the state of case 48",
        &read,
        &want(entries![g3@45], 244),
    );

    // The state of case 53.
    let scene = Scene::one(&file_d1());
    let read = scene.tmp.store().read_log(&req()).await.unwrap();
    assert_read(
        "case 65, the state of case 53",
        &read,
        &want(entries![e1@0, e4@58], 103).damaged(1, 45),
    );

    // The state of case 17.
    let scene = Scene::new(&[att(1, true)]);
    let error = scene.tmp.store().read_log(&req()).await.unwrap_err();
    assert_eq!(
        said(&error),
        Said::NoLog { path: scene.log(1) },
        "case 65, the state of case 17"
    );
}

/// A message starts in lower case and has no full stop at its end (ER4).
fn assert_form(message: &str) {
    let first = message.chars().next().unwrap();
    assert!(!first.is_uppercase(), "{message}");
    assert!(!message.ends_with('.'), "{message}");
}

#[test]
fn case_66_the_messages_of_the_errors_are_those_of_section_5_3() {
    let mut messages: Vec<(&str, String, String)> = Vec::new();

    // The state of case 7 (b): a run whose step has no state.
    let tmp = Tmp::new();
    let store = tmp.store();
    made(&store, &run());
    let error = tmp.read(&req()).unwrap_err();
    let path = format!("{}/state.json", store.step_files(&run(), &step()).dir);
    messages.push((
        "case 7 (b)",
        error.to_string(),
        format!("the step has no state: nothing is at {path}"),
    ));

    // The state of case 5: an attempt that the step does not have.
    let scene = Scene::three();
    scene.put(4, &file_e1());
    messages.push((
        "case 5",
        scene.refused(&req().attempt(4)).to_string(),
        "the step fetch of the run 2026-12-10T03-00-00Z_0000 has no attempt 4".to_owned(),
    ));

    // The state of case 6: a step without attempts.
    let scene = Scene::new(&[]);
    scene.put(1, &file_e1());
    messages.push((
        "case 6",
        scene.refused(&req()).to_string(),
        "the step fetch of the run 2026-12-10T03-00-00Z_0000 has no attempt".to_owned(),
    ));

    // The state of case 17: no log of an attempt that has ended.
    let scene = Scene::new(&[att(1, true)]);
    messages.push((
        "case 17",
        scene.refused(&req()).to_string(),
        format!(
            "the log {} of an attempt that has ended is missing",
            scene.log(1)
        ),
    ));

    // The state of case 16: the empty log and the position 1.
    let scene = Scene::new(&[att(1, false)]);
    messages.push((
        "case 16",
        scene.refused(&req().attempt(1).after(1)).to_string(),
        format!("1 is not a position of the log {}", scene.log(1)),
    ));

    // The state of case 26 (a): a folder at the place of the log.
    let scene = Scene::new(&[att(1, false)]);
    folder(&scene.log(1));
    messages.push((
        "case 26 (a)",
        scene.refused(&req()).to_string(),
        format!("the entry {} is not a regular file", scene.log(1)),
    ));

    // The state of case 22: a file that begins with `hello`.
    let scene = Scene::one(b"hello\n");
    messages.push((
        "case 22",
        scene.refused(&req()).to_string(),
        format!(
            "the file {} does not begin with the header of a step log",
            scene.log(1)
        ),
    ));

    // The state of case 23: a log of the format 2.
    let scene = Scene::one(&joined(&[b"pero-log 2\n", &line_of(&e1())]));
    messages.push((
        "case 23",
        scene.refused(&req()).to_string(),
        format!(
            "the step log {} has a format that this version of Pero does not read",
            scene.log(1)
        ),
    ));

    // The state of case 24 (a): a line of output at the place of the note.
    let scene = Scene::one(&joined(&[
        b"pero-log 1 gap=45\n",
        &line_of(&e1()),
        &line_of(&e4()),
    ]));
    messages.push((
        "case 24 (a)",
        scene.refused(&req()).to_string(),
        format!(
            "the step log {} has no note at the position 45 that its header names",
            scene.log(1)
        ),
    ));

    assert_eq!(messages.len(), 9);
    for (state, got, want) in &messages {
        assert_eq!(got, want, "case 66, the state of {state}");
        assert_form(got);
    }
}

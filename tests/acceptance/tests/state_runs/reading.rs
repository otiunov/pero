//! Cases 51 to 68: reading the documents of a run (specification, Q1 to Q7, G8, K4).
//!
//! “As case 53 before its action” is `created(&["fetch"])`, and “as case 57 before its action”
//! is `created(&["fetch", "publish"])`.

use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::path::Path;

use pero_acceptance::StateDocs;
use pero_contracts::ContentHash;
use pero_contracts::api::RunRef;
use pero_contracts::state::{ReadError, RunStatus, StepStatus};
use pero_platform::write_atomic;
use pero_state::{FileStore, ReadStateError, RunStore};

use crate::support::{
    R1_ID, Tmp, YAML, chain, context, created, exists, json, keys_of, new_run, other, r1, ready,
    result, run, state, step, step_key, storage_failure,
};

/// `Document { path, source }` of a read: the path and the cause.
fn document<T: Debug>(read: Result<T, ReadStateError>) -> (String, ReadError) {
    match read {
        Err(ReadStateError::Document { path, source }) => (path, source),
        other => panic!("expected ReadStateError::Document, got {other:?}"),
    }
}

/// A read that must give `Misplaced` for the file at `path` with the kind `kind`, without a
/// cause. Returns the message of the error.
fn misplaced<T: Debug>(read: Result<T, ReadStateError>, path: &str, kind: &str) -> String {
    match read {
        Err(error @ ReadStateError::Misplaced { .. }) => {
            assert!(
                matches!(
                    &error,
                    ReadStateError::Misplaced { path: found, kind: found_kind }
                        if found == path && *found_kind == kind
                ),
                "expected Misplaced for the {kind} in {path}, got {error:?}"
            );
            assert!(error.source().is_none());
            error.to_string()
        }
        other => panic!("expected ReadStateError::Misplaced, got {other:?}"),
    }
}

/// A read of the workflow copy that must give `CopyMissing` for the file at `path`. Returns
/// the error.
fn copy_missing(read: Result<Vec<u8>, ReadStateError>, path: &str) -> ReadStateError {
    match read {
        Err(error @ ReadStateError::CopyMissing { .. }) => {
            assert!(
                matches!(&error, ReadStateError::CopyMissing { path: found } if found == path),
                "expected CopyMissing for {path}, got {error:?}"
            );
            error
        }
        other => panic!("expected ReadStateError::CopyMissing, got {other:?}"),
    }
}

/// A read of the workflow copy that must give `CopyHash` for the file at `path`. Returns the
/// error.
fn copy_hash(
    read: Result<Vec<u8>, ReadStateError>,
    path: &str,
    expected: ContentHash,
    found: ContentHash,
) -> ReadStateError {
    match read {
        Err(error @ ReadStateError::CopyHash { .. }) => {
            assert!(
                matches!(
                    &error,
                    ReadStateError::CopyHash { path: at, expected: named, found: read }
                        if at == path && *named == expected && *read == found
                ),
                "expected CopyHash for {path} with {expected} and {found}, got {error:?}"
            );
            error
        }
        other => panic!("expected ReadStateError::CopyHash, got {other:?}"),
    }
}

/// The first half of some bytes: a file that was cut short.
fn first_half(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.len() / 2]
}

/// Every read of the run `r` gives what `new` holds, through `store`.
fn assert_reads_as_created(store: &FileStore, r: &RunRef, expected_status: RunStatus) {
    let new = new_run(r, &["fetch"]);
    assert_eq!(
        ready(store.run_state(r)).unwrap(),
        Some(state(r, expected_status))
    );
    assert_eq!(
        ready(store.run_context(r)).unwrap(),
        Some(new.context.clone())
    );
    assert_eq!(ready(store.workflow_copy(&new.context)).unwrap(), YAML);
    assert_eq!(
        ready(store.step_state(r, &step_key("fetch"))).unwrap(),
        Some(new.steps[0].clone())
    );
    assert_eq!(ready(store.step_states(r)).unwrap(), new.steps);
}

#[test]
fn case_51_what_does_not_exist_reads_as_none_and_an_empty_list() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let fetch = step_key("fetch");
    let never_created = [
        run("sandbox", "portal-export", R1_ID),
        run("team", "other", R1_ID),
        other(),
    ];
    let before = tmp.tree();

    for r in &never_created {
        assert_eq!(ready(store.run_state(r)).unwrap(), None, "{r:?}");
        assert_eq!(ready(store.run_context(r)).unwrap(), None, "{r:?}");
        assert_eq!(ready(store.step_state(r, &fetch)).unwrap(), None, "{r:?}");
        assert!(ready(store.step_states(r)).unwrap().is_empty(), "{r:?}");
        assert_eq!(
            ready(store.step_result(r, &fetch, 1)).unwrap(),
            None,
            "{r:?}"
        );
        copy_missing(
            ready(store.workflow_copy(&context(r, YAML))),
            &format!("{}/workflow.yaml", tmp.dir(r)),
        );
    }
    assert_eq!(
        ready(store.step_state(&r1, &step_key("publish"))).unwrap(),
        None
    );

    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_52_every_store_over_the_root_reads_every_run_finished_or_not() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let r2 = run("team", "portal-export", "2026-12-10T03-00-03Z_0001");
    ready(store.create_run(&new_run(&r1, &["fetch"]))).unwrap();
    ready(store.create_run(&new_run(&r2, &["fetch"]))).unwrap();
    ready(store.write_run_state(&state(&r2, RunStatus::Success))).unwrap();

    let new_store = tmp.store();

    assert_reads_as_created(&new_store, &r1, RunStatus::Queued);
    assert_reads_as_created(&new_store, &r2, RunStatus::Success);
}

#[test]
fn case_53_a_run_state_that_cannot_be_used_is_an_error_and_never_none() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let run_file = format!("{}/run.json", tmp.dir(&r1));
    let whole = fs::read(&run_file).unwrap();
    let Some(without_end) = whole.strip_suffix(b"\n}\n") else {
        panic!("run.json does not end as to_json writes it");
    };
    let mut with_extra = without_end.to_vec();
    with_extra.extend_from_slice(b",\n  \"extra\": 1\n}\n");

    let contents: [&[u8]; 6] = [
        b"",
        first_half(&whole),
        br#"{"format": 2, "new": true}"#,
        &with_extra,
        b"[]",
        b"not json",
    ];
    for (position, content) in contents.into_iter().enumerate() {
        fs::write(&run_file, content).unwrap();

        let (path, source) = document(ready(store.run_state(&r1)));

        assert_eq!(path, run_file, "content {position}");
        if position == 2 {
            assert!(
                matches!(source, ReadError::Unsupported { .. }),
                "content {position}: {source:?}"
            );
        } else {
            assert!(
                matches!(source, ReadError::Invalid { .. }),
                "content {position}: {source:?}"
            );
        }
    }

    fs::write(&run_file, b"").unwrap();
    let error = ready(store.run_state(&r1)).unwrap_err();
    let start = format!("the file {run_file} cannot be used: the run state is not valid");
    assert!(chain(&error).starts_with(&start), "{}", chain(&error));

    fs::write(&run_file, br#"{"format": 2, "new": true}"#).unwrap();
    let error = ready(store.run_state(&r1)).unwrap_err();
    assert_eq!(
        chain(&error),
        format!(
            "the file {run_file} cannot be used: the run state has a format that this version \
             of Pero does not read: format version 2 is newer than this version of Pero reads \
             (up to 1)"
        )
    );
}

#[test]
fn case_54_a_context_a_step_state_and_a_step_result_that_cannot_be_used_are_errors() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let fetch = step_key("fetch");
    let dir = tmp.dir(&r1);
    let context_file = format!("{dir}/context.json");
    let state_file = format!("{dir}/steps/fetch/state.json");
    let result_file = format!("{dir}/steps/fetch/attempt-1.result.json");
    fs::write(&result_file, json(&result(&r1, "fetch", 1))).unwrap();

    for (file, kind) in [
        (&context_file, "run context"),
        (&state_file, "step state"),
        (&result_file, "step result"),
    ] {
        let whole = fs::read(file).unwrap();
        let contents: [&[u8]; 3] = [b"", first_half(&whole), br#"{"format": 2}"#];
        for (position, content) in contents.into_iter().enumerate() {
            fs::write(file, content).unwrap();

            let (path, source) = match kind {
                "run context" => document(ready(store.run_context(&r1))),
                "step state" => document(ready(store.step_state(&r1, &fetch))),
                _ => document(ready(store.step_result(&r1, &fetch, 1))),
            };

            assert_eq!(path, *file, "the {kind}, content {position}");
            if position == 2 {
                assert!(
                    matches!(source, ReadError::Unsupported { .. }),
                    "the {kind}, content {position}: {source:?}"
                );
            } else {
                assert!(
                    matches!(source, ReadError::Invalid { .. }),
                    "the {kind}, content {position}: {source:?}"
                );
            }
            assert!(
                source.to_string().starts_with(&format!("the {kind}")),
                "the {kind}, content {position}: {source}"
            );
        }
        // The file is whole again before the next one is damaged.
        fs::write(file, &whole).unwrap();
    }
}

#[test]
fn case_55_a_run_state_that_names_another_run_is_misplaced() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let run_file = format!("{}/run.json", tmp.dir(&r1));

    for x in [
        other(),
        run("team", "other", R1_ID),
        run("sandbox", "portal-export", R1_ID),
    ] {
        fs::write(&run_file, json(&state(&x, RunStatus::Running))).unwrap();

        let message = misplaced(ready(store.run_state(&r1)), &run_file, "run state");

        assert_eq!(
            message,
            format!("the run state in the file {run_file} belongs to another place")
        );
    }
}

#[test]
fn case_56_a_run_context_that_names_another_run_is_misplaced() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let context_file = format!("{}/context.json", tmp.dir(&r1));

    for x in [
        other(),
        run("team", "other", R1_ID),
        run("sandbox", "portal-export", R1_ID),
    ] {
        fs::write(&context_file, json(&context(&x, YAML))).unwrap();

        misplaced(ready(store.run_context(&r1)), &context_file, "run context");
    }
}

#[test]
fn case_57_a_step_state_of_another_step_or_of_another_run_is_misplaced() {
    let (tmp, store, _new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let publish = step_key("publish");
    let steps = format!("{}/steps", tmp.dir(&r1));
    let publish_state = format!("{steps}/publish/state.json");

    let of_fetch = fs::read(format!("{steps}/fetch/state.json")).unwrap();
    fs::write(&publish_state, of_fetch).unwrap();
    misplaced(
        ready(store.step_state(&r1, &publish)),
        &publish_state,
        "step state",
    );

    let of_other = json(&step(&other(), "publish", StepStatus::Waiting));
    fs::write(&publish_state, of_other).unwrap();
    misplaced(
        ready(store.step_state(&r1, &publish)),
        &publish_state,
        "step state",
    );
}

#[test]
fn case_58_a_step_result_of_another_attempt_step_or_run_is_misplaced() {
    let (tmp, store, _new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let fetch = step_key("fetch");
    let publish = step_key("publish");
    let steps = format!("{}/steps", tmp.dir(&r1));
    let r = result(&r1, "fetch", 1);

    let second_attempt = store.attempt_files(&r1, &fetch, 2).result_file;
    assert_eq!(
        second_attempt,
        format!("{steps}/fetch/attempt-2.result.json")
    );
    fs::write(&second_attempt, json(&r)).unwrap();
    let message = misplaced(
        ready(store.step_result(&r1, &fetch, 2)),
        &second_attempt,
        "step result",
    );
    assert_eq!(
        message,
        format!("the step result in the file {second_attempt} belongs to another place")
    );

    let of_publish = store.attempt_files(&r1, &publish, 1).result_file;
    assert_eq!(of_publish, format!("{steps}/publish/attempt-1.result.json"));
    fs::write(&of_publish, json(&r)).unwrap();
    misplaced(
        ready(store.step_result(&r1, &publish, 1)),
        &of_publish,
        "step result",
    );

    let first_attempt = store.attempt_files(&r1, &fetch, 1).result_file;
    assert_eq!(
        first_attempt,
        format!("{steps}/fetch/attempt-1.result.json")
    );
    fs::write(&first_attempt, json(&result(&other(), "fetch", 1))).unwrap();
    misplaced(
        ready(store.step_result(&r1, &fetch, 1)),
        &first_attempt,
        "step result",
    );
}

#[test]
fn case_59_a_folder_in_place_of_a_document_is_a_failure_of_the_storage() {
    let (tmp, store, _new) = created(&["fetch"]);
    let r1 = r1();
    let context_file = format!("{}/context.json", tmp.dir(&r1));
    fs::remove_file(&context_file).unwrap();
    fs::create_dir(&context_file).unwrap();

    let failure = storage_failure(ready(store.run_context(&r1)));

    assert_eq!(failure, ("Read", context_file));
}

#[test]
fn case_60_a_file_above_the_documents_is_a_failure_of_the_storage_and_never_none() {
    let tmp = Tmp::new();
    let root = tmp.root();
    fs::create_dir(root).unwrap();
    fs::write(format!("{root}/runs"), b"x").unwrap();
    let store = tmp.store();
    let r1 = r1();
    let fetch = step_key("fetch");
    let dir = tmp.dir(&r1);

    assert_eq!(
        storage_failure(ready(store.run_state(&r1))),
        ("Read", format!("{dir}/run.json"))
    );
    assert_eq!(
        storage_failure(ready(store.run_context(&r1))),
        ("Read", format!("{dir}/context.json"))
    );
    assert_eq!(
        storage_failure(ready(store.step_state(&r1, &fetch))),
        ("Read", format!("{dir}/steps/fetch/state.json"))
    );
    assert_eq!(
        storage_failure(ready(store.step_result(&r1, &fetch, 1))),
        ("Read", format!("{dir}/steps/fetch/attempt-1.result.json"))
    );
    assert_eq!(
        storage_failure(ready(store.workflow_copy(&context(&r1, YAML)))),
        ("Read", format!("{dir}/workflow.yaml"))
    );
    assert_eq!(
        storage_failure(ready(store.step_states(&r1))),
        ("ListFolder", format!("{dir}/steps"))
    );
}

#[test]
fn case_61_every_read_returns_what_the_file_holds_at_that_moment() {
    let (tmp, store, new) = created(&["fetch"]);
    let r1 = r1();
    let fetch = step_key("fetch");
    let dir = tmp.dir(&r1);
    // The store has read each document once before the files change.
    assert_eq!(ready(store.run_state(&r1)).unwrap(), Some(new.state));
    assert_eq!(ready(store.step_states(&r1)).unwrap(), new.steps);

    let running = state(&r1, RunStatus::Running);
    let done = step(&r1, "fetch", StepStatus::Success);
    fs::write(format!("{dir}/run.json"), json(&running)).unwrap();
    fs::write(format!("{dir}/steps/fetch/state.json"), json(&done)).unwrap();

    assert_eq!(ready(store.run_state(&r1)).unwrap(), Some(running));
    assert_eq!(
        ready(store.step_state(&r1, &fetch)).unwrap(),
        Some(done.clone())
    );
    assert_eq!(ready(store.step_states(&r1)).unwrap(), [done]);
}

#[test]
fn case_62_the_workflow_copy_is_checked_against_the_hash_of_the_context() {
    let (tmp, store, new) = created(&["fetch"]);
    let r1 = r1();
    let copy = format!("{}/workflow.yaml", tmp.dir(&r1));
    let expected = ContentHash::of(YAML);

    assert_eq!(ready(store.workflow_copy(&new.context)).unwrap(), YAML);

    let shortened = &YAML[..YAML.len() - 20];
    fs::write(&copy, shortened).unwrap();
    let found = ContentHash::of(shortened);
    let error = copy_hash(
        ready(store.workflow_copy(&new.context)),
        &copy,
        expected,
        found,
    );
    assert_eq!(
        error.to_string(),
        format!(
            "the workflow copy {copy} has the hash {found}, and the run context names {expected}"
        )
    );
    assert!(error.source().is_none());

    fs::write(&copy, b"").unwrap();
    let error = copy_hash(
        ready(store.workflow_copy(&new.context)),
        &copy,
        expected,
        ContentHash::of(b""),
    );
    assert!(error.source().is_none());

    fs::remove_file(&copy).unwrap();
    let error = copy_missing(ready(store.workflow_copy(&new.context)), &copy);
    assert_eq!(
        error.to_string(),
        format!("the workflow copy {copy} is missing")
    );
    assert!(error.source().is_none());
}

#[test]
fn case_63_the_copy_is_that_of_the_run_the_context_names_with_the_hash_it_names() {
    const B: &[u8] = b"format: 1\nname: portal-export\nsteps: []\n";
    let (tmp, store, new) = created(&["fetch"]);
    let r1 = r1();
    let r2 = run("team", "portal-export", "2026-12-10T03-00-03Z_0001");
    let mut second = new_run(&r2, &[]);
    second.workflow = B.to_vec();
    second.context = context(&r2, B);
    ready(store.create_run(&second)).unwrap();

    assert_eq!(ready(store.workflow_copy(&second.context)).unwrap(), B);
    assert_eq!(ready(store.workflow_copy(&new.context)).unwrap(), YAML);

    let mut with_the_hash_of_b = new.context.clone();
    with_the_hash_of_b.workflow_hash = ContentHash::of(B);
    copy_hash(
        ready(store.workflow_copy(&with_the_hash_of_b)),
        &format!("{}/workflow.yaml", tmp.dir(&r1)),
        ContentHash::of(B),
        ContentHash::of(YAML),
    );
}

#[test]
fn case_64_only_folders_named_by_a_step_key_that_hold_a_state_are_listed() {
    let (tmp, store, new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let steps = format!("{}/steps", tmp.dir(&r1));
    fs::write(format!("{steps}/zzz"), b"x").unwrap();
    fs::write(format!("{steps}/.x.tmp"), b"x").unwrap();
    for folder in [".hidden", "Not A Key", "always.0"] {
        fs::create_dir(format!("{steps}/{folder}")).unwrap();
    }

    let listed = ready(store.step_states(&r1)).unwrap();

    assert_eq!(keys_of(&listed), ["fetch", "publish"]);
    assert_eq!(listed, new.steps);
}

#[test]
fn case_65_the_first_step_state_that_cannot_be_read_ends_the_list() {
    let (tmp, store, new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let steps = format!("{}/steps", tmp.dir(&r1));
    let fetch_state = format!("{steps}/fetch/state.json");
    let publish_state = format!("{steps}/publish/state.json");

    fs::write(&publish_state, b"{").unwrap();
    let (path, _) = document(ready(store.step_states(&r1)));
    assert_eq!(path, publish_state);
    assert_eq!(
        ready(store.step_state(&r1, &step_key("fetch"))).unwrap(),
        Some(new.steps[0].clone())
    );

    fs::write(&fetch_state, b"{").unwrap();
    let (path, _) = document(ready(store.step_states(&r1)));
    assert_eq!(path, fetch_state);
}

#[test]
fn case_66_a_step_result_is_read_from_the_file_of_its_attempt_alone() {
    let (tmp, store, _new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let fetch = step_key("fetch");
    let publish = step_key("publish");
    let r = result(&r1, "fetch", 1);

    assert_eq!(ready(store.step_result(&r1, &fetch, 1)).unwrap(), None);

    // The test writes the result as the wrapper will.
    let result_file = store.attempt_files(&r1, &fetch, 1).result_file;
    write_atomic(Path::new(&result_file), &json(&r)).unwrap();

    assert_eq!(
        ready(store.step_result(&r1, &fetch, 1)).unwrap(),
        Some(r.clone())
    );
    assert_eq!(ready(store.step_result(&r1, &fetch, 2)).unwrap(), None);
    assert_eq!(ready(store.step_result(&r1, &publish, 1)).unwrap(), None);
    assert_eq!(StateDocs::read(Path::new(tmp.root())).results, [r]);
}

#[test]
fn case_67_the_smallest_and_the_largest_attempt_number_read_as_none() {
    let (_tmp, store, _new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let fetch = step_key("fetch");

    assert_eq!(ready(store.step_result(&r1, &fetch, 0)).unwrap(), None);
    assert_eq!(
        ready(store.step_result(&r1, &fetch, 4_294_967_295)).unwrap(),
        None
    );
}

#[test]
fn case_68_a_temporary_file_of_an_interrupted_write_is_not_read_and_is_replaced() {
    let (tmp, store, new) = created(&["fetch", "publish"]);
    let r1 = r1();
    let dir = tmp.dir(&r1);
    let stale_run = format!("{dir}/.run.json.tmp");
    let stale_step = format!("{dir}/steps/fetch/.state.json.tmp");
    fs::write(&stale_run, b"garbage").unwrap();
    fs::write(&stale_step, b"garbage").unwrap();

    assert_eq!(
        ready(store.run_state(&r1)).unwrap(),
        Some(new.state.clone())
    );
    assert_eq!(ready(store.step_states(&r1)).unwrap(), new.steps);

    let running = state(&r1, RunStatus::Running);
    let fetch_running = step(&r1, "fetch", StepStatus::Running);
    ready(store.write_run_state(&running)).unwrap();
    ready(store.write_step_state(&r1, &fetch_running)).unwrap();

    assert!(!exists(&stale_run));
    assert!(!exists(&stale_step));
    assert_eq!(fs::read(format!("{dir}/run.json")).unwrap(), json(&running));
    assert_eq!(
        fs::read(format!("{dir}/steps/fetch/state.json")).unwrap(),
        json(&fetch_running)
    );
}

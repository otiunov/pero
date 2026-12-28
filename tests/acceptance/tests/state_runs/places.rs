//! Cases 12 and 13: the local places of a run, of a command and of an attempt
//! (specification, P1 to P4, F3, G5 and section 6).

use std::fs;

use pero_state::{AttemptFiles, RunFiles, RunStore, StepFiles};

use crate::support::{Tmp, created, exists, is_file, is_folder, json, r1, step_key};

#[test]
fn case_12_the_places_are_the_paths_of_section_6_and_cost_no_input_or_output() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let fetch = step_key("fetch");
    let hook = step_key("on_failure.0");
    let dir = tmp.dir(&r1);
    let before = tmp.tree();

    assert_eq!(
        store.run_files(&r1),
        RunFiles {
            dir: dir.clone(),
            context_file: format!("{dir}/context.json"),
            steps_dir: format!("{dir}/steps"),
        }
    );
    assert_eq!(
        store.step_files(&r1, &fetch),
        StepFiles {
            dir: format!("{dir}/steps/fetch"),
            output_dir: format!("{dir}/steps/fetch/output"),
        }
    );
    assert_eq!(
        store.step_files(&r1, &hook),
        StepFiles {
            dir: format!("{dir}/steps/on_failure.0"),
            output_dir: format!("{dir}/steps/on_failure.0/output"),
        }
    );
    assert_eq!(
        store.attempt_files(&r1, &hook, 2),
        AttemptFiles {
            result_file: format!("{dir}/steps/on_failure.0/attempt-2.result.json"),
            log_file: format!("{dir}/steps/on_failure.0/attempt-2.log"),
        }
    );
    assert_eq!(
        store.attempt_files(&r1, &fetch, 0),
        AttemptFiles {
            result_file: format!("{dir}/steps/fetch/attempt-0.result.json"),
            log_file: format!("{dir}/steps/fetch/attempt-0.log"),
        }
    );
    assert_eq!(
        store.attempt_files(&r1, &fetch, 4_294_967_295),
        AttemptFiles {
            result_file: format!("{dir}/steps/fetch/attempt-4294967295.result.json"),
            log_file: format!("{dir}/steps/fetch/attempt-4294967295.log"),
        }
    );

    assert_eq!(tmp.tree(), before);
    assert!(!exists(tmp.root()));
}

#[test]
fn case_13_the_places_of_a_created_run_hold_what_the_store_writes_and_nothing_more() {
    let (_tmp, store, new) = created(&["fetch"]);
    let r1 = r1();
    let fetch = step_key("fetch");

    let run_files = store.run_files(&r1);
    let step_files = store.step_files(&r1, &fetch);
    let attempt_files = store.attempt_files(&r1, &fetch, 1);

    assert!(is_file(&run_files.context_file));
    assert_eq!(
        fs::read(&run_files.context_file).unwrap(),
        json(&new.context)
    );
    assert!(is_folder(&run_files.dir));
    assert!(is_folder(&run_files.steps_dir));
    assert!(is_folder(&step_files.dir));

    // What other parts create and write is not there: the store never makes it.
    assert!(!exists(&step_files.output_dir));
    assert!(!exists(&attempt_files.result_file));
    assert!(!exists(&attempt_files.log_file));
}

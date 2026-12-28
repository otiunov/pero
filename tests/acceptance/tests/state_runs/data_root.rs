//! Cases 9 to 11: the data root of a `FileStore` (specification, F1 to F3, G7).

use std::fs;

use pero_state::{DataRootError, FileStore, ReadStateError, RunStore, Take};

use crate::support::{Tmp, YAML, context, exists, r1, ready, step_key};

#[test]
fn case_09_a_root_that_is_not_absolute_is_refused_with_the_text_as_given() {
    for text in ["relative/data", "", "~/data", "./data", "data/"] {
        let error = FileStore::new(text).unwrap_err();
        assert_eq!(
            error,
            DataRootError::NotAbsolute {
                path: text.to_owned()
            }
        );
    }

    assert_eq!(
        FileStore::new("relative/data").unwrap_err().to_string(),
        "the data root \"relative/data\" is not an absolute path"
    );
    assert_eq!(
        FileStore::new("").unwrap_err().to_string(),
        "the data root \"\" is not an absolute path"
    );
}

#[test]
fn case_10_the_root_loses_the_slashes_at_its_end_and_nothing_else() {
    const BELOW: &str = "/runs/team/portal-export/2026-12-10T03-00-02Z_k7f2";
    let r1 = r1();
    let forms = [
        ("/srv/pero/data//", "/srv/pero/data", "/srv/pero/data"),
        ("/", "/", ""),
        ("///", "/", ""),
        ("/a/../b/./c//d/", "/a/../b/./c//d", "/a/../b/./c//d"),
    ];
    for (given, root, before_runs) in forms {
        let store = FileStore::new(given).unwrap();
        assert_eq!(store.data_root(), root, "the root given as {given:?}");
        assert_eq!(
            store.run_files(&r1).dir,
            format!("{before_runs}{BELOW}"),
            "the root given as {given:?}"
        );
    }
}

#[test]
fn case_11_a_store_over_a_root_that_does_not_exist_reads_nothing_and_creates_nothing() {
    let tmp = Tmp::new();
    let r1 = r1();
    let fetch = step_key("fetch");
    let file = format!("{}/file", tmp.path().display());
    fs::write(&file, b"x").unwrap();

    // Whatever is at the path, a store is made over it.
    assert!(FileStore::new(file.as_str()).is_ok());

    let store = tmp.store();
    let before = tmp.tree();
    assert_eq!(ready(store.active_runs()).unwrap(), []);
    assert_eq!(ready(store.run_state(&r1)).unwrap(), None);
    assert_eq!(ready(store.run_context(&r1)).unwrap(), None);
    assert_eq!(ready(store.step_state(&r1, &fetch)).unwrap(), None);
    assert_eq!(ready(store.step_states(&r1)).unwrap(), []);
    assert_eq!(ready(store.step_result(&r1, &fetch, 1)).unwrap(), None);
    assert_eq!(ready(store.take_run(&r1)).unwrap(), Take::NotActive);
    match ready(store.workflow_copy(&context(&r1, YAML))) {
        Err(ReadStateError::CopyMissing { path }) => {
            assert_eq!(path, format!("{}/workflow.yaml", tmp.dir(&r1)));
        }
        other => panic!("expected ReadStateError::CopyMissing, got {other:?}"),
    }
    let _ = store.run_files(&r1);
    let _ = store.step_files(&r1, &fetch);
    let _ = store.attempt_files(&r1, &fetch, 1);

    assert_eq!(tmp.tree(), before);
    assert!(!exists(tmp.root()));
}

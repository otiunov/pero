//! Cases 30 to 33: a context with the member through the file store of `pero-state`
//! (specification, P1 to P3).
//!
//! These four cases state a second time what 110 states of the store (D3, N3, Q2, Q3): the
//! bytes of `context.json` are `to_json` of the context, `run_context` returns the context
//! whole and without owning the run, and `write_run_state` does not touch the file.
//!
//! Each case has one temporary folder, made with `tempfile::tempdir()`, and nothing else on
//! the disk. A future of the store is polled once and must be ready (`support::ready`).

use std::{fs, slice};

use pero_contracts::api::RunRef;
use pero_contracts::state::{RunContext, RunState, RunStatus, StateFile};
use pero_state::{FileStore, NewRun, RunStore};
use tempfile::TempDir;

use crate::built::{c3_text, x3_text};
use crate::examples::{c3, x2, x3};
use crate::support::{ready, written};
use crate::values::{C1, MEMBER, T3, X2, X2_ROOT};

/// The temporary folder of one case, and the data root `data` in it.
struct Tmp {
    /// Removes the folder when the case ends.
    _guard: TempDir,
    root: String,
}

impl Tmp {
    /// A fresh temporary folder. Its path is resolved once with `canonicalize`.
    fn new() -> Tmp {
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        let Some(text) = path.to_str() else {
            panic!("the temporary folder {} is not UTF-8", path.display());
        };
        let root = format!("{text}/data");
        Tmp {
            _guard: guard,
            root,
        }
    }

    /// “A store” of the test cases: `FileStore::new` of the data root. A second call gives the
    /// store value that stands for the daemon after a restart.
    fn store(&self) -> FileStore {
        match FileStore::new(&self.root) {
            Ok(store) => store,
            Err(error) => panic!("the store of {} was not opened: {error:?}", self.root),
        }
    }
}

/// C1 as `RunState::from_json` reads it.
fn c1() -> RunState {
    match RunState::from_json(C1.as_bytes()) {
        Ok(state) => state,
        Err(error) => panic!("C1 was not read: {error:?}"),
    }
}

/// “The run of N” of the test cases: the state C1, the context N, the workflow `abc`, whose
/// hash the contexts name, and no steps.
fn run_of(context: RunContext) -> NewRun {
    NewRun {
        state: c1(),
        context,
        workflow: b"abc".to_vec(),
        steps: Vec::new(),
    }
}

/// `create_run` of the run of this context in the store, which must answer `Ok`. Returns the
/// address of the run.
#[track_caller]
fn create(store: &FileStore, context: &RunContext) -> RunRef {
    let new = run_of(context.clone());
    let run = new.run_ref();
    assert_eq!(run.run_id, context.run_id);
    if let Err(error) = ready(store.create_run(&new)) {
        panic!("the run was not created: {error:?}");
    }
    run
}

/// The bytes of the file of the context: `store.run_files(&run).context_file`.
#[track_caller]
fn context_file(store: &FileStore, run: &RunRef) -> Vec<u8> {
    let path = store.run_files(run).context_file;
    match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("the file of the context {path} was not read: {error}"),
    }
}

/// `run_context(&run)` of the store, which must answer `Ok(Some(context))`.
#[track_caller]
fn stored_context(store: &FileStore, run: &RunRef) -> RunContext {
    match ready(store.run_context(run)) {
        Ok(Some(context)) => context,
        other => panic!("expected Ok(Some(context)) from run_context, got {other:?}"),
    }
}

#[test]
fn case_30_the_store_writes_the_member_and_returns_it() {
    assert_eq!(X2.len(), 589, "the text of X2 of the specification");
    let tmp = Tmp::new();
    let store = tmp.store();
    let x2 = x2();

    let run = create(&store, &x2);

    let file = context_file(&store, &run);
    assert_eq!(String::from_utf8_lossy(&file), X2);
    assert_eq!(file.len(), 589);
    assert_eq!(file, written("X2", &x2).into_bytes());
    assert!(file.ends_with(b"  \"vars\": {},\n  \"source_root\": \"/home/alice/src/portal\"\n}\n"));

    let context = stored_context(&store, &run);
    assert_eq!(context, x2);
    assert_eq!(context.source_root.as_deref(), Some(X2_ROOT));
}

#[test]
fn case_31_the_store_carries_a_text_with_control_characters() {
    let expected = x3_text();
    assert_eq!(expected.len(), 615, "the text of X3");
    let tmp = Tmp::new();
    let store = tmp.store();
    let x3 = x3();

    let run = create(&store, &x3);

    let file = context_file(&store, &run);
    assert_eq!(String::from_utf8_lossy(&file), expected);
    assert_eq!(file.len(), 615);
    assert_eq!(file, written("X3", &x3).into_bytes());
    assert!(String::from_utf8_lossy(&file).contains('\u{202e}'));

    let context = stored_context(&store, &run);
    assert_eq!(context, x3);
    assert_eq!(context.source_root.as_deref(), Some(T3));
}

#[test]
fn case_32_a_later_store_reads_the_member_and_a_state_write_leaves_the_file() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let x2 = x2();
    let run = create(&store, &x2);
    let before = context_file(&store, &run);
    assert_eq!(String::from_utf8_lossy(&before), X2);

    // A write of the run state changes no byte of the file of the context.
    let mut running = c1();
    running.status = RunStatus::Running;
    if let Err(error) = ready(store.write_run_state(&running)) {
        panic!("the run state was not written: {error:?}");
    }
    assert_eq!(context_file(&store, &run), before);

    // Another store value over the same data root: the daemon after a restart. It reads the
    // context without owning the run.
    let later = tmp.store();
    match ready(later.active_runs()) {
        Ok(runs) => assert_eq!(runs, slice::from_ref(&run)),
        Err(error) => panic!("the active runs were not listed: {error:?}"),
    }

    let context = stored_context(&later, &run);
    assert_eq!(context, x2);
    assert_eq!(
        context.source_root.as_deref(),
        Some("/home/alice/src/portal")
    );

    match ready(later.run_state(&run)) {
        Ok(Some(state)) => assert_eq!(state, running),
        other => panic!("expected the running state from run_state, got {other:?}"),
    }
    assert_eq!(context_file(&later, &run), before);
}

#[test]
fn case_33_a_context_without_the_member_is_stored_with_the_bytes_of_before() {
    let expected = c3_text();
    assert_eq!(expected.len(), 546, "the text of C3");
    let tmp = Tmp::new();
    let store = tmp.store();
    let c3 = c3();

    let run = create(&store, &c3);

    let file = context_file(&store, &run);
    assert_eq!(String::from_utf8_lossy(&file), expected);
    assert_eq!(file.len(), 546);
    assert_eq!(file, written("C3", &c3).into_bytes());
    assert!(!String::from_utf8_lossy(&file).contains(MEMBER));

    let context = stored_context(&store, &run);
    assert_eq!(context, c3);
    assert_eq!(context.source_root, None);
}

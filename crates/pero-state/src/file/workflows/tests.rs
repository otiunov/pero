//! Unit tests of the workflow store: what cannot be provoked from outside the crate. They
//! use the failure switch of the file operations, which belongs to one store value, and walk
//! a death of the process at every file operation of an accept and of a removal.
//!
//! The numbers in the names are the cases of kind U of
//! `tasks/111-state-workflows/test-cases.md`.

use std::collections::BTreeMap;
use std::fs;
use std::future::Future;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::Interval;
use pero_contracts::state::AcceptedThrough;
use tempfile::TempDir;

use super::super::io::Fault;
use super::*;
use crate::RunStore;

const Y1: &str =
    "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";
const Y2: &str =
    "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 2m\n";
const Y3: &str =
    "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 3m\n";
const RA: &str = "/home/alice/portal";
const RB: &str = "/home/bob/portal";

/// The paths of the workflow `portal-export` of the space `team`, below the data root.
const DIR: &str = "workflows/team/portal-export";
const ACCEPTED: &str = "workflows/team/portal-export/accepted.json";
const REMOVED: &str = "workflows/team/portal-export/removed.json";
const PAUSED: &str = "workflows/team/portal-export/paused.json";
const LAST: &str = "workflows/team/portal-export/last-interval.json";
const AUDIT_DIR: &str = "workflows/team/portal-export/audit";

fn copy(version: u32) -> String {
    format!("{DIR}/v{version}.yaml")
}

fn audit(number: u32) -> String {
    format!("{AUDIT_DIR}/{number:010}.json")
}

type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// A temporary folder with the data root `data` in it, which does not exist yet.
struct Tmp {
    guard: TempDir,
    root: String,
}

impl Tmp {
    fn new() -> Tmp {
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        let root = format!("{}/data", path.to_str().unwrap());
        Tmp { guard, root }
    }

    fn store(&self) -> FileStore {
        FileStore::new(self.root.as_str()).unwrap()
    }

    /// The path of `rest` below the data root.
    fn path(&self, rest: &str) -> String {
        format!("{}/{rest}", self.root)
    }

    /// A path beside the data root, in the temporary folder.
    fn outside(&self, name: &str) -> String {
        format!(
            "{}/{name}",
            self.guard.path().canonicalize().unwrap().display()
        )
    }

    fn exists(&self, rest: &str) -> bool {
        fs::symlink_metadata(self.path(rest)).is_ok()
    }

    fn bytes(&self, rest: &str) -> Vec<u8> {
        fs::read(self.path(rest)).unwrap()
    }

    /// Writes a file by hand, with the folders above it.
    fn put(&self, rest: &str, bytes: &[u8]) {
        let path = self.path(rest);
        fs::create_dir_all(Path::new(&path).parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    /// Every entry below the data root by its path from there, with the bytes of a file and
    /// `None` for anything else. Empty when the data root does not exist. No link is followed.
    fn tree(&self) -> Tree {
        fn walk(dir: &Path, prefix: &str, into: &mut Tree) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries {
                let entry = entry.unwrap();
                let name = format!("{prefix}{}", entry.file_name().to_str().unwrap());
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    into.insert(name.clone(), None);
                    walk(&entry.path(), &format!("{name}/"), into);
                } else if kind.is_file() {
                    into.insert(name, Some(fs::read(entry.path()).unwrap()));
                } else {
                    into.insert(name, None);
                }
            }
        }
        let mut tree = Tree::new();
        walk(Path::new(&self.root), "", &mut tree);
        tree
    }

    /// The paths of `tree()`.
    fn names(&self) -> Vec<String> {
        self.tree().into_keys().collect()
    }

    /// The names of the accepted copies in the folder of the workflow.
    fn copies(&self) -> Vec<String> {
        let prefix = format!("{DIR}/v");
        self.names()
            .into_iter()
            .filter(|name| name.starts_with(&prefix))
            .collect()
    }
}

/// One poll, and the future must be ready.
fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

fn sp() -> SpaceName {
    "team".parse().unwrap()
}

fn wf() -> WorkflowName {
    "portal-export".parse().unwrap()
}

fn alice() -> Actor {
    Actor::User {
        name: "alice".to_owned(),
    }
}

fn bob() -> Actor {
    Actor::User {
        name: "bob".to_owned(),
    }
}

/// `2026-12-08T14:00:00.000Z` plus `minutes`.
fn t(minutes: u32) -> Timestamp {
    format!("2026-12-08T14:{minutes:02}:00.000Z")
        .parse()
        .unwrap()
}

fn apply_for(workflow: &str, text: &str, minutes: u32, who: Actor, root: &str) -> NewVersion {
    NewVersion {
        space: sp(),
        workflow: workflow.parse().unwrap(),
        yaml: text.to_owned(),
        accepted_at: t(minutes),
        accepted_by: who,
        through: AcceptedThrough::Apply,
        source_root: Some(root.to_owned()),
        source_file: None,
    }
}

fn apply(text: &str, minutes: u32, who: Actor) -> NewVersion {
    apply_for("portal-export", text, minutes, who, RA)
}

/// The accept that makes `V2` out of `V1`: `Y2`, by Bob, from his clone.
fn second() -> NewVersion {
    apply_for("portal-export", Y2, 1, bob(), RB)
}

fn rec(version: u32, text: &str, minutes: u32, who: Actor, root: &str) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: AcceptedWorkflow::FORMAT,
        space: sp(),
        workflow: wf(),
        version,
        hash: ContentHash::of(text.as_bytes()),
        accepted_at: t(minutes),
        accepted_by: who,
        through: AcceptedThrough::Apply,
        source_root: Some(root.to_owned()),
        source_file: None,
    }
}

fn del(minutes: u32, who: Actor, version: u32) -> AuditRecord {
    AuditRecord {
        format: AuditRecord::FORMAT,
        at: t(minutes),
        by: who,
        space: sp(),
        workflow: wf(),
        event: AuditEvent::WorkflowDeleted { version },
    }
}

fn paused(flag: bool, minutes: u32) -> PausedState {
    PausedState {
        format: PausedState::FORMAT,
        space: sp(),
        workflow: wf(),
        paused: flag,
        changed_at: t(minutes),
        changed_by: alice(),
    }
}

fn last() -> LastInterval {
    LastInterval {
        format: LastInterval::FORMAT,
        space: sp(),
        workflow: wf(),
        interval: Interval::new(t(0), t(1)).unwrap(),
    }
}

/// `V1`: `Y1` accepted by Alice on a new root.
fn v1() -> Tmp {
    let tmp = Tmp::new();
    let done = ready(tmp.store().accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();
    assert_eq!(done.accepted.version, 1);
    tmp
}

/// `V2`: `V1`, then `Y2` accepted by Bob from his clone.
fn v2() -> Tmp {
    let tmp = v1();
    let done = ready(tmp.store().accept_workflow(&second(), None)).unwrap();
    assert_eq!(done.accepted.version, 2);
    tmp
}

/// `V2` with a record of no bytes: a damaged record.
fn v2_damaged() -> Tmp {
    let tmp = v2();
    tmp.put(ACCEPTED, b"");
    tmp
}

fn pair(tmp: &Tmp) -> Option<AcceptedCopy> {
    ready(tmp.store().accepted_workflow(&sp(), &wf())).unwrap()
}

fn record(tmp: &Tmp) -> Option<AcceptedWorkflow> {
    ready(tmp.store().accepted_record(&sp(), &wf())).unwrap()
}

fn trail(tmp: &Tmp) -> Vec<AuditRecord> {
    let trail = ready(tmp.store().audit_trail(&sp(), &wf())).unwrap();
    assert!(trail.damaged.is_empty(), "{:?}", trail.damaged);
    trail.records
}

fn names(tmp: &Tmp) -> Vec<WorkflowName> {
    ready(tmp.store().workflow_names(&sp())).unwrap()
}

/// The pair of `V1`.
fn pair_v1() -> Option<AcceptedCopy> {
    Some(AcceptedCopy {
        record: rec(1, Y1, 0, alice(), RA),
        yaml: Y1.to_owned(),
    })
}

/// Which storage failure an error of a change is: the operation and the path below the root.
fn storage(tmp: &Tmp, error: &ChangeWorkflowError) -> (&'static str, String) {
    let ChangeWorkflowError::Storage(error) = error else {
        panic!("not a storage failure: {error:?}");
    };
    let (operation, path) = match error {
        StorageError::CreateFolder { path, .. } => ("create", path),
        StorageError::ListFolder { path, .. } => ("list", path),
        StorageError::Inspect { path, .. } => ("look", path),
        StorageError::Read { path, .. } => ("read", path),
        StorageError::Write { path, .. } => ("write", path),
        StorageError::Remove { path, .. } => ("remove", path),
    };
    let rest = path
        .strip_prefix(&format!("{}/", tmp.root))
        .unwrap_or_else(|| panic!("the path {path} is not below the data root"));
    (operation, rest.to_owned())
}

fn failure(operation: &'static str, path: impl Into<String>) -> (&'static str, String) {
    (operation, path.into())
}

/// Case 29: the first accept of a name, with a death at every file operation.
#[test]
fn case_29_a_first_accept_that_dies_at_any_operation_leaves_no_workflow_and_can_be_repeated() {
    // The file operations of the call in the order of AC1, AC6 and AC7, and what is below
    // the data root when the call dies at each of them.
    let folders = ["workflows", "workflows/team", DIR];
    let operations = [
        failure("read", ACCEPTED),
        failure("read", REMOVED),
        failure("create", DIR),
        failure("create", AUDIT_DIR),
        failure("list", AUDIT_DIR),
        failure("write", copy(1)),
        failure("write", audit(1)),
        failure("write", ACCEPTED),
    ];
    let left = |n: usize| -> Vec<String> {
        let mut left: Vec<String> = Vec::new();
        if n > 3 {
            left.extend(folders.iter().map(|name| (*name).to_owned()));
        }
        if n > 4 {
            left.push(AUDIT_DIR.to_owned());
        }
        if n > 6 {
            left.push(copy(1));
        }
        if n > 7 {
            // The death is after the audit record and before the record: with the switch
            // the removal of the audit record fails too, as it would for a dead process.
            left.push(audit(1));
        }
        left.sort();
        left
    };

    for (index, expected) in operations.iter().enumerate() {
        let n = index + 1;
        let tmp = Tmp::new();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(n)));
        let error = ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap_err();
        assert_eq!(storage(&tmp, &error), *expected, "operation {n}");
        store.io.set_fault(None);

        assert_eq!(tmp.names(), left(n), "operation {n}");
        assert!(!tmp.exists(ACCEPTED), "operation {n}");

        // A new store finds no workflow, and the same call takes the same version.
        assert_eq!(pair(&tmp), None, "operation {n}");
        assert_eq!(record(&tmp), None, "operation {n}");
        assert_eq!(names(&tmp), Vec::new(), "operation {n}");
        let again = ready(tmp.store().accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();
        assert_eq!(again.accepted.version, 1, "operation {n}");
        assert_eq!(again.previous, None, "operation {n}");
        assert_eq!(again.damaged, None, "operation {n}");
        let records = if n > 7 { 2 } else { 1 };
        assert_eq!(trail(&tmp).len(), records, "operation {n}");
        assert_eq!(pair(&tmp), pair_v1(), "operation {n}");
        assert_eq!(tmp.copies(), [copy(1)], "operation {n}");
    }

    // Every later operation belongs to the cleanup: the call succeeds. The one after the
    // last proves that the call has no more operations than these.
    for n in operations.len() + 1..=operations.len() + 2 {
        let tmp = Tmp::new();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(n)));
        let done = ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();
        assert_eq!(done.accepted, rec(1, Y1, 0, alice(), RA), "operation {n}");
        assert_eq!(pair(&tmp), pair_v1(), "operation {n}");
        assert_eq!(trail(&tmp).len(), 1, "operation {n}");
    }
}

/// Case 30: a second version, with a death at every file operation.
#[test]
fn case_30_a_new_version_that_dies_at_any_operation_leaves_the_earlier_pair_or_the_new_one() {
    let operations = [
        failure("read", ACCEPTED),
        failure("create", DIR),
        failure("create", AUDIT_DIR),
        failure("list", AUDIT_DIR),
        failure("write", copy(2)),
        failure("write", audit(2)),
        failure("write", ACCEPTED),
    ];
    // Then the cleanup: the listing of the folder and the removal of the earlier copy.
    let cleanup = 2;

    for n in 1..=operations.len() + cleanup + 1 {
        let tmp = v1();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(n)));
        let outcome = ready(store.accept_workflow(&second(), None));
        store.io.set_fault(None);

        if n <= operations.len() {
            let error = outcome.unwrap_err();
            assert_eq!(storage(&tmp, &error), operations[n - 1], "operation {n}");
            // The earlier pair, whole.
            assert_eq!(pair(&tmp), pair_v1(), "operation {n}");
            assert_eq!(tmp.exists(&copy(2)), n > 5, "operation {n}");
            assert_eq!(tmp.exists(&audit(2)), n > 6, "operation {n}");
        } else {
            let done = outcome.unwrap();
            assert_eq!(done.accepted.version, 2, "operation {n}");
            let read = pair(&tmp).unwrap();
            assert_eq!(read.record, rec(2, Y2, 1, bob(), RB), "operation {n}");
            assert_eq!(read.yaml, Y2, "operation {n}");
            // A cleanup that died leaves the earlier copy; a whole one removes it.
            let earlier = n <= operations.len() + cleanup;
            assert_eq!(tmp.exists(&copy(1)), earlier, "operation {n}");
        }

        // The next new version leaves one copy, its own.
        let next = ready(tmp.store().accept_workflow(&apply(Y3, 2, alice()), None)).unwrap();
        let expected = if n <= operations.len() { 2 } else { 3 };
        assert_eq!(next.accepted.version, expected, "operation {n}");
        assert_eq!(tmp.copies(), [copy(expected)], "operation {n}");
        assert_eq!(pair(&tmp).unwrap().yaml, Y3, "operation {n}");
    }
}

/// Case 31: the write of the record fails alone, and the audit record is removed again.
#[test]
fn case_31_when_the_write_of_the_record_fails_alone_its_audit_record_is_removed_again() {
    let tmp = v1();
    let store = tmp.store();
    store.io.set_fault(Some(Fault::At(7)));
    let error = ready(store.accept_workflow(&second(), None)).unwrap_err();
    assert_eq!(storage(&tmp, &error), failure("write", ACCEPTED));
    assert!(!tmp.exists(&audit(2)));
    assert!(tmp.exists(&audit(1)));
    assert_eq!(tmp.bytes(&copy(2)), Y2.as_bytes());
    assert_eq!(pair(&tmp), pair_v1());

    store.io.set_fault(None);
    let done = ready(store.accept_workflow(&second(), None)).unwrap();
    assert_eq!(done.accepted.version, 2);
    assert!(tmp.exists(&audit(2)));
    assert!(!tmp.exists(&audit(3)));
    assert_eq!(trail(&tmp).len(), 2);
}

/// Case 32: the write of the record and the removal of the audit record both fail.
#[test]
fn case_32_the_failure_of_the_record_is_reported_when_the_audit_record_cannot_be_removed() {
    let tmp = v1();
    let store = tmp.store();
    store.io.set_fault(Some(Fault::From(7)));
    let error = ready(store.accept_workflow(&second(), None)).unwrap_err();
    // The failure of the write, not that of the removal.
    assert_eq!(storage(&tmp, &error), failure("write", ACCEPTED));
    assert!(tmp.exists(&audit(2)));
    assert_eq!(pair(&tmp), pair_v1());
}

/// Case 33: a failure in the cleanup is not reported, and the next cleanup makes up for it.
#[test]
fn case_33_a_failure_of_the_cleanup_is_not_reported_and_the_next_cleanup_makes_up_for_it() {
    // 8 is the listing of the cleanup, 9 the removal of the earlier copy.
    for n in [8, 9] {
        let tmp = v1();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::At(n)));
        let done = ready(store.accept_workflow(&second(), None)).unwrap();
        assert_eq!(done.accepted.version, 2, "operation {n}");
        assert_eq!(tmp.copies(), [copy(1), copy(2)], "operation {n}");

        store.io.set_fault(None);
        let next = ready(store.accept_workflow(&apply(Y3, 2, alice()), None)).unwrap();
        assert_eq!(next.accepted.version, 3, "operation {n}");
        assert_eq!(tmp.copies(), [copy(3)], "operation {n}");
    }
}

/// Case 34: a record that takes another source, with a death at every file operation.
#[test]
fn case_34_a_record_that_takes_another_source_is_the_earlier_one_or_the_new_one() {
    let operations = [
        failure("read", ACCEPTED),
        failure("read", copy(2)),
        failure("create", AUDIT_DIR),
        failure("list", AUDIT_DIR),
        failure("write", audit(3)),
        failure("write", ACCEPTED),
    ];
    let earlier = rec(2, Y2, 1, bob(), RB);
    let moved = rec(2, Y2, 1, bob(), RA);
    let copy_before = v2().bytes(&copy(2));

    for n in 1..=operations.len() + 2 {
        let tmp = v2();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(n)));
        let outcome = ready(store.accept_workflow(&apply(Y2, 2, alice()), None));
        store.io.set_fault(None);

        if n <= operations.len() {
            let error = outcome.unwrap_err();
            assert_eq!(storage(&tmp, &error), operations[n - 1], "operation {n}");
            assert_eq!(record(&tmp), Some(earlier.clone()), "operation {n}");
            assert_eq!(tmp.exists(&audit(3)), n > 5, "operation {n}");
        } else {
            let done = outcome.unwrap();
            assert_eq!(done.previous, Some(earlier.clone()), "operation {n}");
            assert_eq!(done.accepted, moved, "operation {n}");
            assert_eq!(record(&tmp), Some(moved.clone()), "operation {n}");
            assert!(tmp.exists(&audit(3)), "operation {n}");
        }
        // The copy is never touched, and nothing is cleaned up.
        assert_eq!(tmp.bytes(&copy(2)), copy_before, "operation {n}");
        assert_eq!(tmp.copies(), [copy(2)], "operation {n}");
    }

    // The write of the record alone.
    let tmp = v2();
    let store = tmp.store();
    store.io.set_fault(Some(Fault::At(6)));
    let error = ready(store.accept_workflow(&apply(Y2, 2, alice()), None)).unwrap_err();
    assert_eq!(storage(&tmp, &error), failure("write", ACCEPTED));
    assert!(!tmp.exists(&audit(3)));
    assert_eq!(record(&tmp), Some(earlier));
    assert_eq!(trail(&tmp).len(), 2);
}

/// Case 40: a removal, with a death at every file operation.
#[test]
fn case_40_a_removal_that_dies_at_any_operation_leaves_the_workflow_or_removes_it() {
    let operations = [
        failure("read", ACCEPTED),
        failure("create", AUDIT_DIR),
        failure("list", AUDIT_DIR),
        failure("write", REMOVED),
        failure("write", audit(2)),
        failure("remove", ACCEPTED),
    ];
    let cleanup = 2;
    let record_bytes = v1().bytes(ACCEPTED);

    // What a new store finds, and what its removal does.
    let afterwards = |tmp: &Tmp, removed: bool, label: &str| {
        if removed {
            assert_eq!(pair(tmp), None, "{label}");
            assert!(names(tmp).is_empty(), "{label}");
        } else {
            assert_eq!(pair(tmp), pair_v1(), "{label}");
            assert_eq!(names(tmp), [wf()], "{label}");
        }
        if tmp.exists(REMOVED) {
            assert_eq!(tmp.bytes(REMOVED), record_bytes, "{label}");
        }
        let again = ready(tmp.store().remove_workflow(&sp(), &wf(), t(2), &alice())).unwrap();
        if removed {
            assert_eq!(again, Removal::Absent, "{label}");
        } else {
            assert_eq!(
                again,
                Removal::Removed(rec(1, Y1, 0, alice(), RA)),
                "{label}"
            );
            assert_eq!(trail(tmp).last(), Some(&del(2, alice(), 1)), "{label}");
            assert_eq!(tmp.copies(), Vec::<String>::new(), "{label}");
        }
        assert_eq!(pair(tmp), None, "{label}");
        assert_eq!(tmp.bytes(REMOVED), record_bytes, "{label}");
    };

    for n in 1..=operations.len() + cleanup + 1 {
        let label = format!("operation {n}");
        let tmp = v1();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(n)));
        let outcome = ready(store.remove_workflow(&sp(), &wf(), t(1), &bob()));
        store.io.set_fault(None);

        if n <= operations.len() {
            let error = outcome.unwrap_err();
            assert_eq!(storage(&tmp, &error), operations[n - 1], "{label}");
            assert_eq!(tmp.exists(REMOVED), n > 4, "{label}");
            assert_eq!(tmp.exists(&audit(2)), n > 5, "{label}");
            assert!(tmp.exists(&copy(1)), "{label}");
            afterwards(&tmp, false, &label);
        } else {
            assert_eq!(
                outcome.unwrap(),
                Removal::Removed(rec(1, Y1, 0, alice(), RA)),
                "{label}"
            );
            assert!(!tmp.exists(ACCEPTED), "{label}");
            assert_eq!(trail(&tmp).last(), Some(&del(1, bob(), 1)), "{label}");
            // A cleanup that died leaves the copy; a whole one removes it.
            let copy_left = n <= operations.len() + cleanup;
            assert_eq!(tmp.exists(&copy(1)), copy_left, "{label}");
            afterwards(&tmp, true, &label);
        }
    }

    // The removal of the record alone.
    let tmp = v1();
    let store = tmp.store();
    store.io.set_fault(Some(Fault::At(6)));
    let error = ready(store.remove_workflow(&sp(), &wf(), t(1), &bob())).unwrap_err();
    assert_eq!(storage(&tmp, &error), failure("remove", ACCEPTED));
    assert!(!tmp.exists(&audit(2)));
    assert!(tmp.exists(&audit(1)));
    assert!(tmp.exists(REMOVED));
    assert!(tmp.exists(&copy(1)));
    afterwards(&tmp, false, "the removal alone");
    assert_eq!(trail(&tmp).len(), 2);
}

/// Case 78: a look that fails lists the name.
#[test]
fn case_78_a_look_that_fails_lists_the_name_and_only_the_listing_fails_the_names() {
    let tmp = Tmp::new();
    let store = tmp.store();
    for name in ["a", "b", "c"] {
        ready(store.accept_workflow(&apply_for(name, Y1, 0, alice(), RA), None)).unwrap();
    }
    let all: Vec<WorkflowName> = ["a", "b", "c"]
        .iter()
        .map(|name| name.parse().unwrap())
        .collect();

    store.io.set_fault(Some(Fault::At(1)));
    match ready(store.workflow_names(&sp())) {
        Err(StorageError::ListFolder { path, .. }) => {
            assert_eq!(path, tmp.path("workflows/team"));
        }
        other => panic!("unexpected answer {other:?}"),
    }
    for n in 2..=4 {
        store.io.set_fault(Some(Fault::At(n)));
        assert_eq!(ready(store.workflow_names(&sp())).unwrap(), all, "look {n}");
    }
    // The call has one listing and three looks, and no other operation.
    store.io.set_fault(Some(Fault::From(5)));
    assert_eq!(ready(store.workflow_names(&sp())).unwrap(), all);
}

/// Case 79 (a): an accept over a damaged record, with a death at every file operation.
#[test]
fn case_79a_an_accept_over_a_damaged_record_that_dies_leaves_the_record_damaged_or_replaced() {
    let operations = [
        failure("read", ACCEPTED),
        // The surviving count.
        failure("list", DIR),
        failure("read", REMOVED),
        failure("list", AUDIT_DIR),
        failure("read", audit(1)),
        failure("read", audit(2)),
        // The steps of AC7.
        failure("create", DIR),
        failure("create", AUDIT_DIR),
        failure("list", AUDIT_DIR),
        failure("write", copy(3)),
        failure("write", audit(3)),
        failure("write", ACCEPTED),
    ];
    let cleanup = 2;
    let call = apply(Y1, 3, alice());

    for n in 1..=operations.len() + cleanup + 1 {
        let label = format!("operation {n}");
        let tmp = v2_damaged();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(n)));
        let outcome = ready(store.accept_workflow(&call, None));
        store.io.set_fault(None);

        // A read of the tombstone or of an audit record that fails gives the count no
        // number and no error (DM2): these operations do not fail the call, and the
        // death shows at the next one that does.
        let reported = match n {
            3 => 4,
            5 | 6 => 7,
            other => other,
        };

        if n <= operations.len() {
            let error = outcome.unwrap_err();
            assert_eq!(storage(&tmp, &error), operations[reported - 1], "{label}");
            // The record is still damaged.
            match ready(tmp.store().accepted_record(&sp(), &wf())) {
                Err(ReadWorkflowError::Document { path, .. }) => {
                    assert_eq!(path, tmp.path(ACCEPTED), "{label}");
                }
                other => panic!("{label}: unexpected answer {other:?}"),
            }
            let copy_written = tmp.exists(&copy(3));
            assert_eq!(copy_written, n > 10, "{label}");

            // The same call again counts the copy that the failed one left.
            let again = ready(tmp.store().accept_workflow(&call, None)).unwrap();
            assert_eq!(again.previous, None, "{label}");
            assert_eq!(again.damaged, Some(tmp.path(ACCEPTED)), "{label}");
            let expected = if copy_written { 4 } else { 3 };
            assert_eq!(again.accepted.version, expected, "{label}");
            assert_eq!(tmp.copies(), [copy(expected)], "{label}");
        } else {
            let done = outcome.unwrap();
            assert_eq!(done.accepted, rec(3, Y1, 3, alice(), RA), "{label}");
            assert_eq!(done.damaged, Some(tmp.path(ACCEPTED)), "{label}");
            assert_eq!(record(&tmp), Some(done.accepted.clone()), "{label}");

            // The same call again is the same file and writes nothing.
            let before = tmp.tree();
            let again = ready(tmp.store().accept_workflow(&call, None)).unwrap();
            assert_eq!(again.previous, Some(done.accepted.clone()), "{label}");
            assert_eq!(again.accepted, done.accepted, "{label}");
            assert_eq!(again.damaged, None, "{label}");
            assert_eq!(tmp.tree(), before, "{label}");
        }
    }
}

/// Case 79 (b): a removal over a damaged record, with a death at every file operation.
#[test]
fn case_79b_a_removal_over_a_damaged_record_that_dies_leaves_it_damaged_or_removes_it() {
    let operations = [
        failure("read", ACCEPTED),
        // The surviving count.
        failure("list", DIR),
        failure("read", REMOVED),
        failure("list", AUDIT_DIR),
        failure("read", audit(1)),
        failure("read", audit(2)),
        // The steps of RM2.
        failure("create", AUDIT_DIR),
        failure("list", AUDIT_DIR),
        failure("write", REMOVED),
        failure("write", audit(3)),
        failure("remove", ACCEPTED),
    ];
    let cleanup = 2;

    for n in 1..=operations.len() + cleanup + 1 {
        let label = format!("operation {n}");
        let tmp = v2_damaged();
        let store = tmp.store();
        store.io.set_fault(Some(Fault::From(n)));
        let outcome = ready(store.remove_workflow(&sp(), &wf(), t(3), &bob()));
        store.io.set_fault(None);

        // As in case 79 (a): a failed read of the count is no error of the call.
        let reported = match n {
            3 => 4,
            5 | 6 => 7,
            other => other,
        };

        if n <= operations.len() {
            let error = outcome.unwrap_err();
            assert_eq!(storage(&tmp, &error), operations[reported - 1], "{label}");
            match ready(tmp.store().accepted_record(&sp(), &wf())) {
                Err(ReadWorkflowError::Document { path, .. }) => {
                    assert_eq!(path, tmp.path(ACCEPTED), "{label}");
                }
                other => panic!("{label}: unexpected answer {other:?}"),
            }
            assert_eq!(tmp.exists(REMOVED), n > 9, "{label}");
            if tmp.exists(REMOVED) {
                assert!(tmp.bytes(REMOVED).is_empty(), "{label}");
            }

            // The count does not fall back: the removal by a new store names the version 2.
            let again = ready(tmp.store().remove_workflow(&sp(), &wf(), t(3), &bob())).unwrap();
            assert_eq!(
                again,
                Removal::RemovedDamaged {
                    path: tmp.path(ACCEPTED),
                    version: 2
                },
                "{label}"
            );
        } else {
            assert_eq!(
                outcome.unwrap(),
                Removal::RemovedDamaged {
                    path: tmp.path(ACCEPTED),
                    version: 2
                },
                "{label}"
            );
            assert_eq!(record(&tmp), None, "{label}");
            let again = ready(tmp.store().remove_workflow(&sp(), &wf(), t(3), &bob())).unwrap();
            assert_eq!(again, Removal::Absent, "{label}");
        }
        assert!(tmp.bytes(REMOVED).is_empty(), "{label}");
        assert_eq!(trail(&tmp).last(), Some(&del(3, bob(), 2)), "{label}");

        // And the name returns with the number after the count.
        let back = ready(tmp.store().accept_workflow(&apply(Y1, 5, alice()), None)).unwrap();
        assert_eq!(back.accepted.version, 3, "{label}");
        assert_eq!(back.damaged, Some(tmp.path(REMOVED)), "{label}");
    }
}

// What must not be removed. Each removal of this interface names one file in the folder of
// its workflow; these tests put everything else next to it and look that it stays.

/// A second workflow, the tombstone of a third, a run and a marker, and beside the copies of
/// the workflow under test: names that are no copy names, a folder and a link with a copy
/// name. Returns the tree with all of it.
fn bystanders(tmp: &Tmp) -> Tree {
    let store = tmp.store();
    ready(store.accept_workflow(&apply_for("billing", Y1, 0, alice(), RA), None)).unwrap();
    ready(store.accept_workflow(&apply_for("gone", Y1, 0, alice(), RA), None)).unwrap();
    let gone: WorkflowName = "gone".parse().unwrap();
    ready(store.remove_workflow(&sp(), &gone, t(1), &bob())).unwrap();
    tmp.put("workflows/team/gone/v1.yaml", Y1.as_bytes());
    tmp.put("workflows/sandbox/portal-export/v1.yaml", Y1.as_bytes());
    tmp.put(
        "runs/team/portal-export/2026-12-10T03-00-02Z_k7f2/workflow.yaml",
        Y1.as_bytes(),
    );
    tmp.put("runs/team/portal-export/v1.yaml", Y1.as_bytes());
    tmp.put(
        "active/team.portal-export.2026-12-10T03-00-02Z_k7f2.json",
        b"{}",
    );
    tmp.put("v1.yaml", Y1.as_bytes());
    tmp.put("workflows/v1.yaml", Y1.as_bytes());
    tmp.put("workflows/team/v1.yaml", Y1.as_bytes());
    for name in [
        "v01.yaml",
        "v0.yaml",
        "V1.yaml",
        "v1.yml",
        "v1.yaml.bak",
        ".v1.yaml.tmp",
    ] {
        tmp.put(&format!("{DIR}/{name}"), b"kept");
    }
    tmp.put(&format!("{DIR}/v8.yaml/v1.yaml"), b"in a folder");
    tmp.put(&format!("{AUDIT_DIR}/v1.yaml"), b"in the audit folder");
    // A link with a copy name, to a file outside the data root.
    fs::write(tmp.outside("target.yaml"), b"outside").unwrap();
    std::os::unix::fs::symlink(
        tmp.outside("target.yaml"),
        tmp.path(&format!("{DIR}/v9.yaml")),
    )
    .unwrap();
    tmp.tree()
}

/// Asserts that every entry of `before` is in `after` as it was, but those named in `but`.
fn kept(before: &Tree, after: &Tree, but: &[&str]) {
    for (name, bytes) in before {
        if but.contains(&name.as_str()) {
            continue;
        }
        assert_eq!(after.get(name), Some(bytes), "{name}");
    }
}

#[test]
fn a_cleanup_removes_the_regular_copies_of_its_own_workflow_and_nothing_else() {
    let tmp = v1();
    ready(tmp.store().write_paused_state(&paused(true, 1))).unwrap();
    ready(tmp.store().write_last_interval(&last())).unwrap();
    tmp.put(&format!("{DIR}/v7.yaml"), b"an older copy");
    let before = bystanders(&tmp);

    // The cleanup of an accept: the two older copies go, and nothing else.
    ready(tmp.store().accept_workflow(&second(), None)).unwrap();
    let after_accept = tmp.tree();
    let v1_copy = copy(1);
    let v7_copy = copy(7);
    kept(&before, &after_accept, &[ACCEPTED, &v1_copy, &v7_copy]);
    assert!(!tmp.exists(&v1_copy));
    assert!(!tmp.exists(&v7_copy));
    assert_eq!(
        after_accept.len(),
        before.len(),
        "two copies went, and the new copy and its audit record came"
    );
    assert_eq!(fs::read(tmp.outside("target.yaml")).unwrap(), b"outside");

    // The cleanup of a removal: the record and the copy go, and nothing else.
    ready(tmp.store().remove_workflow(&sp(), &wf(), t(2), &bob())).unwrap();
    let after_removal = tmp.tree();
    let v2_copy = copy(2);
    kept(&after_accept, &after_removal, &[ACCEPTED, &v2_copy]);
    assert!(!tmp.exists(ACCEPTED));
    assert!(!tmp.exists(&v2_copy));
    assert_eq!(
        after_removal.len(),
        after_accept.len(),
        "the record and the copy went, and the tombstone and an audit record came"
    );
    assert_eq!(fs::read(tmp.outside("target.yaml")).unwrap(), b"outside");
    // The link with a copy name is still a link.
    assert!(
        fs::symlink_metadata(tmp.path(&format!("{DIR}/v9.yaml")))
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn a_failed_change_removes_the_audit_record_that_it_wrote_and_no_other() {
    let tmp = v2();
    let before = tmp.tree();

    // An accept whose record cannot be written: 7 is the write of the record.
    let store = tmp.store();
    store.io.set_fault(Some(Fault::At(7)));
    ready(store.accept_workflow(&apply(Y3, 2, alice()), None)).unwrap_err();
    let after = tmp.tree();
    kept(&before, &after, &[]);
    // Only the copy of the version that was not accepted is new.
    assert_eq!(after.len(), before.len() + 1);
    assert!(tmp.exists(&copy(3)));

    // A removal whose record cannot be removed: 6 is the removal of the record.
    store.io.set_fault(Some(Fault::At(6)));
    ready(store.remove_workflow(&sp(), &wf(), t(3), &bob())).unwrap_err();
    let after_removal = tmp.tree();
    kept(&after, &after_removal, &[]);
    // Only the tombstone is new.
    assert_eq!(after_removal.len(), after.len() + 1);
    assert!(tmp.exists(REMOVED));
    assert_eq!(trail(&tmp).len(), 2);
}

#[test]
fn the_removal_of_a_small_document_removes_that_one_file_and_follows_no_link() {
    let tmp = v1();
    ready(tmp.store().write_paused_state(&paused(true, 1))).unwrap();
    ready(tmp.store().write_last_interval(&last())).unwrap();
    let before = bystanders(&tmp);

    ready(tmp.store().remove_paused_state(&sp(), &wf())).unwrap();
    let after = tmp.tree();
    kept(&before, &after, &[PAUSED]);
    assert_eq!(after.len(), before.len() - 1);
    assert!(!tmp.exists(PAUSED));

    ready(tmp.store().remove_last_interval(&sp(), &wf())).unwrap();
    let after_both = tmp.tree();
    kept(&after, &after_both, &[LAST]);
    assert_eq!(after_both.len(), after.len() - 1);
    assert!(!tmp.exists(LAST));

    // A link at the path: the link goes, and what it leads to stays.
    fs::write(tmp.outside("elsewhere.json"), b"elsewhere").unwrap();
    std::os::unix::fs::symlink(tmp.outside("elsewhere.json"), tmp.path(PAUSED)).unwrap();
    ready(tmp.store().remove_paused_state(&sp(), &wf())).unwrap();
    assert!(!tmp.exists(PAUSED));
    assert_eq!(
        fs::read(tmp.outside("elsewhere.json")).unwrap(),
        b"elsewhere"
    );
    assert_eq!(tmp.tree(), after_both);

    // A folder at the path, with a file in it: refused, and the folder stays as it is.
    tmp.put(&format!("{LAST}/inside.json"), b"inside");
    let with_folder = tmp.tree();
    match ready(tmp.store().remove_last_interval(&sp(), &wf())) {
        Err(StorageError::Remove { path, .. }) => assert_eq!(path, tmp.path(LAST)),
        other => panic!("unexpected answer {other:?}"),
    }
    assert_eq!(tmp.tree(), with_folder);
}

#[test]
fn a_removal_of_a_workflow_that_does_not_exist_removes_no_copy_and_no_document() {
    let tmp = Tmp::new();
    tmp.put(&copy(1), Y1.as_bytes());
    tmp.put(PAUSED, &paused(true, 1).to_json().unwrap());
    tmp.put(REMOVED, &rec(4, Y1, 0, alice(), RA).to_json().unwrap());
    tmp.put(&audit(1), &del(0, bob(), 4).to_json().unwrap());
    let before = tmp.tree();
    let answer = ready(tmp.store().remove_workflow(&sp(), &wf(), t(1), &bob())).unwrap();
    assert_eq!(answer, Removal::Absent);
    assert_eq!(tmp.tree(), before);
}

#[test]
fn making_a_store_reads_nothing_and_the_workflow_store_owns_no_run() {
    let tmp = v1();
    let store = tmp.store();
    // Every file operation fails from the first on: making the store made none.
    store.io.set_fault(Some(Fault::From(1)));
    assert!(ready(store.accepted_record(&sp(), &wf())).is_err());
    store.io.set_fault(None);
    assert_eq!(
        ready(store.accepted_workflow(&sp(), &wf())).unwrap(),
        pair_v1()
    );
    assert!(ready(store.active_runs()).unwrap().is_empty());
}

#[test]
fn the_errors_of_the_workflow_store_stay_below_the_size_that_the_linter_refuses() {
    assert!(size_of::<ReadWorkflowError>() < 128);
    assert!(size_of::<ChangeWorkflowError>() < 128);
    assert!(size_of::<WriteWorkflowError>() < 128);
}

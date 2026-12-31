//! Unit tests of the run list: what cannot be provoked or counted from outside the crate.
//! They use the failure switch of the file operations and its count of calls, which belong
//! to one store value, and they run the pass and the examination apart where something has
//! to happen between the two.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::future::Future;
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::state::{ActiveRunMarker, Actor, ReadError, RunStatus, Trigger};
use pero_contracts::{ContentHash, Duration, Interval, RunId, Timestamp};
use tempfile::TempDir;

use crate::store::{NewRun, RunStore};

use super::super::io::Fault;
use super::*;

const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// A temporary folder with the data root `data` in it, which does not exist yet.
struct Tmp {
    _guard: TempDir,
    root: String,
}

impl Tmp {
    fn new() -> Tmp {
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        let root = format!("{}/data", path.to_str().unwrap());
        Tmp {
            _guard: guard,
            root,
        }
    }

    fn store(&self) -> FileStore {
        FileStore::new(self.root.as_str()).unwrap()
    }

    /// `ROOT/runs`.
    fn runs(&self) -> String {
        format!("{}/runs", self.root)
    }

    /// `ROOT/active`.
    fn active(&self) -> String {
        format!("{}/active", self.root)
    }

    /// `WF`.
    fn wf(&self) -> String {
        format!("{}/runs/team/portal-export", self.root)
    }

    /// `DIR(r)`.
    fn dir(&self, r: &RunRef) -> String {
        format!("{}/runs/{}/{}/{}", self.root, r.space, r.workflow, r.run_id)
    }

    /// `RUN(r)`.
    fn run(&self, r: &RunRef) -> String {
        format!("{}/run.json", self.dir(r))
    }

    /// `CONTEXT(r)`.
    fn context(&self, r: &RunRef) -> String {
        format!("{}/context.json", self.dir(r))
    }

    /// `hand(r, status)`: the run folder with its two documents, by hand.
    fn hand(&self, r: &RunRef, status: RunStatus) {
        write(&self.run(r), &state(r, status).to_json().unwrap());
        write(&self.context(r), &context(r).to_json().unwrap());
    }

    /// `hand_marker(r)`: the marker of the run, by hand.
    fn hand_marker(&self, r: &RunRef) {
        let marker = ActiveRunMarker {
            format: ActiveRunMarker::FORMAT,
            space: r.space.clone(),
            workflow: r.workflow.clone(),
            run_id: r.run_id.clone(),
        };
        let path = format!(
            "{}/{}.{}.{}.json",
            self.active(),
            r.space,
            r.workflow,
            r.run_id
        );
        write(&path, &marker.to_json().unwrap());
    }

    /// `r(first)` to `r(last)` exist, finished.
    fn finished(&self, first: u64, last: u64) {
        for n in first..=last {
            self.hand(&r(n), RunStatus::Success);
        }
    }

    /// A run that is not finished, by hand, with its marker.
    fn unfinished(&self, r: &RunRef, status: RunStatus) {
        self.hand(r, status);
        self.hand_marker(r);
    }

    /// `MIXED` of the test cases, as it is on disk: six runs of `team/portal-export`, one of
    /// `team/billing` and one of `sandbox/portal-export`, five of them not finished.
    fn mixed(&self) {
        self.hand(&r(0), RunStatus::Success);
        self.unfinished(&r(1), RunStatus::Running);
        self.hand(&r(2), RunStatus::Failed);
        self.unfinished(&r(3), RunStatus::NeedsAttention);
        self.hand(&r(4), RunStatus::Cancelled);
        self.unfinished(&r(5), RunStatus::Queued);
        self.unfinished(&rr("team", "billing", 6), RunStatus::Running);
        self.unfinished(&rr("sandbox", "portal-export", 7), RunStatus::Queued);
    }

    /// Every entry below the data root by its path from there, with the bytes of a file.
    fn tree(&self) -> BTreeMap<String, Option<Vec<u8>>> {
        fn walk(dir: &Path, prefix: &str, into: &mut BTreeMap<String, Option<Vec<u8>>>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries {
                let entry = entry.unwrap();
                let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
                if entry.file_type().unwrap().is_dir() {
                    into.insert(name.clone(), None);
                    walk(&entry.path(), &format!("{name}/"), into);
                } else {
                    into.insert(name, Some(fs::read(entry.path()).unwrap()));
                }
            }
        }
        let mut tree = BTreeMap::new();
        walk(Path::new(&self.root), "", &mut tree);
        tree
    }
}

/// One poll, which must find the future ready.
fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

fn write(path: &str, bytes: &[u8]) {
    fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn t0_plus(n: u64) -> Timestamp {
    "2026-12-10T03:00:00Z"
        .parse::<Timestamp>()
        .unwrap()
        .checked_add(Duration::from_secs(60 * n))
        .unwrap()
}

fn id(n: u64) -> RunId {
    RunId::new(t0_plus(n), 0)
}

fn rr(space: &str, workflow: &str, n: u64) -> RunRef {
    RunRef {
        space: space.parse().unwrap(),
        workflow: workflow.parse().unwrap(),
        run_id: id(n),
    }
}

fn r(n: u64) -> RunRef {
    rr("team", "portal-export", n)
}

/// `r(first)` down to `r(last)`: the order of the list.
fn r_down(first: u64, last: u64) -> Vec<RunRef> {
    (last..=first).rev().map(r).collect()
}

fn state(r: &RunRef, status: RunStatus) -> RunState {
    let started_at = r.run_id.start();
    RunState {
        format: RunState::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        status,
        started_at,
        ended_at: status
            .is_finished()
            .then(|| started_at.checked_add(Duration::from_secs(7 * 60)).unwrap()),
        requests: Vec::new(),
    }
}

fn context(r: &RunRef) -> RunContext {
    RunContext {
        format: RunContext::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        workflow_version: 7,
        workflow_hash: ContentHash::of(YAML),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at: r.run_id.start(),
        interval: Interval::new(
            "2026-12-09T03:00:00Z".parse().unwrap(),
            "2026-12-10T03:00:00Z".parse().unwrap(),
        )
        .unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// The run is made through the store, which then owns it when it is not finished.
fn made(store: &FileStore, r: &RunRef, status: RunStatus) {
    let new = NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r),
        workflow: YAML.to_vec(),
        steps: Vec::new(),
    };
    ready(store.create_run(&new)).unwrap();
    if status != RunStatus::Queued {
        ready(store.write_run_state(&state(r, status))).unwrap();
    }
}

fn wf(limit: u32) -> RunQuery {
    RunQuery {
        scope: RunScope::Workflow {
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
        },
        active_only: false,
        after: None,
        limit,
    }
}

fn sp(spaces: &[&str], limit: u32) -> RunQuery {
    RunQuery {
        scope: RunScope::Spaces(spaces.iter().map(|space| space.parse().unwrap()).collect()),
        active_only: false,
        after: None,
        limit,
    }
}

fn active(mut query: RunQuery) -> RunQuery {
    query.active_only = true;
    query
}

fn after(mut query: RunQuery, run: &RunRef) -> RunQuery {
    query.after = Some(run.clone());
    query
}

fn refs(page: &RunPage) -> Vec<RunRef> {
    page.answer.runs.iter().map(RunSummary::run_ref).collect()
}

fn unlisted_refs(page: &RunPage) -> Vec<RunRef> {
    page.unlisted
        .iter()
        .map(|entry| entry.run.clone())
        .collect()
}

fn clean(page: &RunPage) -> bool {
    !page.cut && page.unlisted.is_empty() && page.foreign == ForeignEntries::default()
}

/// One call outside a runtime on a new store value without a fault, and the number of file
/// operations it made.
fn counted(tmp: &Tmp, query: &RunQuery) -> (RunPage, usize) {
    let store = tmp.store();
    store.io.set_fault(None);
    let page = ready(store.list_runs(query)).unwrap();
    (page, store.io.calls())
}

/// One call outside a runtime on a new store value with the fault.
fn faulty(tmp: &Tmp, query: &RunQuery, fault: Fault) -> Result<RunPage, ListRunsError> {
    let store = tmp.store();
    store.io.set_fault(Some(fault));
    ready(store.list_runs(query))
}

/// The path of a refusal of a look.
fn inspect_path(error: &StorageError) -> &str {
    match error {
        StorageError::Inspect { path, .. } => path,
        other => panic!("not a refusal of a look: {other:?}"),
    }
}

// ---- Runs that cannot be listed -------------------------------------------------------

/// Case 41: a refusal for one run makes that run unlisted and the call goes on.
#[test]
fn case_41_a_refusal_for_one_run_makes_that_run_unlisted() {
    let tmp = Tmp::new();
    tmp.finished(0, 2);
    for call in 5..=8 {
        let page = faulty(&tmp, &wf(5), Fault::At(call)).unwrap();
        assert_eq!(refs(&page), [r(1), r(0)], "call {call}");
        assert_eq!(page.answer.next, None);
        assert!(!page.cut);
        assert_eq!(page.foreign, ForeignEntries::default());
        assert_eq!(unlisted_refs(&page), [r(2)], "call {call}");
        let UnlistedRunError::Storage(error) = &page.unlisted[0].error else {
            panic!("call {call}: {:?}", page.unlisted[0].error);
        };
        match (call, error) {
            (5, StorageError::Inspect { path, .. }) | (6, StorageError::Read { path, .. }) => {
                assert_eq!(*path, tmp.run(&r(2)));
            }
            (7, StorageError::Inspect { path, .. }) | (8, StorageError::Read { path, .. }) => {
                assert_eq!(*path, tmp.context(&r(2)));
            }
            other => panic!("{other:?}"),
        }
    }
}

/// Case 42 (a): a refusal for a folder of the scope fails the call, in the order of the
/// looks from the data root down.
#[test]
fn case_42_a_refusal_for_a_folder_of_the_history_fails_the_call() {
    let tmp = Tmp::new();
    tmp.finished(0, 2);
    let team = format!("{}/team", tmp.runs());
    for (call, expected) in [(1, tmp.runs()), (2, team), (3, tmp.wf())] {
        match faulty(&tmp, &wf(5), Fault::At(call)) {
            Err(ListRunsError::Storage(StorageError::Inspect { path, .. })) => {
                assert_eq!(path, expected);
            }
            other => panic!("call {call}: {other:?}"),
        }
    }
    match faulty(&tmp, &wf(5), Fault::At(4)) {
        Err(ListRunsError::Storage(StorageError::ListFolder { path, .. })) => {
            assert_eq!(path, tmp.wf());
        }
        other => panic!("{other:?}"),
    }
}

/// Case 42 (b): the same for `active`, and a refusal of a look on the way to a run makes
/// that run unlisted; the folder is looked at again for the next run.
#[test]
fn case_42_a_refusal_in_the_active_mode() {
    let tmp = Tmp::new();
    tmp.unfinished(&r(0), RunStatus::Running);
    tmp.unfinished(&r(1), RunStatus::Running);
    let query = active(wf(5));
    match faulty(&tmp, &query, Fault::At(1)) {
        Err(ListRunsError::Storage(StorageError::Inspect { path, .. })) => {
            assert_eq!(path, tmp.active());
        }
        other => panic!("{other:?}"),
    }
    match faulty(&tmp, &query, Fault::At(2)) {
        Err(ListRunsError::Storage(StorageError::ListFolder { path, .. })) => {
            assert_eq!(path, tmp.active());
        }
        other => panic!("{other:?}"),
    }
    let page = faulty(&tmp, &query, Fault::At(3)).unwrap();
    assert_eq!(refs(&page), [r(0)]);
    assert_eq!(page.answer.next, None);
    assert!(!page.cut);
    assert_eq!(unlisted_refs(&page), [r(1)]);
    let UnlistedRunError::Storage(error) = &page.unlisted[0].error else {
        panic!("{:?}", page.unlisted[0].error);
    };
    assert_eq!(inspect_path(error), tmp.runs());
}

/// Case 43: a data root in which nothing can be read gives a cut page, not an endless call.
#[test]
fn case_43_a_root_in_which_no_run_can_be_read_gives_a_cut_page() {
    let tmp = Tmp::new();
    tmp.finished(0, 59);
    let page = faulty(&tmp, &wf(10), Fault::From(5)).unwrap();
    assert_eq!(refs(&page), []);
    assert!(page.cut);
    assert_eq!(page.answer.next, Some(r(17)));
    assert_eq!(unlisted_refs(&page), r_down(59, 17));
    assert_eq!(page.unlisted.len(), 43);
    for entry in &page.unlisted {
        let UnlistedRunError::Storage(error) = &entry.error else {
            panic!("{:?}", entry.error);
        };
        assert_eq!(inspect_path(error), tmp.run(&entry.run));
    }
}

/// HE7, and the note of the acceptance test author: the start times of the two documents
/// and the time in the run id are not compared. A store that compares them fails here.
#[test]
fn he7_the_times_of_the_two_documents_and_of_the_run_id_are_not_compared() {
    let tmp = Tmp::new();
    // The state says three minutes after the time of the run id, the context five.
    let mut running = state(&r(0), RunStatus::Running);
    running.started_at = t0_plus(3);
    let mut its_context = context(&r(0));
    its_context.started_at = t0_plus(5);
    assert_ne!(running.started_at, its_context.started_at);
    assert_ne!(running.started_at, r(0).run_id.start());
    assert_ne!(its_context.started_at, r(0).run_id.start());
    write(&tmp.run(&r(0)), &running.to_json().unwrap());
    write(&tmp.context(&r(0)), &its_context.to_json().unwrap());
    tmp.hand_marker(&r(0));

    let expected = RunSummary::new(&running, &its_context);
    assert_eq!(expected.started_at, t0_plus(3));
    for query in [
        wf(5),
        active(wf(5)),
        sp(&["team"], 5),
        active(sp(&["team"], 5)),
    ] {
        let (page, _) = counted(&tmp, &query);
        assert_eq!(
            page.answer.runs,
            std::slice::from_ref(&expected),
            "{query:?}"
        );
        assert_eq!(page.answer.next, None);
        assert!(clean(&page), "{query:?}: {page:?}");
    }
}

/// HE7: the first reason found is the one reported, and a document names its kind.
#[test]
fn a_damaged_document_is_reported_with_its_path_and_the_kind_of_the_document() {
    let tmp = Tmp::new();
    tmp.finished(0, 1);
    write(&tmp.context(&r(1)), b"");
    write(&tmp.run(&r(0)), b"{");
    write(&tmp.context(&r(0)), b"");
    let (page, _) = counted(&tmp, &wf(5));
    assert_eq!(refs(&page), []);
    assert_eq!(unlisted_refs(&page), [r(1), r(0)]);
    match &page.unlisted[0].error {
        UnlistedRunError::Document {
            path,
            source: ReadError::Invalid { kind, .. },
        } => {
            assert_eq!(*path, tmp.context(&r(1)));
            assert_eq!(*kind, "run context");
        }
        other => panic!("{other:?}"),
    }
    match &page.unlisted[1].error {
        UnlistedRunError::Document {
            path,
            source: ReadError::Invalid { kind, .. },
        } => {
            assert_eq!(*path, tmp.run(&r(0)));
            assert_eq!(*kind, "run state");
        }
        other => panic!("{other:?}"),
    }
}

// ---- Foreign entries ------------------------------------------------------------------

/// Case 53: a name that is not UTF-8 is foreign unless its first byte is a dot, and what is
/// not text in it is written as U+FFFD.
///
/// The file system of macOS refuses such a name. The test then writes directly to standard
/// error, which a passing test does not hide, that it gave no verdict, and ends. On Linux
/// the file system takes such a name: a refusal there fails the test, so a green check on
/// Linux is a verdict.
#[test]
fn case_53_a_name_that_is_not_utf_8_is_foreign_unless_it_starts_with_a_dot() {
    let tmp = Tmp::new();
    tmp.finished(0, 0);
    let plain = Path::new(&tmp.wf()).join(OsStr::from_bytes(b"\xFFx"));
    let dotted = Path::new(&tmp.wf()).join(OsStr::from_bytes(b".\xFF"));
    for path in [&plain, &dotted] {
        if let Err(error) = fs::write(path, b"") {
            let system = pero_platform::Platform::current();
            if system == pero_platform::Platform::Linux {
                panic!(
                    "case 53 cannot run: the file system refuses a name that is not UTF-8 \
                     on {system:?}, where the case has to give its verdict: {error}"
                );
            }
            writeln!(
                std::io::stderr(),
                "case 53 DID NOT RUN and gives no verdict: the file system of this system \
                 ({system:?}) refuses a name that is not UTF-8: {error}"
            )
            .unwrap();
            return;
        }
    }
    eprintln!("case 53 ran: the file system took the two names");
    for query in [wf(5), sp(&["team"], 5)] {
        let (page, _) = counted(&tmp, &query);
        assert_eq!(refs(&page), [r(0)]);
        assert!(page.unlisted.is_empty());
        assert_eq!(
            page.foreign,
            ForeignEntries {
                count: 1,
                first: Some(format!("{}/\u{FFFD}x", tmp.wf())),
            }
        );
    }
    // The same for a workflow folder and for a marker with such a name.
    let team = format!("{}/team", tmp.runs());
    fs::create_dir(Path::new(&team).join(OsStr::from_bytes(b"w\xFF"))).unwrap();
    fs::create_dir(Path::new(&team).join(OsStr::from_bytes(b".\xFFw"))).unwrap();
    let (page, _) = counted(&tmp, &sp(&["team"], 5));
    assert_eq!(refs(&page), [r(0)]);
    assert_eq!(
        page.foreign,
        ForeignEntries {
            count: 2,
            first: Some(format!("{}/portal-export/\u{FFFD}x", team)),
        }
    );
    fs::create_dir_all(tmp.active()).unwrap();
    fs::write(
        Path::new(&tmp.active()).join(OsStr::from_bytes(b"\xFF.json")),
        b"",
    )
    .unwrap();
    fs::write(
        Path::new(&tmp.active()).join(OsStr::from_bytes(b".\xFF.json")),
        b"",
    )
    .unwrap();
    let (page, _) = counted(&tmp, &active(wf(5)));
    assert_eq!(refs(&page), []);
    assert_eq!(
        page.foreign,
        ForeignEntries {
            count: 1,
            first: Some(format!("{}/\u{FFFD}.json", tmp.active())),
        }
    );
}

/// The half of case 53 that needs no file: how the helper of the folder listing writes a
/// name that is not UTF-8, and that the dot of its first byte survives.
#[test]
fn a_name_that_is_not_utf_8_is_written_with_the_replacement_character() {
    assert_eq!(OsStr::from_bytes(b"\xFFx").to_string_lossy(), "\u{FFFD}x");
    let dotted = OsStr::from_bytes(b".\xFF").to_string_lossy().into_owned();
    assert_eq!(dotted, ".\u{FFFD}");
    assert!(layout::is_hidden(&dotted));
    assert!(!layout::is_hidden("\u{FFFD}x"));
    // Such a name is the name of nothing that the layout has.
    assert_eq!(layout::run_of_folder_name("\u{FFFD}x"), None);
    assert_eq!(layout::workflow_of_folder_name("w\u{FFFD}"), None);
    assert_eq!(layout::run_of_marker_name("\u{FFFD}.json"), None);
}

/// HF1 and case 54: the count stops at its bound, and `first` is the least path whatever
/// the order in which the entries are met.
#[test]
fn the_count_of_foreign_entries_stops_at_its_bound_and_first_is_the_least_path() {
    let mut foreign = Foreign::default();
    assert_eq!(foreign.0, ForeignEntries::default());
    foreign.add("/d/runs/team", "m");
    foreign.add("/d/runs/team", "b");
    foreign.add("/d/runs/team", "z");
    foreign.add_path("/d/runs/team/c".to_owned());
    assert_eq!(foreign.0.count, 4);
    assert_eq!(foreign.0.first.as_deref(), Some("/d/runs/team/b"));

    foreign.0.count = u32::MAX - 1;
    foreign.add("/d/runs/team", "a");
    assert_eq!(foreign.0.count, u32::MAX);
    foreign.add("/d/runs/team", "y");
    assert_eq!(foreign.0.count, u32::MAX);
    assert_eq!(foreign.0.first.as_deref(), Some("/d/runs/team/a"));
}

// ---- Other writers --------------------------------------------------------------------

/// Case 63 (a): a candidate of the history that is gone when it is examined is passed over.
#[test]
fn case_63_a_run_folder_that_is_gone_at_the_examination_is_passed_over() {
    let tmp = Tmp::new();
    tmp.finished(0, 3);
    let store = tmp.store();
    let query = wf(2);
    let found = pass(&store.io, &store.layout, &query).unwrap();
    assert_eq!(found.candidates, r_down(3, 0));
    fs::remove_dir_all(tmp.dir(&r(3))).unwrap();
    fs::remove_dir_all(tmp.dir(&r(1))).unwrap();

    store.io.set_fault(None);
    let page = store.examine(&query, found);
    assert_eq!(refs(&page), [r(2), r(0)]);
    assert_eq!(page.answer.next, None);
    assert!(clean(&page), "{page:?}");
    // 2 looks for each run that is gone, 2 looks and 2 reads for each of the others.
    assert_eq!(store.io.calls(), 12);
}

/// Case 63 (b): in the active mode the marker is still there, so the run is reported.
#[test]
fn case_63_a_run_of_a_marker_that_is_gone_at_the_examination_is_unlisted() {
    let tmp = Tmp::new();
    for n in 0..=2 {
        tmp.unfinished(&r(n), RunStatus::Running);
    }
    let store = tmp.store();
    let query = active(wf(5));
    let found = pass(&store.io, &store.layout, &query).unwrap();
    assert_eq!(found.candidates, r_down(2, 0));
    fs::remove_dir_all(tmp.dir(&r(1))).unwrap();

    let page = store.examine(&query, found);
    assert_eq!(refs(&page), [r(2), r(0)]);
    assert_eq!(page.answer.next, None);
    assert!(!page.cut);
    assert_eq!(unlisted_refs(&page), [r(1)]);
    match &page.unlisted[0].error {
        UnlistedRunError::NoRunState { path } => assert_eq!(*path, tmp.run(&r(1))),
        other => panic!("{other:?}"),
    }
}

/// HE2: a run state that goes between the look and the read is nothing there. In the
/// history the folder decides then; in the active mode the run is reported.
#[test]
fn a_document_that_is_gone_at_the_read_is_taken_as_nothing_there() {
    // The look sees a file, and the action of the test removes it directly before the read,
    // as a second process would: the read is made and finds nothing.
    let tmp = Tmp::new();
    tmp.finished(0, 1);
    let store = tmp.store();
    let gone = tmp.run(&r(1));
    store.io.before(2, move || fs::remove_file(gone).unwrap());
    let read = store.listed_document(&tmp.run(&r(1)), |_: &RunState| true);
    assert!(matches!(read, Ok(None)), "{read:?}");
    assert_eq!(store.io.calls(), 2, "the look and the read");

    // What the history makes of a run whose run state went in that moment: reported while
    // its folder is there, passed over when the folder is gone too.
    let gone = tmp.run(&r(0));
    store.io.before(2, move || fs::remove_file(gone).unwrap());
    assert!(matches!(
        store.examine_history(&r(0)),
        Err(UnlistedRunError::NoRunState { path }) if path == tmp.run(&r(0))
    ));
    assert_eq!(
        store.io.calls(),
        3,
        "the look, the read and the look at the folder"
    );
    fs::remove_dir_all(tmp.dir(&r(0))).unwrap();
    assert!(matches!(store.examine_history(&r(0)), Ok(None)));
}

/// Case 64: a run of the same daemon that finishes between the pass and the examination is
/// passed over in the active mode.
#[test]
fn case_64_a_run_that_finishes_between_the_pass_and_the_examination_is_passed_over() {
    let tmp = Tmp::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Running);
    made(&store, &r(1), RunStatus::Running);
    let query = active(wf(5));
    let found = pass(&store.io, &store.layout, &query).unwrap();
    assert_eq!(found.candidates, [r(1), r(0)]);
    ready(store.write_run_state(&state(&r(1), RunStatus::Success))).unwrap();

    let page = store.examine(&query, found);
    assert_eq!(refs(&page), [r(0)]);
    assert_eq!(page.answer.next, None);
    assert!(clean(&page), "{page:?}");
}

// ---- Cost -----------------------------------------------------------------------------

/// Case 66: the cost of a page of one workflow is `4 + 4 × (L + 1)`.
#[test]
fn case_66_a_page_of_one_workflow_costs_four_operations_and_four_for_each_run() {
    let tmp = Tmp::new();
    tmp.finished(0, 59);
    assert_eq!(counted(&tmp, &wf(10)).1, 48);
    assert_eq!(counted(&tmp, &after(wf(10), &r(59))).1, 48);
    assert_eq!(counted(&tmp, &wf(50)).1, 208);
    assert_eq!(counted(&tmp, &after(wf(50), &r(59))).1, 208);
}

/// Case 67: the count does not grow with the history.
#[test]
fn case_67_the_cost_of_a_page_does_not_grow_with_the_history() {
    let tmp = Tmp::new();
    tmp.finished(0, 4);
    let (page, calls) = counted(&tmp, &wf(50));
    assert_eq!(refs(&page), r_down(4, 0));
    assert_eq!(calls, 24);

    tmp.finished(5, 299);
    assert_eq!(counted(&tmp, &wf(10)).1, 48);
    assert_eq!(counted(&tmp, &wf(50)).1, 208);

    tmp.finished(300, 599);
    let (page, calls) = counted(&tmp, &wf(500));
    assert_eq!(page.answer.runs.len(), 500);
    assert_eq!(page.answer.next, Some(r(100)));
    assert!(clean(&page));
    assert_eq!(calls, 2008);
}

/// Case 68: a set of spaces lists every folder of the scope once.
#[test]
fn case_68_a_page_of_a_set_of_spaces_lists_every_folder_once() {
    let tmp = Tmp::new();
    tmp.finished(0, 59);
    for n in 100..=106 {
        tmp.hand(&rr("team", "billing", n), RunStatus::Success);
    }
    tmp.hand(&rr("sandbox", "adhoc", 200), RunStatus::Success);
    let (page, calls) = counted(&tmp, &sp(&["team", "sandbox", "other"], 3));
    assert_eq!(
        refs(&page),
        [
            rr("sandbox", "adhoc", 200),
            rr("team", "billing", 106),
            rr("team", "billing", 105)
        ]
    );
    assert_eq!(page.answer.next, Some(rr("team", "billing", 105)));
    assert!(clean(&page));
    // 4 looks and 5 listings for the folders, 16 for the four runs.
    assert_eq!(calls, 25);
}

/// Case 69: the cost of the active mode is the runs that are not finished.
#[test]
fn case_69_the_cost_of_the_active_mode_does_not_depend_on_the_history() {
    let tmp = Tmp::new();
    tmp.mixed();
    let (page, calls) = counted(&tmp, &active(wf(50)));
    assert_eq!(refs(&page), [r(5), r(3), r(1)]);
    assert_eq!(calls, 20);
    let (page, calls) = counted(&tmp, &active(sp(&["team", "sandbox"], 50)));
    assert_eq!(page.answer.runs.len(), 5);
    assert!(clean(&page));
    // 2 for `active`, 1 + 2 spaces + 3 workflows on the way, 5 for each of the 5 runs.
    assert_eq!(calls, 33);

    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Success);
    tmp.unfinished(&r(1), RunStatus::Running);
    tmp.unfinished(&r(5), RunStatus::Queued);
    let (page, calls) = counted(&tmp, &active(wf(50)));
    assert_eq!(refs(&page), [r(5), r(1)]);
    assert_eq!(calls, 15);
    // Whatever the history holds.
    tmp.finished(10, 80);
    assert_eq!(counted(&tmp, &active(wf(50))).1, 15);
}

/// Case 70: where nothing is, one look is all, and the empty set makes no operation.
#[test]
fn case_70_a_scope_without_folders_costs_the_looks_that_find_nothing() {
    let tmp = Tmp::new();
    for (query, expected) in [
        (wf(5), 1),
        (sp(&[], 5), 0),
        (active(sp(&[], 5)), 0),
        (sp(&["team", "sandbox"], 5), 1),
        (active(wf(5)), 1),
    ] {
        let (page, calls) = counted(&tmp, &query);
        assert!(clean(&page) && page.answer.runs.is_empty() && page.answer.next.is_none());
        assert_eq!(calls, expected, "{query:?}");
    }
    fs::create_dir_all(tmp.runs()).unwrap();
    assert_eq!(counted(&tmp, &wf(5)).1, 2);
    fs::create_dir_all(format!("{}/team", tmp.runs())).unwrap();
    assert_eq!(counted(&tmp, &wf(5)).1, 3);
}

/// Case 71: a leftover folder costs two looks, and the marker of a finished run costs no
/// read of a context.
#[test]
fn case_71_what_is_not_listed_costs_no_more_than_the_looks_that_show_it() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Success);
    tmp.hand_marker(&r(0));
    fs::create_dir_all(tmp.dir(&r(1))).unwrap();

    let (page, calls) = counted(&tmp, &wf(5));
    assert_eq!(refs(&page), [r(0)]);
    assert_eq!(unlisted_refs(&page), [r(1)]);
    // 4 for the folders, 2 looks for r(1), 4 for r(0).
    assert_eq!(calls, 10);

    let (page, calls) = counted(&tmp, &active(wf(5)));
    assert_eq!(refs(&page), []);
    assert!(clean(&page), "{page:?}");
    // 2 for `active`, 3 looks on the way, and for r(0) a look at its folder and a look and
    // a read of its state.
    assert_eq!(calls, 8);
}

/// Case 72: nothing beyond the page and its look-ahead is opened.
#[test]
fn case_72_nothing_beyond_the_page_and_its_look_ahead_is_opened() {
    let tmp = Tmp::new();
    tmp.finished(0, 59);
    for n in 0..=39 {
        write(&tmp.run(&r(n)), b"");
    }
    let (page, calls) = counted(&tmp, &wf(10));
    assert_eq!(refs(&page), r_down(59, 50));
    assert_eq!(page.answer.next, Some(r(50)));
    assert!(clean(&page), "{page:?}");
    assert_eq!(calls, 48);
}

/// HG5, with the count: a call that reports changes nothing below the data root.
#[test]
fn a_listing_writes_nothing() {
    let tmp = Tmp::new();
    tmp.mixed();
    fs::create_dir_all(tmp.dir(&r(9))).unwrap();
    tmp.hand_marker(&r(8));
    write(&format!("{}/notes.txt", tmp.wf()), b"x");
    let before = tmp.tree();
    for query in [wf(2), sp(&["team", "sandbox"], 50), active(wf(50))] {
        counted(&tmp, &query);
    }
    assert_eq!(tmp.tree(), before);
}

// ---- The selection --------------------------------------------------------------------

/// Case 73: the selection holds the first addresses of the order and never more than its
/// size, and an address it is offered twice is held once.
#[test]
fn case_73_the_selection_keeps_the_first_of_the_order_in_bounded_memory() {
    const SIZE: usize = 35;
    let offer = |selection: &mut Selection, run: &RunRef| {
        selection.offer(run);
        assert!(selection.held.len() <= SIZE);
        // The room it was made with is never outgrown: one address beyond its size.
        assert_eq!(selection.held.capacity(), capacity_of(SIZE));
    };
    fn capacity_of(size: usize) -> usize {
        Selection::new(size).held.capacity()
    }
    assert!(capacity_of(SIZE) > SIZE);

    // 10 000 addresses in an order that is not the list order: 7 919 is a prime that does
    // not divide 10 000, so the multiples visit every number once.
    let mut selection = Selection::new(SIZE);
    let mut seen = BTreeSet::new();
    for step in 0..10_000u64 {
        let n = (step * 7_919) % 10_000;
        assert!(seen.insert(n));
        offer(&mut selection, &r(n));
    }
    assert_eq!(selection.held, r_down(9_999, 9_965));
    assert!(selection.more);

    // Exactly as many as its size.
    let mut selection = Selection::new(SIZE);
    for step in 0..35u64 {
        offer(&mut selection, &r((step * 11) % 35));
    }
    assert_eq!(selection.held, r_down(34, 0));
    assert!(!selection.more);

    // The same 35, and each of them a second time, at every moment of the filling.
    for again in 0..35u64 {
        let mut selection = Selection::new(SIZE);
        for step in 0..35u64 {
            offer(&mut selection, &r((step * 11) % 35));
            if step == again {
                offer(&mut selection, &r((step * 11) % 35));
            }
        }
        offer(&mut selection, &r(again));
        assert_eq!(selection.held, r_down(34, 0), "{again}");
        assert!(!selection.more, "{again}");
    }

    // The order is the one of the list over spaces and workflows too.
    let mut selection = Selection::new(2);
    for run in [
        rr("b", "w", 1),
        rr("a", "w", 1),
        rr("a", "v", 1),
        rr("z", "z", 0),
    ] {
        selection.offer(&run);
    }
    assert_eq!(selection.held, [rr("a", "v", 1), rr("a", "w", 1)]);
    assert!(selection.more);
}

/// HS1 and the window of HO3.
#[test]
fn the_limit_is_clamped_and_the_window_is_the_page_one_run_and_the_slack() {
    for (limit, effective, examined) in [
        (0, 1, 34),
        (1, 1, 34),
        (2, 2, 35),
        (10, 10, 43),
        (500, 500, 533),
        (501, 500, 533),
        (u32::MAX, 500, 533),
    ] {
        assert_eq!(effective_limit(&wf(limit)), effective);
        assert_eq!(window(&wf(limit)), examined);
    }
}

// ---- The folders ----------------------------------------------------------------------

/// The helper of the folder listing tells a path at which nothing is from an empty folder,
/// hands every entry on with its own kind, and counts as one call.
#[test]
fn the_folder_listing_tells_nothing_there_from_an_empty_folder() {
    let tmp = Tmp::new();
    let store = tmp.store();
    store.io.set_fault(None);
    let mut entries = BTreeMap::new();
    let found = store
        .io
        .each_entry(&tmp.root, |name, kind| {
            entries.insert(name.to_owned(), kind);
        })
        .unwrap();
    assert!(!found);
    assert!(entries.is_empty());

    fs::create_dir_all(&tmp.root).unwrap();
    let found = store
        .io
        .each_entry(&tmp.root, |_, _| panic!("an entry"))
        .unwrap();
    assert!(found);

    fs::create_dir(format!("{}/folder", tmp.root)).unwrap();
    fs::write(format!("{}/file", tmp.root), b"").unwrap();
    std::os::unix::fs::symlink(format!("{}/folder", tmp.root), format!("{}/link", tmp.root))
        .unwrap();
    let found = store
        .io
        .each_entry(&tmp.root, |name, kind| {
            entries.insert(name.to_owned(), kind);
        })
        .unwrap();
    assert!(found);
    assert_eq!(
        entries,
        BTreeMap::from([
            ("file".to_owned(), Kind::File),
            ("folder".to_owned(), Kind::Folder),
            ("link".to_owned(), Kind::Other),
        ])
    );
    assert_eq!(store.io.calls(), 3);

    store.io.set_fault(Some(Fault::At(1)));
    match store.io.each_entry(&tmp.root, |_, _| panic!("an entry")) {
        Err(StorageError::ListFolder { path, .. }) => assert_eq!(path, tmp.root),
        other => panic!("{other:?}"),
    }
}

/// HD7: a folder that is gone when it is listed, after the look found it, gives no entries
/// and is no error. The pass is given a folder that does not exist where the look, which is
/// staged by the order of the calls, would have found one.
#[test]
fn a_workflow_folder_that_is_gone_when_it_is_listed_gives_no_runs() {
    let tmp = Tmp::new();
    fs::create_dir_all(format!("{}/team", tmp.runs())).unwrap();
    let store = tmp.store();
    let query = wf(5);
    let mut pass = Pass {
        io: &store.io,
        layout: &store.layout,
        after: None,
        selection: Selection::new(window(&query)),
        foreign: Foreign::default(),
    };
    pass.workflow(&"team".parse().unwrap(), &"portal-export".parse().unwrap())
        .unwrap();
    assert!(pass.selection.held.is_empty());
    assert!(!pass.selection.more);
    assert_eq!(pass.foreign.0, ForeignEntries::default());
}

// ---- The thread -----------------------------------------------------------------------

/// HT1 and HT2: on a runtime the pass has file operations of its own, and the documents are
/// read through the ones of the store, on the calling thread.
#[tokio::test(flavor = "local")]
async fn on_a_runtime_the_switch_of_the_store_reaches_the_examination_alone() {
    let tmp = Tmp::new();
    tmp.finished(0, 59);
    let store = tmp.store();

    store.io.set_fault(None);
    let page = store.list_runs(&wf(10)).await.unwrap();
    assert_eq!(refs(&page), r_down(59, 50));
    assert_eq!(page.answer.next, Some(r(50)));
    // The 4 operations of the pass are not counted here: 4 for each of the 11 runs.
    assert_eq!(store.io.calls(), 44);

    // Every operation of the store fails: the pass still finds its 43 candidates.
    store.io.set_fault(Some(Fault::From(1)));
    let page = store.list_runs(&wf(10)).await.unwrap();
    assert_eq!(refs(&page), []);
    assert!(page.cut);
    assert_eq!(page.answer.next, Some(r(17)));
    assert_eq!(unlisted_refs(&page), r_down(59, 17));
    assert_eq!(store.io.calls(), 43);
}

/// HT1: the empty set of spaces starts no task and touches nothing, on a runtime too.
#[tokio::test(flavor = "local")]
async fn on_a_runtime_the_empty_set_is_ready_at_once() {
    let tmp = Tmp::new();
    fs::create_dir_all(Path::new(&tmp.root).parent().unwrap()).unwrap();
    fs::write(&tmp.root, b"a plain file").unwrap();
    let store = tmp.store();
    for query in [sp(&[], 5), active(sp(&[], 5))] {
        let page = ready(store.list_runs(&query)).unwrap();
        assert!(clean(&page) && page.answer.runs.is_empty() && page.answer.next.is_none());
    }
}

/// HT6: the page does not depend on whether the call was made on a runtime.
#[test]
fn the_page_is_the_same_on_a_runtime_and_outside_one() {
    let tmp = Tmp::new();
    tmp.mixed();
    fs::create_dir_all(tmp.dir(&r(9))).unwrap();
    tmp.hand_marker(&r(8));
    write(&format!("{}/notes.txt", tmp.wf()), b"x");
    write(&format!("{}/notes.txt", tmp.active()), b"x");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build_local(Default::default())
        .unwrap();
    for query in [
        wf(2),
        after(wf(2), &r(4)),
        sp(&["team", "sandbox"], 50),
        active(wf(50)),
        active(sp(&["team", "sandbox"], 1)),
    ] {
        let outside = ready(tmp.store().list_runs(&query)).unwrap();
        let store = tmp.store();
        let inside = runtime.block_on(store.list_runs(&query)).unwrap();
        // The reasons hold causes that cannot be compared; their texts can.
        assert_eq!(format!("{inside:?}"), format!("{outside:?}"), "{query:?}");
    }
}

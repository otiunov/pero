//! Unit tests of the places of the commands without a run: what cannot be staged from
//! outside one call. They use the failure switch of the file operations, its count of calls
//! and its action, which belong to one store value.
//!
//! The rules of section 6 of the specification hold for every test here (RT1 to RT6). A
//! store is built only over `<the test's own TempDir>/data`: [`Tmp::store`] checks the place
//! of the data root before it builds one. No path comes from an argument, an environment
//! variable or the working directory. A link that leads beside the data root leads into
//! [`Out`], a second `TempDir` of the same test, whose picture is compared afterwards. No
//! test sends a signal, starts a process, sleeps or reads a clock. Where a case says that
//! something is removed by hand, the test moves it to a path of its own temporary folder
//! outside the data root: the test itself removes nothing, and for the product the entry is
//! gone all the same.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::future::Future;
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::state::Exit;
use pero_contracts::step_log::{LogStream, encode_line};
use pero_contracts::{Duration, Timestamp};
use tempfile::TempDir;

use crate::error::StorageError;

use super::super::io::Fault;
use super::*;

/// What one entry is, taken without following a link.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seen {
    Folder { mode: u32 },
    File { mode: u32, bytes: Vec<u8> },
    Link { target: String },
    Other,
}

/// Every path below a folder, relative to it, with what is there. The folder itself has
/// the empty path. Nothing at the path gives the empty picture.
type Picture = BTreeMap<String, Seen>;

fn picture(top: &str) -> Picture {
    fn walk(path: &Path, name: String, into: &mut Picture) {
        let Ok(found) = fs::symlink_metadata(path) else {
            return;
        };
        let mode = found.permissions().mode() & 0o7777;
        let kind = found.file_type();
        if kind.is_dir() {
            into.insert(name.clone(), Seen::Folder { mode });
            for entry in fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                let below = format!("{name}/{}", entry.file_name().to_string_lossy());
                walk(&entry.path(), below, into);
            }
        } else if kind.is_file() {
            let bytes = fs::read(path).unwrap();
            into.insert(name, Seen::File { mode, bytes });
        } else if kind.is_symlink() {
            let target = fs::read_link(path).unwrap().to_string_lossy().into_owned();
            into.insert(name, Seen::Link { target });
        } else {
            into.insert(name, Seen::Other);
        }
    }
    let mut seen = Picture::new();
    walk(Path::new(top), String::new(), &mut seen);
    seen
}

/// A temporary folder with the data root `data` in it, which does not exist yet.
struct Tmp {
    guard: TempDir,
    /// The canonical path of the temporary folder.
    top: String,
    /// `ROOT`: `<top>/data`.
    root: String,
}

impl Tmp {
    fn new() -> Tmp {
        let guard = tempfile::tempdir().unwrap();
        let top = guard
            .path()
            .canonicalize()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let root = format!("{top}/data");
        Tmp { guard, top, root }
    }

    /// A store over `ROOT`, after the check of RT3: the data root lies directly in the
    /// temporary folder that this value holds.
    fn store(&self) -> FileStore {
        let parent = Path::new(&self.root).parent().unwrap();
        assert_eq!(
            parent.canonicalize().unwrap(),
            self.guard.path().canonicalize().unwrap(),
            "the data root of a test lies in its own temporary folder"
        );
        FileStore::new(self.root.as_str()).unwrap()
    }

    /// A path of the temporary folder outside the data root.
    fn aside(&self, name: &str) -> String {
        format!("{}/{name}", self.top)
    }

    fn commands(&self) -> String {
        format!("{}/commands", self.root)
    }

    fn dir(&self, command: &RunId) -> String {
        format!("{}/{command}", self.commands())
    }

    fn result(&self, command: &RunId) -> String {
        format!("{}/result.json", self.dir(command))
    }

    fn log(&self, command: &RunId) -> String {
        format!("{}/output.log", self.dir(command))
    }

    fn parked(&self, command: &RunId) -> String {
        format!("{}/.{command}.removed", self.commands())
    }

    /// `filled(c)`: by hand the place with the two files of the wrapper.
    fn filled(&self, command: &RunId) {
        write(&self.result(command), &res_bytes(command));
        write(&self.log(command), &log3());
    }

    /// `placed(c)`: the place made by the store, and by hand the two files.
    fn placed(&self, store: &FileStore, command: &RunId) {
        ready(store.create_command(command)).unwrap();
        self.filled(command);
    }

    /// The picture of the temporary folder: the data root and what a test moved aside.
    fn seen(&self) -> Picture {
        picture(&self.top)
    }

    /// The kind of what is at a path, without following a link, or `None` for nothing.
    fn look(&self, path: &str) -> Option<Seen> {
        picture(path).remove("")
    }
}

/// `OUT`: a second temporary folder of the same test, beside the data root.
struct Out {
    _guard: TempDir,
    path: String,
}

impl Out {
    /// `OUT` with `OUT/place`, a folder with the two files of `filled` for the command.
    fn with_place(command: &RunId) -> Out {
        let guard = tempfile::tempdir().unwrap();
        let path = guard
            .path()
            .canonicalize()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        write(&format!("{path}/place/result.json"), &res_bytes(command));
        write(&format!("{path}/place/output.log"), &log3());
        Out {
            _guard: guard,
            path,
        }
    }

    fn place(&self) -> String {
        format!("{}/place", self.path)
    }

    fn seen(&self) -> Picture {
        picture(&self.path)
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

/// What moves an entry to another path, as an action of a test: for the product the entry
/// is gone.
fn mover(from: String, to: String) -> impl FnOnce() + 'static {
    move || fs::rename(&from, &to).unwrap()
}

/// What moves an entry aside and puts a link to `target` at its name.
fn swapper(entry: String, aside: String, target: String) -> impl FnOnce() + 'static {
    move || {
        fs::rename(&entry, &aside).unwrap();
        symlink(&target, &entry).unwrap();
    }
}

fn t0() -> Timestamp {
    "2026-12-10T03:00:00Z".parse().unwrap()
}

fn plus(at: Timestamp, secs: u64) -> Timestamp {
    at.checked_add(Duration::from_secs(secs)).unwrap()
}

/// `c(n)` of the test cases.
fn c(n: u64) -> RunId {
    RunId::new(plus(t0(), 60 * n), 0)
}

/// `res(c)` of the test cases.
fn res(command: &RunId) -> StepResult {
    StepResult {
        format: StepResult::FORMAT,
        run_id: command.clone(),
        step: "fetch".parse().unwrap(),
        attempt: 1,
        started_at: t0(),
        ended_at: plus(t0(), 2),
        exit: Exit::Exited { code: 0 },
        stop: None,
        log_stop: None,
    }
}

fn res_bytes(command: &RunId) -> Vec<u8> {
    res(command).to_json().unwrap()
}

/// `LOG3` of the test cases.
fn log3() -> Vec<u8> {
    let mut out = b"pero-log 1\n".to_vec();
    for text in ["one", "two", "three"] {
        encode_line(&mut out, t0(), LogStream::Out, false, text).unwrap();
    }
    out
}

/// What an error is, as the name of the file operation that failed or of the variant, and
/// the path it names.
fn told(error: &CommandError) -> (&'static str, String) {
    fn storage(error: &StorageError) -> (&'static str, String) {
        match error {
            StorageError::CreateFolder { path, .. } => ("create", path.clone()),
            StorageError::ListFolder { path, .. } => ("list", path.clone()),
            StorageError::Inspect { path, .. } => ("look", path.clone()),
            StorageError::Read { path, .. } => ("read", path.clone()),
            StorageError::Write { path, .. } => ("write", path.clone()),
            StorageError::Remove { path, .. } => ("remove file", path.clone()),
        }
    }
    match error {
        CommandError::NotOwned { command } => ("not owned", command.to_string()),
        CommandError::IdTaken { path, .. } => ("id taken", path.clone()),
        CommandError::NotAFolder { path } => ("not a folder", path.clone()),
        CommandError::NotAFile { path } => ("not a file", path.clone()),
        CommandError::Document { path, .. } => ("document", path.clone()),
        CommandError::Misplaced { path, .. } => ("misplaced", path.clone()),
        CommandError::Park { from, .. } => ("park", from.clone()),
        CommandError::RemoveFolder { path, .. } => ("remove tree", path.clone()),
        CommandError::Log(ReadLogError::Storage(error)) => {
            let (operation, path) = storage(error);
            match operation {
                "look" => ("log: look", path),
                _ => ("log: storage", path),
            }
        }
        CommandError::Log(error) => ("log", error.to_string()),
        CommandError::Storage(error) => storage(error),
    }
}

fn not_owned(command: &RunId) -> (&'static str, String) {
    ("not owned", command.to_string())
}

/// The four counters of a sweep, and what its first failure is.
fn counted(sweep: &CommandSweep) -> (u32, u32, u32, u32, Option<(&'static str, String)>) {
    (
        sweep.removed,
        sweep.in_use,
        sweep.foreign,
        sweep.failed,
        sweep.first_failure.as_ref().map(told),
    )
}

/// Case 13 (a): with `commands` there, a creation is two operations, and a failure of
/// either leaves the id free.
#[test]
fn case_13_a_a_creation_beside_commands_is_a_look_and_one_creation() {
    let start = || {
        let tmp = Tmp::new();
        fs::create_dir_all(tmp.commands()).unwrap();
        let store = tmp.store();
        (tmp, store)
    };
    let (tmp, store) = start();
    store.io.set_fault(None);
    let files = ready(store.create_command(&c(0))).unwrap();
    assert_eq!(store.io.calls(), 2);
    assert_eq!(files.dir, tmp.dir(&c(0)));
    assert_eq!(files.result_file, tmp.result(&c(0)));
    assert_eq!(files.log_file, tmp.log(&c(0)));

    for (n, expected) in [(1, ("look", "commands")), (2, ("create", "place"))] {
        let (tmp, store) = start();
        let path = match expected.1 {
            "commands" => tmp.commands(),
            _ => tmp.dir(&c(0)),
        };
        let before = tmp.seen();
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.create_command(&c(0))).unwrap_err();
        assert_eq!(told(&error), (expected.0, path), "operation {n}");
        assert!(matches!(error, CommandError::Storage(_)), "operation {n}");
        store.io.set_fault(None);
        assert_eq!(tmp.seen(), before, "operation {n}");
        let error = ready(store.remove_command(&c(0))).unwrap_err();
        assert_eq!(told(&error), not_owned(&c(0)), "operation {n}");
    }
}

/// Case 13 (b): without a data root a creation is five operations, and what the operations
/// before a failure made stays.
#[test]
fn case_13_b_a_first_creation_is_five_operations_and_a_failure_keeps_what_was_made() {
    let tmp = Tmp::new();
    let store = tmp.store();
    store.io.set_fault(None);
    ready(store.create_command(&c(0))).unwrap();
    assert_eq!(store.io.calls(), 5);
    assert_eq!(
        tmp.look(&tmp.dir(&c(0))),
        Some(Seen::Folder { mode: 0o700 })
    );

    for n in 1..=5 {
        let tmp = Tmp::new();
        let store = tmp.store();
        let expected = match n {
            1 | 4 => ("look", tmp.commands()),
            2 => ("create", tmp.root.clone()),
            3 => ("create", tmp.commands()),
            _ => ("create", tmp.dir(&c(0))),
        };
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.create_command(&c(0))).unwrap_err();
        assert_eq!(told(&error), expected, "operation {n}");
        assert!(matches!(error, CommandError::Storage(_)), "operation {n}");
        store.io.set_fault(None);
        // What the earlier operations made stays, and nothing more was made.
        assert_eq!(tmp.look(&tmp.root).is_some(), n > 2, "operation {n}");
        assert_eq!(tmp.look(&tmp.commands()).is_some(), n > 3, "operation {n}");
        assert_eq!(tmp.look(&tmp.dir(&c(0))), None, "operation {n}");
        assert!(!store.owns_command(&c(0)), "operation {n}");
        let error = ready(store.command_result(&c(0))).unwrap_err();
        assert_eq!(told(&error), not_owned(&c(0)), "operation {n}");
    }
}

/// Case 13 (c) and (d): what another process puts at `commands` between the first look and
/// the creation is taken as what the second look shows.
#[test]
fn case_13_c_d_commands_that_appears_between_the_look_and_the_creation() {
    // (c) A folder: the answer that the name exists is no failure.
    let tmp = Tmp::new();
    let store = tmp.store();
    let commands = tmp.commands();
    store
        .io
        .before(3, move || fs::create_dir(&commands).unwrap());
    ready(store.create_command(&c(0))).unwrap();
    assert!(matches!(
        tmp.look(&tmp.dir(&c(0))),
        Some(Seen::Folder { .. })
    ));
    assert!(store.owns_command(&c(0)));

    // (d) The folder that the call made is replaced by a regular file before the second
    // look.
    let tmp = Tmp::new();
    let store = tmp.store();
    let (commands, aside) = (tmp.commands(), tmp.aside("moved"));
    store.io.before(4, move || {
        fs::rename(&commands, &aside).unwrap();
        fs::write(&commands, b"keep").unwrap();
    });
    let error = ready(store.create_command(&c(0))).unwrap_err();
    assert_eq!(told(&error), ("not a folder", tmp.commands()));
    assert!(!store.owns_command(&c(0)));
    assert!(matches!(tmp.look(&tmp.commands()), Some(Seen::File { .. })));
}

/// Case 34: the five operations of a removal, each failing in its turn, and the second call
/// after a failure of the tree removal.
#[test]
fn case_34_the_five_operations_of_a_removal_and_the_call_that_is_made_again() {
    let start = || {
        let tmp = Tmp::new();
        let store = tmp.store();
        tmp.placed(&store, &c(0));
        (tmp, store)
    };
    let (tmp, store) = start();
    store.io.set_fault(None);
    assert!(ready(store.remove_command(&c(0))).unwrap());
    assert_eq!(store.io.calls(), 5);
    assert_eq!(tmp.look(&tmp.dir(&c(0))), None);
    assert_eq!(tmp.look(&tmp.parked(&c(0))), None);

    // 1 to 3: the three looks. Nothing changes, and the place stays owned.
    for n in 1..=3 {
        let (tmp, store) = start();
        let before = tmp.seen();
        let expected = match n {
            1 => tmp.commands(),
            2 => tmp.parked(&c(0)),
            _ => tmp.dir(&c(0)),
        };
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.remove_command(&c(0))).unwrap_err();
        assert_eq!(told(&error), ("look", expected), "operation {n}");
        assert!(matches!(error, CommandError::Storage(_)), "operation {n}");
        store.io.set_fault(None);
        assert_eq!(tmp.seen(), before, "operation {n}");
        assert_eq!(
            ready(store.command_result(&c(0))).unwrap(),
            Some(res(&c(0))),
            "operation {n}"
        );
    }

    // 4: the rename. Nothing changes; the same call again removes the place.
    let (tmp, store) = start();
    let before = tmp.seen();
    store.io.set_fault(Some(Fault::At(4)));
    let error = ready(store.remove_command(&c(0))).unwrap_err();
    match &error {
        CommandError::Park { from, to, .. } => {
            assert_eq!(from, &tmp.dir(&c(0)));
            assert_eq!(to, &tmp.parked(&c(0)));
        }
        other => panic!("not a failed rename: {other:?}"),
    }
    store.io.set_fault(None);
    assert_eq!(tmp.seen(), before);
    assert!(store.owns_command(&c(0)));
    assert!(ready(store.remove_command(&c(0))).unwrap());
    assert_eq!(tmp.look(&tmp.dir(&c(0))), None);

    // 5: the tree removal. The place is parked and still owned; the same call again is
    // four operations and removes the parked folder.
    let (tmp, store) = start();
    store.io.set_fault(Some(Fault::At(5)));
    let error = ready(store.remove_command(&c(0))).unwrap_err();
    assert!(matches!(error, CommandError::RemoveFolder { .. }));
    assert_eq!(told(&error), ("remove tree", tmp.parked(&c(0))));
    assert_eq!(tmp.look(&tmp.dir(&c(0))), None);
    assert!(matches!(
        tmp.look(&tmp.parked(&c(0))),
        Some(Seen::Folder { .. })
    ));
    assert!(store.owns_command(&c(0)));
    store.io.set_fault(None);
    assert!(ready(store.remove_command(&c(0))).unwrap());
    assert_eq!(store.io.calls(), 4);
    assert_eq!(tmp.look(&tmp.parked(&c(0))), None);
    assert!(!store.owns_command(&c(0)));
    assert_eq!(
        told(&ready(store.remove_command(&c(0))).unwrap_err()),
        not_owned(&c(0))
    );

    // The four operations of that second call, by the failure of each: the look at
    // `commands`, the look at the parked name, the tree removal, the look at the place.
    for n in 1..=4 {
        let (tmp, store) = start();
        store.io.set_fault(Some(Fault::At(5)));
        ready(store.remove_command(&c(0))).unwrap_err();
        let expected = match n {
            1 => ("look", tmp.commands()),
            2 => ("look", tmp.parked(&c(0))),
            3 => ("remove tree", tmp.parked(&c(0))),
            _ => ("look", tmp.dir(&c(0))),
        };
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.remove_command(&c(0))).unwrap_err();
        assert_eq!(told(&error), expected, "operation {n} of the second call");
        assert!(store.owns_command(&c(0)), "operation {n}");
        // Whatever failed, one more call ends the removal (CD4).
        store.io.set_fault(None);
        ready(store.remove_command(&c(0))).unwrap();
        assert_eq!(tmp.look(&tmp.parked(&c(0))), None, "operation {n}");
        assert!(!store.owns_command(&c(0)), "operation {n}");
    }
}

/// Case 35: a link that takes the place of the place, or of the parked folder, between two
/// operations is moved and removed as a link.
#[test]
fn case_35_a_link_that_appears_inside_a_removal_goes_as_a_link() {
    // (a) Before the rename, at the name of the place.
    let tmp = Tmp::new();
    let out = Out::with_place(&c(0));
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    let outside = out.seen();
    store.io.before(
        4,
        swapper(tmp.dir(&c(0)), tmp.aside("place-aside"), out.place()),
    );
    assert!(ready(store.remove_command(&c(0))).unwrap());
    assert_eq!(tmp.look(&tmp.dir(&c(0))), None);
    assert_eq!(tmp.look(&tmp.parked(&c(0))), None);
    assert_eq!(out.seen(), outside);

    // (b) Before the tree removal, at the parked name.
    let tmp = Tmp::new();
    let out = Out::with_place(&c(0));
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    let outside = out.seen();
    store.io.before(
        5,
        swapper(tmp.parked(&c(0)), tmp.aside("parked-aside"), out.place()),
    );
    assert!(ready(store.remove_command(&c(0))).unwrap());
    assert_eq!(tmp.look(&tmp.dir(&c(0))), None);
    assert_eq!(tmp.look(&tmp.parked(&c(0))), None);
    assert_eq!(out.seen(), outside);
}

/// The start of case 43: three leftover places and one parked folder, by hand.
fn swept() -> (Tmp, FileStore) {
    let tmp = Tmp::new();
    for n in 0..3 {
        tmp.filled(&c(n));
    }
    write(&format!("{}/old.txt", tmp.parked(&c(3))), b"old");
    let store = tmp.store();
    (tmp, store)
}

/// Case 43 (a) to (e): the fifteen operations of a sweep and their order, and what a
/// failure of each does.
#[test]
fn case_43_the_operations_of_a_sweep_in_their_order_and_the_failures_it_goes_past() {
    // (a)
    let (tmp, store) = swept();
    store.io.set_fault(None);
    let sweep = ready(store.sweep_commands()).unwrap();
    assert_eq!(store.io.calls(), 15);
    assert_eq!(counted(&sweep), (4, 0, 0, 0, None));
    assert_eq!(fs::read_dir(tmp.commands()).unwrap().count(), 0);

    // (b) The look and the listing end the call.
    for (n, operation) in [(1, "look"), (2, "list")] {
        let (tmp, store) = swept();
        let before = tmp.seen();
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.sweep_commands()).unwrap_err();
        assert_eq!(told(&error), (operation, tmp.commands()), "operation {n}");
        assert!(matches!(error, CommandError::Storage(_)), "operation {n}");
        assert_eq!(tmp.seen(), before, "operation {n}");
    }

    // The order of the operations 3 to 15, by the failure of each: the tree removal of the
    // parked folder, then for each leftover place, in the order of the ids, the look at the
    // parked name, the look at the place, the rename and the tree removal.
    let order = |tmp: &Tmp| {
        let mut order = vec![("remove tree", tmp.parked(&c(3)))];
        for n in 0..3 {
            order.push(("look", tmp.parked(&c(n))));
            order.push(("look", tmp.dir(&c(n))));
            order.push(("park", tmp.dir(&c(n))));
            order.push(("remove tree", tmp.parked(&c(n))));
        }
        order
    };
    for index in 0..13 {
        let n = index + 3;
        let (tmp, store) = swept();
        let expected = order(&tmp).swap_remove(index);
        store.io.set_fault(Some(Fault::At(n)));
        let sweep = ready(store.sweep_commands()).unwrap();
        // Whichever operation fails, one of the four folders stays and three go.
        assert_eq!(
            counted(&sweep),
            (3, 0, 0, 1, Some(expected)),
            "operation {n}"
        );
    }

    // (c) The rename of the first place fails: the place stays, the sweep goes on.
    let (tmp, store) = swept();
    store.io.set_fault(Some(Fault::At(6)));
    let sweep = ready(store.sweep_commands()).unwrap();
    assert_eq!(
        counted(&sweep),
        (3, 0, 0, 1, Some(("park", tmp.dir(&c(0)))))
    );
    assert!(matches!(
        sweep.first_failure,
        Some(CommandError::Park { .. })
    ));
    assert!(matches!(
        tmp.look(&tmp.dir(&c(0))),
        Some(Seen::Folder { .. })
    ));
    assert_eq!(
        fs::read(tmp.result(&c(0))).unwrap(),
        res_bytes(&c(0)),
        "the place that could not be parked keeps its files"
    );
    for n in 1..3 {
        assert_eq!(tmp.look(&tmp.dir(&c(n))), None);
    }

    // (d) Everything after the listing fails: four failures, and the first is kept.
    let (tmp, store) = swept();
    let before = tmp.seen();
    store.io.set_fault(Some(Fault::From(3)));
    let sweep = ready(store.sweep_commands()).unwrap();
    assert_eq!(
        counted(&sweep),
        (0, 0, 0, 4, Some(("remove tree", tmp.parked(&c(3)))))
    );
    assert!(matches!(
        sweep.first_failure,
        Some(CommandError::RemoveFolder { .. })
    ));
    assert_eq!(tmp.seen(), before);

    // (e) A place that is gone when its turn comes is no failure and is not counted.
    let (tmp, store) = swept();
    store.io.before(4, mover(tmp.dir(&c(0)), tmp.aside("gone")));
    let sweep = ready(store.sweep_commands()).unwrap();
    assert_eq!(counted(&sweep), (3, 0, 0, 0, None));
    assert_eq!(fs::read_dir(tmp.commands()).unwrap().count(), 0);
}

/// Case 43 (f): a folder whose name is not UTF-8 is foreign and stays. On Linux the part
/// gives its verdict; where the file system refuses such a name it says so and gives none.
#[test]
fn case_43_f_a_folder_whose_name_is_not_utf_8_is_foreign_and_stays() {
    let (tmp, store) = swept();
    let odd = Path::new(&tmp.commands()).join(OsStr::from_bytes(b"\xFF"));
    if let Err(error) = fs::create_dir(&odd) {
        let system = pero_platform::Platform::current();
        if system == pero_platform::Platform::Linux {
            panic!(
                "case 43 (f) cannot run: the file system refuses a name that is not UTF-8 on \
                 {system:?}, where the case has to give its verdict: {error}"
            );
        }
        writeln!(
            std::io::stderr(),
            "case 43 (f) did not run and gives no verdict: the file system of this system \
             ({system:?}) refuses a name that is not UTF-8: {error}"
        )
        .unwrap();
        return;
    }
    let sweep = ready(store.sweep_commands()).unwrap();
    assert_eq!(counted(&sweep), (4, 0, 1, 0, None));
    assert!(fs::symlink_metadata(&odd).unwrap().is_dir());
    assert_eq!(fs::read_dir(tmp.commands()).unwrap().count(), 1);
}

/// Case 48: the ownership. An id that the value owns is taken whatever is on disk (step 1
/// of CC1), a method for an id that is not owned touches no file, a failed removal leaves
/// the id owned, and a sweep leaves the place of its own value.
#[test]
fn case_48_the_ownership_is_asked_first_and_changes_only_by_a_creation_and_a_removal() {
    let tmp = Tmp::new();
    let store = tmp.store();
    store.io.set_fault(None);
    assert_eq!(
        told(&ready(store.command_result(&c(0))).unwrap_err()),
        not_owned(&c(0))
    );
    assert_eq!(
        told(&ready(store.command_log(&c(0), None, None)).unwrap_err()),
        not_owned(&c(0))
    );
    assert_eq!(
        told(&ready(store.remove_command(&c(0))).unwrap_err()),
        not_owned(&c(0))
    );
    assert_eq!(store.io.calls(), 0);
    assert_eq!(tmp.look(&tmp.root), None);

    // The place of an owned id is taken away by hand. The id stays owned, so a second
    // creation is refused without a file operation, and nothing is made again.
    ready(store.create_command(&c(0))).unwrap();
    fs::rename(tmp.dir(&c(0)), tmp.aside("by-hand")).unwrap();
    assert_eq!(tmp.look(&tmp.dir(&c(0))), None);
    store.io.set_fault(None);
    let error = ready(store.create_command(&c(0))).unwrap_err();
    assert_eq!(store.io.calls(), 0);
    match &error {
        CommandError::IdTaken { command, path } => {
            assert_eq!(command, &c(0));
            assert_eq!(path, &tmp.dir(&c(0)));
        }
        other => panic!("an id that the value owns was not refused as taken: {other:?}"),
    }
    assert_eq!(
        tmp.look(&tmp.dir(&c(0))),
        None,
        "the refused creation made the place again"
    );
    assert!(!ready(store.remove_command(&c(0))).unwrap());
    let files = ready(store.create_command(&c(0))).unwrap();
    assert_eq!(files.dir, tmp.dir(&c(0)));
    assert!(matches!(
        tmp.look(&tmp.dir(&c(0))),
        Some(Seen::Folder { .. })
    ));

    // On a new value: a removal that fails leaves the id owned, the sweep counts the place
    // as in use and removes nothing, and the removal made again succeeds.
    let tmp = Tmp::new();
    let store = tmp.store();
    ready(store.create_command(&c(0))).unwrap();
    store.io.set_fault(Some(Fault::At(1)));
    let error = ready(store.remove_command(&c(0))).unwrap_err();
    assert_eq!(told(&error), ("look", tmp.commands()));
    store.io.set_fault(None);
    let before = tmp.seen();
    let sweep = ready(store.sweep_commands()).unwrap();
    assert_eq!(counted(&sweep), (0, 1, 0, 0, None));
    assert_eq!(tmp.seen(), before);
    assert!(ready(store.remove_command(&c(0))).unwrap());
    assert_eq!(tmp.look(&tmp.dir(&c(0))), None);
}

/// CS2, first group: a folder with a parked name is a parked folder "whoever owns its id".
/// A sweep removes it also when its value owns the id, and counts as in use only a place.
#[test]
fn a_sweep_removes_the_parked_folder_of_an_id_that_its_value_owns() {
    // A place of the value, and beside it a parked folder of the same id.
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    write(&format!("{}/old.txt", tmp.parked(&c(0))), b"old");
    let place = picture(&tmp.dir(&c(0)));
    let sweep = ready(store.sweep_commands()).unwrap();
    assert_eq!(counted(&sweep), (1, 1, 0, 0, None));
    assert_eq!(tmp.look(&tmp.parked(&c(0))), None);
    assert_eq!(picture(&tmp.dir(&c(0))), place);
    assert_eq!(
        ready(store.command_result(&c(0))).unwrap(),
        Some(res(&c(0)))
    );

    // What a removal that failed at its tree removal left: the id is owned, and only the
    // parked folder is there. The sweep removes it and counts no place in use; the
    // ownership ends with the removal that the caller makes again.
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(1));
    store.io.set_fault(Some(Fault::At(5)));
    ready(store.remove_command(&c(1))).unwrap_err();
    store.io.set_fault(None);
    assert!(matches!(
        tmp.look(&tmp.parked(&c(1))),
        Some(Seen::Folder { .. })
    ));
    let sweep = ready(store.sweep_commands()).unwrap();
    assert_eq!(counted(&sweep), (1, 0, 0, 0, None));
    assert_eq!(fs::read_dir(tmp.commands()).unwrap().count(), 0);
    assert!(store.owns_command(&c(1)));
    assert!(!ready(store.remove_command(&c(1))).unwrap());
    assert_eq!(
        told(&ready(store.remove_command(&c(1))).unwrap_err()),
        not_owned(&c(1))
    );
}

/// Case 49: outside a runtime the read of the log runs in place, and its first three
/// operations are the looks at `commands`, at the place and at the log.
#[test]
fn case_49_the_read_of_the_log_starts_with_three_looks_and_is_ready_outside_a_runtime() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    store.io.set_fault(None);
    let read = ready(store.command_log(&c(0), None, None)).unwrap();
    assert!(store.io.calls() > 3);
    assert_eq!(read.answer.attempt, 1);
    assert!(read.answer.ended);
    assert_eq!(read.answer.entries.len(), 3);

    for n in 1..=3 {
        let before = tmp.seen();
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.command_log(&c(0), None, None)).unwrap_err();
        let expected = match n {
            1 => ("look", tmp.commands()),
            2 => ("look", tmp.dir(&c(0))),
            _ => ("log: look", tmp.log(&c(0))),
        };
        assert_eq!(told(&error), expected, "operation {n}");
        assert_eq!(
            matches!(error, CommandError::Storage(_)),
            n < 3,
            "operation {n}"
        );
        assert_eq!(tmp.seen(), before, "operation {n}");
    }
}

/// CT2: on a runtime the read of the log does every file operation in the piece of work
/// that it hands over, with file operations of its own, and checks the ownership in place.
#[tokio::test(flavor = "local")]
async fn on_a_runtime_the_read_of_the_log_leaves_the_file_operations_of_the_value_alone() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));

    // Every operation of the value would fail: the work does not use them.
    store.io.set_fault(Some(Fault::From(1)));
    let read = store.command_log(&c(0), None, None).await.unwrap();
    assert_eq!(read.answer.entries.len(), 3);
    assert_eq!(store.io.calls(), 0);

    // The ownership is asked before anything is handed over: ready at the first poll.
    let error = ready(store.command_log(&c(1), None, None)).unwrap_err();
    assert_eq!(told(&error), not_owned(&c(1)));
    assert_eq!(store.io.calls(), 0);
}

/// Case 50: the four operations of the read of a result, and a result that goes between
/// the look and the read.
#[test]
fn case_50_the_read_of_a_result_is_three_looks_and_one_read() {
    let start = || {
        let tmp = Tmp::new();
        let store = tmp.store();
        tmp.placed(&store, &c(0));
        (tmp, store)
    };
    let (tmp, store) = start();
    store.io.set_fault(None);
    assert_eq!(
        ready(store.command_result(&c(0))).unwrap(),
        Some(res(&c(0)))
    );
    assert_eq!(store.io.calls(), 4);

    for n in 1..=4 {
        let before = tmp.seen();
        let expected = match n {
            1 => ("look", tmp.commands()),
            2 => ("look", tmp.dir(&c(0))),
            3 => ("look", tmp.result(&c(0))),
            _ => ("read", tmp.result(&c(0))),
        };
        store.io.set_fault(Some(Fault::At(n)));
        let error = ready(store.command_result(&c(0))).unwrap_err();
        assert_eq!(told(&error), expected, "operation {n}");
        assert!(matches!(error, CommandError::Storage(_)), "operation {n}");
        assert_eq!(tmp.seen(), before, "operation {n}");
    }

    let (tmp, store) = start();
    store
        .io
        .before(4, mover(tmp.result(&c(0)), tmp.aside("result-aside")));
    assert_eq!(ready(store.command_result(&c(0))).unwrap(), None);
    assert!(store.owns_command(&c(0)));
}

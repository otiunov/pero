//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::error::Error;
use std::future::Future;
use std::pin::pin;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};
use std::thread::ThreadId;

use pero_acceptance::wait_for;
use pero_access::{
    AccessMap, AccessMapError, AuthenticationError, Authenticator, AuthorizationError, Authorizer,
    Grants, Identity, LocalUsers, Scope, Subject, UserLookup,
};
use pero_contracts::api::{
    AccessLevel, Caller, DaemonReloadRequest, DaemonStatusRequest, RunListRequest, RunStartRequest,
};
use pero_contracts::{Duration, ManualClock, SharedClock, SpaceName, Timestamp, WorkflowName};
use pero_platform::{User, UserError};

// ---------------------------------------------------------------------------------------
// The values
// ---------------------------------------------------------------------------------------

/// `DAEMON` of the test cases: the user id the daemon of a test runs as. A plain number that
/// is never looked up in the system.
pub const DAEMON: u32 = 501;
/// `ALICE` of the test cases.
pub const ALICE: u32 = 1001;
/// `BOB` of the test cases.
pub const BOB: u32 = 1002;

pub const READER: AccessLevel = AccessLevel::Reader;
pub const MEMBER: AccessLevel = AccessLevel::Member;
pub const ADMINISTRATOR: AccessLevel = AccessLevel::Administrator;

/// The three levels, from the lowest.
pub const LEVELS: [AccessLevel; 3] = [READER, MEMBER, ADMINISTRATOR];

/// The text of the source that the faults `Lookup` and `Groups` give their error.
pub const AWAY: &str = "the directory is away";

/// The name that the fault `NameNotUtf8` gives its error: `al`, U+FFFD, `ce`.
pub const BROKEN_NAME: &str = "al\u{FFFD}ce";

/// A moment, from its text.
pub fn ts(text: &str) -> Timestamp {
    match text.parse() {
        Ok(moment) => moment,
        Err(error) => panic!("{text} is no timestamp: {error}"),
    }
}

/// `T0` of the test cases.
pub fn t0() -> Timestamp {
    ts("2026-12-25T03:00:00.000Z")
}

/// `clock` of the test cases: a manual clock that starts at `T0`.
pub fn clock() -> Arc<ManualClock> {
    Arc::new(ManualClock::new(t0()))
}

/// The clock of a test, as a `LocalUsers` takes it.
pub fn shared(clock: &Arc<ManualClock>) -> SharedClock {
    let shared: SharedClock = clock.clone();
    shared
}

/// “After *n* s” of the test cases.
pub fn after(clock: &ManualClock, seconds: u64) {
    clock.advance(Duration::from_secs(seconds));
}

/// `local(n)` of the test cases.
pub fn local(uid: u32) -> Caller {
    Caller::Local { uid }
}

/// `none` of the test cases: a list of no groups.
pub fn none() -> Vec<String> {
    Vec::new()
}

/// `auth` of the test cases, for the daemon of the user id `daemon_uid`.
pub fn auth_of(clock: &Arc<ManualClock>, daemon_uid: u32, users: &Users) -> LocalUsers<Users> {
    LocalUsers::with_lookup(shared(clock), daemon_uid, users.clone())
}

/// New values for one test or one part of it: the clock at `T0`, an empty user database, and
/// `auth`, which is `LocalUsers::with_lookup(clock, DAEMON, users)`.
pub fn world() -> (Arc<ManualClock>, Users, LocalUsers<Users>) {
    let clock = clock();
    let users = Users::default();
    let auth = auth_of(&clock, DAEMON, &users);
    (clock, users, auth)
}

/// `now(future)` of the test cases: polls the future once and fails the test when it is
/// pending.
pub fn now<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is pending at its first poll"),
    }
}

/// The chain of an error: its text and the text of every source below it.
pub fn chain(error: &(dyn Error + 'static)) -> Vec<String> {
    let mut texts = vec![error.to_string()];
    let mut source = error.source();
    while let Some(cause) = source {
        texts.push(cause.to_string());
        source = cause.source();
    }
    texts
}

// ---------------------------------------------------------------------------------------
// The user database of a test
// ---------------------------------------------------------------------------------------

/// How a lookup of the user database of a test fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// `UserError::Lookup { uid, source }` with the source `AWAY`.
    Lookup,
    /// `UserError::NameNotUtf8 { uid, name }` with the name `BROKEN_NAME`.
    NameNotUtf8,
    /// `UserError::Groups { name: "alice", source }` with the source `AWAY`.
    Groups,
    /// The lookup panics.
    Panic,
}

/// The four faults.
pub const FAULTS: [Fault; 4] = [
    Fault::Lookup,
    Fault::NameNotUtf8,
    Fault::Groups,
    Fault::Panic,
];

/// What the user database of a test holds for one user id.
#[derive(Clone)]
enum Entry {
    User { name: String, groups: Vec<String> },
    Fault(Fault),
}

/// The closed gate: where every lookup says that it started, and where it waits.
#[derive(Clone)]
struct Gate {
    started: Sender<u32>,
    /// The receiving end of `release`, under a lock of its own: a waiting lookup takes it for
    /// one look at a time and never across a pause.
    release: Arc<Mutex<Receiver<()>>>,
}

#[derive(Default)]
struct Shared {
    entries: Mutex<BTreeMap<u32, Entry>>,
    lookups: Mutex<Vec<(u32, ThreadId)>>,
    gate: Mutex<Option<Gate>>,
}

/// `Users` of the test cases: a `UserLookup` that the test fills. A clone is the same user
/// database: the test keeps one, and the `LocalUsers` gets the other.
#[derive(Clone, Default)]
pub struct Users {
    shared: Arc<Shared>,
}

/// A lock of the test support. No lookup panics or waits while it holds one, so none is
/// ever poisoned by a lookup; a test that failed elsewhere must not fail a second time here.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Users {
    /// Makes the lookup of `uid` return that user.
    pub fn set<G: AsRef<str>>(&self, uid: u32, name: &str, groups: impl IntoIterator<Item = G>) {
        let entry = Entry::User {
            name: name.to_owned(),
            groups: groups
                .into_iter()
                .map(|group| group.as_ref().to_owned())
                .collect(),
        };
        lock(&self.shared.entries).insert(uid, entry);
    }

    /// Makes the lookup of `uid` return `Ok(None)`, as for a user id that was never set.
    pub fn remove(&self, uid: u32) {
        lock(&self.shared.entries).remove(&uid);
    }

    /// Makes the lookup of `uid` fail.
    pub fn fault(&self, uid: u32, fault: Fault) {
        lock(&self.shared.entries).insert(uid, Entry::Fault(fault));
    }

    /// The number of lookups so far.
    pub fn calls(&self) -> usize {
        lock(&self.shared.lookups).len()
    }

    /// The user ids of the lookups so far, in order.
    pub fn asked(&self) -> Vec<u32> {
        lock(&self.shared.lookups)
            .iter()
            .map(|(uid, _)| *uid)
            .collect()
    }

    /// The thread of every lookup so far, in order.
    pub fn threads(&self) -> Vec<ThreadId> {
        lock(&self.shared.lookups)
            .iter()
            .map(|(_, thread)| *thread)
            .collect()
    }

    /// From now on every lookup sends its user id to `started` and then waits at the gate,
    /// before it reads its entry.
    ///
    /// `release` is the one sending end of its channel, and `Users` keeps no copy of it: the
    /// test keeps it as a local of its body, so that a test whose body fails drops it and
    /// lets every waiting lookup through before its runtime ends.
    pub fn close_gate(&self) -> (Started, Sender<()>) {
        let (started, started_end) = mpsc::channel();
        let (release, release_end) = mpsc::channel();
        *lock(&self.shared.gate) = Some(Gate {
            started,
            release: Arc::new(Mutex::new(release_end)),
        });
        let started = Started {
            receiver: Arc::new(Mutex::new(started_end)),
        };
        (started, release)
    }

    /// Ends the gate for the lookups that start later. A lookup that waits at the gate keeps
    /// waiting for its message.
    pub fn open_gate(&self) {
        *lock(&self.shared.gate) = None;
    }
}

impl UserLookup for Users {
    fn user_by_uid(&self, uid: u32) -> Result<Option<User>, UserError> {
        lock(&self.shared.lookups).push((uid, std::thread::current().id()));

        // The gate is copied out of its lock: a lookup that waits holds no lock that another
        // lookup or the test needs.
        let gate = lock(&self.shared.gate).clone();
        if let Some(gate) = gate {
            // A test that has ended has dropped the receiving end: go on without a word.
            let _ = gate.started.send(uid);
            // An event and never time: one message lets one lookup through, and a sending end
            // that is gone lets every lookup through, because the test that held it has
            // ended. The watchdog of the harness ends the wait of a failing test by a panic.
            wait_for(
                &format!(
                    "the release of the lookup of the user id {uid}, which is held at the gate"
                ),
                || match lock(&gate.release).try_recv() {
                    Ok(()) | Err(TryRecvError::Disconnected) => Some(()),
                    Err(TryRecvError::Empty) => None,
                },
            );
        }

        // The entry is read after the gate, and its lock is free again before anything else.
        let entry = lock(&self.shared.entries).get(&uid).cloned();
        match entry {
            None => Ok(None),
            Some(Entry::User { name, groups }) => Ok(Some(User { uid, name, groups })),
            Some(Entry::Fault(Fault::Lookup)) => Err(UserError::Lookup {
                uid,
                source: std::io::Error::other(AWAY),
            }),
            Some(Entry::Fault(Fault::NameNotUtf8)) => Err(UserError::NameNotUtf8 {
                uid,
                name: BROKEN_NAME.to_owned(),
            }),
            Some(Entry::Fault(Fault::Groups)) => Err(UserError::Groups {
                name: "alice".to_owned(),
                source: std::io::Error::other(AWAY),
            }),
            // Outside every lock.
            Some(Entry::Fault(Fault::Panic)) => {
                panic!("the lookup of the user id {uid} panics, as its test asked")
            }
        }
    }
}

/// The receiving end of `started` of a closed gate.
pub struct Started {
    receiver: Arc<Mutex<Receiver<u32>>>,
}

impl Started {
    /// `started()` of the test cases: the user id of the next lookup that reached the gate.
    ///
    /// The wait runs on a blocking thread and the test awaits it, so the thread of the
    /// runtime is free while the test waits. A lookup that never starts fails the test with
    /// the message of the watchdog of the harness.
    pub async fn next(&self) -> u32 {
        let receiver = Arc::clone(&self.receiver);
        let waited = tokio::task::spawn_blocking(move || {
            wait_for("a lookup to reach the gate", || {
                lock(&receiver).try_recv().ok()
            })
        })
        .await;
        match waited {
            Ok(uid) => uid,
            Err(error) => match error.try_into_panic() {
                Ok(panic) => std::panic::resume_unwind(panic),
                Err(error) => panic!("the wait for a lookup did not finish: {error}"),
            },
        }
    }
}

// ---------------------------------------------------------------------------------------
// Identities
// ---------------------------------------------------------------------------------------

pub fn alice() -> Identity {
    Identity::new("alice", ["eng"])
}

pub fn bob() -> Identity {
    Identity::new("bob", ["eng"])
}

pub fn dan() -> Identity {
    Identity::new("dan", ["eng", "leads"])
}

pub fn eve() -> Identity {
    Identity::new("eve", ["guests"])
}

pub fn carol() -> Identity {
    Identity::new("carol", none())
}

pub fn olga() -> Identity {
    Identity::new("olga", ["ops"])
}

pub fn owner() -> Identity {
    Identity::owner("uid:501", none())
}

/// The identity of a result of `authenticate`; an error fails the test.
pub fn identity_of(result: Result<Identity, AuthenticationError>) -> Identity {
    match result {
        Ok(identity) => identity,
        Err(error) => panic!("the caller has no identity: {:?}", chain(&error)),
    }
}

// ---------------------------------------------------------------------------------------
// Maps
// ---------------------------------------------------------------------------------------

/// `u(x)` of the test cases.
pub fn u(name: &str) -> Subject {
    Subject::user(name)
}

/// `g(x)` of the test cases.
pub fn g(name: &str) -> Subject {
    Subject::group(name)
}

/// The space of that name.
pub fn space(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(space) => space,
        Err(error) => panic!("{name} is no space name: {error}"),
    }
}

/// One grant of a space of a map.
pub type Grant = (Subject, AccessLevel);

/// One space of a map: its name and its grants.
pub type SpaceGrants<'a> = (&'a str, &'a [Grant]);

/// `AccessMap::new` of these administrators and these spaces, each with its grants.
pub fn try_map(
    administrators: &[Subject],
    spaces: &[SpaceGrants<'_>],
) -> Result<AccessMap, AccessMapError> {
    let spaces: BTreeMap<SpaceName, Grants> = spaces
        .iter()
        .map(|(name, grants)| (space(name), grants.iter().cloned().collect::<Grants>()))
        .collect();
    AccessMap::new(administrators.iter().cloned().collect(), spaces)
}

/// `map(…)` of the test cases: `AccessMap::new`, which must succeed.
pub fn map(administrators: &[Subject], spaces: &[SpaceGrants<'_>]) -> AccessMap {
    match try_map(administrators, spaces) {
        Ok(map) => map,
        Err(error) => panic!("the map of the test is refused: {error}"),
    }
}

/// `SAMPLE` of the test cases.
pub fn sample() -> AccessMap {
    map(
        &[u("carol"), g("ops")],
        &[
            (
                "team",
                &[
                    (u("alice"), MEMBER),
                    (g("eng"), READER),
                    (g("leads"), MEMBER),
                ],
            ),
            ("alice-dev", &[(u("alice"), MEMBER)]),
            ("prod", &[(g("eng"), READER)]),
            ("system", &[]),
            ("empty", &[]),
        ],
    )
}

/// The five spaces of `SAMPLE`, in the order of their names.
pub const SAMPLE_SPACES: [&str; 5] = ["alice-dev", "empty", "prod", "system", "team"];

// ---------------------------------------------------------------------------------------
// Scopes and refusals
// ---------------------------------------------------------------------------------------

/// The entries of a scope, from names.
pub fn levels(entries: &[(&str, AccessLevel)]) -> BTreeMap<SpaceName, AccessLevel> {
    entries
        .iter()
        .map(|(name, level)| (space(name), *level))
        .collect()
}

/// `{team: member}` of the test cases: the scope of these entries.
pub fn scope(entries: &[(&str, AccessLevel)]) -> Scope {
    Scope::new(levels(entries))
}

/// `hidden(x)` of the test cases.
pub fn hidden(name: &str) -> Result<Scope, AuthorizationError> {
    Err(AuthorizationError::NotVisible { space: space(name) })
}

/// `forbidden(x, l, n)` of the test cases.
pub fn forbidden(
    name: &str,
    level: AccessLevel,
    needed: AccessLevel,
) -> Result<Scope, AuthorizationError> {
    Err(AuthorizationError::Forbidden {
        space: space(name),
        level,
        needed,
    })
}

// ---------------------------------------------------------------------------------------
// Requests
// ---------------------------------------------------------------------------------------

/// `start(x)` of the test cases: the space `x`, the workflow `nightly`, no parameters.
pub fn start(name: &str) -> RunStartRequest {
    let workflow = match WorkflowName::new("nightly") {
        Ok(workflow) => workflow,
        Err(error) => panic!("nightly is no workflow name: {error}"),
    };
    RunStartRequest {
        space: space(name),
        workflow,
        params: BTreeMap::new(),
    }
}

/// `list(x)` of the test cases.
pub fn list_in(name: &str) -> RunListRequest {
    RunListRequest {
        space: Some(space(name)),
        ..RunListRequest::default()
    }
}

/// `list()` of the test cases.
pub fn list() -> RunListRequest {
    RunListRequest::default()
}

/// `reload(x)` of the test cases.
pub fn reload_in(name: &str) -> DaemonReloadRequest {
    DaemonReloadRequest {
        space: Some(space(name)),
    }
}

/// `reload()` of the test cases.
pub fn reload() -> DaemonReloadRequest {
    DaemonReloadRequest { space: None }
}

/// `status` of the test cases.
pub fn status() -> DaemonStatusRequest {
    DaemonStatusRequest {}
}

// ---------------------------------------------------------------------------------------
// Stubs of the two interfaces
// ---------------------------------------------------------------------------------------

/// `Fixed(answer)` of the test cases: an `Authenticator` that returns the answer, without
/// waiting, and counts its calls.
///
/// An error of authentication cannot be copied, so the answer is given once: a second call
/// fails the test. `admit` calls its authenticator once.
pub struct Fixed {
    answer: RefCell<Option<Result<Identity, AuthenticationError>>>,
    calls: Cell<usize>,
}

impl Fixed {
    pub fn new(answer: Result<Identity, AuthenticationError>) -> Fixed {
        Fixed {
            answer: RefCell::new(Some(answer)),
            calls: Cell::new(0),
        }
    }

    /// How often `authenticate` was called.
    pub fn calls(&self) -> usize {
        self.calls.get()
    }
}

impl Authenticator for Fixed {
    async fn authenticate(&self, _caller: &Caller) -> Result<Identity, AuthenticationError> {
        self.calls.set(self.calls.get() + 1);
        let answer = self.answer.borrow_mut().take();
        match answer {
            Some(answer) => answer,
            None => panic!("the authenticator of the test was called a second time"),
        }
    }
}

/// One call of the check, as `Recording` saw it: the identity, the space and the level.
pub type Checked = (Identity, Option<SpaceName>, AccessLevel);

/// `Recording(answer)` of the test cases: an `Authorizer` that returns the answer and records
/// the identity, the space and the level of every call.
pub struct Recording {
    answer: Result<Scope, AuthorizationError>,
    checked: RefCell<Vec<Checked>>,
}

impl Recording {
    pub fn new(answer: Result<Scope, AuthorizationError>) -> Recording {
        Recording {
            answer,
            checked: RefCell::new(Vec::new()),
        }
    }

    /// The calls so far, in order.
    pub fn checked(&self) -> Vec<Checked> {
        self.checked.borrow().clone()
    }
}

impl Authorizer for Recording {
    fn check(
        &self,
        identity: &Identity,
        space: Option<&SpaceName>,
        needed: AccessLevel,
    ) -> Result<Scope, AuthorizationError> {
        self.checked
            .borrow_mut()
            .push((identity.clone(), space.cloned(), needed));
        self.answer.clone()
    }
}

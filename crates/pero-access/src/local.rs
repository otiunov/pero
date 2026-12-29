//! The local-user implementation of authentication.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use pero_contracts::api::Caller;
use pero_contracts::{Duration, SharedClock, Timestamp};
use pero_platform::{User, UserError};

use crate::authentication::{AuthenticationError, Authenticator};
use crate::identity::Identity;

/// How long an answer of the user database is used: 60 seconds.
pub const IDENTITY_TTL: Duration = Duration::from_secs(60);

/// The user id that is an owner of every daemon.
pub const ROOT_UID: u32 = 0;

/// The user database, as `LocalUsers` asks it. A call may block for long:
/// `LocalUsers` makes it on a blocking thread.
pub trait UserLookup: Send + Sync + 'static {
    /// As `pero_platform::user_by_uid`: `Ok(None)` when no user has the id.
    fn user_by_uid(&self, uid: u32) -> Result<Option<User>, UserError>;
}

/// The user database of the system: `pero_platform::user_by_uid`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SystemUsers;

impl UserLookup for SystemUsers {
    fn user_by_uid(&self, uid: u32) -> Result<Option<User>, UserError> {
        pero_platform::user_by_uid(uid)
    }
}

/// An answer of the user database that returned `Ok`: a user, or “no such user”.
struct Kept {
    /// What the clock showed when the call that made the lookup started it.
    at: Timestamp,
    user: Option<User>,
}

impl Kept {
    /// True while less than `IDENTITY_TTL` has passed since the lookup started, and the
    /// clock has not gone back behind that start.
    fn usable(&self, now: Timestamp) -> bool {
        let ttl_millis = IDENTITY_TTL.as_secs().saturating_mul(1000);
        u64::try_from(now.millis_since(self.at)).is_ok_and(|age| age < ttl_millis)
    }
}

/// The local-user implementation of authentication: the identity of
/// `Caller::Local { uid }` is the operating system user with that id.
///
/// The user the daemon runs as and the user id [`ROOT_UID`] are owners, and an owner is never
/// refused: without an answer of the user database its name is `uid:<n>`. An answer is used
/// for less than [`IDENTITY_TTL`] after its lookup started; a failure is never kept, and no
/// kept answer stands in for one.
pub struct LocalUsers<L = SystemUsers> {
    clock: SharedClock,
    daemon_uid: u32,
    lookup: Arc<L>,
    /// At most one answer for a user id. Never borrowed across a wait.
    kept: RefCell<BTreeMap<u32, Kept>>,
}

impl LocalUsers<SystemUsers> {
    /// With the user database of the system. `daemon_uid` is the user the daemon
    /// runs as: `pero_platform::current_uid()`.
    pub fn new(clock: SharedClock, daemon_uid: u32) -> LocalUsers<SystemUsers> {
        LocalUsers::with_lookup(clock, daemon_uid, SystemUsers)
    }
}

impl<L: UserLookup> LocalUsers<L> {
    /// With a user database of the caller’s, for tests and stubs.
    pub fn with_lookup(clock: SharedClock, daemon_uid: u32, lookup: L) -> LocalUsers<L> {
        LocalUsers {
            clock,
            daemon_uid,
            lookup: Arc::new(lookup),
            kept: RefCell::new(BTreeMap::new()),
        }
    }

    /// The user id it was built with.
    pub fn daemon_uid(&self) -> u32 {
        self.daemon_uid
    }

    /// The kept answer of the user id, when it is usable at `now`.
    fn kept_answer(&self, uid: u32, now: Timestamp) -> Option<Option<User>> {
        let kept = self.kept.borrow();
        let answer = kept.get(&uid)?;
        answer.usable(now).then(|| answer.user.clone())
    }

    /// Keeps the answer of a lookup that started at `at`, and drops every older answer that
    /// is not usable any more. The new answer is not measured.
    fn keep(&self, uid: u32, at: Timestamp, user: Option<User>) {
        let now = self.clock.now();
        let mut kept = self.kept.borrow_mut();
        kept.retain(|_, answer| answer.usable(now));
        kept.insert(uid, Kept { at, user });
    }

    /// One lookup, on a thread of the blocking pool of the runtime.
    async fn look_up(&self, uid: u32) -> Result<Option<User>, AuthenticationError> {
        // The free function of Tokio panics outside a runtime; the handle says so instead.
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return Err(AuthenticationError::LookupStopped { uid, source: None });
        };
        let lookup = Arc::clone(&self.lookup);
        match runtime
            .spawn_blocking(move || lookup.user_by_uid(uid))
            .await
        {
            Ok(Ok(user)) => Ok(user),
            Ok(Err(source)) => Err(AuthenticationError::Lookup { uid, source }),
            Err(source) => Err(AuthenticationError::LookupStopped {
                uid,
                source: Some(source),
            }),
        }
    }
}

impl<L: UserLookup> Authenticator for LocalUsers<L> {
    async fn authenticate(&self, caller: &Caller) -> Result<Identity, AuthenticationError> {
        // No wildcard: a second kind of caller must stop the build here.
        let Caller::Local { uid } = *caller;
        let owner = uid == self.daemon_uid || uid == ROOT_UID;

        let started = self.clock.now();
        let answer = match self.kept_answer(uid, started) {
            Some(user) => Ok(user),
            None => {
                let answer = self.look_up(uid).await;
                if let Ok(user) = &answer {
                    self.keep(uid, started, user.clone());
                }
                answer
            }
        };

        match (answer, owner) {
            (Ok(Some(user)), true) => Ok(Identity::owner(user.name, user.groups)),
            (Ok(Some(user)), false) => Ok(Identity::new(user.name, user.groups)),
            // An owner has its rights from the user id, which the kernel reported.
            (Ok(None) | Err(_), true) => {
                Ok(Identity::owner(format!("uid:{uid}"), Vec::<String>::new()))
            }
            (Ok(None), false) => Err(AuthenticationError::UnknownUser { uid }),
            (Err(error), false) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
    use std::task::{Context, Poll, Waker};

    use pero_contracts::ManualClock;

    use super::*;

    const T0: &str = "2026-12-25T03:00:00.000Z";

    /// How long a test waits for a lookup to start, and a held lookup for its release, before
    /// it fails. It only ends a failing test: a passing one never waits that long, and no
    /// result depends on it.
    const WATCHDOG: std::time::Duration = std::time::Duration::from_secs(60);

    fn clock() -> Arc<ManualClock> {
        match T0.parse() {
            Ok(start) => Arc::new(ManualClock::new(start)),
            Err(error) => panic!("{T0} is no timestamp: {error}"),
        }
    }

    fn local(uid: u32) -> Caller {
        Caller::Local { uid }
    }

    /// The two ends that a held lookup uses: it reports its user id, then waits to be let
    /// through.
    type Gate = (Sender<u32>, Receiver<()>);

    /// A user database that knows every user id as `user<uid>` in the group `eng`, counts its
    /// calls and, with a gate, holds each lookup until the test lets it through.
    #[derive(Default)]
    struct Everybody {
        calls: AtomicUsize,
        gate: Mutex<Option<Gate>>,
    }

    impl Everybody {
        /// From now on every lookup sends its user id to the first end and then waits for a
        /// message on the second. A lookup also goes on when the sending end is gone, so a
        /// test that fails does not leave its lookup waiting. A lookup that is neither let
        /// through nor left behind within `WATCHDOG` panics: see `user_by_uid`.
        fn close_gate(&self) -> (Receiver<u32>, Sender<()>) {
            let (started, on_start) = channel();
            let (release, on_release) = channel();
            match self.gate.lock() {
                Ok(mut gate) => *gate = Some((started, on_release)),
                Err(error) => panic!("the gate is poisoned: {error}"),
            }
            (on_start, release)
        }
    }

    impl UserLookup for Arc<Everybody> {
        fn user_by_uid(&self, uid: u32) -> Result<Option<User>, UserError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if let Ok(gate) = self.gate.lock()
                && let Some((started, release)) = gate.as_ref()
            {
                // Either end may be gone when the test has ended: the lookup goes on.
                let _ = started.send(uid);
                // The one other wait on real time of these tests, and a watchdog like the
                // first: a test lets its lookup through, or drops the sending end, at once, so
                // a passing test never waits for it and no result depends on it. It only ends
                // a test whose code is wrong in a way that keeps the test from ever letting
                // the lookup through: a lookup on the thread of the test itself, or a second
                // lookup that no test expects. Such a lookup panics, so the call that waits
                // for it gets no answer of the user database and its test fails.
                match release.recv_timeout(WATCHDOG) {
                    Ok(()) | Err(RecvTimeoutError::Disconnected) => {}
                    Err(RecvTimeoutError::Timeout) => panic!(
                        "the held lookup of the user id {uid} was not let through in {WATCHDOG:?}"
                    ),
                }
            }
            Ok(Some(User {
                uid,
                name: format!("user{uid}"),
                groups: vec![String::from("eng")],
            }))
        }
    }

    fn user(uid: u32) -> Identity {
        Identity::new(format!("user{uid}"), ["eng"])
    }

    async fn identity_of<L: UserLookup>(auth: &LocalUsers<L>, uid: u32) -> Identity {
        match auth.authenticate(&local(uid)).await {
            Ok(identity) => identity,
            Err(error) => panic!("the user id {uid} has no identity: {error}"),
        }
    }

    fn kept_answers<L>(auth: &LocalUsers<L>) -> usize {
        auth.kept.borrow().len()
    }

    /// Case 56, N12: an answer that ran out is dropped when the next answer is kept, and
    /// not by time alone.
    #[tokio::test(flavor = "local")]
    async fn case_56_the_number_of_kept_answers() {
        let clock = clock();
        let users = Arc::new(Everybody::default());
        let auth = LocalUsers::with_lookup(clock.clone(), 501, Arc::clone(&users));

        for uid in 1000..1010 {
            assert_eq!(identity_of(&auth, uid).await, user(uid));
        }
        assert_eq!(kept_answers(&auth), 10);

        clock.advance(Duration::from_secs(59));
        assert_eq!(identity_of(&auth, 2000).await, user(2000));
        assert_eq!(kept_answers(&auth), 11);

        clock.advance(Duration::from_secs(1));
        assert_eq!(kept_answers(&auth), 11, "nothing is dropped by time alone");
        assert_eq!(identity_of(&auth, 1000).await, user(1000));
        assert_eq!(kept_answers(&auth), 2);
        assert_eq!(users.calls.load(Ordering::SeqCst), 12);

        // The two that are left are the answer of 2000, one second old, and the new one of
        // 1000: neither call asks the user database.
        assert_eq!(identity_of(&auth, 2000).await, user(2000));
        assert_eq!(identity_of(&auth, 1000).await, user(1000));
        assert_eq!(users.calls.load(Ordering::SeqCst), 12);
    }

    /// N12: an answer whose own lookup took `IDENTITY_TTL` or longer is kept all the same,
    /// used by no call, and dropped when the next answer is kept.
    #[tokio::test(flavor = "local")]
    async fn case_56_an_answer_that_is_old_when_it_is_kept_is_kept_and_not_used() {
        let clock = clock();
        let users = Arc::new(Everybody::default());
        let auth = LocalUsers::with_lookup(clock.clone(), 501, Arc::clone(&users));
        let (started, release) = users.close_gate();

        let caller = local(1001);
        let mut call = pin!(auth.authenticate(&caller));
        let mut context = Context::from_waker(Waker::noop());
        assert!(call.as_mut().poll(&mut context).is_pending());
        match started.recv_timeout(WATCHDOG) {
            Ok(uid) => assert_eq!(uid, 1001),
            Err(error) => panic!("the lookup of the user id 1001 did not start: {error}"),
        }
        clock.advance(IDENTITY_TTL);
        if release.send(()).is_err() {
            panic!("the lookup of the user id 1001 is gone before it was let through");
        }
        match call.await {
            Ok(identity) => assert_eq!(identity, user(1001)),
            Err(error) => panic!("the user id 1001 has no identity: {error}"),
        }
        assert_eq!(kept_answers(&auth), 1);

        // The kept answer is 60 seconds old by its start: the next call asks again, and its
        // answer takes the place of the old one.
        drop(release);
        assert_eq!(identity_of(&auth, 1001).await, user(1001));
        assert_eq!(users.calls.load(Ordering::SeqCst), 2);
        assert_eq!(kept_answers(&auth), 1);
    }

    /// D11, N2, N13 (design review 2, F17): the wait for a lookup has no limit, and a call
    /// leaves nothing on the clock, neither while it waits nor afterwards.
    #[tokio::test(flavor = "local")]
    async fn a_call_waits_for_its_lookup_without_a_limit_and_without_a_sleep_of_the_clock() {
        let clock = clock();
        let users = Arc::new(Everybody::default());
        let auth = LocalUsers::with_lookup(clock.clone(), 501, Arc::clone(&users));
        let (started, release) = users.close_gate();

        let caller = local(1001);
        let mut call = pin!(auth.authenticate(&caller));
        let mut context = Context::from_waker(Waker::noop());
        assert!(call.as_mut().poll(&mut context).is_pending());
        match started.recv_timeout(WATCHDOG) {
            Ok(uid) => assert_eq!(uid, 1001),
            Err(error) => panic!("the lookup of the user id 1001 did not start: {error}"),
        }

        // The lookup is held: nothing waits on the clock.
        assert_eq!(clock.pending_sleeps(), 0);
        assert_eq!(clock.next_deadline(), None);

        // An hour passes, and the call still waits for its lookup.
        clock.advance(Duration::from_secs(3600));
        assert!(
            call.as_mut().poll(&mut context).is_pending(),
            "the call gave up while its lookup was held"
        );
        assert_eq!(clock.pending_sleeps(), 0);
        assert_eq!(clock.next_deadline(), None);

        // Let through, the lookup gives the call its answer.
        if release.send(()).is_err() {
            panic!("the lookup of the user id 1001 is gone before it was let through");
        }
        match call.await {
            Ok(identity) => assert_eq!(identity, user(1001)),
            Err(error) => panic!("the user id 1001 has no identity: {error}"),
        }
        assert_eq!(users.calls.load(Ordering::SeqCst), 1);
        assert_eq!(clock.pending_sleeps(), 0);
        assert_eq!(clock.next_deadline(), None);
    }

    /// The same for an owner: it waits for its lookup like everybody else (section 12).
    #[tokio::test(flavor = "local")]
    async fn an_owner_waits_for_its_lookup_too() {
        let clock = clock();
        let users = Arc::new(Everybody::default());
        let auth = LocalUsers::with_lookup(clock.clone(), 501, Arc::clone(&users));
        let (started, release) = users.close_gate();

        let caller = local(501);
        let mut call = pin!(auth.authenticate(&caller));
        let mut context = Context::from_waker(Waker::noop());
        assert!(call.as_mut().poll(&mut context).is_pending());
        match started.recv_timeout(WATCHDOG) {
            Ok(uid) => assert_eq!(uid, 501),
            Err(error) => panic!("the lookup of the user id 501 did not start: {error}"),
        }
        clock.advance(Duration::from_secs(3600));
        assert!(call.as_mut().poll(&mut context).is_pending());
        assert_eq!(clock.pending_sleeps(), 0);

        if release.send(()).is_err() {
            panic!("the lookup of the user id 501 is gone before it was let through");
        }
        match call.await {
            Ok(identity) => assert_eq!(identity, Identity::owner("user501", ["eng"])),
            Err(error) => panic!("the user id 501 has no identity: {error}"),
        }
        assert_eq!(clock.pending_sleeps(), 0);
    }

    /// N12 (code review 1, F7): the older answers are measured when the new answer is kept,
    /// at the end of its lookup, and not when that lookup started.
    #[tokio::test(flavor = "local")]
    async fn an_answer_that_ran_out_during_a_lookup_is_dropped_when_that_lookup_is_kept() {
        let clock = clock();
        let users = Arc::new(Everybody::default());
        let auth = LocalUsers::with_lookup(clock.clone(), 501, Arc::clone(&users));

        // An answer of T0, and thirty seconds later a lookup for another user id that is held.
        assert_eq!(identity_of(&auth, 1000).await, user(1000));
        clock.advance(Duration::from_secs(30));
        let (started, release) = users.close_gate();
        let caller = local(1001);
        let mut call = pin!(auth.authenticate(&caller));
        let mut context = Context::from_waker(Waker::noop());
        assert!(call.as_mut().poll(&mut context).is_pending());
        match started.recv_timeout(WATCHDOG) {
            Ok(uid) => assert_eq!(uid, 1001),
            Err(error) => panic!("the lookup of the user id 1001 did not start: {error}"),
        }
        assert_eq!(kept_answers(&auth), 1);

        // While it is held the first answer runs out: usable at the start of the lookup, 60
        // seconds old at its end.
        clock.advance(Duration::from_secs(30));
        if release.send(()).is_err() {
            panic!("the lookup of the user id 1001 is gone before it was let through");
        }
        match call.await {
            Ok(identity) => assert_eq!(identity, user(1001)),
            Err(error) => panic!("the user id 1001 has no identity: {error}"),
        }
        assert_eq!(kept_answers(&auth), 1, "the answer of T0 is still kept");
        assert_eq!(users.calls.load(Ordering::SeqCst), 2);
    }

    /// N1 (code review 1, F5): an owner is the user id of the daemon or `ROOT_UID`, and no
    /// other one, also not a user id below the daemon's.
    #[tokio::test(flavor = "local")]
    async fn a_user_id_below_the_one_of_the_daemon_is_no_owner() {
        let auth = LocalUsers::with_lookup(clock(), 501, Arc::new(Everybody::default()));

        for uid in [1, 500, 502] {
            let identity = identity_of(&auth, uid).await;
            assert_eq!(identity, user(uid));
            assert!(!identity.is_owner(), "the user id {uid} is an owner");
        }
        for uid in [ROOT_UID, 501] {
            let identity = identity_of(&auth, uid).await;
            assert_eq!(identity, Identity::owner(format!("user{uid}"), ["eng"]));
            assert!(identity.is_owner(), "the user id {uid} is no owner");
        }
    }

    /// N7: outside a runtime no lookup is made, nothing is kept, and the call does not wait.
    #[test]
    fn outside_a_runtime_a_call_is_ready_at_once() {
        let auth = LocalUsers::with_lookup(clock(), 501, Arc::new(Everybody::default()));
        let caller = local(1001);
        let mut call = pin!(auth.authenticate(&caller));
        let mut context = Context::from_waker(Waker::noop());
        match call.as_mut().poll(&mut context) {
            Poll::Ready(Err(AuthenticationError::LookupStopped { uid, source })) => {
                assert_eq!(uid, 1001);
                assert!(source.is_none());
            }
            Poll::Ready(other) => panic!("not LookupStopped: {other:?}"),
            Poll::Pending => panic!("the call waits although there is no runtime"),
        }
        assert_eq!(kept_answers(&auth), 0);
    }
}

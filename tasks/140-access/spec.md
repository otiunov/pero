# 140-access: specification

Design iteration 1. Part “Access” of the build plan, crate `pero-access`, which is empty today.

## 1. Scope

The board line: “Authentication and authorization interfaces, the local-user implementation on the socket, the mapping of identities and groups to spaces and levels, the one check function”.

In scope:

- The identity of a caller: `Identity`.
- The authentication interface, `Authenticator`: from what the transport knows of a caller, a `pero_contracts::api::Caller`, to an identity.
- Its local-user implementation, `LocalUsers`: the user id of the socket peer becomes a name and groups through the user database, which a test replaces (`UserLookup`), on a thread that is not the thread of the runtime, with the answers kept for one minute by the clock.
- The mapping as a value, `AccessMap`: the administrators, and for every space the users and groups that have a level in it.
- The authorization interface, `Authorizer`, which is the one check function of the concept, and its implementation by `AccessMap`.
- The way of one command through both, `admit`: the rules B1, B2, B3 and B5 of 013 and B21 of 016, with the error kinds and the messages of the API.
- What the audit records as “who”: `Identity::actor`.

Out of scope:

- The configuration keys of the mapping and of the administrators, and reading any file: 133. This crate gets the mapping as a value.
- Calling the crate from the binary. Nothing of the daemon changes with this task: the skeleton backend of 020 stays as it is until 300 replaces it, and the guard that puts every command through `admit`, the rule B4 and the log of a refused caller are 300’s.
- The mode of the socket file: 150, and 300 with 133. This task says what the mapping can tell them (`AccessMap::names_someone`).
- Writing an audit record: the tasks that write state (151, 221, 222). This task fixes only the text of the name.
- The system space itself: 231.
- Tokens, the runner level, the draft level with approval, the network port, an external identity provider and a policy engine. Section 10 says where each plugs in.
- A limit on the wait for a slow user database: section 12.

## 2. Decisions

An entry marked A*n* is an assumption: the concept does not decide it. The assumptions are listed in section 15 and in `docs/open-questions.md`, section `140-access`.

| # | Decision | What | Follows from |
| --- | --- | --- | --- |
| D1 | Two traits and one function | `Authenticator` and `Authorizer` are the two interfaces. `admit` is the one way of a command through both. A command never calls an implementation directly | Concept, “Authentication and authorization providers” (“Two separate interfaces in the daemon, both in place from the first version”); `CLAUDE.md`, “Design rules” (“Identity and permission checks go through the authentication and authorization interfaces”) |
| D2 | Authentication waits, authorization does not | `Authenticator::authenticate` is an `async fn`: the local lookup can wait for a directory service, and a later provider validates a token or asks an identity provider. `Authorizer::check` is a plain function: the mapping is in memory, and the policy engines the concept names, Cedar and Casbin, “embed in Rust as a library”. A16 | `CLAUDE.md`, “Interfaces that wait”; concept, “Access” (“One check function”) |
| D3 | Generics, one thread | Both traits are used through generics. No method asks for a `Send` future, no trait object is needed, and `async-trait` is not used | `CLAUDE.md`, “Async runtime” and “Interfaces that wait” |
| D4 | The input of authentication is `&Caller` | `Caller::Local { uid }` is all the transport knows. The crate never sees a connection or a request | 013, section 5 (`Caller`); 150, D4 and I3 |
| D5 | An identity is a name, groups and the owner mark | It carries no spaces: nothing about an operating system user names a space. The mapping gives the spaces, and it sits behind the check function. A1 | Concept, “Access” (“In the first version it looks at the operating system user and the mapping in the daemon configuration”) |
| D6 | Two callers are owners of the daemon, and an owner is an administrator | The user the daemon runs as, and the user id 0. The mapping cannot take this away. It is what holds with no mapping at all. A2, A3 | 020, section 10 (the frozen tests need the user of the daemon to be a member of `demo` with no access configuration); 150, I4 and A16 (the socket mode `Owner` admits exactly these two); concept, “Access to spaces” (the known limitation: every step runs as the daemon’s user) |
| D7 | Authentication never refuses an owner | An owner that the user database does not know, or whose lookup fails, is let in under the name `uid:<n>`. Its rights come from the user id, which the kernel reported, and not from a name. A4 | 013 B1 (“When there is none”): for an owner there is one |
| D8 | Another caller without a user is `unauthenticated`; a lookup that fails is `internal` | As the skeleton answers today, and also when the request names no space (A14). A failed lookup never falls back to an older answer. A13 | 013 B1 and B7; 020, D6 and the table of messages |
| D9 | The lookup runs on a blocking thread, behind `UserLookup` | `pero_platform::user_by_uid` can wait for a directory service, and on the one thread that would stop every connection and the scheduler. `UserLookup` is the seam for tests | 150, section 12, the note for 140; 014, US6; `CLAUDE.md`, “Async runtime” (“Work that blocks for long … goes to `spawn_blocking`”) |
| D10 | An answer is kept for 60 seconds | The answer of the user database for a user id, a user or “no such user”, is used for less than `IDENTITY_TTL` after its lookup started, by the clock. A failure is not kept. So a user who leaves a group keeps its level for less than a minute. A5 | 150, section 12 (“cache the answer or ask on a blocking thread”): both; `CLAUDE.md`, “Clock” |
| D11 | No shared lookups and no limit on the wait | Every call that finds no usable answer starts a lookup of its own and waits for it as long as the system takes. Section 12 says what that costs. A6 | `CLAUDE.md`, lightness budget (“few moving parts”) |
| D12 | The mapping is a value | `AccessMap` holds the administrators and, for every space that exists, the grants of that space. It is built once and never changes; a daemon that wants another mapping builds another value | 130, section 10, the note for 140; 131, D21 (the set of spaces is fixed while the daemon runs) |
| D13 | A subject is a user or a group, by name | Compared exactly, byte for byte, with the names the user database returns. A user and a group of the same name are different subjects. A7 | Concept, “Access to spaces” (“which identities or groups have access”) |
| D14 | Of several grants the highest counts | A user named by its own name and by two of its groups has the highest of the three levels. There is no grant that lowers a level. A8 | The order of `AccessLevel` (013): `reader < member < administrator` |
| D15 | A space cannot give the level `administrator` | “Administrator: all spaces and the daemon settings” is no level of one space. `AccessMap::new` refuses such a grant. A9 | Concept, “Access to spaces”, “Levels in the first version”; 016, D27 |
| D16 | Access is not inherited | A level in a space says nothing about its parent or its children. The map does not know which space is the parent of which. A10 | Concept, “Space inheritance” (“What is inherited: variables, secrets, pools and the time zone”); 016, B37 (`parent` is named only when the caller has a level in the parent too) |
| D17 | The system space is a space without grants | The crate knows no name of a space. A space of the map that has no grant gives a level to administrators only, and that is how the system space is passed. A11 | Concept, “Cleanup and retention” (“Only an administrator can see and change the system space”); 016, B37; 131, section 5.3 (`SYSTEM_SPACE` belongs to `pero-config`) |
| D18 | A personal space has no rule of its own | It is a space whose grants name its developer. The daemon gives no level because a space and a user have the same name. A12 | Concept, “Development on a shared machine” (“The daemon checks the caller’s access to that space”) and “Access to spaces” (“An administrator sets this, not the user”) |
| D19 | One check, one shape of the answer | With a space or without one, the check answers with a `Scope`: the spaces the command may act in and the level of the caller in each. With a space it has one entry | 013, section 11, and 016, section 11, the notes for 140 (“B21 is one more case of the one check function”) |
| D20 | “Not visible” has one value | A space that does not exist and a space in which the caller has no level give the same `Denied::NotVisible`, which has no field that could tell them apart | 013, D6 and B2 |
| D21 | The error kinds and the messages are fixed here | `AccessError` becomes an `ApiError` in one place, so that the daemon and the stub answer alike. The message of `forbidden` names the command and the two levels. A15 | 013, B1 to B3; 020, the table of messages |
| D22 | The crate logs nothing | The cause of a failed lookup stays in the error, as its `source`, for the log of whoever calls `admit`. It does not go into the answer | `CLAUDE.md`, “Output and log” and “Errors”; 013, B7 |
| D23 | The audit records `Identity::name` | Through `Identity::actor`, which gives `Actor::User { name }`: the user name, and `uid:<n>` for an owner without one | Concept, “Access” (“Audit. History records who started or changed a workflow”); 012, `Actor::User` |
| D24 | No dependency outside the workspace list | `pero-contracts`, `pero-platform`, `thiserror` and `tokio` with the feature `rt`. Section 11 | `CLAUDE.md`, “Dependencies” |
| D25 | No split | One crate, about 500 lines of code, one reader. Section 14 | `CLAUDE.md`, “Main session and the board” |

### The levels

The order and the names are those of `pero_contracts::api::AccessLevel` (013). What each allows follows from the command tables of 013 and 016:

| Level | In a space |
| --- | --- |
| `reader` | The nine read-only commands: `run_list`, `run_show`, `run_log`, `workflow_list`, `workflow_show`, `workflow_schema`, `daemon_status`, `secret_names`, `space_vars` |
| `member` | Those, and the ten others: `run_start`, `run_rerun`, `run_resume`, `run_cancel`, `workflow_check`, `workflow_apply`, `workflow_delete`, `workflow_pause`, `workflow_resume`, `daemon_reload` |
| `administrator` | Every command, in every space, the system space included. No command asks for this level (016, D27) |

The check knows no command by name. It compares the level of the caller with `Command::LEVEL`.

## 3. What this task adds

| Item | Kind | Section |
| --- | --- | --- |
| `Identity` | The caller, after authentication | 5.1 |
| `Authenticator`, `AuthenticationError` | The authentication interface | 5.2 |
| `LocalUsers`, `UserLookup`, `SystemUsers`, `IDENTITY_TTL`, `ROOT_UID` | The local-user implementation | 5.3 |
| `Subject`, `Grants`, `AccessMap`, `AccessMapError` | The mapping | 5.4 |
| `Authorizer`, `Scope`, `Denied` | The authorization interface | 5.5 |
| `admit`, `Admitted`, `AccessError` | The way of a command | 5.6 |

It changes nothing that exists: no contract, no function of `pero-platform`, no line of the binary.

## 4. Layout and ownership

The task owns the crate `pero-access`. Every public item is reached at the crate root, `pero_access::…`; the modules are private, and how the code is divided among them is the developer’s. A division that fits: `identity.rs`, `authentication.rs`, `local.rs`, `map.rs`, `authorization.rs`, `command.rs`.

## 5. Interface

The code blocks give every public item in full. A derive that is listed is part of the interface.

### 5.1 Identity

```rust
/// Who is calling: the answer of authentication.
///
/// Two identities are equal when the name, the groups and the owner mark are equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity { /* private */ }

impl Identity {
    /// An identity that has its levels from the mapping: not an owner.
    /// Nothing is checked; a group that is named twice is kept once.
    pub fn new(
        name: impl Into<String>,
        groups: impl IntoIterator<Item = impl Into<String>>,
    ) -> Identity;

    /// An owner of the daemon: the same, with the owner mark.
    pub fn owner(
        name: impl Into<String>,
        groups: impl IntoIterator<Item = impl Into<String>>,
    ) -> Identity;

    /// The name: what the mapping compares and what the audit records.
    pub fn name(&self) -> &str;

    /// The names of the groups, in byte order.
    pub fn groups(&self) -> &std::collections::BTreeSet<String>;

    /// True for the user the daemon runs as and for the user id 0.
    pub fn is_owner(&self) -> bool;

    /// What a record of “who started” or “who changed” holds:
    /// `Actor::User { name }` with `name()`.
    pub fn actor(&self) -> pero_contracts::state::Actor;
}
```

A list without groups is written `Vec::<String>::new()`; the type of an empty array cannot be inferred.

### 5.2 Authentication

```rust
/// The authentication interface: who is calling.
pub trait Authenticator {
    /// The identity of the caller of one request.
    async fn authenticate(
        &self,
        caller: &pero_contracts::api::Caller,
    ) -> Result<Identity, AuthenticationError>;
}

/// Why a caller has no identity.
#[derive(Debug, thiserror::Error)]
pub enum AuthenticationError {
    /// The caller is nobody: `unauthenticated`.
    #[error("no user has the user id {uid}")]
    UnknownUser { uid: u32 },

    /// The user database failed: `internal`.
    #[error("the user id {uid} could not be looked up")]
    Lookup {
        uid: u32,
        #[source]
        source: pero_platform::UserError,
    },

    /// The lookup did not come back: it panicked, the runtime is shutting down,
    /// or there is no runtime. `internal`.
    #[error("the lookup of the user id {uid} did not finish")]
    LookupStopped { uid: u32 },
}
```

The future of `authenticate` borrows the authenticator and the caller, and nothing promises that it is `Send`. The trait is used through generics: `fn f<N: Authenticator>(authenticator: &N)`.

### 5.3 Local users

```rust
/// How long an answer of the user database is used: 60 seconds.
pub const IDENTITY_TTL: pero_contracts::Duration = pero_contracts::Duration::from_secs(60);

/// The user id that is an owner of every daemon.
pub const ROOT_UID: u32 = 0;

/// The user database, as `LocalUsers` asks it. A call may block for long:
/// `LocalUsers` makes it on a blocking thread.
pub trait UserLookup: Send + Sync + 'static {
    /// As `pero_platform::user_by_uid`: `Ok(None)` when no user has the id.
    fn user_by_uid(&self, uid: u32) -> Result<Option<pero_platform::User>, pero_platform::UserError>;
}

/// The user database of the system: `pero_platform::user_by_uid`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SystemUsers;

impl UserLookup for SystemUsers { /* … */ }

/// The local-user implementation of authentication: the identity of
/// `Caller::Local { uid }` is the operating system user with that id.
pub struct LocalUsers<L = SystemUsers> { /* private */ }

impl LocalUsers<SystemUsers> {
    /// With the user database of the system. `daemon_uid` is the user the daemon
    /// runs as: `pero_platform::current_uid()`.
    pub fn new(clock: pero_contracts::SharedClock, daemon_uid: u32) -> LocalUsers<SystemUsers>;
}

impl<L: UserLookup> LocalUsers<L> {
    /// With a user database of the caller’s, for tests and stubs.
    pub fn with_lookup(clock: pero_contracts::SharedClock, daemon_uid: u32, lookup: L) -> LocalUsers<L>;

    /// The user id it was built with.
    pub fn daemon_uid(&self) -> u32;
}

impl<L: UserLookup> Authenticator for LocalUsers<L> { /* … */ }
```

`LocalUsers` is held by one owner and shared by reference or in an `Rc`. Whether it is `Send`, `Sync`, `Clone` or `Debug` is not promised.

### 5.4 The mapping

```rust
/// Whom the mapping names: a user or a group, by the name the user database gives.
/// `Display` writes `the user alice` and `the group eng`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    User(String),
    Group(String),
}

impl Subject {
    pub fn user(name: impl Into<String>) -> Subject;
    pub fn group(name: impl Into<String>) -> Subject;
    /// The name, of either kind.
    pub fn name(&self) -> &str;
}

impl std::fmt::Display for Subject { /* … */ }

/// The levels that one space gives.
pub type Grants = std::collections::BTreeMap<Subject, pero_contracts::api::AccessLevel>;

/// The mapping of the daemon configuration: the administrators, and for every
/// space that exists, who has a level in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccessMap { /* private */ }

impl AccessMap {
    /// `spaces` names every space that exists, also one that gives nobody a level.
    pub fn new(
        administrators: std::collections::BTreeSet<Subject>,
        spaces: std::collections::BTreeMap<pero_contracts::SpaceName, Grants>,
    ) -> Result<AccessMap, AccessMapError>;

    pub fn administrators(&self) -> &std::collections::BTreeSet<Subject>;
    pub fn spaces(&self) -> &std::collections::BTreeMap<pero_contracts::SpaceName, Grants>;

    /// True when the map names at least one administrator or gives at least one level.
    pub fn names_someone(&self) -> bool;
}

/// Why a mapping is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AccessMapError {
    #[error("an administrator has an empty name")]
    EmptyAdministrator,

    #[error("the space {space} gives a level to an empty name")]
    EmptySubject { space: pero_contracts::SpaceName },

    #[error("the space {space} gives {subject} the level administrator, which no single space gives")]
    AdministratorGrant { space: pero_contracts::SpaceName, subject: Subject },
}
```

The order of `Subject` exists so that it can be a key; which subject comes first is not fixed. `AccessMap`, `Subject`, `Identity` and `Scope` are plain data: `Send + Sync + 'static`.

### 5.5 Authorization

```rust
/// The spaces a command may act in, and the level of the caller in each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scope { /* private */ }

impl Scope {
    pub fn new(levels: std::collections::BTreeMap<pero_contracts::SpaceName, pero_contracts::api::AccessLevel>) -> Scope;
    pub fn levels(&self) -> &std::collections::BTreeMap<pero_contracts::SpaceName, pero_contracts::api::AccessLevel>;
    /// The level of the caller in that space, when the scope holds it.
    pub fn level(&self, space: &pero_contracts::SpaceName) -> Option<pero_contracts::api::AccessLevel>;
    pub fn into_levels(self) -> std::collections::BTreeMap<pero_contracts::SpaceName, pero_contracts::api::AccessLevel>;
}

/// Why the check refuses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Denied {
    /// The caller sees no such space: there is none, or it has no level in it.
    #[error("no space {space} is visible to the caller")]
    NotVisible { space: pero_contracts::SpaceName },

    /// The caller sees the space, and its level there is too low.
    #[error("the level {level} in the space {space} is below the level {needed}")]
    Forbidden {
        space: pero_contracts::SpaceName,
        level: pero_contracts::api::AccessLevel,
        needed: pero_contracts::api::AccessLevel,
    },
}

/// The authorization interface: the one check function. May this subject (the
/// identity) do this action (a command that needs the level `needed`) on this
/// object (the space, or every space when there is none)?
pub trait Authorizer {
    fn check(
        &self,
        identity: &Identity,
        space: Option<&pero_contracts::SpaceName>,
        needed: pero_contracts::api::AccessLevel,
    ) -> Result<Scope, Denied>;
}

impl Authorizer for AccessMap { /* … */ }
```

What every implementation of `Authorizer` keeps, and what `admit` and its callers rely on:

- With `Some(space)`: `Ok` holds exactly that space, with the level of the caller in it, which is at least `needed`. `Err(NotVisible)` when the caller has no level there, whether or not the space exists. `Err(Forbidden)` when the caller has a level there and it is below `needed`.
- With `None`: always `Ok`, with exactly the spaces in which the level of the caller is at least `needed`, and that level for each.

### 5.6 The way of a command

```rust
/// A caller that passed the rules B1 to B3 of 013, or B21 of 016.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admitted {
    /// Who is calling. `identity.actor()` is what a record of the command holds.
    pub identity: Identity,
    /// Where the command may act.
    pub scope: Scope,
}

/// Why a command is refused before its own code runs.
#[derive(Debug, thiserror::Error)]
pub enum AccessError {
    /// B1. The text and the source are those of the inner error.
    #[error(transparent)]
    Authentication(#[from] AuthenticationError),

    /// B2.
    #[error("no space {space} is visible to the caller")]
    NotVisible { space: pero_contracts::SpaceName },

    /// B3.
    #[error("{command} needs the level {needed} in the space {space}, and the caller has the level {level}")]
    Forbidden {
        command: &'static str,
        space: pero_contracts::SpaceName,
        level: pero_contracts::api::AccessLevel,
        needed: pero_contracts::api::AccessLevel,
    },
}

impl AccessError {
    /// The error kind of the API for this refusal.
    pub fn code(&self) -> pero_contracts::api::ErrorCode;
}

/// `ApiError::new(error.code(), error.to_string())`.
impl From<AccessError> for pero_contracts::api::ApiError { /* … */ }

/// The rules B1, B2 and B3 for one request, in this order, or B21 when the
/// request names no space.
pub async fn admit<C, N, Z>(
    authenticator: &N,
    authorizer: &Z,
    caller: &pero_contracts::api::Caller,
    request: &C,
) -> Result<Admitted, AccessError>
where
    C: pero_contracts::api::Command,
    N: Authenticator,
    Z: Authorizer;
```

How the assembly uses it, as a sketch that is not part of the interface:

```rust
async fn handle(&self, caller: &Caller, request: C) -> Result<C::Response, ApiError> {
    let admitted = pero_access::admit(&self.users, &self.map, caller, &request).await?;
    self.run(admitted, request).await // B4 and the command itself
}
```

### 5.7 The texts and the error kinds

`{uid}` is a decimal number, `{space}` the name of the space, `{level}` and `{needed}` the texts `reader`, `member` and `administrator`, `{command}` the `NAME` of the command.

| Value | Text | `AccessError::code()` | Status |
| --- | --- | --- | --- |
| `AuthenticationError::UnknownUser` | `no user has the user id {uid}` | `Unauthenticated` | 401 |
| `AuthenticationError::Lookup` | `the user id {uid} could not be looked up` | `Internal` | 500 |
| `AuthenticationError::LookupStopped` | `the lookup of the user id {uid} did not finish` | `Internal` | 500 |
| `Denied::NotVisible`, `AccessError::NotVisible` | `no space {space} is visible to the caller` | `NotFound` | 404 |
| `Denied::Forbidden` | `the level {level} in the space {space} is below the level {needed}` | | |
| `AccessError::Forbidden` | `{command} needs the level {needed} in the space {space}, and the caller has the level {level}` | `Forbidden` | 403 |
| `AccessMapError::EmptyAdministrator` | `an administrator has an empty name` | | |
| `AccessMapError::EmptySubject` | `the space {space} gives a level to an empty name` | | |
| `AccessMapError::AdministratorGrant` | `the space {space} gives {subject} the level administrator, which no single space gives` | | |

The first and the fourth text are the ones the skeleton answers with today (020, the table of messages).

## 6. Behaviour

### General

- G1. The public interface of the crate is section 5, and every item of it is reached at the crate root.
- G2. The crate reads no file and no environment variable, opens no socket and starts no process. The only call that leaves the process is `pero_platform::user_by_uid`, made by `SystemUsers`.
- G3. The crate writes no log record and prints nothing.
- G4. The crate starts no thread and no timer of its own and does nothing when nobody calls it. A lookup runs on a thread of Tokio’s blocking pool, which Tokio starts when it is needed and ends when it has been idle.
- G5. Time comes only from the clock that a `LocalUsers` is given. The map, the check and `admit` use no time.
- G6. The crate has no `unsafe`, no `cfg(target_os)` and no call of `libc`.

### Identity

- I1. `Identity::new(name, groups)` has that name, the set of those groups and no owner mark. `Identity::owner(name, groups)` is the same with the mark. Neither checks anything: an empty name and an empty group name are kept.
- I2. Two identities are equal exactly when the name, the set of groups and the mark are equal.
- I3. `actor()` is `Actor::User { name }` with the text of `name()`.

### Local users

In these statements `uid` is the user id of `Caller::Local { uid }`, and the *lookup* is one call of `UserLookup::user_by_uid(uid)`.

- N1. The caller is an *owner* when `uid` equals the `daemon_uid` the value was built with, or `ROOT_UID`.
- N2. A call of `authenticate` makes at most one lookup. The lookup never runs on the thread that called `authenticate`: it runs on a thread of the blocking pool of the Tokio runtime. While it runs, `authenticate` is pending and the calling thread is free for other tasks.
- N3. When the lookup returns a user and the caller is no owner, the result is `Identity::new(user.name, user.groups)`.
- N4. When the lookup returns a user and the caller is an owner, the result is `Identity::owner(user.name, user.groups)`.
- N5. When the lookup returns `Ok(None)` and the caller is no owner, the result is `AuthenticationError::UnknownUser { uid }`.
- N6. When the lookup returns `Err(error)` and the caller is no owner, the result is `AuthenticationError::Lookup { uid, source: error }`, with the error as it was returned. Every variant of `UserError` is treated alike.
- N7. When the lookup does not come back, the result for a caller that is no owner is `AuthenticationError::LookupStopped { uid }`. This is the case when the lookup panics, when the runtime shuts down before it ran, and when `authenticate` is called outside a Tokio runtime, where no lookup is made.
- N8. For an owner, in the cases of N5, N6 and N7 the result is `Identity::owner(format!("uid:{uid}"), no groups)`. Authentication of an owner never fails.
- N9. The answer of a lookup that returned `Ok`, a user or `None`, is *kept* for its user id, together with the time `t` that the clock showed when the call that made the lookup started it, read before the lookup. A call that reads the time `now` from the clock uses the kept answer of its user id, and makes no lookup, exactly when `0 ≤ now − t < IDENTITY_TTL`. N3, N4, N5 and N8 hold for a kept answer as for a fresh one.
- N10. Otherwise the call makes a lookup, and an answer that returned `Ok` takes the place of the kept one. When two lookups for one user id overlap, which of their answers stays kept is not fixed; each is used only by the rule of N9 with its own `t`.
- N11. A lookup that failed (N6) or did not come back (N7) is not kept: the next call for that user id makes a lookup again.
- N12. When an answer is kept, every kept answer that is not usable at that moment, by the rule of N9 with the time read then, is dropped. So right after an answer is kept a `LocalUsers` holds none that is a minute old, and its memory is bounded by the number of user ids that call within a minute.
- N13. `LocalUsers` asks the clock only for the time. It starts no sleep and no timer: an answer that has run out stays until N12 drops it.
- N14. Calls for different user ids do not wait for one another: their lookups run at the same time.
- N15. A call that is dropped while its lookup runs leaves the value usable. The lookup ends on its thread; whether its answer is kept is not fixed. A later call follows N9 and N10.
- N16. `LocalUsers::new(clock, daemon_uid)` behaves as `LocalUsers::with_lookup(clock, daemon_uid, SystemUsers)`, and `SystemUsers.user_by_uid(uid)` returns what `pero_platform::user_by_uid(uid)` returns. `daemon_uid()` returns the value that was given.

### The mapping

- M1. `AccessMap::new` returns `EmptyAdministrator` when a subject of `administrators` has an empty name; `EmptySubject { space }` when a subject of the grants of `space` has an empty name; `AdministratorGrant { space, subject }` when the grants of `space` give `subject` the level `Administrator`. Of several faults, which one is reported is not fixed. Every other input is accepted: no name is looked up in the user database, a space may have no grant, and there may be no space.
- M2. `administrators()` and `spaces()` return what was given. `AccessMap::default()` equals `AccessMap::new` of two empty collections. Two maps are equal when both parts are equal.
- M3. `names_someone()` is true exactly when `administrators()` is not empty or some space has a grant.
- M4. A subject *matches* an identity: `Subject::User(name)` when `identity.name()` equals `name`; `Subject::Group(name)` when `identity.groups()` holds `name`. The texts are compared byte for byte. A user subject is never matched through a group, and a group subject never through the name.
- M5. An identity is an *administrator* when it is an owner, or when a subject of `administrators()` matches it.
- M6. The *level* of an identity in a space: none when `spaces()` does not hold the space; otherwise `Administrator` when the identity is an administrator; otherwise the highest level among the grants of that space whose subject matches the identity; none when no grant matches. Nothing else counts: not the grants of another space, and not the name of the space.

### The check of `AccessMap`

- Z1. `check(identity, Some(space), needed)` returns `Err(Denied::NotVisible { space })` when the identity has no level in the space. The value is the same for a space that the map does not hold and for one that it holds.
- Z2. It returns `Err(Denied::Forbidden { space, level, needed })` when the identity has the level `level` in the space and `level < needed`.
- Z3. Otherwise it returns `Ok` with a scope of one entry: the space and the level of the identity in it. The level is the level of the identity, not `needed`.
- Z4. `check(identity, None, needed)` returns `Ok` with a scope that holds exactly the spaces of the map in which the level of the identity is at least `needed`, each with that level. The scope may be empty.
- Z5. The check keeps nothing between calls and reads no clock: the same map and the same arguments give the same result.
- Z6. `Scope::new(levels)` holds those entries; `levels()` returns them; `level(space)` is the entry of that space; `into_levels()` gives them back. `Scope::default()` is empty. Two scopes are equal when their entries are equal.

### The way of a command

- D1. `admit` calls `authenticator.authenticate(caller)` once. When that returns `Err(error)`, `admit` returns `AccessError::Authentication(error)` and does not call the authorizer.
- D2. Otherwise it calls `authorizer.check(&identity, request.space(), C::LEVEL)` once. When that returns `Ok(scope)`, `admit` returns `Admitted { identity, scope }`.
- D3. When the check returns `Denied::NotVisible { space }`, `admit` returns `AccessError::NotVisible { space }`.
- D4. When the check returns `Denied::Forbidden { space, level, needed }`, `admit` returns `AccessError::Forbidden { command: C::NAME, space, level, needed }`.
- D5. `admit` does nothing else: it validates nothing, records nothing and keeps nothing. It waits only where the authenticator waits; with an authenticator that does not wait, its future is ready at the first poll.

### The answers of the API

- E1. `AccessError::code()` is `Unauthenticated` for `Authentication(UnknownUser)`, `Internal` for `Authentication(Lookup)` and `Authentication(LookupStopped)`, `NotFound` for `NotVisible` and `Forbidden` for `Forbidden`.
- E2. `ApiError::from(error)` equals `ApiError::new(error.code(), error.to_string())`, and the texts are those of section 5.7.
- E3. The text of an `AccessError` holds nothing but the user id of the caller, the name of the space that the request named, the name of the command and two levels. It never holds the cause of a failed lookup, which is reached through `source()`; never the name or a group of a user; and nothing that tells a space that does not exist from one that the caller may not see.
- E4. `AccessError::Authentication(error)` has the text of `error` and the source of `error`.

### Workspace

- W1. `crates/pero-access/Cargo.toml` gets the dependencies of section 11 and no other. `Cargo.lock` changes by the list of dependencies in the entry of `pero-access` and by one line in the entry of `pero-acceptance`; no package is new.
- W2. `scripts/check.sh` passes. No file of another crate changes, except the manifest of the acceptance tests (section 13).
- W3. No crate of the binary depends on `pero-access` after this task, so the binary does not change, and the frozen tests of every other task run unchanged.

## 7. What holds, by case

| Case | What holds | Statements |
| --- | --- | --- |
| No mapping at all: no administrator is named and no space has a grant | An owner is an administrator in every space of the map. Nobody else has a level anywhere. `names_someone()` is false; by the rule that 150 proposes for 300, the daemon then binds with the socket mode `Owner`, which admits exactly the owners | M5, M6, M3 |
| The user of the daemon | An owner. With a user entry it has its name and groups; without one, or when the lookup fails, it is `uid:<n>` | N1, N4, N8 |
| The user id 0 | The same | N1, N4, N8 |
| A user in several groups with different levels | The highest of the levels that match | M6 |
| A level given on a parent space | Nothing for the child, and the reverse | M6 |
| The personal space of a user | A space as every other: its developer has the level its grants give | M6 |
| The system space | A space without grants: administrators only | M6 |
| A space that does not exist | `NotVisible`, for an administrator too | Z1, M6 |
| A caller with no level anywhere | Authenticated. A request that names a space: `not_found`. A request that names none: admitted with an empty scope | Z1, Z4, D2 |
| A user id without a user, no owner | `unauthenticated`, whatever the request names | N5, D1 |
| The user database fails, no owner | `internal`; nothing older is used | N6, N11 |
| A user is removed from a group | The level is gone less than 60 seconds later, by the clock of the daemon | N9 |
| A grant is removed from the configuration | At the next start of the daemon (131, D21): the map never changes | D12 |

Two examples, with the map SAMPLE of the test cases: the administrators are the user `carol` and the group `ops`; `team` gives `member` to the user `alice` and to the group `leads`, and `reader` to the group `eng`; `alice-dev` gives `member` to the user `alice`; `prod` gives `reader` to the group `eng`; `system` gives nothing.

- `bob`, in the group `eng`, sends `run_start` for `team`: `forbidden`, `run_start needs the level member in the space team, and the caller has the level reader`. For `alice-dev` and for `nowhere`: `not_found`, `no space alice-dev is visible to the caller` and `no space nowhere is visible to the caller`.
- `alice`, in the group `eng`, sends `daemon_status`: the scope is `alice-dev` = `member`, `prod` = `reader`, `team` = `member`. `carol` gets five spaces, `system` among them, each with `administrator`.

## 8. Who gets what

| Task | Gets | Must not |
| --- | --- | --- |
| 133-config-access | The model of its keys: administrators are a set of `Subject`; a space has `Grants`. It builds an `AccessMap`, or returns the two collections for 300 to build one; `AccessMapError` says what is wrong, and 133 adds the place in the file | Give a meaning to a level. Copy the grants of a parent into a child (D16). Accept `administrator` in a space file (D15). Look a name up in the user database |
| 150-api-server | Nothing. It passes `Caller::Local { uid }` on | Look a user up (its I3) |
| 151-api-runs, 154-api-stub | `admit` with `AccessMap`, and an `Authenticator` over their seed: a few lines that return a seeded `Identity` for a user id, or `LocalUsers::with_lookup` with a seeded `UserLookup`. Then the stub answers B1 to B3 and B21 with the kinds and the texts of the daemon. Whether `pero-api` takes the dependency is 154’s to decide | Write the three messages a second time |
| 220, 221, 222 | An `Admitted` from the guard: `identity.actor()` for a record of who changed a workflow, `scope` for the spaces to act in. The periodic check has no caller and records `Actor::Daemon` (016, section 11) | Decide who may do what, or name a user themselves |
| 231-ops-system-space | The rule that a space without grants is for administrators only | Give the system space a grant |
| 300-assembly | Everything: `LocalUsers::new(clock, pero_platform::current_uid())`, one `AccessMap` built from the spaces of 131, the keys of 133 and the system space, and one guard that calls `admit` for every command before the code of the command | Call an authenticator or a check outside the guard. Leave a space out of the map: a space that is not in it is invisible to everyone. Bind the socket with `Everyone` while a command does not go through the guard (150, section 12) |

Notes in full are in section 14.

## 9. How it is tested

- **Other users and groups are values.** No test needs a second user, a group, root or a directory service. A test builds a `LocalUsers` with `with_lookup` and a user database of its own: a table from user id to a `pero_platform::User`, to a failure or to a panic, which counts its calls, records the thread of each, and can hold a lookup until the test lets it through. The user ids in these tests are plain numbers, 501 and 1001; none is looked up in the system.
- **Time is a `ManualClock`.** A test moves it with `advance` and `set`. No test sleeps, and none depends on how long a lookup takes.
- **A lookup is a real thread.** That is the one event of the real world in these tests. A test waits for it through a channel that the replaced lookup writes to, never by time.
- **The mapping and the check are pure.** Their tests build values and compare values, without a runtime.
- **What is left for the real system** is small: that `SystemUsers` passes on what `pero_platform::user_by_uid` returns, and that `LocalUsers::new` with it gives the user that runs the test, the user id 0 and a user id that nobody has the identities of N3 to N8. The witness is `pero_platform::user_by_uid` itself, which 014 tests against the `id` command of the system; so the expected values are read at run time and the tests hold on every machine, as any user, root included, with or without an entry for the user in the user database. These are the cases of kind I. They run wherever `scripts/check.sh` runs: on macOS in every local run, on Linux in the check of the pull request.
- **Not tested**: a directory service, a lookup that is slow in the real system, and a daemon that calls the crate, which does not exist before 300.

## 10. Later waves

Nothing of this is built. The table says where each feature of `docs/later.md` and of the concept, “Access”, plugs in, and what stays as it is.

| Feature | Plugs in | A caller of `admit` changes |
| --- | --- | --- |
| Tokens | A new variant of `Caller` (013, section 11) and an authenticator for it; `LocalUsers` reads its one variant with a pattern that stops compiling when a second one appears. A token “sets a space and an access level”: the identity gets a bound of one space and one level, and the check never gives more than the bound, so “with a token for one space the other spaces are invisible” is `NotVisible`, as today. `AuthenticationError` gets a variant for a token that is not known, with the kind `unauthenticated` | Nothing |
| The network port | A transport that builds the new `Caller` | Nothing |
| The runner and the draft level | New variants of `AccessLevel` and new values of `Command::LEVEL`, both contracts. The check compares levels in one place. The approval of a draft is the business of apply, not of access | Nothing |
| An external identity provider | A third authenticator; this is why `authenticate` waits | Nothing |
| A policy engine | A second `Authorizer`. If it needs the name of the command and not only its level, `check` gets one more argument, which `admit` has at hand as `C::NAME` | Nothing; `admit` and the implementations change |

Validation rejects the fields of these features where they could be written: in the configuration, which is 133’s, by the rule of 130 that an unknown key is refused. This crate reads no document.

## 11. Dependencies

`crates/pero-access/Cargo.toml`:

```toml
[dependencies]
pero-contracts = { workspace = true }
pero-platform = { workspace = true }
thiserror = { workspace = true }
tokio = { workspace = true, features = ["rt"] }

[dev-dependencies]
tokio = { workspace = true, features = ["macros", "rt"] }
```

| Dependency | Reason |
| --- | --- |
| `pero-contracts` | `Caller`, `AccessLevel`, `Command`, `ApiError`, `ErrorCode`, `Actor`, `SpaceName`, `Duration`, `SharedClock` |
| `pero-platform` | `user_by_uid`, `User`, `UserError`: only the platform module calls the system |
| `thiserror` | The error enums, as everywhere |
| `tokio`, feature `rt` | `spawn_blocking`, for the lookup. The feature is on in the binary already |
| `tokio`, feature `macros`, for tests | `#[tokio::test(flavor = "local")]` |

All four are in `[workspace.dependencies]` and in `Cargo.lock`. No `log`: the crate writes no record (G3). No `serde`: nothing of this crate is read from or written to a document.

### Notes for the developer

- Read the caller with a pattern that cannot fail, `let Caller::Local { uid } = *caller;`, and with no wildcard arm, so that a second variant of `Caller` stops the build of this crate.
- Start the lookup through `tokio::runtime::Handle::try_current()` and `Handle::spawn_blocking`. The free function `tokio::task::spawn_blocking` panics outside a runtime, and N7 asks for `LookupStopped` there.
- The error of the join handle, a panic of the lookup or a runtime that shuts down, is `LookupStopped`; it is not unwrapped.
- The rule of N9 is in milliseconds: `now.millis_since(t)` is at least 0 and less than 60 000.
- Hold no borrow of the kept answers across the `await` of the lookup: another call runs meanwhile (N14).

### Lightness

The crate adds no thread, no timer and no task of its own. Measured with a throwaway implementation on macOS, with the real user database and a user in 13 groups: a call that uses a kept answer takes 0.3 µs; a call that asks the system takes 53 µs, of which the lookup is 38 µs; the first call of a process takes 3 ms, because Tokio starts a thread. Tokio ends an idle thread of its pool after 10 seconds, so a daemon that nobody calls has none. A kept answer is a name and a list of group names, a few hundred bytes for every user that called in the last minute.

## 12. Known limits

- **A slow user database.** A call waits for its lookup as long as the system takes, and each such call holds one connection of the server and one thread of the blocking pool. The server of 150 keeps at most 64 connections open (`MAX_CONNECTIONS`). If a directory service hangs for the users that call, the API answers nobody once 64 of their requests wait, an owner included, until a lookup returns. A lookup whose call was dropped keeps its thread until the system returns; Tokio’s pool has at most 512 threads, and the other blocking work of the daemon shares it. The scheduler and the steps are not touched: the thread of the runtime never waits (N2). Closing this needs a limit on the wait together with one shared lookup per user id, so that a slow answer still arrives and is kept; that is more machinery than the first version carries. A6.
- **The user of the daemon is trusted in full.** So is the user id 0. This is the concept’s limitation, not a new one: a member of any space runs commands as the daemon’s user.
- **Two names for one user id.** The identity has the name that the system returns for the user id. A grant for a second name of the same id never matches.
- **A name is not a user id.** A user that is removed and whose name is given to another person passes the grants of the name on. The mapping names what an administrator writes, which is a name.
- **Access that the configuration gave is taken away by a restart** (131, D21), and access that a group gave within a minute (N9).

## 13. Files this task may touch

- `crates/pero-access/**`: the developer.
- `Cargo.lock`: the lines of W1.
- `tests/acceptance/tests/access/**`, new, and one line in `tests/acceptance/Cargo.toml`, `pero-access = { workspace = true }` under `[dev-dependencies]` before `pero-config`: the acceptance test author.
- `tasks/140-access/**`.
- `docs/open-questions.md`: the section `140-access`.

Nothing else. In particular not `crates/pero`, not `crates/pero-contracts`, not `crates/pero-platform` and not `CLAUDE.md`.

## 14. Split and notes for other tasks

### Split

None. A throwaway implementation of the whole interface has 490 lines, almost without comments, and the cases of the kinds A and I written out have 1 760 lines; one reader can take both in one session. Nothing in the task waits for another task.

### Proposed tasks

None. The task needs no change of a contract and no new function of `pero-platform`: `user_by_uid` returns the name and the groups, and `current_uid` the user of the daemon.

One thing is left to the person and is not proposed as a task: the limit on the wait for a slow user database (section 12, A6).

### Notes for other tasks

- **133.** The two keys are yours; the model is section 5.4. The administrators key gives a set of `Subject`, and the access key of a space file gives `Grants`. Your syntax must tell a user from a group and must be able to write every name the system can return: a group name can hold spaces, `@`, `\` and a dot. A space file may name `reader` and `member` only; `AccessMap::new` refuses `administrator` there (D15), and you add the place in the file to the error. Do not copy the grants of the parent into a child (D16): of everything a space file holds, access is not inherited. A space that has only a folder has no grants, so only administrators and the owners reach it; this answers the question that 131 left you, and the frozen tests of 020 hold, because the user of the daemon is an owner. Say in your design that a change takes a restart (131, D21). The keys of tokens and of the other levels stay unknown and refused.
- **150.** Nothing changes for you.
- **151, 154.** See section 8. A stub that keeps its own table of user ids and identities needs about ten lines to be an `Authenticator`.
- **220, 221, 222.** You are called with an `Admitted`. The name in a record is `admitted.identity.actor()`; do not build an `Actor::User` from anything else. A command that names no space acts in the spaces of `admitted.scope` and in no other (016, B21).
- **231.** Put the system space into the map with no grants. If it may ever get a space file, the access key must stay refused for it.
- **300.** Build one `LocalUsers` and one `AccessMap` at the start and keep them for the life of the process. The map holds every space of `Spaces::all()` of 131, each with the grants that 133 read or with none, and the system space with none. A space that is missing from the map does not exist for any caller, an administrator included. Bind the socket with `SocketAccess::Owner` while `names_someone()` is false, and with `Everyone` otherwise (150, A3); with `Owner` every caller that the server lets in is an owner, so the two rules agree. Your guard calls `admit` first and logs an `AccessError` whose `code()` is `Internal` with its chain of sources; a refusal of the other kinds is an everyday answer and no warning. The walk of `COMMANDS` that 013 asks of you needs two callers; `LocalUsers::with_lookup` gives them without a second user on the machine. The frozen tests of 020 hold without any configuration of access.
- **232-ops-install.** A daemon that is installed for several users needs the mapping in its configuration, and then the socket is open to every user of the machine; say so where a person reads it.

## 15. Assumptions

Recorded in `docs/open-questions.md`, section `140-access`, with the same numbers. A2, A3, A5, A6, A8, A9, A10 and A13 are marked there for the person.

- A1. An identity of the first version carries no spaces, although the concept lists “name, spaces, groups”: the mapping gives the spaces, behind the check function.
- A2. The user the daemon runs as is an administrator, whatever the mapping says.
- A3. The user id 0 is an administrator too.
- A4. An owner that the user database does not know, or whose lookup fails, is let in as `uid:<n>`.
- A5. An answer of the user database is used for less than 60 seconds. The number is fixed in the code; there is no setting.
- A6. A call waits for the user database without a limit, and two calls do not share a lookup.
- A7. Names are compared exactly. The mapping names users and groups by name only, never by number.
- A8. Of several grants the highest counts; no grant lowers a level.
- A9. A space cannot give the level `administrator`.
- A10. Access is not inherited from the parent space, in either direction.
- A11. The system space reaches the crate as a space without grants; the crate knows no name of a space.
- A12. A personal space gives its developer nothing by its name.
- A13. A caller that is no owner and whose lookup fails is refused with `internal`; an older answer is never used in its place.
- A14. A request of a caller without a user is `unauthenticated` also when it names no space.
- A15. The message of `forbidden` names the level of the caller and the level the command needs.
- A16. The check function does not wait. An implementation that must wait changes the trait and `admit`, and no command.

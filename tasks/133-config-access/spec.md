# 133-config-access: specification

Design iteration 1. Board line: “Proposed by 130 design review 1: no config task defined the keys that 140 reads. The access mapping of identities and groups to spaces with a level, and the administrators keys, in the configuration; 140 takes the mapping as a value and needs no new dependency”. Part: Config and spaces, crate `pero-config`. Depends on 131 and 140.

Task 136-config-open changed one statement of this specification, W3: the crate `pero-config` depends on `pero-platform` from 136 on. The old and the new text stand in section 7 of `tasks/136-config-open/spec.md`. This file holds the new text, and it holds from the merge of 136.

This task builds on 130, 131, 132 and 140. A statement of another task is cited with the number of the task in front, as “130 G1” or “131 S7”; a statement without such a number is one of this file.

## 1. Scope

In scope:

- One more key of the main file, `administrators`, which names the administrators of the daemon: users and groups of the operating system, by name.
- One more key of a space file, `access`, which gives users and groups a level in that space: `reader` or `member`.
- What the crate returns for them, as plain data of its own: `Config::administrators()`, `Space::access()` and the type `AccessSubject`.
- The checks of both keys, with three new variants of `ValueError`.
- What a missing key means, where a personal space gets its user from, when a change takes effect, and which part of the questions about the socket of a daemon with several users is decided here (section 10).
- One frozen test and no code for a finding of the backlog: every row of `SETTINGS` is read (130, code review 1, finding 5).

Out of scope, each with its owner:

- Turning the data into the `AccessMap` of 140, building the authenticator and the guard, and calling them: 300. Nothing of this task is wired into the binary.
- Looking a name up in the user database: the authenticator of 140, at the time of a call. This crate never asks the system who a name is.
- The meaning of a level and the check function: 140.
- The mode of the socket file and when a daemon opens its socket to every user: 150 and 300, with the rule of 140 (its section 14). The change of a mode that does not follow a link: 018. This task adds no setting for either (D19).
- A share of the connections for each user: a task of `pero-api` that this design proposes (section 10).
- Tokens, the runner level and the draft level: later waves. Their keys and their level texts stay unknown and refused (D20).
- Reading the configuration again while the daemon runs: nobody builds it in the first version (131 D21).
- Writing the two keys from `pero install`: 232. The documentation for a person: 302.
- The backlog of `sources.rs` (134, code review 1, findings 1 to 6 and 8): not taken, because this design does not touch that file (D21).

## 2. Decisions

Each decision names where it comes from. “Assumption” marks what the concept does not say; those are listed in section 11 and in `docs/open-questions.md`.

- **D1. Two keys, each in one place.** `administrators` is a key of the main file and of nothing else. `access` is a key of a space file and of nothing else. Reason: the concept, “Layout on disk and configuration” (“Daemon-wide settings such as the socket path and the roots exist only in the main file; the parent and access exist only in the space file”), and “Access to spaces” (“The daemon configuration lists, for each space, which identities or groups have access and with which level, and names the administrators”). Who is an administrator is a fact of the daemon and not of one space, so it is a daemon-wide setting. The names of the keys are an assumption (A1).
- **D2. The main file gives no access to all spaces.** There is no key of the main file that gives a level in every space, and `access` is not a setting with a default (131 D6 lists those, and access is not among them). Reason: the concept sentence of D1, which keeps access out of the main file; and `CLAUDE.md`, “Design rules” (“The daemon acts only within the spaces the caller has access to”): a default that opens every space, also the spaces that are added later, is the opposite of naming who may do what. An administrator is the one who reaches every space. Assumption A2.
- **D3. The form of `administrators`.** A table with the keys `users` and `groups`, each an array of names. Reason: 140, section 14, the note for 133 (“Your syntax must tell a user from a group and must be able to write every name the system can return: a group name can hold spaces, `@`, `\` and a dot”). Two keys tell the kinds apart without a mark inside the name, so no name needs an escape of ours and every text that TOML can write is a name. An administrator has no level to state, so a list is enough. Assumption A3.
- **D4. The form of `access`.** A table with the keys `users` and `groups`, each a table from a name to a level. Reason: as D3 for the two kinds. With the name as the key, one line reads “who gets what”, the TOML reader itself refuses a subject that stands twice in one table, and a level of a later wave is a new text of a value and no new key. With the level as the key, a name could stand under two levels and would need a rule of ours. Assumption A3.
- **D5. A name is a text that is taken as it is written.** The empty text and a text with a control character are refused; every other text is a name, byte for byte: nothing is trimmed, and no case and no Unicode form is changed. A name is never looked up, so a name that no user and no group has is accepted and gives nobody anything. The configuration names by name and never by number: a text of digits is a name. Reason: 130 V3, the rule for a text of the configuration; 140, section 8 (“Look a name up in the user database” stands under what 133 must not do) and section 14 (an empty name is among what `AccessMap::new` refuses, so it is refused here first); 140 compares the name that the system returns with the name of the mapping, so a name that differs in one byte fails closed. A check against the user database would make the start of the daemon wait for a directory service and would refuse a valid file on the day a group is renamed. Assumption A4.
- **D6. A space gives two levels.** `reader` and `member`, the texts of `AccessLevel::as_str`. The text `administrator` is refused with a message of its own that says where the administrators are named; every other text is no level. Reason: the concept, “Access to spaces” (“Administrator: all spaces and the daemon settings”), 140 D15 (no administrator level in one space, and `AccessMap::new` refuses one), and its note for 133 (“what `AccessMap::new` refuses, you refuse first, where the person reads the fault, with the place in the file”).
- **D7. Each thing is said once; a conflict between a user and a group is none.** A name twice in one list of `administrators` is refused. A subject twice in one table of `access` is refused by the TOML reader, as a key that comes twice. The same text as a user and as a group names two subjects. A user and one of its groups with different levels in one space are both accepted, and so is an administrator that a space also names: 140 gives the caller the highest level (its D14, “Of several grants the highest counts”), so nothing here has to choose. Reason for the refusal in a list: who takes one of two equal lines out of a list believes that the administrator is gone, and it is not. Assumption A5.
- **D8. Access is the own value of a space and is never inherited.** `Space::access()` is what the space’s own file says. A child gets nothing from its parent, a parent nothing from its child, and the main file gives nothing (D2). Reason: the concept, “Space inheritance” (“What is inherited: variables, secrets, pools and the time zone”), which does not list access; 140 D16 and its note for 133 (“Do not copy the grants of the parent into a child: of everything a space file holds, access is not inherited”). The sentence of the same section, “The parent is set by an administrator …, because it grants access”, speaks of what a child reads through its parent, the values and the secrets that 131 and 132 built, and not of a level in the parent.
- **D9. A space that names nobody is reached by the administrators and the owners of the daemon only.** That holds for a space without the key, for a space with an empty table, and for a space that has only a folder in the spaces root and so no space file. Giving somebody a level in such a space means writing a space file for it. The system space has no space file (131 S4) and so never an `access` key. Reason: 140, section 14 (the note for 133 answers the question that 131 left: “A space that has only a folder has no grants, so only administrators and the owners reach it”); the frozen tests of 020 hold, because the user the daemon runs as is an owner (140 D6). Assumption A2.
- **D10. A mapping cannot name a space that does not exist.** The access to a space stands in the file of that space, and a space file makes its space (131 D8). So the question “what if the mapping names an unknown space” has no case in this design; the nearest fault, a file whose name is no space name, is 131 S4.
- **D11. A personal space gets its user from its space file.** An administrator writes the file of the space, with the management mode, the parent, the schedule default and the user under `access.users`. There is no key `owner`, and no rule that reads a user out of the name of a space. Reason: the concept, “Access to spaces” (“An administrator sets this, not the user”) and “Development on a shared machine” (“they share one daemon and each has a personal space”), which names no other way in which a space gets its user. A rule by name would give access without a line that says so. Assumption A6.
- **D12. No environment variable sets either key.** `SETTINGS` gets no row, so `PERO_DAEMON_ADMINISTRATORS` and `PERO_DAEMON_ACCESS` are unknown variables (130 E2). Reason: 131 D6 and M2 (a table has no variable); a variable holds one text, and a list of names in one text needs a separator that a name may hold; and who has which level should stand in the files that an administrator reviews, not in the environment of a service. This is also the answer to the backlog finding about rows and variables as far as this task goes: it adds no row, so it adds no row that could be accepted and ignored. T1 closes the finding for the rows that exist.
- **D13. Both loads read and check `administrators`.** `ClientConfig::load` accepts the key and checks it exactly as `Config::load` does; `ClientConfig` gets no method for it. Reason: 130 C1, which case 46 of 130 holds: for arguments that fail one of the steps 1 to 5 of 130 G1, both loads return the same error. 130, section 10, left the choice to this task; one main file with two readings would be the surprise. What follows is marked for the person (A7): a fault in the key stops every command of a client, and the names of the administrators can be read by everybody who may read the main file.
- **D14. The checks come last in their file.** In the main file `administrators` is checked after `notify`, the last value of 130 G1, step 3 (131 M5). In a space file `access` is checked after `secrets_file`, the last value of 131 S7 (132 K2). Inside a key the order is fixed by the specification and not by the file: users before groups. Reason: 130 and 131, section 10 (“Put your checks … after those of this task”); the entries of a table are checked in the byte order of their keys, as 131 K4 does.
- **D15. The crate returns plain data of its own.** A subject is `AccessSubject`, a kind and a name; the administrators are a set of subjects; the access of a space is a map from a subject to an `AccessLevel` of the contracts. `pero-config` does not depend on `pero-access`. Reason: 140, section 14 (“You do not use the types of this crate, and `pero-config` gets no dependency on `pero-access`, which would bring `pero-platform` and Tokio with it”), and 130, section 10. 300 turns the data into the `Subject`s and `Grants` of 140 with six lines (section 10).
- **D16. What a load returns always builds a map.** No subject that a load returns has an empty name, and no space gives the level `administrator`. So `AccessMap::new` over the data of a successful load never fails, and a failure of it is a fault of the assembly and not of a file. Reason: 140, section 14.
- **D17. Three variants of `ValueError`, none of `ConfigError`.** A refused name uses the variants that 130 has for a text, `Empty` and `ControlCharacter`. New are `NotAnAccessLevel`, `AdministratorLevel` and `NamedTwice`. A fault of the form, such as a key that is unknown or a value of the wrong TOML type, is `ConfigError::File`, as for every other key (130 F2). Reason: `CLAUDE.md`, “Errors”; 130 D20 and 131, section 10 (later tasks add variants).
- **D18. A change takes effect at the next start of the daemon.** That holds for giving and for taking away, for a level in a space and for an administrator. Reason: 130 D16 and 131 D21 (the configuration is read once, at the start; nothing reads it while the daemon runs). The one thing that acts without a restart is the system: a user who leaves a group loses what that group gave within a minute (140, its A5). So naming groups is the way to take access away from a person without a restart. 131 and 140 have marked this for the person; A8 points to them.
- **D19. The configuration has no setting for the socket of a daemon with several users.** No key and no variable sets the mode of the socket file, a group for it, or a switch that opens it. Whether the socket is open to every user follows from the mapping alone, by the rule of 140. Reason: 150, its A3 (“There is no setting for the mode and none for a group”); `CLAUDE.md`, “few moving parts”. Section 10 says, question by question, what this task decides about the socket and what stays with 300.
- **D20. The later waves keep their door.** A token becomes a third key beside `users` and `groups`, or a key of its own; the runner level and the draft level become two more texts of a level. Until then `tokens` is an unknown key and `runner` and `draft_author` are no levels, so nothing of the second wave is accepted and ignored. Reason: `CLAUDE.md`, “Scope” (“Validation rejects the YAML fields of these features”); for the configuration, 140, section 10 (“in the configuration, which is 133’s, by the rule of 130 that an unknown key is refused”).
- **D21. From the backlog.** Taken: 130, code review 1, finding 5, as the frozen case 41 and statement T1, with no change of code. Not taken: 134, code review 1, findings 1 to 6 and 8, which are tests and comments of `sources.rs`; this design does not touch that file, and they stay for 135 or a later task of the crate.
- **D22. One pull request.** About 200 lines of code with their documentation, one new module, and 41 acceptance cases. No split.

### What earlier tasks asked of this one

| Asked by | What | Where it is answered |
| --- | --- | --- |
| 130, section 10 (the note for 133), D26 | Define both keys; return plain data with `AccessLevel` and `SpaceName`; say whether a client checks the key; say whether there is a variable | D1, D15, D13, D12 |
| 130, design review 2, finding 6; 130 D16 | Say when a change of the administrators or of the access takes effect | D18 |
| 131, section 10 (the note for 133) | A restart also for an access that is taken away; who reaches a space that has only a folder | D18, D9 |
| 140, sections 8 and 14 (the notes for 133) | No dependency on `pero-access`; refuse first what `AccessMap::new` refuses; a syntax for every name; no grants copied from a parent; the restart; the socket; the keys of later waves stay refused | D15, D16, D3 to D5, D8, D18, D19, D20 |
| 140, design review 2, F19, F20, F21 | What of the conditions for an open socket is this task’s | Section 10 |
| 150, section 12 (the note for 133 and 300), A3; design review 1, findings 2 and 7 | Which access the daemon binds with; the folder of the socket; limits for each user | D19, section 10 |
| 130, code review 1, finding 5 | Rows of `SETTINGS` and variables | D12, D21, T1 |
| 134, code review 1, findings 1 to 6 and 8 | Tests and comments of `sources.rs` | Not taken (D21) |

## 3. What this task adds and what it changes

Added:

- One key of the main file, `administrators`, and the method `Config::administrators`.
- One key of a space file, `access`, and the method `Space::access`.
- The type `AccessSubject`.
- Three variants of `ValueError`. `ConfigError` gets none.

Changed, all by extension:

- 130 G1, step 3: the values of the main file go on, after `notify`, with `administrators` (M7). The main file gets one more key (130, section 5.2; 131, section 5.1).
- 131 S7: the checks of one space file go on, after `secrets_file`, with `access` (S7). A space file gets an eleventh key (131, section 5.2; 132, section 5.1).
- `ClientConfig::load` accepts the key `administrators` and checks it (D13).
- Two `Config` values that differ only in `administrators()` are not equal, and two `Space` values that differ only in `access()` are not equal.
- The documentation of the crate.

Not changed: every signature of 130, 131, 132 and 134; `SETTINGS`, which keeps its rows; `ConfigError`; 130 G2 to G5 and 131 Z2 to Z6, which hold with the two keys (G1 to G4 below); the dependencies of the crate; `crates/pero-config/Cargo.toml`.

The frozen acceptance tests of 130, 131, 132 and 134 pass unchanged, and no frozen case has to change:

- No frozen case uses `administrators`, `access` or another name of this task as a key or a variable that the first version does not know. 130 and 131 say so in their section 10, and a search of `tests/acceptance/tests/config_main`, `config_spaces`, `config_secrets` and `config_sources` for `access` and `admin` finds nothing.
- The surface tests of 130 and 131 ask that `Config`, `Space`, `Spaces` and `ValueError` are `Debug + Clone + PartialEq + Eq + Send + Sync + 'static`. A set and a map of texts and levels, and three variants that hold texts, keep that.
- No frozen test matches an error enum exhaustively or counts the rows of `SETTINGS` (131, section 10; 132, section 10).
- Case 55 of 130 reads the sources of the crate for six texts (130 W4), and case 81 of 010 for the texts of 132 W5. The new file keeps both rules (W5).
- Checked with a throwaway implementation of this specification (`notes.md`): the tests of `config_main`, `config_spaces`, `config_secrets` and `config_sources` and the unit tests of the crate pass against it, except case 55 of 130, which could not find the sources from the place of the copy.

Outside the crate:

- `docs/open-questions.md` gets the section `## 133-config-access`.
- By the acceptance test author: the new test target `tests/acceptance/tests/config_access/`. It needs nothing new in `tests/acceptance/Cargo.toml`: `pero-config`, `pero-access`, `pero-contracts`, `pero-platform` and `tempfile` are there. `Cargo.lock` does not change.
- `CLAUDE.md`, the root `Cargo.toml`, `clippy.toml`, `scripts/check.sh`, the contracts crate, `pero-access`, `pero-platform`, `pero-api` and the crate `pero` do not change. No contract change is needed.

## 4. Layout and ownership

Everything public is exported from the crate root, and no module is public (130, section 4). The developer chooses the files. Advice: one new private module, `access`, with the type `AccessSubject`, the two private types that the TOML reader fills and the two checks; `file.rs` and `load.rs` change by the key, the value and the method of the main file, `spaces.rs` by those of a space file, `error.rs` by the three variants, and `src/lib.rs` by the lines that declare and export. The tables of both keys are read through the wrapper that refuses an array in the place of a table, as the tables of 131 are (`TableOnly`), and the private types refuse unknown fields.

The documentation of the crate says what this task built. Its sentence “Not built here: the access to a space and the administrators belong to task 133” goes.

## 5. Interface

This task adds no command, so no exit code, and no file that Pero writes: the main file and the space files are written by a person and read by the daemon.

### 5.1 The key of the main file

```toml
[administrators]
users = ["carol"]
groups = ["ops", "Domain Admins"]
```

| Key | TOML type | Meaning |
| --- | --- | --- |
| `administrators` | table | Who is an administrator of this daemon. Optional; without it nobody is named |
| `administrators.users` | array of strings | Names of users. Optional |
| `administrators.groups` | array of strings | Names of groups: every user in such a group is an administrator. Optional |

The key has no variable and no default other than “nobody”. The user the daemon runs as and the user id 0 are administrators without being named (140 D6); the key adds to them and cannot take them away.

The other forms of TOML give the same value:

```toml
administrators = { users = ["carol"], groups = ["ops", "Domain Admins"] }
```

```toml
administrators.users = ["carol"]
administrators.groups = ["ops", "Domain Admins"]
```

### 5.2 The key of a space file

```toml
[access.users]
alice = "member"
"bob@corp.example" = "reader"

[access.groups]
eng = "reader"
'CORP\data leads' = "member"
```

| Key | TOML type | Meaning |
| --- | --- | --- |
| `access` | table | Who has a level in this space. Optional; without it the space names nobody (D9) |
| `access.users` | table, name to string | For each user that is named, the level: `reader` or `member`. Optional |
| `access.groups` | table, name to string | For each group that is named, the level of every user in it. Optional |

A name that is no bare key of TOML is written in quotes: a name with a space, a dot, `@`, `\`, `:` or a letter outside ASCII. A bare key holds ASCII letters, digits, `-` and `_`; a bare key with a dot, such as `first.last = "member"`, is read by TOML as a table and is refused (S3), so that name is written `"first.last"`.

The key is not inherited and has no default in the main file (D2, D8). The other forms of TOML give the same value:

```toml
access = { users = { alice = "member" }, groups = { eng = "reader" } }
```

```toml
access.users.alice = "member"
access.groups.eng = "reader"
```

### 5.3 Public items

All exported from the crate root of `pero-config`.

```rust
/// Whom an access rule of the configuration names: a user or a group of the operating
/// system, by name. The name is the text of the configuration, byte for byte; nothing has
/// looked it up.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AccessSubject {
    /// The user of this name.
    User(String),
    /// Every user in the group of this name.
    Group(String),
}

impl AccessSubject {
    /// The name, of either kind.
    pub fn name(&self) -> &str;
}

impl Config {
    /// The setting `administrators`: the subjects that the main file names as
    /// administrators of the daemon. Empty without the key.
    pub fn administrators(&self) -> &std::collections::BTreeSet<AccessSubject>;
}

impl Space {
    /// The setting `access`: the level that the space's own file gives each subject, which
    /// is `Reader` or `Member` and never `Administrator`. Empty without the key and for a
    /// space without a space file. It is the own value of the space: nothing comes from
    /// its parent or from the main file.
    pub fn access(
        &self,
    ) -> &std::collections::BTreeMap<AccessSubject, pero_contracts::api::AccessLevel>;
}
```

The order of the variants is part of the interface: `User` comes before `Group`, so a set or a map of subjects holds the users first and then the groups, each in the byte order of their names (R4).

`ClientConfig` gets no method. `SETTINGS` gets no row. There is no constructor and no check function for a subject: the variants are public, and a value that a test or 300 builds by hand is not checked by anything of this crate; the promise of R1 is about what a load returns.

### 5.4 Errors

`ValueError` gets three variants, after those of 130, 131 and 132, which do not change:

```rust
pub enum ValueError {
    // … the variants of 130, 131 and 132 …

    /// The level of an entry of `access` is no level that a space gives.
    #[error("{value:?} is not an access level of a space: expected reader or member")]
    NotAnAccessLevel {
        /// The text of the value.
        value: String,
    },

    /// An entry of `access` gives the level `administrator`.
    #[error(
        "a space does not give the level administrator: the administrators are named in the main file, under the key administrators"
    )]
    AdministratorLevel,

    /// A name stands twice in one list of `administrators`.
    #[error("{value:?} is named twice")]
    NamedTwice {
        /// The name.
        value: String,
    },
}
```

None of the three has a `source()`. Which error reports what:

| Fault | Error |
| --- | --- |
| A key or a table that is no key of its file or of its table; a value of the wrong TOML type; a key or a table that comes twice | `ConfigError::File` (130 F2, F3; M3, S3) |
| A name that is empty | `ConfigError::Value` with `ValueError::Empty` |
| A name with a control character | `ConfigError::Value` with `ValueError::ControlCharacter { value }` |
| A name twice in one list of `administrators` | `ConfigError::Value` with `ValueError::NamedTwice { value }` |
| The level `administrator` in a space file | `ConfigError::Value` with `ValueError::AdministratorLevel` |
| Another text that is no level | `ConfigError::Value` with `ValueError::NotAnAccessLevel { value }` |
| A variable `PERO_DAEMON_ADMINISTRATORS` or `PERO_DAEMON_ACCESS` | `ConfigError::UnknownVariable` (130 E2) |

In a `ConfigError::Value` of this task, `setting` is `administrators` or `access`, the top-level key, and the origin is `ValueOrigin::File` with the path of the file as 130 and 131 give it, and the place of the text that is refused (M4, S4, S5). A user name and a group name are no secrets; an error names them.

## 6. Behaviour

### Names

- N1. A *name* is the text of one TOML string: an element of `administrators.users` or of `administrators.groups`, or a key of `access.users` or of `access.groups`. It is the text that the TOML reader gives: for a basic string and for a key in double quotes with the escapes of TOML resolved, for a literal string and a key in single quotes the text between the quotes, and for a bare key the key.
- N2. A name is refused when it is the empty text (`ValueError::Empty`), or when it holds a control character, which is a character for which `char::is_control` is true (`ValueError::ControlCharacter` with the text). These are the two rules of 130 V3.
- N3. Every other text is a name and is taken exactly as it is: nothing is trimmed, no case is changed, no Unicode form is changed, and no length is asked beyond the bound of the file. So a single space, ` carol ` with its two spaces, `CORP\dave`, `erin@corp.example`, `first.last`, `uid:1000`, `1001` and `root` are names; `carol` and `Carol` are two names; and `é` written as U+00E9 and as `e` followed by U+0301 are two names.
- N4. A name is never looked up. No call of this crate asks the system about a user or a group, so a name that nobody has is accepted, and a text of digits is a name and not a number of a user or of a group.
- N5. A name under `users` is the subject `AccessSubject::User(name)`, and a name under `groups` is `AccessSubject::Group(name)`. The same text may stand under both; those are two subjects.

### The administrators

- M1. `administrators` is a key of the main file. In a space file it is an unknown key (131 S5): `ConfigError::File` whose message starts with ``unknown field `administrators` ``.
- M2. Its value is a table with at most the keys `users` and `groups`, each an array of strings, in every form of TOML that writes a table (section 5.1). Without the key, with a table that has no key, and with arrays that have no element, nobody is named: `Config::administrators()` is empty. One of the two keys may stand alone.
- M3. These are faults of 130 F2, reported as `ConfigError::File` with the place and the message of 130 F3: an `administrators` that is no table, which includes an array, also an array of two arrays; a key of the table other than `users` and `groups`, whose message starts with `unknown field`, a space and the key between two grave accents, at the place of the first character of that key; a `users` or a `groups` that is no array; an element that is no string, for which only the line is fixed; and a key or a table that comes twice, for which only the line is fixed and is that of the second. For a value of the wrong type that is written with a table header, as `[administrators.users]` and `[[administrators]]` are, only the variant is fixed.
- M4. Every element is a name (N1) and is checked by N2. A name that is refused is `ConfigError::Value` with the setting `administrators`, the `ValueError` of N2 as the source, and `ValueOrigin::File` with the path of the main file as it was given and the place of the first character of the element, which is the quote that opens it (131 K1).
- M5. A name that stands twice in one array is `ConfigError::Value` with the setting `administrators` and `ValueError::NamedTwice` with the name, at the place of the later of the two elements. Names are compared byte for byte. The same text in `users` and in `groups` is not twice (N5).
- M6. The order of the checks inside the key: the elements of `users` in the order of the array, then the elements of `groups` in the order of the array, whatever the order of the two keys in the file. For each element N2 comes first and then M5. The first fault is reported.
- M7. The place of the key in 130 G1: `administrators` is the last value of step 3, after `notify` (131 M5). So a value of the main file that 130 or 131 refuses is reported before a fault of M4 or M5; a fault of M4 or M5 is reported before an unknown variable (step 4) and before a variable with a refused value (step 5); and a fault of M3 belongs to step 2 and is reported before every value.
- M8. No variable sets the key. A variable `PERO_DAEMON_ADMINISTRATORS`, `PERO_DAEMON_ACCESS` or `PERO_DAEMON_ADMINISTRATORS_USERS` that is set is `ConfigError::UnknownVariable` with its name (130 E2), for both loads. `SETTINGS` has no row whose name is `administrators` or `access` and no row with one of these variables.
- M9. `ClientConfig::load` accepts the key and checks it as `Config::load` does: for the same arguments both return the same error for a fault of M3, M4 or M5 (130 C1). With a valid key the client load returns what it returns without the key.
- M10. `Config::administrators()` holds one subject for every name of the key (N5) and nothing else. Two `Config` values are equal only when their administrators are equal. The order of the elements, the order of the two keys and the form of TOML do not show in the value.
- M11. No other value of a `Config` depends on the key. 130 I2 holds for a main file with the key: the `path` line in front of it changes `path` and nothing else.

### The access to a space

- S1. `access` is a key of a space file. In the main file it is an unknown key (130 F2): `ConfigError::File` whose message starts with ``unknown field `access` ``, from both loads.
- S2. Its value is a table with at most the keys `users` and `groups`. Each is a table whose keys are names and whose values are strings, in every form of TOML that writes a table (section 5.2). Without the key, with a table that has no key, and with tables that have no entry, the space names nobody: `Space::access()` is empty. One of the two keys may stand alone.
- S3. These are faults of 130 F2, reported as 131 S5 says for a space file, as `ConfigError::File` with the path of the space file and the place and the message of 130 F3: an `access` that is no table, which includes an array, also an array of tables; a key of the table other than `users` and `groups`, whose message starts with `unknown field`, a space and the key between two grave accents, at the place of the first character of that key; a `users` or a `groups` that is no table; a level that is no string, at the place of the first character of the value when it is written after `=`; and a key or a table that comes twice, for which only the line is fixed and is that of the second. TOML compares keys after it has read them, so `alice` and `"alice"` in one table are one key twice. A bare key with a dot, as in `first.last = "member"`, is read by TOML as a table in the place of a level and is such a fault too; for it, and for every value of the wrong type that is written with a table header, only the variant is fixed.
- S4. Every key of `users` and of `groups` is a name (N1) and is checked by N2. A name that is refused is `ConfigError::Value` with the setting `access`, the `ValueError` of N2 as the source, and `ValueOrigin::File` with the path of the space file and the place of the first character of the key, which for a key in quotes is the quote that opens it (131 K1).
- S5. The value of an entry is the level. The text `reader` gives `AccessLevel::Reader` and the text `member` gives `AccessLevel::Member`. The text `administrator` is `ConfigError::Value` with the setting `access` and `ValueError::AdministratorLevel`. Every other text is `ConfigError::Value` with the setting `access` and `ValueError::NotAnAccessLevel` with the text. Texts are compared byte for byte, so `Member`, `reader` with a space after it, the empty text, `admin`, `runner` and `draft_author` are no levels. The place is that of the first character of the value, which is the quote that opens it.
- S6. The order of the checks inside the key: the entries of `users` in the byte order of their names, then the entries of `groups` in the byte order of their names, whatever the order in the file (as 131 K4). For each entry the name comes first (S4) and then the level (S5). The first fault is reported.
- S7. The place of the key in 131 S7: `access` is checked after `secrets_file` (132 K2), so it is the last value of a space file, and every fault of 131 S7 and of 132 K2 in the same file is reported first. In 131 Z1 it belongs to step 3: a fault of `access` is reported before a fault of a space file that follows in the byte order of the names, before a failure of the listing of the spaces root (step 4) and before a fault of a parent (step 5). A fault of S3 belongs to the reading of the file and is reported before every value of that file.
- S8. `Space::access()` is the own value of the space: one entry for every entry of the two tables of its own file, with the subject of N5 and the level of S5, and nothing else. Nothing comes from the parent of the space, from a child or from the main file. A space that has no space file has no entry.
- S9. A space file that holds the key and nothing else is a space file like every other: it makes its space (131 D8), which is folder-managed and has the values of the defaults.
- S10. No other value of a `Space` depends on the key. Two `Space` values are equal only when their access is equal, and so are two `Spaces` values. The order of the entries, the order of the two tables and the form of TOML do not show in the value.
- S11. The system space gets no access from a file: a space file named `system.toml` is `ConfigError::ReservedSpace` and is not opened (131 S4), whatever it holds.
- S12. `Config::load` and `ClientConfig::load` read no space file (130 G2): a fault of `access` fails `Spaces::load` and neither of them.

### What comes out

- R1. In every `Config` that a load returns, every subject of `administrators()` has a name that N2 accepts. In every `Spaces` that `Spaces::load` returns, every subject of every `access()` has such a name, and every level is `AccessLevel::Reader` or `AccessLevel::Member`.
- R2. So the mapping of 140 can always be built from a successful load. With `AccessSubject::User(n)` turned into `pero_access::Subject::user(n)` and `AccessSubject::Group(n)` into `Subject::group(n)`, `AccessMap::new` returns `Ok` for the administrators of the `Config` and a map that holds every space of `Spaces::all()` with the entries of its `access()`, with or without further spaces that have no entry, such as the system space. The map that is built equals the map that the same names and levels give when they are written by hand.
- R3. A configuration *names nobody* when `Config::administrators()` is empty and `Space::access()` is empty for every space of `Spaces::all()`. For the map of R2 that is exactly the case in which `names_other_than(x)` is false for every text `x`, the empty text among them; with one name anywhere, `names_other_than("")` is true.
- R4. `AccessSubject` is ordered with every user before every group, and inside a kind by the byte order of the names. `administrators()` and `access()` are iterated in that order.
- R5. `AccessSubject::name()` returns the name of either kind, unchanged. Two subjects are equal when their kinds and their names are equal. The `Debug` text of a subject is that of the derive: `User("alice")`, `Group("eng")`.

### The table of settings

- T1. Every row of `SETTINGS` is read. For each row, a load without a main file and with exactly one variable, the variable of the row set to the text of the one character U+0001, fails with `ConfigError::Value` whose `setting` is the name of the row and whose origin is `ValueOrigin::Variable` with the variable of the row. That holds for `Config::load` and for `ClientConfig::load`. So no row is accepted and ignored (130, code review 1, finding 5). The merged code keeps this already; the statement freezes it.

### General rules

- G1. No input makes a load panic: no text of the two keys in a main file or in a space file (130 G4, 131 Z4).
- G2. Every message of section 5.4 starts in lower case and has no full stop at its end. The chain of an error of this task is one line without a control character, whatever name or level the file holds (130 G5, 131 Z5).
- G3. The two keys ask nothing more of the file system than 130 G2 and 131 Z2 say, and nothing of the user database. Nothing is kept between two loads: a load after a file was replaced gives the values of the new file (130 G3, 131 Z3).
- G4. Nothing of the process is read: not the environment, the user, the groups of the process or the current directory (130 W4, 131 Z6). No clock is needed, and none is taken.
- G5. The crate writes no log and prints nothing for the two keys. A name that no user has is not reported by this crate (N4).

### Workspace

- W1. `scripts/check.sh` passes in the task worktree.
- W2. The frozen acceptance tests of 130, 131, 132 and 134 are unchanged and pass: `git diff --exit-code main -- tests/acceptance/tests/config_main tests/acceptance/tests/config_spaces tests/acceptance/tests/config_secrets tests/acceptance/tests/config_sources` shows nothing, and `cargo test -p pero-acceptance --test config_main --test config_spaces --test config_secrets --test config_sources` passes.
- W3. `crates/pero-config/Cargo.toml`, the root `Cargo.toml`, `tests/acceptance/Cargo.toml` and `Cargo.lock` are unchanged. The dependencies of the crate outside tests are `jiff`, `pero-contracts`, `pero-platform`, `serde`, `thiserror` and `toml`, and nothing else: not `pero-access` or `log`. (Text of 136: `pero-platform` joined the list, for the open of a file, and it brings `libc` and `tokio` into the dependency tree; the old sentence had five names and excluded `pero-platform` and `tokio`. 136 D7 and W2.)
- W4. The branch changes only files that section 9 lists.
- W5. 130 W4 and 132 W5 hold for every file below `crates/pero-config/src`, the new one too: no line there that is no comment line names `env::var`, `env::home_dir`, `env::current_dir`, `env::set_var` or `env::remove_var`, and no file holds the text `unsafe_code` or `target_os`, in a comment either.
- W6. Every public item has a documentation comment with the meaning that section 5 gives it. The documentation of the crate says what this task built and no longer says that the access is not built.
- W7. `SETTINGS` and `ConfigError` are as on main: no row and no variant is added, removed or changed.

## 7. Examples

A daemon on a shared machine, with a team space that follows a folder, a personal space of one developer, and a production space that the team may read. `carol` and the members of the group `ops` are administrators.

`/etc/pero/pero.toml`:

```toml
spaces_root = "/srv/pero/spaces"
apps_root = "/srv/pero/apps"
data_root = "/var/lib/pero"
socket = "/run/pero/pero.sock"

[administrators]
users = ["carol"]
groups = ["ops"]
```

`/etc/pero/spaces.d/team.toml`:

```toml
[access.users]
alice = "member"

[access.groups]
eng = "reader"
leads = "member"
```

`/etc/pero/spaces.d/alice-dev.toml`, the personal space of `alice`, written by an administrator:

```toml
managed_by = "api"
parent = "team"
schedules_on = false

[access.users]
alice = "member"
```

`/etc/pero/spaces.d/prod.toml`:

```toml
[access.groups]
eng = "reader"
```

What the crate returns: `Config::administrators()` is `{User("carol"), Group("ops")}`. `access()` of `team` is `{User("alice"): Member, Group("eng"): Reader, Group("leads"): Member}`, of `alice-dev` it is `{User("alice"): Member}`, and of `prod` it is `{Group("eng"): Reader}`. A folder `/srv/pero/spaces/demo` without a space file is a space whose `access()` is empty.

What 140 makes of it, once 300 has built the map: `alice`, who is in the group `eng`, is a member of `team` and of `alice-dev` and a reader of `prod`. `bob`, who is in `eng` too, is a reader of `team` and of `prod` and does not see `alice-dev`: the parent gives him nothing there, and the child gives `alice` nothing in `team` that the file of `team` does not give. Nobody but `carol`, the members of `ops`, the user the daemon runs as and the user id 0 sees `demo` and the system space.

The chains of four errors, each one line. The first is that of the main file above with `users = ["carol", "carol"]` on its line 7; the others are those of a `prod.toml` that gives `carol` the level `administrator` on its line 3, that gives the group `eng` the level `admin` on its line 2, and that has an entry with the key `""` on its line 2:

```text
the setting administrators is not valid in the configuration file /etc/pero/pero.toml, line 7, column 19: "carol" is named twice
the setting access is not valid in the configuration file /etc/pero/spaces.d/prod.toml, line 3, column 9: a space does not give the level administrator: the administrators are named in the main file, under the key administrators
the setting access is not valid in the configuration file /etc/pero/spaces.d/prod.toml, line 2, column 7: "admin" is not an access level of a space: expected reader or member
the setting access is not valid in the configuration file /etc/pero/spaces.d/prod.toml, line 2, column 1: the value is empty
```

## 8. Dependencies

None is new: not to the workspace, not to the crate, not to the acceptance crate. `crates/pero-config/Cargo.toml` does not change.

The crate still does not depend on `pero-access`, `pero-platform`, Tokio, `clap` or `log`. `AccessLevel` comes from `pero-contracts`, which the crate has. The acceptance tests of this task use `pero-access` and `pero-platform`, which the acceptance crate has since 140 and 014.

## 9. Files this task may touch

- `crates/pero-config/src/**`, `crates/pero-config/tests/**`.
- By the acceptance test author only: `tests/acceptance/tests/config_access/**`, all new. `tests/acceptance/Cargo.toml`, the harness in `tests/acceptance/src/` and the test targets of other tasks are not touched.
- `docs/open-questions.md`, `tasks/133-config-access/**`.

Nothing else.

## 10. Split, proposed tasks and notes for other tasks

### Split

None. The task fits one pull request (D22).

### Proposed tasks

For the main session. Nothing is needed in `pero-contracts`, `pero-access` or `pero-platform`.

| Id suggestion | Crate | Scope | Depends on | Who waits for it |
| --- | --- | --- | --- | --- |
| 157-api-connection-share | `pero-api` | A bound on how many of the 64 connections of the server one user id may hold at a time, or a reserve of connections for the user the daemon runs as, so that one admitted user cannot keep every other user and the owner out (150, design review 1, finding 7: “Resolve in the note for 133 and 300, before `Everyone` is first used”). A constant of the server, as the 64 are (150, its A6), and no setting of the configuration (D19) | 150 | 300, before it binds with `SocketAccess::Everyone` |

The reason it is no part of this task: the count of connections is code of the server, and this task owns `pero-config`. The reason it is no setting: 150 fixed its limits as constants, and a number that an administrator must tune for a daemon to be safe is a moving part.

### The mapping and the socket: whose is what

A mapping that names somebody other than the user the daemon runs as is what opens the socket to every user of the machine, under the four conditions of 140, section 14. This table goes through the open points of 140 and 150 and says what this task decides.

| Point | From | What this task decides | Who owns the rest |
| --- | --- | --- | --- |
| A setting for the mode of the socket file, for a group of it, or a switch that opens it | 150, A3 | There is none, as a key and as a variable (D19). The two modes of 150 stay the only ones | Nobody |
| Condition 1: the mapping names somebody else | 140 D26, A17 | The data: `Config::administrators()` and every `Space::access()`. The rule is `AccessMap::names_other_than` of 140, which 300 asks about the map it built (R2) | 300 |
| A mapping that names only `root` opens the socket, although the user id 0 is an owner without being named | 140, design review 2, F20 | Nothing can be decided here: which name the user id 0 has is an answer of the user database, and this crate looks nothing up (N4), so `root` is a name like every other. This design recommends that 300 accepts it as it stands: who writes a name into the mapping asks for a daemon of several users, the guard holds either way, and a second lookup at the start is avoided (A10). If 300 wants the narrower rule, it has what it needs without a change of 140: the subjects of the map are public | 300 |
| The user database is asked at every start, also for a mapping that names nobody | 140, design review 2, F21 | Nothing to decide; this task gives what makes the cheap answer safe: no subject has an empty name (R1), so `names_other_than("")` is false exactly for a configuration that names nobody (R3). 300 asks the user database for the name of the daemon’s user only when `names_other_than("")` is true | 300 |
| Condition 4 and the folders above the folder of the socket | 140, design review 2, F19; 150, design review 1, finding 2 | No key. `pero-config` checks the socket as a text and never looks at the file system for it (130 G2), so it cannot hold this check. There is no setting that waives it | 300 for the check at the start; 232 for where the socket of an installed daemon lies |
| Condition 3: the mode is changed without following a link | 150, code review 1, finding 3; 140, F4 and F22 | Nothing | 018 for the function, and the one line of `Listener::bind` in `pero-api`, whose owner the main session names (F22) |
| The mapping names somebody else, and the folder of the socket fails condition 4: does the daemon refuse to start, or bind for its owner alone and say so in its log | 140, section 14, condition 4 (“yours to decide with 133”) | It does not start, and the error names the folder (A9). The configuration asks for something that cannot be given safely, and a daemon that goes on would serve none of the users it names, who cannot read its log. That is the rule of every other fault of the configuration | 300 builds and tests it |
| Limits for each user before `Everyone` is first used | 150, design review 1, finding 7 | No setting (D19). A task of `pero-api` is proposed above | The proposed task; 300 waits for it |

### Notes for other tasks

The main session passes these on.

- **300 (the assembly).** Build the map of 140 once, after `Spaces::load`, from `config.administrators()`, every space of `spaces.all()` with its `access()`, and the system space with no entry. The whole conversion, as the acceptance tests of this task write it:

  ```rust
  fn subject(subject: &AccessSubject) -> Subject {
      match subject {
          AccessSubject::User(name) => Subject::user(name.as_str()),
          AccessSubject::Group(name) => Subject::group(name.as_str()),
      }
  }

  let administrators = config.administrators().iter().map(subject).collect();
  let mut grants: BTreeMap<SpaceName, Grants> = spaces
      .all()
      .iter()
      .map(|space| {
          let levels = space.access().iter().map(|(who, level)| (subject(who), *level)).collect();
          (space.name().clone(), levels)
      })
      .collect();
  grants.insert(system, Grants::new());
  AccessMap::new(administrators, grants)
  ```

  Here `system` is the `SpaceName` of the system space. `AccessMap::new` cannot fail for a loaded configuration (R2); treat an error as a fault of the program. The table above holds what this design gives you for the socket: no setting; refuse to start when the mapping names somebody else and the folder of the socket is not safe; accept a mapping that names `root`; and ask for the name of the daemon’s user only when the configuration names somebody. A socket in a folder that other users cannot search serves none of them even with the open mode; the default socket lies in the data root, so a daemon with a mapping needs the setting `socket` (the note for 232). Do not bind with `Everyone` before 018 and the proposed task above are merged. A daemon without the two keys behaves as today: the frozen tests of 020 pass with no configuration of access.
- **232 (install).** A daemon that is installed for one user needs neither key. For several users the person writes `administrators` into the main file and one space file for every space that somebody other than an administrator shall reach; a space with only a folder is reached by the administrators alone (D9). The socket then lies outside the data root, in a folder that only the user of the daemon can write and that the other users can search (140, section 14). The `path` line that you write in front of the main file keeps a main file with `administrators` valid (M11). The main file is read by every client, so it is readable by the users of the daemon, and with it the names of the administrators (A7); the space files are read by the daemon alone and may be closed to others.
- **302 (the documentation).** Say: the two keys with the examples of section 7; that a name is written exactly as the system writes it, with quotes around a name that has a space, a dot, `@` or `\`; that a mistyped name is accepted and gives nobody anything; that every change needs a restart of the daemon, and that a level given through a group ends within a minute after the user has left the group; that a new personal space is a new file and a restart.
- **231 (the system space).** The system space has no space file and so no `access` key (S11): the administrators and the owners reach it, and nobody else. If it ever gets a file of its own, the key must stay refused for it (140, section 14).
- **152, 153 (the clients).** Nothing to do. A client reads the main file strictly, so a fault in `administrators` fails every command with the chain of the error, as a fault in every other key does (D13).
- **135 and every later task of this crate.** Nothing of this task is in your way: `access` stands after `secrets_file` in 131 S7, and `administrators` after `notify` in 130 G1. The backlog of `sources.rs` (134, code review 1, findings 1 to 6 and 8) is still open. The frozen tests of this task use these as names that the first version does not know, so no later task defines them: in the main file the keys `access`, `admins`, `administrator` and `Administrators`; in a space file the keys `administrators`, `owner`, `Access` and `users`; in `administrators` the keys `tokens`, `user`, `Users`, `group` and `reader`; in `access` the keys `tokens`, `user`, `Users`, `group`, `reader` and `owner`; as levels the texts `admin`, `adm`, `runner`, `draft_author`, `draft`, `owner`, `none`, `read`, `nope`, `x` and `y`; and the variables `PERO_DAEMON_ADMINISTRATORS`, `PERO_DAEMON_ACCESS`, `PERO_DAEMON_ADMINISTRATORS_USERS` and `PERO_DAEMON_ZZZ`. A task of the second wave that adds tokens or the two levels changes those cases through a review of this specification. The tests never match an error enum exhaustively and never count the rows of `SETTINGS`; case 41 walks the rows and asks of each that its variable refuses the character U+0001, so a later setting whose variable accepts every text needs that case changed.
- **140.** Nothing changes for you. Your backlog findings F19, F20 and F21 are answered in the table above as far as the configuration can answer them; F22 stays with the main session.
- **The main session.** One proposed task (above). The assumptions A2, A4, A6, A7, A8, A9, A10 and A11 are marked for the person in `docs/open-questions.md`.

## 11. Assumptions

Each is also in `docs/open-questions.md`, section `## 133-config-access`, with the same number. A2, A4, A6, A7, A8, A9, A10 and A11 are marked there for the person.

- A1. The keys are named `administrators`, in the main file, and `access`, in a space file. The concept gives the places and not the names.
- A2. The main file gives no access to all spaces, and a space that names nobody is reached by the administrators and the owners of the daemon only. So on a machine with several users every space that somebody else shall reach needs a space file, also a space that is otherwise only a folder.
- A3. `administrators` is a table of two lists, `users` and `groups`; `access` is a table of two tables, `users` and `groups`, from a name to a level.
- A4. A name is taken as it is written and is never looked up: a mistyped name, and a name in another case than the system writes it, is accepted without a word and gives nobody anything. A name is refused only when it is empty or holds a control character, so a user or a group whose name holds a control character cannot be named. A user or a group is named by its name and never by its number.
- A5. A name twice in one list of the administrators is refused; a user and one of its groups with different levels, and an administrator that a space names too, are accepted.
- A6. A personal space gets its user from the space file that an administrator writes. A new developer means a new file and a restart of the daemon; no command creates a space.
- A7. A client checks `administrators` too, so a fault in that key stops every command, and the names of the administrators can be read by everybody who may read the main file, which every user of the daemon must.
- A8. Every change of the two keys takes effect at the next start of the daemon, also taking a level or the administration away from somebody. 131 (its A15) and 140 (its note on taking access away) have marked the same for the person.
- A9. A daemon whose mapping names somebody other than its own user and whose socket lies in a folder that is not safe for an open socket does not start. The other choice is to serve its own user alone and to say so in its log. This is this task’s half of a decision that 140 gave to 300 and 133 together.
- A10. A mapping that names only `root` opens the socket to every user like a mapping that names any other user. The configuration cannot tell that name from another, and this design recommends that 300 does not try.
- A11. There is no setting for the socket of a daemon with several users, and none for a share of connections for each user; the share is a proposed task of `pero-api` that 300 waits for before it opens a socket.
- A12. No environment variable sets either key.
- A13. Access is not inherited, in either direction, and the system space has no access key.
- A14. The frozen case for the rows of `SETTINGS` uses the character U+0001 as a value that no setting accepts.
- A15. A token of the second wave becomes a key beside `users` and `groups` or a key of its own, and the two levels of the second wave become two more level texts. Nothing of them is accepted now.

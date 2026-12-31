//! Acceptance tests of task 155-api-stub-reload, written from
//! `tasks/155-api-stub-reload/spec.md` and `test-cases.md`: `daemon_reload` of the stub engine
//! of `pero-api`, the module `pero_api::stub`, with the folder of a space in the seed
//! (`FolderSeed`, `Seed::folder`, `Seed::folder_seed`, `Stub::set_folder`) and the seven
//! variants that the task adds to `SeedError`.
//!
//! The number in a test name is the number of the test case it covers. Every case of kind A
//! has one test: the cases 1 to 83. The cases 84 to 94 (kind U), 95 to 99 (kind C), 100 to 103
//! (kind R) and 104 (kind I) are not here.
//!
//! The 48 kind B cases that the task owes are among them: the cases 174 to 201, 203 and 204 of
//! 016 and 205 to 220 of 023 are the rows 1 to 51 of the table (`table`, with one test for
//! each row in `rows`, whose name has the number of the kind B case after `owed`), case 202 is
//! case 58 and case 221 is case 59 (`more`).
//!
//! What a test of this target may check is F1 to F4 of the specification. In short:
//!
//! - Only statements tagged *frozen* are checked, and nothing that only the model of the stub
//!   gives. The cases 66 and 74 rest on the one statement tagged *default* (RL4), in its form
//!   only: neither the path nor a message of the entry of a folder that the seed does not
//!   state is compared with a text.
//! - No text of the specification, 5.3 or 5.4 stands here as a literal. A refused seed is
//!   matched by its variant and its members, never by its message.
//! - A message of a finding of the layer `environment` is checked for its form and for the
//!   values that the case names (`support::form`, `support::form_naming`), and never compared
//!   with a text. The findings of a file that the rest of layer 2 rejects are compared with
//!   the findings that `workflow_check` of the same stub gave right before the reload
//!   (`expect::layer_2`).
//! - A finding of a file that fails layer 1 is compared with what `pero_workflow::check_bytes`
//!   returns in the test for the same bytes (`expect::l1`), never with a text.
//! - A finding of an unreadable path or of a folder that cannot be read is the message that
//!   the case seeded, compared whole (`support::fu`, `support::fs`).
//! - No test looks at the answer for a version without a successor, at the version of a
//!   workflow that returns after a removal, or at a paused state after a removal.
//! - Two answers of the stub are compared with each other only where F2 names a rule for it:
//!   the `rejected` entries of two reloads between which nothing changed (the cases 58 to 60
//!   and 66; 016, B41); the findings of `workflow_check` and of the reload (`expect::layer_2`;
//!   016, B39, B25 and B26); a stub and the stub made from its snapshot (case 73; 154, V4);
//!   two requests that read as the same value (case 65); and, for a command other than the
//!   reload, a stub and the stub of the same seed with a folder (case 71; FO7).
//! - After a reload that changed the state, a test reads the state through
//!   `accepted_workflow`, `workflow_yaml` and `folder_seed` of the snapshot and through
//!   `workflow_show` and `workflow_list`. After a reload that changed nothing and after an
//!   error it compares the whole snapshot. No test compares the whole snapshot after a reload
//!   that removed a workflow.
//!
//! The rules of the test cases hold for every module:
//!
//! - No test starts a process: `pero` is never started, no probe is run, and no test sends a
//!   signal.
//! - No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its
//!   temporary folder, in case 83 (`socket`).
//! - No test sleeps and none measures time. Time is a `ManualClock` that the test owns and
//!   moves. The cases 1 to 82 wait for nothing: `support::call_on` polls the future of a call
//!   once and fails when it is pending (RL1), so none of them has a runtime and none can hang.
//!   Case 83 waits only inside `Served::start`, `Served::stop` and `http_request`, which have
//!   the watchdog of the harness.
//! - No test depends on the user that runs it. The cases 1 to 82 name their callers by user
//!   ids of the seed. Case 83 seeds the user id of the test itself, whatever it is, the user
//!   id 0 included.
//! - No test writes or reads a file, and none looks for a folder: every path of a seed
//!   (`/srv/pero/spaces/team/…`) is a text. A `Sandbox` is made in case 83 only for its
//!   temporary folder and the path of its socket.
//! - No text of `values` names a time zone, so layer 1 reads nothing but the bytes that it is
//!   given, and no test depends on the time zone database of the machine (156, GE6).
//! - Case 68 holds one file of 262 145 bytes in memory; nothing else is large.
//! - Every seed is built through the functions of the seed, never as a literal. Every name of
//!   a secret is made up, and no test has a value of a secret.
//! - Every case runs wherever the target is built: no test is skipped by a condition, and none
//!   is ignored. A test that walks several rows of the table asserts at its end the number of
//!   rows that it ran, and each of the cases 58 to 60 also the list of its rows without a
//!   `rejected` entry.
//! - No file of another target is included: the helpers and the conventions of 154 and 156
//!   that these cases need are written again in `support`.

mod callers;
mod expect;
mod folders;
mod more;
mod rows;
mod seed;
mod seeds;
mod socket;
mod support;
mod table;
mod value;
mod values;

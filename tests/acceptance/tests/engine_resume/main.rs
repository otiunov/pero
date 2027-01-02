//! Acceptance tests of task 208-engine-resume that run in the test process: the cases 1 to 49
//! and 81 to 88 of `tasks/208-engine-resume/test-cases.md`, written from that file and from
//! `tasks/208-engine-resume/spec.md` alone. The cases 50 and 51, which need a real wrapper,
//! are the target `engine_resume_real`.
//!
//! The number in a test name is the number of the test case it covers. A case with forms has
//! one test for each form, named with the letter of the form.
//!
//! The engine runs on the thread of the test, on stand-ins: the recording store, the gate and
//! the fixture of the frozen support file of task 200, the seeding and the recording history
//! of the frozen kit of task 203, and the rig of the frozen kit of task 204 with its launcher,
//! its provider, its list of records and its count of sleeps. No case starts a process, and no
//! case reaches the body of `StepLauncher::is_alive` in the trait: the launcher of the rig
//! answers it from its script. The processes `P1`, `P2` and `Q` are made up.
//!
//! The rules of the specification, section 12.2:
//!
//! - Every await goes through `pero_acceptance::within`, directly or through a function of a
//!   frozen file or of the kit of this target (TC1). No test polls, and none sleeps.
//! - `support` is the frozen file of task 200, `adopt_kit` the frozen kit of task 203 and
//!   `cancel_kit` the frozen kit of task 204. Each is taken in unchanged with `#[path]` and is
//!   never copied (TC2). The launcher and the engines of the kit of 203 are used in no case
//!   (TC3).
//! - After `resume` has answered, the run task may have acted (TC5, RE9). At the answer a
//!   test reads the writes of the call and nothing of the run task. Whatever follows is
//!   awaited as an event before it is compared: a launch, a request to the gate, or the end
//!   of the run.
//! - A stop and a stop request are records of the rig, not events of the fixture; a case
//!   that names both reads them as one list.
//! - No test compares a log line, the text of an error, the answer `Gone` or the number of
//!   turns that the engine needs.

mod kit;

mod cancel;
mod died;
mod half_done;
mod hooks;
mod notify;
mod permits;
mod plain;
mod refused;
mod word;

#[path = "../engine_core/support.rs"]
#[allow(dead_code)]
mod support;

#[path = "../engine_adopt/kit.rs"]
#[allow(dead_code)]
mod adopt_kit;

#[path = "../engine_cancel/kit.rs"]
#[allow(dead_code)]
mod cancel_kit;

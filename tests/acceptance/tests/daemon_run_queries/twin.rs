//! Cases 49 to 52: the stub and the value answer alike.

use std::fmt::Debug;
use std::num::NonZeroU32;
use std::sync::Arc;

use pero_access::AccessMap;
use pero_api::queries::RunQueries;
use pero_api::stub::{AttemptSeed, RunSeed, Seed, StepSeed, Stub};
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, Command, Handle, ManagedBy, RunListRequest, RunLogRequest,
    RunLogResponse, RunRef, RunShowRequest,
};
use pero_contracts::state::{RunStatus, StepKey, StepStatus};
use pero_contracts::step_log::{LogEntry, LogPosition, LogStream};
use pero_contracts::{Interval, ManualClock};
use pero_state::{FileStore, NewRun, RunStore};
use serde::Serialize;

use crate::support::{
    ALICE, BOB, CAROL, DAVE, LogRequestExt, NOBODY, Scene, Users, answered, fetch, hook, line_of,
    list, load, log_bytes, log_of, ready, run_id, show, space, ts, workflow,
};

/// `YD` of the test cases: the workflow `portal-export` of the scene `TWIN`.
const YD: &str = "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n  - id: load\n    run: echo load\n    timeout: 1m\n    needs: [fetch]\n";

/// `YDB` of the test cases: the workflow `billing` of the scene `TWIN`.
const YDB: &str =
    "format: 1\nname: billing\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// The value of these cases.
type Value = RunQueries<FileStore, Users, AccessMap>;

/// The address with these three names.
fn address(space_name: &str, workflow_name: &str, id: &str) -> RunRef {
    RunRef {
        space: space(space_name),
        workflow: workflow(workflow_name),
        run_id: run_id(id),
    }
}

/// The interval of every run of the scene.
fn interval() -> Interval {
    Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap()
}

/// `2026-12-10T03-07-00Z_k7f2` of `team`/`portal-export`.
fn seventh() -> RunRef {
    address("team", "portal-export", "2026-12-10T03-07-00Z_k7f2")
}

/// The running run of the scene.
fn running() -> RunRef {
    address("team", "portal-export", "2026-12-10T05-00-00Z_aaaa")
}

/// One run of the scene: its seed and the attempts of its step `fetch`.
struct Seeded {
    run: RunSeed,
    attempts: Vec<(u32, AttemptSeed)>,
}

/// One of the twelve finished runs of `team`/`portal-export`.
fn finished(minute: u32) -> Seeded {
    let run = address(
        "team",
        "portal-export",
        &format!("2026-12-10T03-{minute:02}-00Z_k7f2"),
    );
    let start = run.run_id.start();
    let mut first = AttemptSeed::new(1, start)
        .ended_at(ts("2026-12-10T04:00:00Z"))
        .signal(15);
    for n in 0..40 {
        first = first.line(start, LogStream::Out, format!("first {n}"));
    }
    let mut second = AttemptSeed::new(2, start)
        .ended_at(ts("2026-12-10T04:00:01Z"))
        .exit_code(0);
    for n in 0..40 {
        let stream = if n % 3 == 0 {
            LogStream::Err
        } else {
            LogStream::Out
        };
        second = second.line(start, stream, format!("row {n} of page {}", n % 7));
    }
    second = second.continued(start, LogStream::Out, " (tail)");
    let seed = RunSeed::new(&run, 3, YD, RunStatus::Success, interval())
        .ended_at(ts("2026-12-10T04:00:02Z"))
        .manual("alice")
        .var("REGION", "eu")
        .step(
            StepSeed::new(fetch(), StepStatus::Success)
                .attempt(first.clone())
                .attempt(second.clone()),
        );
    Seeded {
        run: seed,
        attempts: vec![(1, first), (2, second)],
    }
}

/// The fifteen runs of the scene.
fn seeded() -> Vec<Seeded> {
    let mut runs: Vec<Seeded> = (0..12).map(finished).collect();

    let run = running();
    let attempt = AttemptSeed::new(1, run.run_id.start())
        .line(ts("2026-12-10T05:00:01Z"), LogStream::Out, "starting")
        .gap(ts("2026-12-10T05:00:02Z"), 86, 2)
        .line(ts("2026-12-10T05:00:03Z"), LogStream::Out, "still here");
    runs.push(Seeded {
        run: RunSeed::new(&run, 3, YD, RunStatus::Running, interval())
            .step(StepSeed::new(fetch(), StepStatus::Running).attempt(attempt.clone())),
        attempts: vec![(1, attempt)],
    });

    runs.push(Seeded {
        run: RunSeed::new(
            &address("team", "billing", "2026-12-10T03-05-00Z_0001"),
            1,
            YDB,
            RunStatus::Failed,
            interval(),
        )
        .ended_at(ts("2026-12-10T03:06:00Z")),
        attempts: Vec::new(),
    });
    runs.push(Seeded {
        run: RunSeed::new(
            &address("ops", "billing", "2026-12-10T03-05-00Z_0000"),
            1,
            YDB,
            RunStatus::Queued,
            interval(),
        ),
        attempts: Vec::new(),
    });
    runs
}

/// `gap_at` of a log: the number of bytes of the lines before the note, when it has one.
fn gap_at(entries: &[LogEntry]) -> Option<u64> {
    let mut position = 0;
    for entry in entries {
        if matches!(entry, LogEntry::Gap(_)) {
            return Some(position);
        }
        position += line_of(entry).len() as u64;
    }
    None
}

/// The scene `TWIN`: the same runs in a stub and in the files of a store.
pub struct Twin {
    _scene: Scene,
    stub: Stub,
    value: Value,
    /// The entries of the log of every attempt of a step `fetch`.
    logs: Vec<(RunRef, u32, Vec<LogEntry>)>,
}

impl Twin {
    /// Builds the scene, awaited.
    pub async fn new_async() -> Twin {
        let runs = seeded();
        assert_eq!(runs.len(), 15);

        let team = space("team");
        let ops = space("ops");
        let mut seed = Seed::new()
            .user(1001, "alice")
            .user(1002, "bob")
            .user(1003, "carol")
            .user(1004, "dave")
            .administrator("carol")
            .space(&team, ManagedBy::Api)
            .space(&ops, ManagedBy::Api)
            .grant(&team, "alice", AccessLevel::Member)
            .grant(&team, "bob", AccessLevel::Reader)
            .grant(&ops, "bob", AccessLevel::Reader);
        for seeded in &runs {
            seed = seed.run(seeded.run.clone());
        }
        let clock = Arc::new(ManualClock::new(ts("2026-12-25T03:00:00.000Z")));
        let stub = match Stub::new(seed, clock) {
            Ok(stub) => stub,
            Err(error) => panic!("the seed of the scene was refused: {error}"),
        };

        let scene = Scene::new();
        let mut logs = Vec::new();
        for seeded in &runs {
            let run = seeded.run.run_ref();
            let last = seeded.run.state().clone();
            let mut first = last.clone();
            if first.status.is_finished() {
                first.status = RunStatus::Running;
                first.ended_at = None;
            }
            let new = NewRun {
                state: first.clone(),
                context: seeded.run.context().clone(),
                workflow: seeded.run.yaml().as_bytes().to_vec(),
                steps: seeded.run.step_states(),
            };
            if let Err(error) = scene.fs.create_run(&new).await {
                panic!("the run {run:?} was not created: {error:?}");
            }
            for (number, attempt) in &seeded.attempts {
                let Some(entries) = attempt.log() else {
                    panic!("the attempt {number} of {run:?} has no log");
                };
                scene.put(
                    &run,
                    &fetch(),
                    *number,
                    &log_bytes(gap_at(entries), entries),
                );
                logs.push((run.clone(), *number, entries.to_vec()));
            }
            if first != last {
                scene.write_state_async(&last).await;
            }
        }

        let value = scene.value();
        Twin {
            _scene: scene,
            stub,
            value,
            logs,
        }
    }

    /// Builds the scene outside a runtime.
    pub fn new() -> Twin {
        ready(Twin::new_async())
    }

    /// Sends the request to the stub and to the value; the two answers are *alike*.
    pub async fn pair<C>(&self, caller: &Caller, request: C)
    where
        C: Command + Clone + Debug,
        C::Response: Serialize + Debug,
        Stub: Handle<C>,
        Value: Handle<C>,
    {
        let stub = self.stub.handle(caller, request.clone()).await;
        let value = answered(&self.value, caller, request.clone()).await;
        alike(&format!("{caller:?}, {request:?}"), &stub, &value);
    }

    /// The entries of the log of this attempt of `fetch`, as the seed has them.
    fn log(&self, run: &RunRef, attempt: u32) -> &[LogEntry] {
        match self
            .logs
            .iter()
            .find(|(of, number, _)| of == run && *number == attempt)
        {
            Some((_, _, entries)) => entries,
            None => panic!("the scene has no log of the attempt {attempt} of {run:?}"),
        }
    }
}

/// *Alike*: two successes that are equal as JSON, whole, or two errors with the same code.
#[track_caller]
fn alike<T: Serialize + Debug>(
    label: &str,
    stub: &Result<T, ApiError>,
    value: &Result<T, ApiError>,
) {
    match (stub, value) {
        (Ok(stub), Ok(value)) => {
            let same = serde_json::to_value(stub).unwrap() == serde_json::to_value(value).unwrap();
            assert!(
                same,
                "{label}: two successes differ\n  stub {stub:?}\n value {value:?}"
            );
        }
        (Err(stub), Err(value)) => assert!(
            stub.code == value.code,
            "{label}: two errors differ\n  stub {} {:?}\n value {} {:?}",
            stub.code,
            stub.message,
            value.code,
            value.message
        ),
        (stub, value) => {
            panic!("{label}: a success beside an error\n  stub {stub:?}\n value {value:?}")
        }
    }
}

/// The five callers of the grids.
fn callers() -> [Caller; 5] {
    [ALICE, BOB, CAROL, DAVE, NOBODY]
}

/// The grid of case 49: 312 requests.
pub fn list_grid() -> Vec<RunListRequest> {
    let mut grid = Vec::new();
    for space_name in [None, Some("team"), Some("ops"), Some("nowhere")] {
        let workflows: &[Option<&str>] = match space_name {
            None => &[None],
            Some(_) => &[None, Some("portal-export"), Some("billing"), Some("gone")],
        };
        for workflow_name in workflows {
            for active in [None, Some(true), Some(false)] {
                for limit in [None, Some(1), Some(5), Some(500)] {
                    for after in [None, Some(seventh())] {
                        let mut request = list();
                        request.space = space_name.map(space);
                        request.workflow = workflow_name.map(workflow);
                        request.active = active;
                        request.limit = limit.and_then(NonZeroU32::new);
                        request.after = after;
                        grid.push(request);
                    }
                }
            }
        }
    }
    grid
}

/// The six addresses of case 50.
fn addresses() -> Vec<RunRef> {
    vec![
        seventh(),
        running(),
        address("team", "portal-export", "2026-12-10T09-00-00Z_zzzz"),
        address("team", "billing", "2026-12-10T03-05-00Z_0001"),
        address("ops", "billing", "2026-12-10T03-05-00Z_0000"),
        address("nowhere", "billing", "2026-12-10T03-05-00Z_0000"),
    ]
}

/// The grid of case 50: 6 requests.
pub fn show_grid() -> Vec<RunShowRequest> {
    addresses().iter().map(show).collect()
}

/// The grid of case 51, in the order in which the case names its members: 5 625 requests.
pub fn log_grid() -> Vec<RunLogRequest> {
    let keys: [StepKey; 3] = [fetch(), load(), hook()];
    let mut grid = Vec::new();
    for run in addresses().iter().take(5) {
        for key in &keys {
            for attempt in [None, Some(0), Some(1), Some(2), Some(3)] {
                let afters: &[Option<u64>] = match attempt {
                    None => &[None],
                    Some(_) => &[None, Some(0), Some(34), Some(35), Some(1_000_000)],
                };
                for after in afters {
                    for search in [None, Some("page 3"), Some("nothing has this")] {
                        for limit in [None, Some(1), Some(7)] {
                            if after.is_some() && search.is_some() && limit.is_some() {
                                continue;
                            }
                            for max_bytes in [None, Some(1), Some(120)] {
                                let mut request = log_of(run, key);
                                request.attempt = attempt;
                                request.after = after.map(LogPosition::new);
                                request.search = search.map(str::to_owned);
                                request.limit = limit.and_then(NonZeroU32::new);
                                request.max_bytes = max_bytes.and_then(NonZeroU32::new);
                                grid.push(request);
                            }
                        }
                    }
                }
            }
        }
    }
    grid
}

#[test]
fn case_49_the_lists_are_alike() {
    let twin = Twin::new();
    let grid = list_grid();
    assert_eq!(grid.len(), 312);
    for caller in callers() {
        for request in &grid {
            ready(twin.pair(&caller, request.clone()));
        }
    }
}

#[test]
fn case_50_the_views_are_alike() {
    let twin = Twin::new();
    let grid = show_grid();
    assert_eq!(grid.len(), 6);
    for caller in callers() {
        for request in &grid {
            ready(twin.pair(&caller, request.clone()));
        }
    }
}

#[test]
fn case_51_the_logs_are_alike() {
    let twin = Twin::new();
    let grid = log_grid();
    assert_eq!(grid.len(), 5625);
    assert_eq!(
        callers().len() * (list_grid().len() + show_grid().len() + grid.len()),
        29_715
    );
    for caller in callers() {
        for request in &grid {
            ready(twin.pair(&caller, request.clone()));
        }
    }
}

/// The most answers that a walk of case 52 may have. The longest log of the scene has 41
/// entries, which are six answers of seven entries; a walk that does not end fails the case
/// here and does not go on for ever.
const LONGEST_WALK: usize = 64;

/// A walk of case 52 over one backend: `limit: 7`, `after` from 0 and then the `next` of
/// the answer before, until an answer has `more` false. An error answer fails the case.
fn walked<B: Handle<RunLogRequest>>(
    who: &str,
    backend: &B,
    run: &RunRef,
    attempt: u32,
) -> Vec<RunLogResponse> {
    let mut answers = Vec::new();
    let mut after = 0;
    loop {
        assert!(
            answers.len() < LONGEST_WALK,
            "{who}: the walk of the attempt {attempt} of {run:?} has {LONGEST_WALK} answers and does not end"
        );
        let request = log_of(run, &fetch()).attempt(attempt).limit(7).after(after);
        let answer = match ready(backend.handle(&BOB, request)) {
            Ok(answer) => answer,
            Err(error) => panic!(
                "{who}: the walk of the attempt {attempt} of {run:?} at {after}: {} {:?}",
                error.code, error.message
            ),
        };
        let more = answer.more;
        after = answer.next.get();
        answers.push(answer);
        if !more {
            return answers;
        }
    }
}

#[test]
fn case_52_two_walks_are_alike() {
    let twin = Twin::new();
    for (run, attempt) in [(seventh(), 1), (seventh(), 2), (running(), 1)] {
        let label = format!("the attempt {attempt} of {run:?}");
        let of_the_stub = walked("the stub", &twin.stub, &run, attempt);
        let of_the_value = walked("the value", &twin.value, &run, attempt);
        assert_eq!(
            of_the_stub.len(),
            of_the_value.len(),
            "{label}: the number of answers"
        );
        for (place, (stub, value)) in of_the_stub.iter().zip(&of_the_value).enumerate() {
            assert!(
                serde_json::to_value(stub).unwrap() == serde_json::to_value(value).unwrap(),
                "{label}: the answers at the place {place} differ\n  stub {stub:?}\n value {value:?}"
            );
        }
        let entries = twin.log(&run, attempt);
        for (who, answers) in [("the stub", &of_the_stub), ("the value", &of_the_value)] {
            let joined: Vec<LogEntry> = answers
                .iter()
                .flat_map(|answer| answer.entries.iter().map(|item| item.entry.clone()))
                .collect();
            assert!(
                joined == entries,
                "{label}: the entries of {who}, joined, are not those of the seed"
            );
        }
    }
}

/// Case 57 (b): on a runtime, by `BOB`, every request of the grids of the cases 49 and 50,
/// and every seventh request of the grid of case 51 in its order.
pub async fn grids_on_a_runtime() {
    let twin = Twin::new_async().await;
    for request in list_grid() {
        twin.pair(&BOB, request).await;
    }
    for request in show_grid() {
        twin.pair(&BOB, request).await;
    }
    for request in log_grid().into_iter().step_by(7) {
        twin.pair(&BOB, request).await;
    }
}

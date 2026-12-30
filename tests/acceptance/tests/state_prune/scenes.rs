//! The states that more than one case starts from: `FIVE`, `STANDINGS`, the five tests of
//! the cases 22 and 32, and the start of the cases 40 and 41. No tests.

use pero_contracts::api::RunRef;
use pero_contracts::state::{ReadError, RunState, RunStatus, StateFile};
use pero_state::{BlockReason, FileStore, RunStanding, RunStore};

use crate::support::{
    LOG, Out, Tmp, blocked, finished, folder, full, hook, json, link, made, r, state, step, write,
};

/// `FIVE` of the test cases: `made(r(n), Success)` for n from 0 to 4. Returns the store that
/// made them.
pub fn five(tmp: &Tmp) -> FileStore {
    let store = tmp.store();
    for n in 0..=4 {
        made(&store, &r(n), RunStatus::Success);
    }
    store
}

/// The bytes of `state(r, Success).to_json()` with the value of `format` raised by one.
pub fn newer_format(r: &RunRef) -> Vec<u8> {
    let text = String::from_utf8(json(&state(r, RunStatus::Success))).unwrap();
    let written = format!("\"format\": {}", RunState::FORMAT.get());
    let raised = format!("\"format\": {}", RunState::FORMAT.get() + 1);
    assert_eq!(text.matches(&written).count(), 1, "{text}");
    let bytes = text.replace(&written, &raised).into_bytes();
    assert!(
        matches!(
            RunState::from_json(&bytes),
            Err(ReadError::Unsupported { .. })
        ),
        "the fixture is not a run state of a newer format"
    );
    bytes
}

/// The runs `r(5)`, `r(6)` and `r(8)` of `STANDINGS`, by hand: a run state of a newer format,
/// the run state of another run, and a folder at `run.json`.
pub fn blocked_three(tmp: &Tmp) {
    write(&tmp.run(&r(5)), &newer_format(&r(5)));
    write(&tmp.run(&r(6)), &json(&state(&r(7), RunStatus::Success)));
    folder(&tmp.run(&r(8)));
}

/// The standings of `r(5)`, `r(6)` and `r(8)` of `STANDINGS`.
pub fn blocked_three_standings(tmp: &Tmp) -> Vec<(RunRef, RunStanding)> {
    vec![
        (r(5), blocked(tmp.run(&r(5)), BlockReason::NewerFormat)),
        (r(6), blocked(tmp.run(&r(6)), BlockReason::Misplaced)),
        (r(8), blocked(tmp.run(&r(8)), BlockReason::NotAFile)),
    ]
}

/// `STANDINGS` of the test cases. Returns the store that made `r(0)` and `r(1)`.
pub fn standings(tmp: &Tmp) -> FileStore {
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    made(&store, &r(1), RunStatus::Running);
    tmp.hand(&r(2), RunStatus::Running);
    tmp.empty(&r(3));
    write(&tmp.run(&r(4)), b"{");
    blocked_three(tmp);
    store
}

/// The eight standings of `STANDINGS`, in the order of the conventions: of `r(0)` to `r(6)`
/// and of `r(8)`.
pub fn standings_expected(tmp: &Tmp) -> Vec<(RunRef, RunStanding)> {
    let mut expected = vec![
        (r(0), finished(0, RunStatus::Success)),
        (r(1), RunStanding::Marked),
        (
            r(2),
            RunStanding::Unfinished {
                status: RunStatus::Running,
            },
        ),
        (r(3), RunStanding::Leftover),
        (
            r(4),
            RunStanding::Damaged {
                path: tmp.run(&r(4)),
            },
        ),
    ];
    expected.extend(blocked_three_standings(tmp));
    expected
}

/// What lies where a folder on the way to the run `r(0)` belongs: the five tests of the
/// cases 22 and 32.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InTheWay {
    /// (a) `RUNS` is a link to a folder of `OUT` that holds `team/portal-export/<id(0)>`.
    RunsLink,
    /// (b) `RUNS/team` is a link to a folder of `OUT` that holds `portal-export/<id(0)>`.
    SpaceLink,
    /// (c) `WF` is a link to a folder of `OUT` that holds `<id(0)>`.
    WorkflowLink,
    /// (d) `DIR(r(0))` is a link to `OUT/run`.
    RunLink,
    /// (e) `DIR(r(0))` is a regular file.
    RunFile,
}

/// One of the five start states of the cases 22 and 32.
pub struct Way {
    pub tmp: Tmp,
    pub out: Out,
    /// The path of the entry that is in the way: the path that `Blocked` names.
    pub path: String,
    /// Whether that entry is a link.
    pub is_link: bool,
}

/// The start state of one of the five tests of the cases 22 and 32: `OUT/run` for `r(0)`,
/// and what the variant names in the way.
pub fn in_the_way(way: InTheWay) -> Way {
    let tmp = Tmp::new();
    let out = Out::new();
    let run = out.run(&r(0));
    let path = match way {
        InTheWay::RunsLink => {
            link(&out.runs(&r(0)), &tmp.runs());
            tmp.runs()
        }
        InTheWay::SpaceLink => {
            link(&out.space(&r(0)), &tmp.space_of(&r(0)));
            tmp.space_of(&r(0))
        }
        InTheWay::WorkflowLink => {
            link(&out.wf(&r(0)), &tmp.wf());
            tmp.wf()
        }
        InTheWay::RunLink => {
            link(&run, &tmp.dir(&r(0)));
            tmp.dir(&r(0))
        }
        InTheWay::RunFile => {
            write(&tmp.dir(&r(0)), b"not a folder");
            tmp.dir(&r(0))
        }
    };
    Way {
        tmp,
        out,
        path,
        is_link: way != InTheWay::RunFile,
    }
}

/// The start state of the cases 40 and 41: `full(r(0), Success)` with, by hand, more logs, a
/// temporary log, a step result and an output folder in `steps/fetch`, and one log in a second
/// step folder, `steps/on_failure.0`. Returns the store that made the run and the paths of the
/// five files that are logs: the four logs and the temporary log.
pub fn many_logs(tmp: &Tmp) -> (FileStore, Vec<String>) {
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    let fetch = store.step_files(&r(0), &step()).dir;
    let second = store.step_files(&r(0), &hook()).dir;
    assert_eq!(fetch, tmp.fetch(&r(0)));
    assert_eq!(second, format!("{}/on_failure.0", tmp.steps(&r(0))));

    write(&format!("{fetch}/attempt-2.log"), LOG);
    write(&format!("{fetch}/attempt-10.log"), LOG);
    write(&format!("{fetch}/.attempt-3.log.tmp"), b"12345");
    write(&format!("{fetch}/attempt-1.result.json"), b"{}");
    write(&format!("{fetch}/output/attempt-9.log"), LOG);
    write(&format!("{second}/attempt-1.log"), LOG);

    let logs = vec![
        format!("{fetch}/attempt-1.log"),
        format!("{fetch}/attempt-2.log"),
        format!("{fetch}/attempt-10.log"),
        format!("{fetch}/.attempt-3.log.tmp"),
        format!("{second}/attempt-1.log"),
    ];
    (store, logs)
}

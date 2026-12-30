//! Cases 1 to 5: the interface (specification, section 5, PG1 to PG6, PT1, PT5).

use std::error::Error;
use std::fmt::Debug;
use std::hash::Hash;
use std::io;
use std::rc::Rc;

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_contracts::{Duration, Timestamp};
use pero_state::{
    BlockReason, FileStore, ForeignEntries, LogsRemoval, OLD_RUNS_MAX, OldRuns, OldRunsQuery,
    PRUNE_GRACE, PruneError, PruneStore, RunRemoval, RunStanding, StorageError, Sweep, TreeSize,
};
use tokio::task::JoinError;

use crate::scenes::{five, standings, standings_expected};
use crate::support::{
    Tmp, assert_blocks, assert_swept_nothing, assert_weight, exists, finished, folder,
    is_empty_folder, later, logs_removed, made, outside_runtime, page, r, ready, rs, weight_below,
    write,
};

/// A value of section 5.1 that can be printed, copied and compared.
fn a_value<T: Debug + Clone + PartialEq + Eq>() {}

/// A value that can also be copied bit for bit.
fn a_copy<T: Copy>() {}

/// A value that can be printed.
fn printed<T: Debug>() {}

/// An error enum of section 5.3.
fn an_error<T: Error + 'static>() {}

/// A value that can be hashed.
fn hashed<T: Hash>() {}

/// An implementation of the interface for the cleanup.
fn a_prune_store<S: PruneStore>() {}

/// The name of the variant of a standing. Every variant is named, with the types of its
/// members, and there is no wildcard.
fn standing_variant(standing: &RunStanding) -> &'static str {
    match standing {
        RunStanding::Absent => "Absent",
        RunStanding::Marked => "Marked",
        RunStanding::Finished {
            status,
            started_at,
            ended_at,
        } => {
            let _: (&RunStatus, &Timestamp, &Option<Timestamp>) = (status, started_at, ended_at);
            "Finished"
        }
        RunStanding::Unfinished { status } => {
            let _: &RunStatus = status;
            "Unfinished"
        }
        RunStanding::Leftover => "Leftover",
        RunStanding::Damaged { path } => {
            let _: &String = path;
            "Damaged"
        }
        RunStanding::Blocked { path, reason } => {
            let _: (&String, &BlockReason) = (path, reason);
            "Blocked"
        }
    }
}

/// The name of a reason. Every variant is named.
fn reason_variant(reason: BlockReason) -> &'static str {
    match reason {
        BlockReason::NotAFolder => "NotAFolder",
        BlockReason::NotAFile => "NotAFile",
        BlockReason::NewerFormat => "NewerFormat",
        BlockReason::Misplaced => "Misplaced",
    }
}

/// The name of the variant of a removal of a run. Every variant is named.
fn removal_variant(removal: &RunRemoval) -> &'static str {
    match removal {
        RunRemoval::Removed { standing, freed } => {
            let _: (&RunStanding, &TreeSize) = (standing, freed);
            "Removed"
        }
        RunRemoval::Kept(standing) => {
            let _: &RunStanding = standing;
            "Kept"
        }
    }
}

/// The name of the variant of a removal of logs. Every variant is named.
fn logs_variant(removal: &LogsRemoval) -> &'static str {
    match removal {
        LogsRemoval::Removed { freed } => {
            let _: &TreeSize = freed;
            "Removed"
        }
        LogsRemoval::Kept(standing) => {
            let _: &RunStanding = standing;
            "Kept"
        }
    }
}

/// The name of the variant of an error of the cleanup. Each of the six is named, with the
/// types of its members.
fn error_variant(error: &PruneError) -> &'static str {
    match error {
        PruneError::NotOwner { path, owner, user } => {
            let _: (&String, &u32, &u32) = (path, owner, user);
            "NotOwner"
        }
        PruneError::NotAFolder { path } => {
            let _: &String = path;
            "NotAFolder"
        }
        PruneError::Park { from, to, source } => {
            let _: (&String, &String, &io::Error) = (from, to, source);
            "Park"
        }
        PruneError::RemoveFolder { path, source } => {
            let _: (&String, &io::Error) = (path, source);
            "RemoveFolder"
        }
        PruneError::Worker { source } => {
            let _: &JoinError = source;
            "Worker"
        }
        PruneError::Storage(error) => {
            let _: &StorageError = error;
            "Storage"
        }
    }
}

#[test]
fn case_01_the_names_of_section_5_are_exported_from_the_crate_root() {
    let tmp = Tmp::new();
    let root = tmp.root().to_owned();

    a_value::<OldRunsQuery>();
    a_value::<OldRuns>();
    a_value::<RunStanding>();
    a_value::<BlockReason>();
    a_copy::<BlockReason>();
    a_value::<TreeSize>();
    a_copy::<TreeSize>();
    a_value::<RunRemoval>();
    a_value::<LogsRemoval>();
    printed::<Sweep>();
    an_error::<PruneError>();
    a_prune_store::<FileStore>();
    hashed::<BlockReason>();

    let limit: u32 = OLD_RUNS_MAX;
    assert_eq!(limit, 1_000);
    let grace: Duration = PRUNE_GRACE;
    assert_eq!(grace, Duration::from_secs(3_600));

    let query = OldRunsQuery {
        after: Some(r(0)),
        limit: 7,
    };
    let _: (&Option<RunRef>, &u32) = (&query.after, &query.limit);
    let answer = OldRuns {
        runs: vec![r(0), r(1)],
        next: Some(r(1)),
        foreign: ForeignEntries::default(),
    };
    let _: (&Vec<RunRef>, &Option<RunRef>, &ForeignEntries) =
        (&answer.runs, &answer.next, &answer.foreign);
    assert_eq!(answer.clone(), answer);

    let size = TreeSize {
        bytes: 3,
        on_disk: 1_024,
        entries: 2,
    };
    let _: (u64, u64, u64) = (size.bytes, size.on_disk, size.entries);
    assert_eq!(
        TreeSize::default(),
        TreeSize {
            bytes: 0,
            on_disk: 0,
            entries: 0,
        }
    );

    let sweep = Sweep {
        parked: 1,
        temporary: 2,
        freed: size,
        failed: 1,
        first_failure: Some(PruneError::NotAFolder {
            path: format!("{root}/runs"),
        }),
    };
    let _: (u32, u32, TreeSize, u32, &Option<PruneError>) = (
        sweep.parked,
        sweep.temporary,
        sweep.freed,
        sweep.failed,
        &sweep.first_failure,
    );

    let standings = [
        RunStanding::Absent,
        RunStanding::Marked,
        finished(0, RunStatus::Success),
        RunStanding::Unfinished {
            status: RunStatus::Running,
        },
        RunStanding::Leftover,
        RunStanding::Damaged {
            path: format!("{root}/x"),
        },
        RunStanding::Blocked {
            path: format!("{root}/x"),
            reason: BlockReason::NotAFolder,
        },
    ];
    let names: Vec<&str> = standings.iter().map(standing_variant).collect();
    assert_eq!(
        names,
        [
            "Absent",
            "Marked",
            "Finished",
            "Unfinished",
            "Leftover",
            "Damaged",
            "Blocked"
        ]
    );
    let reasons = [
        BlockReason::NotAFolder,
        BlockReason::NotAFile,
        BlockReason::NewerFormat,
        BlockReason::Misplaced,
    ];
    let names: Vec<&str> = reasons.iter().copied().map(reason_variant).collect();
    assert_eq!(
        names,
        ["NotAFolder", "NotAFile", "NewerFormat", "Misplaced"]
    );
    assert_eq!(
        removal_variant(&RunRemoval::Removed {
            standing: RunStanding::Leftover,
            freed: size,
        }),
        "Removed"
    );
    assert_eq!(
        removal_variant(&RunRemoval::Kept(RunStanding::Marked)),
        "Kept"
    );
    assert_eq!(
        logs_variant(&LogsRemoval::Removed { freed: size }),
        "Removed"
    );
    assert_eq!(
        logs_variant(&LogsRemoval::Kept(RunStanding::Absent)),
        "Kept"
    );

    // The error of PG7, with its text; and the texts and the causes of the others that can be
    // built without a runtime (section 5.3).
    let not_owner = PruneError::NotOwner {
        path: root.clone(),
        owner: 501,
        user: 0,
    };
    assert_eq!(error_variant(&not_owner), "NotOwner");
    assert_eq!(
        not_owner.to_string(),
        format!("the data root {root} belongs to the user 501, and the cleanup runs as the user 0")
    );
    assert!(not_owner.source().is_none());

    let not_a_folder = PruneError::NotAFolder {
        path: format!("{root}/runs"),
    };
    assert_eq!(error_variant(&not_a_folder), "NotAFolder");
    assert_eq!(
        not_a_folder.to_string(),
        format!("the entry {root}/runs is not a folder")
    );
    assert!(not_a_folder.source().is_none());

    let park = PruneError::Park {
        from: format!("{root}/a"),
        to: format!("{root}/b"),
        source: io::Error::other("refused"),
    };
    assert_eq!(error_variant(&park), "Park");
    assert_eq!(
        park.to_string(),
        format!("cannot move the folder {root}/a to {root}/b")
    );
    assert!(park.source().is_some_and(|cause| cause.is::<io::Error>()));

    let remove_folder = PruneError::RemoveFolder {
        path: format!("{root}/b"),
        source: io::Error::other("refused"),
    };
    assert_eq!(error_variant(&remove_folder), "RemoveFolder");
    assert_eq!(
        remove_folder.to_string(),
        format!("cannot remove the folder {root}/b")
    );
    assert!(
        remove_folder
            .source()
            .is_some_and(|cause| cause.is::<io::Error>())
    );

    let inner = StorageError::Inspect {
        path: format!("{root}/runs"),
        source: io::Error::other("refused"),
    };
    let text = inner.to_string();
    let storage = PruneError::from(inner);
    assert_eq!(error_variant(&storage), "Storage");
    assert_eq!(storage.to_string(), text);
    assert!(
        storage
            .source()
            .is_some_and(|cause| cause.is::<io::Error>())
    );

    // No file was touched: the temporary folder of the test is as empty as it was made.
    assert!(!exists(tmp.root()));
    assert!(tmp.seen().is_empty());
}

/// Calls the six methods through the bound `S: PruneStore` alone, and gives their answers.
async fn all<S: PruneStore>(
    store: &S,
) -> (
    OldRuns,
    RunStanding,
    RunRemoval,
    LogsRemoval,
    Sweep,
    TreeSize,
) {
    let query = OldRunsQuery {
        after: None,
        limit: 10,
    };
    let runs = store.old_runs(&query).await.unwrap();
    let standing = store.run_standing(&r(0)).await.unwrap();
    let removal = store.remove_run(&r(9), later()).await.unwrap();
    let logs = store.remove_run_logs(&r(0)).await.unwrap();
    let sweep = store.sweep_leftovers(later()).await.unwrap();
    let size = store.runs_size().await.unwrap();
    (runs, standing, removal, logs, sweep, size)
}

#[tokio::test(flavor = "local")]
async fn case_02_the_interface_is_used_through_a_generic_bound_and_in_a_local_task() {
    let tmp = Tmp::new();
    five(&tmp);
    let before = tmp.seen();
    let five_runs = page(&rs(0, 4), None);
    let finished_first = finished(0, RunStatus::Success);

    // Through the bound alone, outside a runtime: every future is ready at its first poll.
    let (runs, standing, removal, logs, sweep, size) = outside_runtime(|| ready(all(&tmp.store())));
    assert_eq!(runs, five_runs);
    assert_eq!(standing, finished_first);
    assert_eq!(removal, RunRemoval::Kept(RunStanding::Absent));
    assert_eq!(logs_removed(logs), TreeSize::default());
    assert_swept_nothing(&sweep);
    assert_blocks(size);
    assert_weight(size, weight_below(&tmp.runs()), "the size");

    // On the runtime, in a task that holds the store through an `Rc`.
    let store = Rc::new(tmp.store());
    let moved = Rc::clone(&store);
    let task = tokio::task::spawn_local(async move {
        let query = OldRunsQuery {
            after: None,
            limit: 10,
        };
        let runs = moved.old_runs(&query).await.unwrap();
        let standing = moved.run_standing(&r(0)).await.unwrap();
        (runs, standing)
    });
    let (runs, standing) = task.await.unwrap();
    assert_eq!(runs, five_runs);
    assert_eq!(standing, finished_first);

    // On the runtime, `run_standing` is ready at its first poll, with the same answer.
    let polled = ready(store.run_standing(&r(0))).unwrap();
    assert_eq!(polled, finished_first);

    tmp.assert_unchanged(&before, "the calls of case 2");
}

/// The six methods for the run `r(0)` and the time `LATER`, where there is nothing: the
/// answers of PG6.
fn assert_nothing_there(tmp: &Tmp) {
    assert_eq!(tmp.old_runs(None, 10), page(&[], None));
    assert_eq!(tmp.standing(&r(0)), RunStanding::Absent);
    assert_eq!(
        tmp.remove(&r(0), later()),
        RunRemoval::Kept(RunStanding::Absent)
    );
    assert_eq!(
        tmp.remove_logs(&r(0)),
        LogsRemoval::Kept(RunStanding::Absent)
    );
    assert_swept_nothing(&tmp.sweep(later()));
    assert_eq!(tmp.size(), TreeSize::default());
}

#[test]
fn case_03_without_a_data_root_every_method_answers_that_nothing_is_there() {
    let tmp = Tmp::new();
    assert!(!exists(tmp.root()));

    assert_nothing_there(&tmp);
    assert!(!exists(tmp.root()), "a call created the data root");
    assert!(tmp.seen().is_empty());

    // The same with the data root an empty folder, which stays empty.
    folder(tmp.root());
    let before = tmp.seen();
    assert_nothing_there(&tmp);
    assert!(is_empty_folder(tmp.root()));
    tmp.assert_unchanged(&before, "the calls on an empty data root");
}

#[test]
fn case_04_the_three_reading_methods_change_nothing() {
    let tmp = Tmp::new();
    standings(&tmp);
    write(&format!("{}/kept.txt", tmp.parked(&r(9))), b"parked");
    write(&tmp.temporary_marker(&r(9)), b"");
    let before = tmp.seen();

    let mut runs = rs(0, 6);
    runs.push(r(8));
    assert_eq!(tmp.old_runs(None, 1000), page(&runs, None));
    for (run, expected) in standings_expected(&tmp) {
        assert_eq!(tmp.standing(&run), expected, "{run:?}");
    }
    assert_eq!(tmp.standing(&r(7)), RunStanding::Absent);
    assert_eq!(tmp.standing(&r(9)), RunStanding::Absent);
    assert_weight(tmp.size(), weight_below(&tmp.runs()), "the size");

    tmp.assert_unchanged(&before, "old_runs, run_standing and runs_size");
}

#[test]
fn case_05_a_second_store_value_gives_the_same_answers_and_nothing_is_kept_between_calls() {
    let tmp = Tmp::new();
    let first = five(&tmp);
    let second = tmp.store();
    let query = OldRunsQuery {
        after: None,
        limit: 10,
    };

    let five_runs = page(&rs(0, 4), None);
    assert_eq!(ready(first.old_runs(&query)).unwrap(), five_runs);
    assert_eq!(ready(second.old_runs(&query)).unwrap(), five_runs);
    let finished_first = finished(0, RunStatus::Success);
    assert_eq!(ready(first.run_standing(&r(0))).unwrap(), finished_first);
    assert_eq!(ready(second.run_standing(&r(0))).unwrap(), finished_first);

    made(&first, &r(5), RunStatus::Success);

    let six_runs = page(&rs(0, 5), None);
    assert_eq!(ready(first.old_runs(&query)).unwrap(), six_runs);
    assert_eq!(ready(second.old_runs(&query)).unwrap(), six_runs);
}

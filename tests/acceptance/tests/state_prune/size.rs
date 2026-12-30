//! Cases 52 to 55 and 85: the size of everything below `runs`, the calls on a runtime, and
//! the space on disk (specification, PZ1 to PZ4, PT2, PT5, D16, section 7).

use pero_contracts::state::RunStatus;
use pero_state::{
    LogsRemoval, OldRuns, OldRunsQuery, PruneStore, RunRemoval, RunStanding, Sweep, TreeSize,
};

use crate::scenes::five;
use crate::support::{
    MIB, Out, Refused, Tmp, YAML, assert_blocks, assert_weight, context, entries_and_bytes,
    finished, folder, full, full_bytes, is_file, json, later, link, made, noise, outside_runtime,
    page, r, ready, refused, removed, rr, rs, state, sync, weight, weight_below, write,
    write_synced,
};

#[test]
fn case_52_the_size_is_the_weight_of_everything_below_runs_and_of_nothing_else() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    let other = rr("sandbox", "nightly", 1);
    made(&store, &other, RunStatus::Running);
    let big = out.big();
    write(&format!("{}/file.txt", tmp.parked(&r(2))), b"12345");
    write(&format!("{}/readme.txt", tmp.runs()), b"7 bytes");
    write(&format!("{}/.hidden/file.txt", tmp.wf()), b"123");
    link(&big, &format!("{}/link", tmp.wf()));
    assert!(is_file(&tmp.marker(&other)));
    let outside = out.picture();
    let before = tmp.seen();

    let size = tmp.size();
    assert_weight(size, weight_below(&tmp.runs()), "the size");
    // The same number, counted by hand. The entries below `RUNS`: `team`, `portal-export`,
    // the 8 of the run folder of `full`, the parked folder and its file, `.hidden` and its
    // file, the link, `readme.txt`, `sandbox`, `nightly`, and the 5 of the run folder of
    // `made`: the folder, three files and the folder `steps`.
    let made_bytes = (YAML.len()
        + json(&context(&other)).len()
        + json(&state(&other, RunStatus::Running)).len()) as u64;
    assert_weight(
        size,
        entries_and_bytes(
            23,
            full_bytes(&r(0), RunStatus::Success) + made_bytes + 5 + 7 + 3,
        ),
        "the size",
    );
    assert!(size.bytes < MIB, "the bytes of `OUT/big` are in the size");

    tmp.assert_unchanged(&before, "runs_size");
    out.assert_unchanged(&outside);
}

#[test]
fn case_53_a_regular_file_at_runs_is_not_a_folder() {
    let tmp = Tmp::new();
    write(&tmp.runs(), b"a plain file");
    let before = tmp.seen();

    let error = tmp.size_refused();
    assert_eq!(refused(&error), Refused::NotAFolder(tmp.runs()));

    tmp.assert_unchanged(&before, "runs_size");
}

#[test]
fn case_53_a_link_at_runs_is_not_a_folder_and_is_not_gone_through() {
    let tmp = Tmp::new();
    let out = Out::new();
    link(&out.big(), &tmp.runs());
    let outside = out.picture();
    let before = tmp.seen();

    let error = tmp.size_refused();
    assert_eq!(refused(&error), Refused::NotAFolder(tmp.runs()));

    tmp.assert_unchanged(&before, "runs_size");
    out.assert_unchanged(&outside);
}

#[test]
fn case_54_runs_itself_is_not_counted_and_an_empty_folder_weighs_one_entry() {
    let tmp = Tmp::new();
    folder(&tmp.runs());
    assert_eq!(tmp.size(), TreeSize::default());

    folder(&tmp.wf());
    assert_weight(tmp.size(), entries_and_bytes(2, 0), "the size");
}

/// A weight without its `on_disk`, which only case 85 compares.
fn plain(size: TreeSize) -> TreeSize {
    assert_blocks(size);
    TreeSize { on_disk: 0, ..size }
}

/// The answers of the six calls of case 55, in a form that can be compared: every weight
/// without its `on_disk`, and of the sweep its numbers and whether it names a failure.
#[derive(Debug, PartialEq, Eq)]
struct Row {
    runs: OldRuns,
    standing: RunStanding,
    logs: LogsRemoval,
    removal: RunRemoval,
    sweep: (u32, u32, TreeSize, u32, bool),
    size: TreeSize,
}

impl Row {
    fn of(
        runs: OldRuns,
        standing: RunStanding,
        logs: LogsRemoval,
        removal: RunRemoval,
        sweep: Sweep,
        size: TreeSize,
    ) -> Row {
        Row {
            runs,
            standing,
            logs: match logs {
                LogsRemoval::Removed { freed } => LogsRemoval::Removed {
                    freed: plain(freed),
                },
                kept @ LogsRemoval::Kept(_) => kept,
            },
            removal: match removal {
                RunRemoval::Removed { standing, freed } => RunRemoval::Removed {
                    standing,
                    freed: plain(freed),
                },
                kept @ RunRemoval::Kept(_) => kept,
            },
            sweep: (
                sweep.parked,
                sweep.temporary,
                plain(sweep.freed),
                sweep.failed,
                sweep.first_failure.is_some(),
            ),
            size: plain(size),
        }
    }
}

/// The query of case 55.
fn first_ten() -> OldRunsQuery {
    OldRunsQuery {
        after: None,
        limit: 10,
    }
}

#[tokio::test(flavor = "local")]
async fn case_55_the_answers_do_not_depend_on_whether_a_call_is_made_on_a_runtime() {
    // On the runtime, awaited.
    let on = Tmp::new();
    five(&on);
    let dir_weight = weight(&on.dir(&r(0)));
    let store = on.store();
    let awaited = Row::of(
        store.old_runs(&first_ten()).await.unwrap(),
        store.run_standing(&r(0)).await.unwrap(),
        store.remove_run_logs(&r(0)).await.unwrap(),
        store.remove_run(&r(0), later()).await.unwrap(),
        store.sweep_leftovers(later()).await.unwrap(),
        store.runs_size().await.unwrap(),
    );

    // The same six calls on a second, equal start state, outside a runtime, through `ready`.
    let off = Tmp::new();
    five(&off);
    let polled = outside_runtime(|| {
        let store = off.store();
        Row::of(
            ready(store.old_runs(&first_ten())).unwrap(),
            ready(store.run_standing(&r(0))).unwrap(),
            ready(store.remove_run_logs(&r(0))).unwrap(),
            ready(store.remove_run(&r(0), later())).unwrap(),
            ready(store.sweep_leftovers(later())).unwrap(),
            ready(store.runs_size()).unwrap(),
        )
    });

    assert_eq!(awaited, polled);
    assert!(
        on.seen() == off.seen(),
        "the two trees differ in {:?}",
        on.seen().differences(&off.seen())
    );

    // And both rows are the answers that the specification gives for `FIVE`.
    let expected = Row {
        runs: page(&rs(0, 4), None),
        standing: finished(0, RunStatus::Success),
        logs: LogsRemoval::Removed {
            freed: TreeSize::default(),
        },
        removal: RunRemoval::Removed {
            standing: finished(0, RunStatus::Success),
            freed: plain(dir_weight),
        },
        sweep: (0, 0, TreeSize::default(), 0, false),
        size: plain(weight_below(&on.runs())),
    };
    assert_eq!(awaited, expected);
    assert_eq!(dir_weight.entries, 5);
}

#[test]
fn case_85_the_space_on_disk_is_the_blocks_that_the_system_reports() {
    let tmp = Tmp::new();
    let out = Out::new();
    // Every file of this case is written by hand and then synced.
    write_synced(&tmp.run(&r(0)), &json(&state(&r(0), RunStatus::Success)));
    write_synced(&tmp.context(&r(0)), &json(&context(&r(0))));
    let output = format!("{}/output", tmp.fetch(&r(0)));
    write_synced(&format!("{output}/big.bin"), &noise(MIB));
    out.big();
    sync(&out.big_file());
    link(&out.big_file(), &format!("{output}/link"));
    let outside = out.picture();
    let late = "this file system reports the blocks of a file late, or not at all: case 85 needs \
                one that reports them as soon as the file is synced, and fails here";

    let b = weight_below(&tmp.runs());
    let first = tmp.size();
    let second = tmp.size();
    let b2 = weight_below(&tmp.runs());
    assert!(
        b == b2,
        "the file system changed its report under the test, from {b:?} to {b2:?}: {late}"
    );
    assert!(
        b.on_disk >= MIB,
        "a synced file of 1 048 576 bytes takes {} bytes on disk: {late}",
        b.on_disk
    );
    assert_eq!(first, b, "the first size, in all three fields");
    assert_eq!(second, b, "the second size, in all three fields");
    // `team`, `portal-export`, the run folder with its two documents, `steps`, `fetch`,
    // `output`, `big.bin` and the link.
    assert_eq!(b.entries, 10);
    assert_blocks(b);

    let w = weight(&tmp.dir(&r(0)));
    let (standing, freed) = removed(tmp.remove(&r(0), later()));
    assert_eq!(standing, finished(0, RunStatus::Success));
    assert!(
        freed == w,
        "the removal freed {freed:?}, and the run folder weighed {w:?} before it; where only \
         `on_disk` differs: {late}"
    );
    assert!(freed.on_disk >= MIB, "{freed:?}");

    let last = tmp.size();
    assert_eq!((last.entries, last.bytes), (2, 0), "{last:?}");
    assert!(
        last.on_disk + MIB <= b.on_disk,
        "the size on disk went from {} to {}",
        b.on_disk,
        last.on_disk
    );

    out.assert_unchanged(&outside);
}

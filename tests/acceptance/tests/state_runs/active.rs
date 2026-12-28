//! Cases 69 to 75: the runs that have a marker (specification, M1 to M6).

use std::fs;
use std::os::unix::fs::symlink;

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_state::{FileStore, RunStore, Take};

use crate::support::{R1_ID, Tmp, new_run, r1, ready, run, state, storage_failure};

/// The five runs of case 70, `[a, b, c, d, e]`, created in this order in a new store.
fn five_runs(tmp: &Tmp) -> (FileStore, [RunRef; 5]) {
    let store = tmp.store();
    let runs = [
        r1(),
        run("team", "alpha", R1_ID),
        run("sandbox", "portal-export", "2026-12-11T00-00-00Z_0000"),
        run("team", "portal-export", "2026-12-09T00-00-00Z_zzzz"),
        run("sandbox", "zeta", R1_ID),
    ];
    for r in &runs {
        ready(store.create_run(&new_run(r, &[]))).unwrap();
    }
    (store, runs)
}

/// `[c, e, b, a, d]` of the cases 70 and 71: the five runs in the order of the run list.
fn in_list_order(runs: &[RunRef; 5]) -> Vec<RunRef> {
    let [a, b, c, d, e] = runs;
    vec![c.clone(), e.clone(), b.clone(), a.clone(), d.clone()]
}

#[test]
fn case_69_no_active_folder_and_an_empty_one_give_an_empty_list() {
    let tmp = Tmp::new();
    fs::create_dir(tmp.root()).unwrap();
    let store = tmp.store();

    assert!(ready(store.active_runs()).unwrap().is_empty());

    fs::create_dir(format!("{}/active", tmp.root())).unwrap();
    assert!(ready(store.active_runs()).unwrap().is_empty());
}

#[test]
fn case_70_the_active_runs_come_in_the_order_of_the_run_list() {
    let tmp = Tmp::new();
    let (store, runs) = five_runs(&tmp);

    assert_eq!(ready(store.active_runs()).unwrap(), in_list_order(&runs));
}

#[test]
fn case_71_only_a_regular_file_with_the_name_of_a_marker_counts() {
    let tmp = Tmp::new();
    let (store, runs) = five_runs(&tmp);
    let active = format!("{}/active", tmp.root());
    for name in [
        ".team.x.2026-12-10T03-00-02Z_k7f2.json.tmp",
        "notes.txt",
        "team.portal-export.json",
        "Team.x.2026-12-10T03-00-02Z_k7f2.json",
        "team.x.2026-13-10T03-00-02Z_k7f2.json",
        "team.x.2026-12-10T03-00-02Z_k7f2.json.bak",
        "team.x.y.2026-12-10T03-00-02Z_k7f2.json",
    ] {
        fs::write(format!("{active}/{name}"), b"x").unwrap();
    }
    let under_a_folder = run("team", "y", R1_ID);
    let under_a_link = run("team", "z", R1_ID);
    fs::create_dir(tmp.marker(&under_a_folder)).unwrap();
    symlink(tmp.marker(&runs[1]), tmp.marker(&under_a_link)).unwrap();
    assert_eq!(
        tmp.marker(&under_a_link),
        format!("{active}/team.z.2026-12-10T03-00-02Z_k7f2.json")
    );
    let before = tmp.tree();

    assert_eq!(ready(store.active_runs()).unwrap(), in_list_order(&runs));

    let new_store = tmp.store();
    assert_eq!(
        ready(new_store.take_run(&under_a_folder)).unwrap(),
        Take::NotActive
    );
    assert_eq!(
        ready(new_store.take_run(&under_a_link)).unwrap(),
        Take::NotActive
    );
    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_72_the_content_of_a_marker_is_not_read() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let r1 = r1();
    let second = run("team", "portal-export", "2026-12-10T03-00-03Z_0001");
    let third = run("team", "portal-export", "2026-12-10T03-00-04Z_0002");
    for r in [&r1, &second, &third] {
        ready(store.create_run(&new_run(r, &[]))).unwrap();
    }
    let marker_of_r1 = fs::read(tmp.marker(&r1)).unwrap();
    fs::write(tmp.marker(&r1), b"").unwrap();
    fs::write(tmp.marker(&second), b"garbage").unwrap();
    fs::write(tmp.marker(&third), marker_of_r1).unwrap();

    assert_eq!(
        ready(store.active_runs()).unwrap(),
        [third.clone(), second.clone(), r1.clone()]
    );

    let new_store = tmp.store();
    for r in [&r1, &second, &third] {
        assert_eq!(ready(new_store.take_run(r)).unwrap(), Take::Taken, "{r:?}");
    }
}

#[test]
fn case_73_the_list_is_the_names_in_the_active_folder_and_nothing_below_runs_is_looked_at() {
    let tmp = Tmp::new();
    let root = tmp.root();
    let r1 = r1();
    let later = run("team", "alpha", "2026-12-11T00-00-00Z_0000");
    fs::create_dir(root).unwrap();
    fs::create_dir(format!("{root}/active")).unwrap();
    fs::write(format!("{root}/runs"), b"x").unwrap();
    fs::write(tmp.marker(&r1), b"").unwrap();
    fs::write(tmp.marker(&later), b"").unwrap();
    let store = tmp.store();
    let before = tmp.tree();

    assert_eq!(ready(store.active_runs()).unwrap(), [later, r1]);
    assert_eq!(tmp.tree(), before);
}

#[test]
fn case_74_a_file_in_place_of_the_active_folder_fails_the_list() {
    let tmp = Tmp::new();
    let root = tmp.root();
    fs::create_dir(root).unwrap();
    fs::write(format!("{root}/active"), b"x").unwrap();
    let store = tmp.store();

    let failure = storage_failure(ready(store.active_runs()));

    assert_eq!(failure, ("ListFolder", format!("{root}/active")));
}

#[test]
fn case_75_a_finished_run_is_no_longer_listed() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let first = r1();
    let second = run("team", "portal-export", "2026-12-10T03-00-03Z_0001");
    let third = run("team", "portal-export", "2026-12-10T03-00-04Z_0002");
    for r in [&first, &second, &third] {
        ready(store.create_run(&new_run(r, &[]))).unwrap();
    }

    ready(store.write_run_state(&state(&second, RunStatus::Success))).unwrap();

    assert_eq!(ready(store.active_runs()).unwrap(), [third, first]);
}

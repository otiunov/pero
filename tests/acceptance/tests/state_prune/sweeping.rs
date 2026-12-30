//! Cases 46 to 51: sweeping leftovers (specification, PW1 to PW6, PK2 to PK4, PN1, PN7).

use pero_contracts::Timestamp;
use pero_contracts::state::RunStatus;
use pero_state::TreeSize;

use crate::support::{
    MIB, Out, Refused, Tmp, assert_swept, assert_swept_nothing, entries_and_bytes, exists, folder,
    id, is_file, later, link, made, old, parked_name, r, refused, rr, run_folder, weight, write,
    young,
};

/// The sum of two weights.
fn sum(a: TreeSize, b: TreeSize) -> TreeSize {
    TreeSize {
        bytes: a.bytes + b.bytes,
        on_disk: a.on_disk + b.on_disk,
        entries: a.entries + b.entries,
    }
}

#[test]
fn case_46_a_sweep_removes_every_parked_folder_and_the_old_temporary_files_of_markers() {
    let tmp = Tmp::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Success);
    made(&store, &r(1), RunStatus::Running);
    made(&store, &rr("team", "billing", 2), RunStatus::Success);

    let parked = [
        tmp.parked(&r(3)),
        tmp.parked(&r(4)),
        tmp.parked(&rr("team", "billing", 5)),
    ];
    run_folder(&parked[0], &r(3));
    write(&format!("{}/steps/fetch/file.txt", parked[1]), b"x");
    folder(&parked[2]);
    let temporary = [
        tmp.temporary_marker(&r(6)),
        tmp.temporary_marker(&rr("team", "billing", 7)),
    ];
    write(&temporary[0], b"123");
    write(&temporary[1], b"");
    // The names are those of section 7 of the specification.
    assert_eq!(
        temporary[0],
        format!("{}/.team.portal-export.{}.json.tmp", tmp.active(), id(6))
    );
    assert_eq!(
        parked[0],
        format!("{}/.2026-12-10T03-03-00Z_0000.removed", tmp.wf())
    );

    let p = parked
        .iter()
        .map(|path| weight(path))
        .fold(TreeSize::default(), sum);
    assert_eq!(p.entries, 8);
    let f = temporary
        .iter()
        .map(|path| weight(path))
        .fold(TreeSize::default(), sum);
    assert_eq!((f.entries, f.bytes), (2, 3));

    // A parked folder has no age: it goes at a time at which every run id is young.
    let before = tmp.seen();
    let sweep = tmp.sweep(Timestamp::UNIX_EPOCH);
    assert_swept(&sweep, 3, 0, p);
    let gone: Vec<&str> = parked.iter().map(String::as_str).collect();
    tmp.assert_gone(&before, &gone, "the first sweep");
    assert!(is_file(&temporary[0]));
    assert!(is_file(&temporary[1]));

    // The temporary files go when their run ids are old.
    let before = tmp.seen();
    let sweep = tmp.sweep(later());
    assert_swept(&sweep, 0, 2, f);
    let gone: Vec<&str> = temporary.iter().map(String::as_str).collect();
    tmp.assert_gone(&before, &gone, "the second sweep");
    assert!(is_file(&tmp.marker(&r(1))));

    let before = tmp.seen();
    assert_swept_nothing(&tmp.sweep(later()));
    tmp.assert_unchanged(&before, "the third sweep");
}

#[test]
fn case_47_a_temporary_file_of_a_marker_is_removed_only_when_its_run_id_is_old() {
    let tmp = Tmp::new();
    let file = tmp.temporary_marker(&r(3));
    write(&file, b"{}\n");
    let w = weight(&file);
    let before = tmp.seen();

    assert_swept_nothing(&tmp.sweep(young(3)));
    assert_swept_nothing(&tmp.sweep(Timestamp::UNIX_EPOCH));
    tmp.assert_unchanged(&before, "a sweep at a time at which the run id is young");

    let sweep = tmp.sweep(old(3));
    assert_swept(&sweep, 0, 1, w);
    assert_eq!(sweep.freed.entries, 1);
    tmp.assert_gone(&before, &[&file], "the sweep");
}

#[test]
fn case_48_nothing_else_in_active_is_removed() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Running);
    out.big();
    let active = tmp.active();
    // A marker of a run that does not exist.
    tmp.hand_marker(&r(1));
    // Five names that are no temporary marker names.
    for name in [
        ".x.tmp".to_owned(),
        ".team.portal-export.notanid.json.tmp".to_owned(),
        format!(".team.{}.json.tmp", id(2)),
        format!("team.portal-export.{}.json.tmp", id(2)),
        format!(".team.portal-export.{}.json", id(2)),
    ] {
        write(&format!("{active}/{name}"), b"x");
    }
    // A folder and a link with temporary marker names.
    write(
        &format!("{}/file.txt", tmp.temporary_marker(&r(3))),
        b"in a folder",
    );
    link(&out.big_file(), &tmp.temporary_marker(&r(4)));
    let outside = out.picture();
    let before = tmp.seen();

    assert_swept_nothing(&tmp.sweep(Timestamp::MAX));

    tmp.assert_unchanged(&before, "the sweep");
    out.assert_unchanged(&outside);
}

#[test]
fn case_49_nothing_with_a_parked_name_is_removed_unless_it_is_a_folder_in_a_workflow_folder() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    made(&store, &r(0), RunStatus::Success);
    let big = out.big();
    let out_wf = format!("{}/wf", out.path());
    write(
        &format!("{out_wf}/{}/file.txt", parked_name(&id(9))),
        b"outside",
    );

    let wf = tmp.wf();
    let team = tmp.space_of(&r(0));
    // A folder with a parked name where no workflow folder is.
    for above in [tmp.runs(), team.clone(), tmp.dir(&r(0))] {
        write(
            &format!("{above}/{}/file.txt", parked_name(&id(1))),
            b"not in a workflow folder",
        );
    }
    // In the workflow folder: a file and a link with parked names, and three other names that
    // start with a dot.
    write(&format!("{wf}/{}", parked_name(&id(2))), b"a file");
    link(&big, &format!("{wf}/{}", parked_name(&id(3))));
    write(&format!("{wf}/.keep/file.txt"), b"x");
    write(&format!("{wf}/.notanid.removed/file.txt"), b"x");
    write(&format!("{wf}/{}.bak/file.txt", parked_name(&id(4))), b"x");
    // A link to a folder that holds a parked folder.
    link(&out_wf, &format!("{team}/linked"));
    let outside = out.picture();
    let before = tmp.seen();

    assert_swept_nothing(&tmp.sweep(later()));

    tmp.assert_unchanged(&before, "the sweep");
    out.assert_unchanged(&outside);
}

#[test]
fn case_50_a_a_sweep_works_in_runs_and_in_active() {
    let tmp = Tmp::new();
    write(&format!("{}/file.txt", tmp.parked(&r(0))), b"parked");
    write(&tmp.temporary_marker(&r(1)), b"");
    let before = tmp.seen();

    let sweep = tmp.sweep(later());
    assert_swept(&sweep, 1, 1, entries_and_bytes(3, 6));

    tmp.assert_gone(
        &before,
        &[&tmp.parked(&r(0)), &tmp.temporary_marker(&r(1))],
        "the sweep",
    );
}

#[test]
fn case_50_b_a_sweep_works_in_runs_when_nothing_is_at_active() {
    let tmp = Tmp::new();
    write(&format!("{}/file.txt", tmp.parked(&r(0))), b"parked");
    let before = tmp.seen();

    let sweep = tmp.sweep(later());
    assert_swept(&sweep, 1, 0, entries_and_bytes(2, 6));

    tmp.assert_gone(&before, &[&tmp.parked(&r(0))], "the sweep");
    assert!(!exists(&tmp.active()));
}

#[test]
fn case_50_c_a_regular_file_at_runs_ends_the_sweep_before_anything_is_removed() {
    let tmp = Tmp::new();
    write(&tmp.runs(), b"a plain file");
    write(&tmp.temporary_marker(&r(1)), b"");
    let before = tmp.seen();

    let error = tmp.sweep_refused(later());
    assert_eq!(refused(&error), Refused::NotAFolder(tmp.runs()));

    tmp.assert_unchanged(&before, "the sweep");
    assert!(is_file(&tmp.temporary_marker(&r(1))));
}

#[test]
fn case_50_d_a_regular_file_at_active_ends_the_sweep_before_anything_is_removed() {
    let tmp = Tmp::new();
    write(&format!("{}/file.txt", tmp.parked(&r(0))), b"parked");
    write(&tmp.active(), b"a plain file");
    let before = tmp.seen();

    let error = tmp.sweep_refused(later());
    assert_eq!(refused(&error), Refused::NotAFolder(tmp.active()));

    tmp.assert_unchanged(&before, "the sweep");
    assert!(is_file(&format!("{}/file.txt", tmp.parked(&r(0)))));
}

#[test]
fn case_51_a_link_inside_a_parked_folder_is_removed_as_a_link() {
    let tmp = Tmp::new();
    let out = Out::new();
    let big = out.big();
    let parked = tmp.parked(&r(0));
    let output = format!("{parked}/steps/fetch/output");
    link(&big, &format!("{output}/dir-link"));
    link(&out.big_file(), &format!("{output}/file-link"));
    write(&format!("{output}/data.bin"), &[7; 10]);
    let outside = out.picture();
    let before = tmp.seen();
    let w = weight(&parked);
    assert_eq!((w.entries, w.bytes), (7, 10));
    assert!(w.bytes < MIB);

    let sweep = tmp.sweep(later());
    assert_swept(&sweep, 1, 0, entries_and_bytes(7, 10));

    tmp.assert_gone(&before, &[&parked], "the sweep");
    assert!(!exists(&parked));
    out.assert_unchanged(&outside);
}

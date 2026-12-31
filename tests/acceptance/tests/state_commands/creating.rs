//! Cases 4 to 12: making a place (specification, section 8.2, CC1 to CC6; CK1, CK2; CG3, CN3).

use pero_contracts::RunId;
use pero_state::FileStore;

use crate::support::{
    Out, Said, Seen, Tmp, bits, c, create, created, exists, folder, id_taken, is_empty_folder,
    is_file, is_folder, is_link, link, logged, mask_bits, names_in, not_owned, refused, remove,
    result, set_bits, swept, t0, write,
};

#[test]
fn case_04_the_first_place_makes_the_root_and_commands_and_answers_the_three_paths() {
    let tmp = Tmp::new();
    assert!(!exists(tmp.root()));
    let store = tmp.store();

    let files = created(&store, &c(0));
    let dir = format!("{}/commands/2026-12-10T03-00-00Z_0000", tmp.root());
    assert_eq!(files.dir, dir);
    assert_eq!(files.result_file, format!("{dir}/result.json"));
    assert_eq!(files.log_file, format!("{dir}/output.log"));

    // Exactly three paths, and a look at each: all three are folders, none is a link.
    let seen = tmp.seen();
    assert_eq!(
        seen.names(),
        [
            "data",
            "data/commands",
            "data/commands/2026-12-10T03-00-00Z_0000"
        ]
    );
    assert!(is_folder(tmp.root()));
    assert!(is_folder(&tmp.commands()));
    assert!(is_empty_folder(&tmp.dir(&c(0))));
}

#[test]
fn case_05_commands_and_the_place_are_private_and_the_root_has_the_mode_of_the_system() {
    let tmp = Tmp::new();
    let m = mask_bits(&tmp);
    let store = tmp.store();
    created(&store, &c(0));

    for path in [tmp.commands(), tmp.dir(&c(0))] {
        let found = bits(&path);
        assert_eq!(found, 0o700 & m, "the bits of {path} are {found:o}");
        assert_eq!(found & 0o077, 0, "the bits of {path} are {found:o}");
    }
    let root = bits(tmp.root());
    assert_eq!(
        root, m,
        "the bits of the data root are {root:o}, M is {m:o}"
    );
}

#[test]
fn case_06_a_folder_commands_that_exists_keeps_its_mode() {
    let tmp = Tmp::new();
    let m = mask_bits(&tmp);
    folder(&tmp.commands());
    set_bits(&tmp.commands(), 0o755);
    let store = tmp.store();

    created(&store, &c(0));
    let commands = bits(&tmp.commands());
    assert_eq!(commands, 0o755, "the bits of COMMANDS are {commands:o}");
    let place = bits(&tmp.dir(&c(0)));
    assert_eq!(place, 0o700 & m, "the bits of the place are {place:o}");
}

#[test]
fn case_07_one_place_for_each_id_and_an_id_that_is_taken_is_refused() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let first = RunId::new(t0(), 0);
    let second = RunId::new(t0(), 1);
    assert_eq!(first, c(0));

    created(&store, &first);
    created(&store, &second);
    assert_eq!(
        names_in(&tmp.commands()),
        ["2026-12-10T03-00-00Z_0000", "2026-12-10T03-00-00Z_0001"]
    );
    assert!(is_empty_folder(&tmp.dir(&first)));
    assert!(is_empty_folder(&tmp.dir(&second)));

    let before = tmp.seen();
    // The id that the value owns already.
    let again = RunId::new(t0(), 0);
    assert_eq!(
        refused(create(&store, &again)),
        id_taken(&again, tmp.dir(&c(0)))
    );
    // The suffix after the last one: the id of the call, at the place of `c(0)`.
    let wrapped = RunId::new(t0(), 1_679_616);
    assert_eq!(
        refused(create(&store, &wrapped)),
        id_taken(&wrapped, tmp.dir(&c(0)))
    );
    tmp.assert_unchanged(&before, "the two refused creations");
}

/// Case 8 after its start: something has the name of the place. The creation is refused,
/// nothing changes, and the value does not own the id.
fn the_name_is_taken(tmp: &Tmp, out: Option<&Out>) {
    let store = tmp.store();
    let before = tmp.seen();
    let outside = out.map(Out::picture);

    assert_eq!(
        refused(create(&store, &c(0))),
        id_taken(&c(0), tmp.dir(&c(0)))
    );
    tmp.assert_unchanged(&before, "the refused creation");
    assert_eq!(refused(result(&store, &c(0))), not_owned(&c(0)));
    tmp.assert_unchanged(&before, "the refused read of the result");
    if let (Some(out), Some(outside)) = (out, outside) {
        out.assert_unchanged(&outside);
    }
}

#[test]
fn case_08_a_a_folder_at_the_name_of_the_place_is_id_taken() {
    let tmp = Tmp::new();
    write(&format!("{}/file.txt", tmp.dir(&c(0))), b"keep");
    the_name_is_taken(&tmp, None);
    assert!(is_folder(&tmp.dir(&c(0))));
}

#[test]
fn case_08_b_a_regular_file_at_the_name_of_the_place_is_id_taken() {
    let tmp = Tmp::new();
    write(&tmp.dir(&c(0)), b"keep");
    the_name_is_taken(&tmp, None);
    assert!(is_file(&tmp.dir(&c(0))));
}

#[test]
fn case_08_c_a_link_to_a_folder_at_the_name_of_the_place_is_id_taken_and_not_followed() {
    let tmp = Tmp::new();
    let out = Out::new();
    link(&out.place(&c(0)), &tmp.dir(&c(0)));
    the_name_is_taken(&tmp, Some(&out));
    assert!(is_link(&tmp.dir(&c(0))));
}

#[test]
fn case_08_d_a_link_to_nothing_at_the_name_of_the_place_is_id_taken_and_nothing_is_made() {
    let tmp = Tmp::new();
    let out = Out::new();
    link(&out.absent(), &tmp.dir(&c(0)));
    the_name_is_taken(&tmp, Some(&out));
    assert!(is_link(&tmp.dir(&c(0))));
    assert!(!exists(&out.absent()));
}

/// Case 9 after its start: `ROOT` is there and something that is no folder is at `COMMANDS`.
fn commands_is_no_folder(tmp: &Tmp, out: Option<&Out>) {
    let store = tmp.store();
    let before = tmp.seen();
    let outside = out.map(Out::picture);

    assert_eq!(
        refused(create(&store, &c(0))),
        Said::NotAFolder(tmp.commands())
    );
    tmp.assert_unchanged(&before, "the refused creation");
    if let (Some(out), Some(outside)) = (out, outside) {
        out.assert_unchanged(&outside);
    }
}

#[test]
fn case_09_a_a_regular_file_at_commands_is_not_a_folder() {
    let tmp = Tmp::new();
    write(&tmp.commands(), b"keep");
    commands_is_no_folder(&tmp, None);
    assert!(is_file(&tmp.commands()));
}

#[test]
fn case_09_b_a_link_to_a_folder_at_commands_is_not_a_folder_and_no_place_is_made_behind_it() {
    let tmp = Tmp::new();
    let out = Out::new();
    folder(tmp.root());
    let target = out.commands();
    link(&target, &tmp.commands());
    commands_is_no_folder(&tmp, Some(&out));
    assert!(is_link(&tmp.commands()));
    assert!(
        is_empty_folder(&target),
        "a folder was made in OUT/commands"
    );
}

#[test]
fn case_09_c_a_link_to_nothing_at_commands_is_not_a_folder_and_nothing_is_made() {
    let tmp = Tmp::new();
    let out = Out::new();
    folder(tmp.root());
    link(&out.absent(), &tmp.commands());
    commands_is_no_folder(&tmp, Some(&out));
    assert!(is_link(&tmp.commands()));
    assert!(!exists(&out.absent()));
}

#[test]
fn case_10_a_a_data_root_behind_a_link_keeps_the_text_it_was_given() {
    let tmp = Tmp::new();
    let real = format!("{}/real", tmp.path());
    let alias = format!("{}/alias", tmp.path());
    folder(&real);
    link(&real, &alias);
    let store = tmp.store_through_link("alias", "real");

    let files = created(&store, &c(0));
    assert_eq!(
        files.dir,
        format!("{alias}/data/commands/2026-12-10T03-00-00Z_0000")
    );
    assert!(is_folder(&format!(
        "{real}/data/commands/2026-12-10T03-00-00Z_0000"
    )));
}

#[test]
fn case_10_b_slashes_at_the_end_of_the_data_root_are_not_in_the_paths() {
    let tmp = Tmp::new();
    let store = tmp.store_over_text(&format!("{}//", tmp.root()));

    let files = created(&store, &c(0));
    assert_eq!(
        files.dir,
        format!("{}/commands/2026-12-10T03-00-00Z_0000", tmp.root())
    );
    assert_eq!(files, tmp.files(&c(0)));
    assert!(is_folder(&tmp.dir(&c(0))));
}

#[test]
fn case_11_a_an_id_is_free_again_after_its_place_was_removed() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));

    match remove(&store, &c(0)) {
        Ok(true) => {}
        other => panic!("remove_command gave {other:?}"),
    }
    let files = created(&store, &c(0));
    assert_eq!(files, tmp.files(&c(0)));
    assert!(is_empty_folder(&tmp.dir(&c(0))));
}

#[test]
fn case_11_b_an_id_is_free_once_the_file_at_its_name_is_gone() {
    let tmp = Tmp::new();
    let store = tmp.store();
    write(&tmp.dir(&c(0)), b"keep");

    assert_eq!(
        refused(create(&store, &c(0))),
        id_taken(&c(0), tmp.dir(&c(0)))
    );
    tmp.remove_name(&tmp.dir(&c(0)));
    let files = created(&store, &c(0));
    assert_eq!(files, tmp.files(&c(0)));
    assert!(is_empty_folder(&tmp.dir(&c(0))));
}

/// Everything below `TMP` but `COMMANDS` and what is below it.
fn beside_commands(tmp: &Tmp) -> Seen {
    tmp.seen().without("data/commands")
}

/// The neighbours of case 12 are as they were.
#[track_caller]
fn assert_neighbours(tmp: &Tmp, before: &Seen, what: &str) {
    let after = beside_commands(tmp);
    assert!(
        *before == after,
        "{what} changed {:?}",
        before.differences(&after)
    );
}

/// The calls of case 12, each of which must be `Ok`, with a look at the neighbours after
/// every one.
fn every_call_beside_the_neighbours(tmp: &Tmp, store: &FileStore, before: &Seen) {
    tmp.placed(store, &c(0));
    assert_neighbours(tmp, before, "placed(c(0))");

    match result(store, &c(0)) {
        Ok(Some(_)) => {}
        other => panic!("command_result gave {other:?}"),
    }
    assert_neighbours(tmp, before, "result(c(0))");

    logged(store, &c(0), None, None);
    assert_neighbours(tmp, before, "log(c(0))");

    tmp.filled(&c(1));
    swept(store);
    assert_neighbours(tmp, before, "sweep()");

    if let Err(error) = remove(store, &c(0)) {
        panic!("remove_command failed: {error:?}");
    }
    assert_neighbours(tmp, before, "remove(c(0))");
}

#[test]
fn case_12_no_method_touches_another_entry_of_the_data_root() {
    let tmp = Tmp::new();
    let root = tmp.root();
    for path in [
        format!("{root}/daemon.log"),
        format!("{root}/pero.sock"),
        format!("{root}/runs/keep.txt"),
        format!("{root}/active/keep.txt"),
        format!("{root}/workflows/keep.txt"),
        format!("{root}/other/keep.txt"),
    ] {
        write(&path, b"keep");
    }
    let before = beside_commands(&tmp);
    assert_eq!(
        before.names(),
        [
            "data",
            "data/active",
            "data/active/keep.txt",
            "data/daemon.log",
            "data/other",
            "data/other/keep.txt",
            "data/pero.sock",
            "data/runs",
            "data/runs/keep.txt",
            "data/workflows",
            "data/workflows/keep.txt",
        ]
    );
    let store = tmp.store();

    every_call_beside_the_neighbours(&tmp, &store, &before);

    // At the end: the six files and their folders, and beside them only `data/commands`, an
    // empty folder.
    let end = tmp.seen();
    let mut names = before.names();
    names.push("data/commands");
    names.sort_unstable();
    assert_eq!(end.names(), names);
    assert!(is_empty_folder(&tmp.commands()));
}

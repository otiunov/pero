//! Cases 27 to 33: removing a place (specification, section 8.5, CD1 to CD6; CK3, CK5; CG5;
//! RS6).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pero_state::FileStore;

use crate::support::{
    Out, Said, Tmp, bits, c, create, created, exists, id_taken, is_empty_folder, is_file,
    is_folder, is_link, link, litter, log, not_owned, refused, remove, rename, res, result,
    set_bits, write,
};

/// `remove(c(n))` that must be `Ok` with this answer.
#[track_caller]
fn assert_removed(store: &FileStore, n: u64, expected: bool) {
    match remove(store, &c(n)) {
        Ok(answer) if answer == expected => {}
        other => panic!("remove_command(c({n})) gave {other:?}, and not Ok({expected})"),
    }
}

/// Nothing is at `DIR(c(0))` and nothing at `PARKED(c(0))`, and `COMMANDS` is an empty folder.
#[track_caller]
fn assert_all_gone(tmp: &Tmp) {
    assert!(!exists(&tmp.dir(&c(0))), "something is at DIR(c(0))");
    assert!(!exists(&tmp.parked(&c(0))), "something is at PARKED(c(0))");
    assert!(
        is_empty_folder(&tmp.commands()),
        "COMMANDS is no empty folder"
    );
}

#[test]
fn case_27_a_removal_takes_exactly_its_place_and_ends_the_ownership() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    tmp.placed(&store, &c(1));

    let before = tmp.seen();
    assert_removed(&store, 0, true);
    tmp.assert_gone(&before, &[&tmp.dir(&c(0))], "the removal of c(0)");
    assert!(!exists(&tmp.parked(&c(0))), "something is at PARKED(c(0))");
    assert!(is_folder(&tmp.commands()));
    assert!(is_file(&tmp.result(&c(1))));
    assert!(is_file(&tmp.log(&c(1))));

    let before = tmp.seen();
    assert_eq!(refused(remove(&store, &c(0))), not_owned(&c(0)));
    tmp.assert_unchanged(&before, "the refused second removal");
}

#[test]
fn case_28_everything_in_the_place_goes_with_it_and_a_link_goes_as_a_link() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    litter(&tmp.dir(&c(0)), &out, &c(0));

    let before = tmp.seen();
    let outside = out.picture();
    assert_removed(&store, 0, true);
    tmp.assert_gone(&before, &[&tmp.dir(&c(0))], "the removal of c(0)");
    assert!(!exists(&tmp.parked(&c(0))), "something is at PARKED(c(0))");
    out.assert_unchanged(&outside);
}

#[test]
fn case_29_an_empty_place_is_removed_and_commands_stays() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));

    assert_removed(&store, 0, true);
    assert!(is_empty_folder(&tmp.commands()));
}

#[test]
fn case_30_a_a_parked_folder_of_an_earlier_removal_goes_with_the_place() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    write(&format!("{}/old.txt", tmp.parked(&c(0))), b"old");

    assert_removed(&store, 0, true);
    assert_all_gone(&tmp);
}

#[test]
fn case_30_b_a_place_that_was_parked_already_is_removed_from_its_parked_name() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    rename(&tmp.dir(&c(0)), &tmp.parked(&c(0)));

    assert_removed(&store, 0, true);
    assert_all_gone(&tmp);
}

/// Case 31 after `placed(c(0))`: `park` puts something that is no folder at `PARKED(c(0))`.
/// The removal is refused before the place is touched, the value still owns the place, and
/// the removal succeeds once the entry is gone.
fn the_parked_name_is_no_folder(tmp: &Tmp, out: Option<&Out>, park: impl FnOnce(&str)) {
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    park(&tmp.parked(&c(0)));

    let before = tmp.seen();
    let outside = out.map(Out::picture);
    assert_eq!(
        refused(remove(&store, &c(0))),
        Said::NotAFolder(tmp.parked(&c(0)))
    );
    tmp.assert_unchanged(&before, "the refused removal");
    match result(&store, &c(0)) {
        Ok(Some(found)) => assert_eq!(found, res(&c(0))),
        other => panic!("command_result after the refused removal gave {other:?}"),
    }

    tmp.remove_name(&tmp.parked(&c(0)));
    assert_removed(&store, 0, true);
    assert!(is_empty_folder(&tmp.commands()));
    if let (Some(out), Some(outside)) = (out, outside) {
        out.assert_unchanged(&outside);
    }
}

#[test]
fn case_31_a_a_regular_file_at_the_parked_name_stops_the_removal_before_the_place() {
    let tmp = Tmp::new();
    the_parked_name_is_no_folder(&tmp, None, |path| write(path, b"keep"));
}

#[test]
fn case_31_b_a_link_at_the_parked_name_is_never_followed_and_never_removed() {
    let tmp = Tmp::new();
    let out = Out::new();
    let target = out.place(&c(0));
    the_parked_name_is_no_folder(&tmp, Some(&out), |path| {
        link(&target, path);
        assert!(is_link(path));
    });
}

#[test]
fn case_32_a_a_place_that_the_value_did_not_make_is_not_its_own() {
    let tmp = Tmp::new();
    tmp.filled(&c(0));
    let a = tmp.store();

    let before = tmp.seen();
    assert_eq!(refused(remove(&a, &c(0))), not_owned(&c(0)));
    assert_eq!(refused(result(&a, &c(0))), not_owned(&c(0)));
    assert_eq!(refused(log(&a, &c(0), None, None)), not_owned(&c(0)));
    tmp.assert_unchanged(&before, "the three refused calls");
}

#[test]
fn case_32_b_a_second_value_does_not_own_the_place_of_the_first() {
    let tmp = Tmp::new();
    let a = tmp.store();
    tmp.placed(&a, &c(1));
    let b = tmp.store();

    let before = tmp.seen();
    assert_eq!(refused(remove(&b, &c(1))), not_owned(&c(1)));
    assert_eq!(refused(result(&b, &c(1))), not_owned(&c(1)));
    assert_eq!(refused(log(&b, &c(1), None, None)), not_owned(&c(1)));
    assert_eq!(refused(create(&b, &c(1))), id_taken(&c(1), tmp.dir(&c(1))));
    tmp.assert_unchanged(&before, "the four refused calls");
}

/// Gives every folder below the path that has the bits `0o500` the bits `0o700`, following
/// no link. It never panics: it runs when a guard is dropped.
fn make_writable_below(path: &Path) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(seen) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !seen.is_dir() {
            continue;
        }
        if seen.permissions().mode() & 0o777 == 0o500 {
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o700));
        }
        make_writable_below(&path);
    }
}

/// The guard of case 33: when it is dropped, also when the test fails, the folder that the
/// test gave the bits `0o500` has the bits `0o700` again, wherever below `TMP` a store has
/// moved it, so that the temporary folder can remove itself.
struct Writable<'a> {
    tmp: &'a Tmp,
}

impl Drop for Writable<'_> {
    fn drop(&mut self) {
        make_writable_below(Path::new(self.tmp.path()));
    }
}

#[test]
fn case_33_a_rename_that_is_refused_leaves_the_place_and_the_removal_can_be_made_again() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    let commands = tmp.commands();

    let _guard = Writable { tmp: &tmp };
    set_bits(&commands, 0o500);
    assert_eq!(bits(&commands), 0o500);
    // The case needs a system that honours the write bit of a folder for the user of the
    // test. Where it does not, as for the user root, the case cannot run, and it fails.
    let probe = format!("{commands}/probe");
    assert!(
        fs::write(&probe, b"").is_err(),
        "the user of this test can write into a folder with the bits 500: case 33 cannot run here"
    );

    let before = tmp.seen();
    assert_eq!(
        refused(remove(&store, &c(0))),
        Said::Park {
            from: tmp.dir(&c(0)),
            to: tmp.parked(&c(0)),
        }
    );
    tmp.assert_unchanged(&before, "the refused removal");
    assert!(is_file(&tmp.result(&c(0))));
    assert!(is_file(&tmp.log(&c(0))));

    set_bits(&commands, 0o700);
    assert_removed(&store, 0, true);
    assert!(!exists(&tmp.dir(&c(0))), "something is at DIR(c(0))");
}

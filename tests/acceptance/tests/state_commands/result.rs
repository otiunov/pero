//! Cases 14 to 20: the step result of a place (specification, section 8.3, CR1 to CR3; CG4;
//! CK1, CK2, CK4; CO2; and the same starts for the log, the removal and the sweep).

use pero_contracts::state::{CommandList, StateFile, StepKey, StepResult};

use crate::support::{
    Out, Said, Tmp, assert_sweep, c, create, created, exists, fill, folder, is_empty_folder,
    is_link, json, link, log, no_log, not_owned, refused, remove, rename, res, res_bytes, result,
    sweep, swept, write,
};

#[test]
fn case_14_no_result_then_only_the_temporary_name_then_the_result() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));

    let before = tmp.seen();
    match result(&store, &c(0)) {
        Ok(None) => {}
        other => panic!("an empty place gave {other:?}"),
    }
    tmp.assert_unchanged(&before, "the read of an empty place");

    write(
        &format!("{}/.result.json.tmp", tmp.dir(&c(0))),
        &res_bytes(&c(0)),
    );
    let before = tmp.seen();
    match result(&store, &c(0)) {
        Ok(None) => {}
        other => panic!("a place with the temporary name alone gave {other:?}"),
    }
    tmp.assert_unchanged(&before, "the read beside the temporary name");

    write(&tmp.result(&c(0)), &res_bytes(&c(0)));
    let before = tmp.seen();
    match result(&store, &c(0)) {
        Ok(Some(found)) => assert_eq!(found, res(&c(0))),
        other => panic!("a place with its result gave {other:?}"),
    }
    tmp.assert_unchanged(&before, "the read of the result");
}

/// Case 15 after `create(c(0))`: these bytes are at `RESULT(c(0))`, and the read answers
/// `Document` with the path and this reason of the reader of the document.
fn not_a_document(bytes: &[u8], reason: &'static str) {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));
    write(&tmp.result(&c(0)), bytes);

    let before = tmp.seen();
    assert_eq!(
        refused(result(&store, &c(0))),
        Said::Document(tmp.result(&c(0)), reason)
    );
    tmp.assert_unchanged(&before, "the refused read");
}

#[test]
fn case_15_a_one_brace_is_no_document() {
    not_a_document(b"{", "Invalid");
}

#[test]
fn case_15_b_a_result_of_a_newer_format_is_no_document() {
    let text = String::from_utf8(res_bytes(&c(0))).unwrap();
    let now = StepResult::FORMAT.get();
    let raised = text.replacen(
        &format!("\"format\": {now}"),
        &format!("\"format\": {}", now + 1),
        1,
    );
    assert_ne!(raised, text, "the text of RES has no member format: {text}");
    not_a_document(raised.as_bytes(), "Unsupported");
}

#[test]
fn case_16_a_a_result_that_names_another_command_is_misplaced() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));
    write(&tmp.result(&c(0)), &res_bytes(&c(1)));

    assert_eq!(
        refused(result(&store, &c(0))),
        Said::Misplaced {
            path: tmp.result(&c(0)),
            found: c(1),
        }
    );
}

#[test]
fn case_16_b_the_step_key_and_the_attempt_of_a_result_are_not_compared() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));
    let written = StepResult {
        step: StepKey::Entry {
            list: CommandList::NotifyFailed,
            index: 0,
        },
        attempt: 7,
        ..res(&c(0))
    };
    write(&tmp.result(&c(0)), &json(&written));

    match result(&store, &c(0)) {
        Ok(Some(found)) => assert_eq!(found, written),
        other => panic!("command_result gave {other:?}"),
    }
}

/// Case 17 after its start: something that is no regular file is at `RESULT(c(0))` of a place
/// that the value owns.
fn the_result_is_no_file(tmp: &Tmp, out: Option<&Out>, place: impl FnOnce(&str)) {
    let store = tmp.store();
    created(&store, &c(0));
    place(&tmp.result(&c(0)));

    let before = tmp.seen();
    let outside = out.map(Out::picture);
    assert_eq!(
        refused(result(&store, &c(0))),
        Said::NotAFile(tmp.result(&c(0)))
    );
    tmp.assert_unchanged(&before, "the refused read");
    if let (Some(out), Some(outside)) = (out, outside) {
        out.assert_unchanged(&outside);
    }
}

#[test]
fn case_17_a_a_folder_at_the_name_of_the_result_is_not_a_file() {
    let tmp = Tmp::new();
    the_result_is_no_file(&tmp, None, folder);
}

#[test]
fn case_17_b_a_link_to_a_result_is_not_a_file_and_is_not_read() {
    let tmp = Tmp::new();
    let out = Out::new();
    let target = format!("{}/result.json", out.place(&c(0)));
    assert_eq!(std::fs::read(&target).unwrap(), res_bytes(&c(0)));
    the_result_is_no_file(&tmp, Some(&out), |path| link(&target, path));
    assert!(is_link(&tmp.result(&c(0))));
}

#[test]
fn case_17_c_a_link_to_nothing_is_not_a_file() {
    let tmp = Tmp::new();
    let out = Out::new();
    let target = out.absent();
    the_result_is_no_file(&tmp, Some(&out), |path| link(&target, path));
    assert!(is_link(&tmp.result(&c(0))));
}

#[test]
fn case_18_a_link_at_the_name_of_an_owned_place_is_never_followed() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    created(&store, &c(0));
    tmp.remove_empty_folder(&tmp.dir(&c(0)));
    link(&out.place(&c(0)), &tmp.dir(&c(0)));

    let before = tmp.seen();
    let outside = out.picture();
    let not_a_folder = Said::NotAFolder(tmp.dir(&c(0)));
    assert_eq!(refused(result(&store, &c(0))), not_a_folder);
    assert_eq!(refused(log(&store, &c(0), None, None)), not_a_folder);
    assert_eq!(refused(remove(&store, &c(0))), not_a_folder);
    assert_sweep(&swept(&store), 0, 0, 1, 0);

    assert!(is_link(&tmp.dir(&c(0))), "the link is not at DIR(c(0))");
    tmp.assert_unchanged(&before, "the four calls");
    out.assert_unchanged(&outside);
}

#[test]
fn case_19_a_link_at_commands_is_never_followed_by_any_method() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    created(&store, &c(0));

    let target = out.commands();
    fill(&format!("{target}/{}", c(0)), &c(0));
    write(
        &format!("{target}/.2026-12-10T03-09-00Z_0000.removed/file.txt"),
        b"keep",
    );
    rename(&tmp.commands(), &format!("{}/moved", tmp.path()));
    link(&target, &tmp.commands());

    let before = tmp.seen();
    let outside = out.picture();
    let not_a_folder = Said::NotAFolder(tmp.commands());
    assert_eq!(refused(result(&store, &c(0))), not_a_folder);
    assert_eq!(refused(log(&store, &c(0), None, None)), not_a_folder);
    assert_eq!(refused(remove(&store, &c(0))), not_a_folder);
    assert_eq!(refused(sweep(&store)), not_a_folder);
    assert_eq!(refused(create(&store, &c(1))), not_a_folder);

    assert!(is_link(&tmp.commands()), "the link is not at COMMANDS");
    tmp.assert_unchanged(&before, "the five calls");
    out.assert_unchanged(&outside);
}

/// The four calls of case 20 for a place that the value owns and that is gone from the disk.
/// `look` is called after every call.
fn the_place_is_gone(tmp: &Tmp, store: &pero_state::FileStore, look: impl Fn(&str)) {
    match result(store, &c(0)) {
        Ok(None) => {}
        other => panic!("command_result gave {other:?}"),
    }
    look("result(c(0))");
    assert_eq!(
        refused(log(store, &c(0), None, None)),
        no_log(tmp.log(&c(0)))
    );
    look("log(c(0))");
    match remove(store, &c(0)) {
        Ok(false) => {}
        other => panic!("the first remove_command gave {other:?}"),
    }
    look("the first remove(c(0))");
    assert_eq!(refused(remove(store, &c(0))), not_owned(&c(0)));
    look("the second remove(c(0))");
}

#[test]
fn case_20_a_a_place_that_was_removed_by_hand_reads_as_nothing_and_stays_owned_until_removed() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    tmp.remove_folder(&tmp.dir(&c(0)));

    the_place_is_gone(&tmp, &store, |what| {
        assert!(
            is_empty_folder(&tmp.commands()),
            "COMMANDS is no empty folder after {what}"
        );
    });
}

#[test]
fn case_20_b_without_commands_the_calls_answer_the_same_and_do_not_make_it_again() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));
    tmp.remove_folder(&tmp.commands());

    the_place_is_gone(&tmp, &store, |what| {
        assert!(
            !exists(&tmp.commands()),
            "something is at COMMANDS after {what}"
        );
    });
}

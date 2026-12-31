//! Cases 21 to 26: the log of a place (specification, section 8.4, CL1 to CL4; CT2; CK4).

use pero_state::{CommandStore, DamagedLines, LogRead};

use crate::support::{
    HEADER, LogSaid, Out, Said, Tmp, Twin, c, created, entries_of, folder, is_link, line, link,
    log, log_of, log3, logged, no_log, nz, out_lines, ready, refused, twin, write,
};

/// The answer that case 21 names for `LOG3`: the three lines `one`, `two` and `three` in this
/// order, each with the time `T0` and the stream `Out`; the attempt 1, ended; not cut, and no
/// damaged line.
#[track_caller]
fn assert_log3(read: &LogRead) {
    assert_eq!(entries_of(read), out_lines(&["one", "two", "three"]));
    assert_eq!(read.answer.attempt, 1, "{read:?}");
    assert!(read.answer.ended, "{read:?}");
    assert!(!read.cut, "{read:?}");
    assert_eq!(read.damaged, DamagedLines::default(), "{read:?}");
}

#[test]
fn case_21_the_log_of_a_place_is_read_as_the_log_of_an_attempt_that_has_ended() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));

    let before = tmp.seen();
    let read = logged(&store, &c(0), None, None);
    tmp.assert_unchanged(&before, "the read of the log");

    assert_log3(&read);
    assert_eq!(read, twin(&store, &log3(), None, None));
}

#[test]
fn case_22_a_the_limit_and_the_bytes_bound_the_end_of_the_log() {
    let tmp = Tmp::new();
    let store = tmp.store();
    tmp.placed(&store, &c(0));

    let two = logged(&store, &c(0), nz(2), None);
    let one = logged(&store, &c(0), None, nz(1));
    assert_eq!(entries_of(&two), out_lines(&["two", "three"]));
    assert_eq!(entries_of(&one), out_lines(&["three"]));

    let twin = ready(Twin::make(&store));
    assert_eq!(two, ready(twin.read(&store, &log3(), nz(2), None)));
    assert_eq!(one, ready(twin.read(&store, &log3(), None, nz(1))));
}

#[test]
fn case_22_b_the_last_five_of_two_thousand_lines() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));
    let texts: Vec<String> = (0..2_000).map(|n| format!("line {n:04}")).collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let big = log_of(&texts);
    write(&tmp.log(&c(0)), &big);

    let read = logged(&store, &c(0), nz(5), None);
    assert_eq!(
        entries_of(&read),
        out_lines(&[
            "line 1995",
            "line 1996",
            "line 1997",
            "line 1998",
            "line 1999"
        ])
    );
    assert_eq!(read, twin(&store, &big, nz(5), None));
}

#[test]
fn case_23_a_a_place_without_a_log_has_no_log() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));

    let before = tmp.seen();
    assert_eq!(
        refused(log(&store, &c(0), None, None)),
        no_log(tmp.log(&c(0)))
    );
    tmp.assert_unchanged(&before, "the refused read of the log");
}

#[test]
fn case_23_b_a_log_without_bytes_is_a_log_without_entries() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));
    write(&tmp.log(&c(0)), b"");

    let before = tmp.seen();
    let read = logged(&store, &c(0), None, None);
    tmp.assert_unchanged(&before, "the read of the log");

    assert!(read.answer.entries.is_empty(), "{read:?}");
    assert_eq!(read, twin(&store, b"", None, None));
}

#[test]
fn case_23_c_the_temporary_name_of_the_log_is_never_read() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));
    write(&format!("{}/.output.log.tmp", tmp.dir(&c(0))), &log3());

    let before = tmp.seen();
    assert_eq!(
        refused(log(&store, &c(0), None, None)),
        no_log(tmp.log(&c(0)))
    );
    tmp.assert_unchanged(&before, "the refused read of the log");
}

/// Case 24 after `create(c(0))`: `place` puts something at `LOG(c(0))`, and the read answers
/// this error of the reader of a log, with `LOG(c(0))` as its path.
fn the_log_is_refused(
    out: Option<&Out>,
    place: impl FnOnce(&str),
    expected: impl FnOnce(String) -> LogSaid,
) -> Tmp {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));
    place(&tmp.log(&c(0)));

    let before = tmp.seen();
    let outside = out.map(Out::picture);
    assert_eq!(
        refused(log(&store, &c(0), None, None)),
        Said::Log(expected(tmp.log(&c(0))))
    );
    tmp.assert_unchanged(&before, "the refused read of the log");
    if let (Some(out), Some(outside)) = (out, outside) {
        out.assert_unchanged(&outside);
    }
    tmp
}

#[test]
fn case_24_a_a_folder_at_the_name_of_the_log_is_not_a_file() {
    the_log_is_refused(None, folder, LogSaid::NotAFile);
}

#[test]
fn case_24_b_a_link_to_a_log_is_not_a_file_and_is_not_read() {
    let out = Out::new();
    let target = format!("{}/output.log", out.place(&c(0)));
    assert_eq!(std::fs::read(&target).unwrap(), log3());
    let tmp = the_log_is_refused(Some(&out), |path| link(&target, path), LogSaid::NotAFile);
    assert!(is_link(&tmp.log(&c(0))));
}

#[test]
fn case_24_c_a_file_without_the_header_is_not_a_log() {
    the_log_is_refused(None, |path| write(path, b"not a log\n"), LogSaid::NotALog);
}

#[test]
fn case_24_d_a_header_of_a_newer_format_is_unsupported() {
    the_log_is_refused(
        None,
        |path| write(path, b"pero-log 2\n"),
        LogSaid::Unsupported,
    );
}

#[test]
fn case_25_a_line_that_is_no_entry_is_counted_and_is_no_error() {
    let tmp = Tmp::new();
    let store = tmp.store();
    created(&store, &c(0));
    let (one, three) = (line("one"), line("three"));
    let parts: [&[u8]; 4] = [HEADER, &one, b"not an entry\n", &three];
    let damaged = parts.concat();
    write(&tmp.log(&c(0)), &damaged);

    let read = logged(&store, &c(0), None, None);
    assert_eq!(entries_of(&read), out_lines(&["one", "three"]));
    assert_eq!(read.damaged.count, 1, "{read:?}");
    assert_eq!(read, twin(&store, &damaged, None, None));
}

#[tokio::test(flavor = "local")]
async fn case_26_on_a_runtime_the_read_of_the_log_is_awaited_and_answers_the_same() {
    let tmp = Tmp::new();
    let store = tmp.store();
    // The in-place method, through `ready` on the runtime.
    tmp.placed(&store, &c(0));

    let before = tmp.seen();
    let read = match store.command_log(&c(0), None, None).await {
        Ok(read) => read,
        Err(error) => panic!("command_log failed: {error:?}"),
    };
    tmp.assert_unchanged(&before, "the read of the log");

    assert_log3(&read);
    let twin = Twin::make(&store).await;
    assert_eq!(read, twin.read(&store, &log3(), None, None).await);
}

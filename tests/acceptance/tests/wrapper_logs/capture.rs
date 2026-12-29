//! Cases 51 to 62 and 134: the capture (specification, O1 to O6, V1, V4 to V7, G6 to G9, I5,
//! B1, D3, Y7, section 4.7).
//!
//! Nothing is stopped here. Every command ends by itself: at once, or after the gates that
//! the test opens by writing a file, which give up by themselves after 23 seconds.

use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use pero_acceptance::{STEP_PATH, t0};
use pero_contracts::state::Exit;

use crate::support::{
    BIG, BOTH, BYTES, COUNT, Case, ERR, FDS, HEADER, LASTWORDS, LONG, NOEND, OUT, PARTS, STDIN,
    STEPS, TOKEN, create_folder, holds, line, names_in, read_bytes, t0_plus, texts_of,
    wrapper_ends_with_0,
};

#[tokio::test(flavor = "local")]
async fn case_051_the_two_streams_of_a_command_are_in_its_log() {
    let case = Case::new();

    let started = case.start(case.step(BOTH)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);

    // The two lines, in either order.
    let hello = line(t0(), OUT, false, "hello");
    let oops = line(t0(), ERR, false, "oops");
    assert!(
        log == [hello.clone(), oops.clone()] || log == [oops, hello],
        "{log:?}"
    );
    // The file is the header and these two lines.
    assert_eq!(case.log_bytes().len(), 80);
}

#[tokio::test(flavor = "local")]
async fn case_052_a_command_that_writes_nothing_leaves_a_log_of_the_header() {
    let case = Case::new();

    let started = case.start(case.step("exit 0")).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert!(case.final_log().is_empty());
    assert_eq!(case.log_bytes(), HEADER);
    assert_eq!(HEADER.len(), 11);
}

#[tokio::test(flavor = "local")]
async fn case_053_the_lines_of_each_stream_keep_their_order() {
    let case = Case::new();

    let started = case.start(case.step(COUNT)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);

    assert_eq!(log.len(), 400);
    for line in &log {
        assert_eq!(line.0, t0(), "{line:?}");
        assert!(!line.2, "{line:?}");
    }
    let out: Vec<String> = (0..200).map(|i| format!("line-{i}")).collect();
    let err: Vec<String> = (0..200).map(|i| format!("e-{i}")).collect();
    assert_eq!(texts_of(&log, OUT), out);
    assert_eq!(texts_of(&log, ERR), err);
}

#[tokio::test(flavor = "local")]
async fn case_054_an_entry_carries_the_time_of_the_clock_at_its_read() {
    let case = Case::new();
    let one = line(t0(), OUT, false, "one");
    let two = line(t0_plus(5), ERR, false, "two");
    let three = line(t0_plus(9), OUT, false, "three");

    let started = case.start(case.step(STEPS)).await;
    // The first entry is in the file before the clock is moved, so its time is T0.
    let first = case.wait_for_log_lines(1);
    case.move_clock(5);
    case.write_file("go1.txt");
    let second = case.wait_for_log_lines(2);
    case.move_clock(4);
    case.write_file("go2.txt");
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(first, std::slice::from_ref(&one));
    assert_eq!(second, [one.clone(), two.clone()]);
    assert_eq!(log, [one, two, three]);
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.ended_at, t0_plus(9));
}

#[tokio::test(flavor = "local")]
async fn case_055_a_last_line_without_a_line_feed_is_an_entry() {
    let case = Case::new();

    let started = case.start(case.step(NOEND)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(log, [line(t0(), OUT, false, "no newline")]);
    assert_eq!(case.log_bytes().last(), Some(&b'\n'));
}

#[tokio::test(flavor = "local")]
async fn case_056_a_long_line_is_cut_into_two_entries() {
    let case = Case::new();

    let started = case.start(case.step(LONG)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(
        log,
        [
            line(t0(), OUT, false, &"0".repeat(16_384)),
            line(t0(), OUT, true, &"0".repeat(3_616)),
        ]
    );
}

#[tokio::test(flavor = "local")]
async fn case_057_a_byte_that_is_not_text_becomes_the_replacement_character() {
    let case = Case::new();

    let started = case.start(case.step(BYTES)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(log, [line(t0(), OUT, false, "a\u{FFFD}b")]);
}

#[tokio::test(flavor = "local")]
async fn case_058_every_round_of_a_large_output_is_in_the_file_before_the_command_goes_on() {
    let case = Case::new();

    let started = case.start(case.step(BIG)).await;
    let mut seen = Vec::new();
    for round in 0..16 {
        // The command wrote this round and waits at its gate. It writes the next round only
        // when the test has seen this one in the file: the wrapper has read it then, and the
        // pipe is empty again.
        let lines = case.wait_for_log_lines(200 * (round + 1));
        seen.push(lines.len());
        case.write_file(&format!("go-{round}.txt"));
    }
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);

    // The look that ended the wait of round r found exactly 200·(r + 1) lines.
    let expected_seen: Vec<usize> = (1..=16).map(|rounds| 200 * rounds).collect();
    assert_eq!(seen, expected_seen);

    assert_eq!(log.len(), 3_200);
    let dots = ".".repeat(48);
    let lines_of_rounds = |letter: char, rounds: std::ops::Range<usize>| -> Vec<String> {
        rounds
            .flat_map(|round| (0..200).map(move |i| (round, i)))
            .map(|(round, i)| format!("{letter} {round} {i} {dots}"))
            .collect()
    };
    // `texts_of` also sees that no line is continued.
    assert_eq!(texts_of(&log, ERR), lines_of_rounds('e', 0..8));
    assert_eq!(texts_of(&log, OUT), lines_of_rounds('o', 8..16));
}

#[tokio::test(flavor = "local")]
async fn case_059_the_standard_input_of_the_command_is_at_its_end() {
    let case = Case::new();

    let started = case.start(case.step(STDIN)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(read_bytes(&case.work.join("stdin.txt")), b"eof\n");
    assert!(case.final_log().is_empty());
    assert_eq!(case.log_bytes(), HEADER);
}

#[tokio::test(flavor = "local")]
async fn case_060_the_last_words_of_a_command_that_fails_are_in_its_log() {
    let case = Case::new();

    let started = case.start(case.step(LASTWORDS)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 3 });
    assert_eq!(result.stop, None);
    assert_eq!(log, [line(t0(), ERR, false, "last words")]);
}

#[tokio::test(flavor = "local")]
async fn case_061_a_value_to_mask_reaches_no_file_of_the_attempt() {
    let case = Case::new();
    let value = "tok-121-not-real";

    let step = case.step_with_env(TOKEN, &[("TOKEN", value)]).mask([value]);
    let started = case.start(step).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(texts_of(&log, OUT), ["token=***", "plain"]);
    assert_eq!(texts_of(&log, ERR), ["again ***"]);

    // Every file in `attempt`: the log, the result, and whatever else is there.
    let names = names_in(&case.attempt);
    assert!(names.contains(&"attempt-1.log".to_owned()), "{names:?}");
    for name in names {
        let bytes = read_bytes(&case.attempt.join(&name));
        assert!(!holds(&bytes, value.as_bytes()), "{name} holds the value");
    }
}

#[tokio::test(flavor = "local")]
async fn case_062_a_value_that_is_written_in_two_parts_is_masked() {
    let case = Case::new();

    let step = case.step(PARTS).mask(["tok-121-not-real"]);
    let started = case.start(step).await;
    case.wait_for_file("ready.txt");
    // The command has written the beginning of the value and no line feed.
    let at_ready = case.log_bytes();
    case.write_file("go.txt");
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(at_ready, HEADER);
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(log, [line(t0(), OUT, false, "A *** B")]);
    let bytes = case.log_bytes();
    assert!(!holds(&bytes, b"tok-121-"));
    assert!(!holds(&bytes, b"not-real"));
}

/// The one child that a test of this target starts itself (XL11): `/bin/sh -c FDS` with the
/// working directory `folder`, the environment `PATH` = `STEP_PATH` alone and `/dev/null` for
/// its three standard descriptors. The command ends at once, writes `fds.txt` into `folder`,
/// starts nothing and signals nothing. `status` collects it.
fn run_fds_as_a_child_of_the_test(folder: &Path) -> ExitStatus {
    let status = Command::new("/bin/sh")
        .arg("-c")
        .arg(FDS)
        .current_dir(folder)
        .env_clear()
        .env("PATH", STEP_PATH)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match status {
        Ok(status) => status,
        Err(error) => panic!("cannot run /bin/sh -c with the command FDS: {error}"),
    }
}

/// The lines of the file `fds.txt` of a folder.
fn fds_lines(folder: &Path) -> Vec<String> {
    let bytes = read_bytes(&folder.join("fds.txt"));
    String::from_utf8_lossy(&bytes)
        .lines()
        .map(str::to_owned)
        .collect()
}

/// One round of case 134: the command FDS as a child of the test, in the folder `base`, which
/// is created here, and then as the step of this case. Returns the lines of the two files
/// `fds.txt`: those of the child of the test, and those of the step.
async fn fds_round(case: &Case, base: &Path) -> (Vec<String>, Vec<String>) {
    create_folder(base);
    let status = run_fds_as_a_child_of_the_test(base);
    assert_eq!(status.code(), Some(0), "{status:?}");

    let started = case.start(case.step(FDS)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert!(case.final_log().is_empty());
    assert_eq!(case.log_bytes(), HEADER);

    (fds_lines(base), fds_lines(&case.work))
}

/// Whether every line of the file of the step is in the file of the child of the test.
fn holds_nothing_more(of_the_step: &[String], of_the_child: &[String]) -> bool {
    of_the_step.iter().all(|line| of_the_child.contains(line))
}

#[tokio::test(flavor = "local")]
async fn case_134_a_step_holds_no_descriptor_of_the_wrapper() {
    let case = Case::new();

    // The file of the child of the test lists what the test process hands to every child it
    // starts. A step must hold nothing beyond that: nothing of the wrapper.
    let base = case.sb.apps_root().join("base");
    let (mut of_the_child, mut of_the_step) = fds_round(&case, &base).await;

    if !holds_nothing_more(&of_the_step, &of_the_child) {
        // A test binary runs its tests on several threads, and a child that another thread
        // starts at the wrong moment can inherit a pipe once. A wrapper that hands a
        // descriptor of its own to a step does so in every round.
        eprintln!(
            "case 134 takes its second round: in the first one the step held {of_the_step:?} and the child of the test {of_the_child:?}"
        );
        let second = case.second_round();
        let base2 = case.sb.apps_root().join("base2");
        (of_the_child, of_the_step) = fds_round(&second, &base2).await;
    }

    assert!(
        holds_nothing_more(&of_the_step, &of_the_child),
        "the step holds a descriptor that a child of the test does not: the step {of_the_step:?}, the child of the test {of_the_child:?}"
    );
    assert_eq!(
        of_the_step.last().map(String::as_str),
        Some("probe-ok"),
        "{of_the_step:?}"
    );
}

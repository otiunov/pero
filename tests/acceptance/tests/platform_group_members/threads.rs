//! Case 11: a program whose first thread has ended while another of its threads runs is a
//! member (specification, M5, rule 4 of LX5; K-L8 of 120).
//!
//! The helper is a small `python3` program: its first thread ends itself while a second one
//! waits for the end of the standard input, which is a pipe of the test. The case needs
//! `python3` with its module `ctypes`. On Linux it never reports: it is the only check on a
//! real system of M5 and of the field with the number of threads, so there a helper that
//! cannot run is a failed case. On macOS it reports when `python3` cannot be started or ends
//! without its line, and asserts from its witness on.
//!
//! A red check must say why (design review 2, F16): the standard error of the helper goes to
//! a file of the test, and every failure before the look shows what the file holds.

use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use pero_acceptance::wait_for;
use pero_platform::Platform;

use crate::support::{
    collect, empty, ended, expect_look, let_go, lines, next_line, output, pid_of, report, start,
};

/// The seven lines of the helper.
const PROGRAM: &str = "import ctypes, os, sys, threading\n\
def hold():\n\
\x20   os.read(0, 1)\n\
threading.Thread(target=hold).start()\n\
sys.stdout.write('ready\\n')\n\
sys.stdout.flush()\n\
ctypes.CDLL(None).pthread_exit(None)\n";

/// What the helper wrote to its standard error, as the end of a failure message.
fn errors_of_helper(path: &Path) -> String {
    match fs::read(path) {
        Ok(content) => format!(
            "; the standard error of the helper: {:?}",
            String::from_utf8_lossy(&content)
        ),
        Err(error) => format!("; the standard error of the helper cannot be read: {error}"),
    }
}

/// The exit status of the helper, where there is one, as a part of a failure message. It asks
/// without waiting.
fn status_of_helper(helper: &mut Child) -> String {
    match helper.try_wait() {
        Ok(Some(status)) => format!("; the helper has ended: {status}"),
        Ok(None) => String::from("; the helper has not ended"),
        Err(error) => format!("; the helper cannot be asked whether it has ended: {error}"),
    }
}

/// Shows the standard error of the helper when the test fails where no message of this module
/// can carry it: on the watchdog of a wait. What a print macro writes is shown only for a
/// failing test.
struct ShownOnFailure {
    errors: PathBuf,
}

impl Drop for ShownOnFailure {
    fn drop(&mut self) {
        if std::thread::panicking() {
            println!("the helper of case 11{}", errors_of_helper(&self.errors));
        }
    }
}

/// The state of a process as `/proc/<id>/stat` shows it: the first field after the last `)`.
fn state_in(stat: &str) -> Option<&str> {
    let (_, after_name) = stat.rsplit_once(')')?;
    after_name.split_ascii_whitespace().next()
}

/// The Linux witness that the first thread has ended: `/proc/<id>/stat` shows the state `Z`.
/// The same state is shown when the whole program has ended; `try_wait` tells the two apart
/// afterwards.
fn wait_for_the_linux_witness(helper: &mut Child, errors: &Path) {
    let path = format!("/proc/{}/stat", helper.id());
    let mut shown: Option<String> = None;
    wait_for(
        &format!("the state Z in {path}: the first thread of the helper of case 11 to end"),
        || {
            let content = match fs::read(&path) {
                Ok(content) => String::from_utf8_lossy(&content).into_owned(),
                Err(error) => panic!(
                    "case 11: {path} cannot be read: {error}{}{}",
                    status_of_helper(helper),
                    errors_of_helper(errors)
                ),
            };
            // Shown only when the test fails: what the system showed while the witness waited.
            if shown.as_deref() != Some(content.as_str()) {
                println!("case 11: {path} holds {content:?}");
                shown = Some(content.clone());
            }
            (state_in(&content) == Some("Z")).then_some(())
        },
    );
}

/// The macOS witness that the first thread has ended: `ps -M` prints one line for every
/// thread after its header, and exactly one is left. `false` when none is left: the program
/// has ended as a whole.
fn wait_for_the_macos_witness(helper: &mut Child, errors: &Path) -> bool {
    let id = helper.id().to_string();
    let mut shown: Option<usize> = None;
    wait_for(
        "ps -M to print one thread for the helper of case 11, or none",
        || {
            let printed = match output(Command::new("ps").args(["-M", "-p", &id])) {
                Ok(printed) => printed,
                Err(error) => panic!(
                    "case 11 needs the program ps: {error}{}{}",
                    status_of_helper(helper),
                    errors_of_helper(errors)
                ),
            };
            let threads = printed
                .lines()
                .filter(|line| !line.trim().is_empty())
                .count()
                .saturating_sub(1);
            // Shown only when the test fails: what the system showed while the witness waited.
            if shown != Some(threads) {
                println!("case 11: ps -M -p {id} printed {printed:?}");
                shown = Some(threads);
            }
            match threads {
                0 => Some(false),
                1 => Some(true),
                _ => None,
            }
        },
    )
}

/// Case 11: the program counts as a member although its first thread has ended, and the answer
/// turns to no once its last thread has ended.
#[test]
fn case_11_a_program_whose_first_thread_has_ended_is_a_member() {
    let platform = Platform::current();
    let folder = match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("case 11: no temporary folder: {error}"),
    };
    // A file is no pipe: nothing can wait on it.
    let errors = folder.path().join("helper-stderr.txt");
    let errors_file = match File::create(&errors) {
        Ok(file) => file,
        Err(error) => panic!("case 11: cannot create {}: {error}", errors.display()),
    };

    let mut command = Command::new("python3");
    command
        .arg("-c")
        .arg(PROGRAM)
        .arg("pero-017-threads")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::from(errors_file))
        .process_group(0);
    let started = start(&mut command);
    // The command holds the file of the standard error; the helper has its own handle.
    drop(command);

    // (1) The start fails.
    let mut leader = match started {
        Ok(leader) => leader,
        Err(error) => match platform {
            Platform::Linux => panic!(
                "case 11 needs python3 with ctypes on Linux: python3 could not be started: {error}"
            ),
            Platform::Macos => {
                report(11, &format!("python3 cannot be started: {error}"));
                return;
            }
        },
    };
    let group = pid_of(&leader);
    let _shown_on_failure = ShownOnFailure {
        errors: errors.clone(),
    };

    // (2) The helper ended without its line.
    let mut printed = lines(&mut leader);
    if next_line(&mut printed, "ready").is_none() {
        match platform {
            Platform::Linux => panic!(
                "case 11 needs python3 with ctypes on Linux: the helper ended without the line ready{}{}",
                status_of_helper(&mut leader),
                errors_of_helper(&errors)
            ),
            Platform::Macos => {
                report(11, "python3 ended without the line ready");
                // Not seen in a passing run; with `--nocapture` it says why.
                println!("the helper of case 11{}", errors_of_helper(&errors));
                let_go(&mut leader);
                ended(group);
                collect(&mut leader);
                return;
            }
        }
    }

    // The witness that the first thread has ended. From here on nothing reports, on either
    // system.
    match platform {
        Platform::Linux => wait_for_the_linux_witness(&mut leader, &errors),
        Platform::Macos => {
            if !wait_for_the_macos_witness(&mut leader, &errors) {
                panic!(
                    "case 11: the helper ended as a whole when its first thread ended{}{}",
                    status_of_helper(&mut leader),
                    errors_of_helper(&errors)
                );
            }
        }
    }
    // The system does not hand a process to its parent while one of its threads runs. On
    // Linux this is what tells “the first thread has ended” from “the program has ended”,
    // which both show the state `Z`.
    match leader.try_wait() {
        Ok(None) => {}
        Ok(Some(status)) => panic!(
            "case 11: the helper ended as a whole when its first thread ended: {status}{}",
            errors_of_helper(&errors)
        ),
        Err(error) => panic!(
            "case 11: the helper cannot be asked whether it has ended: {error}{}",
            errors_of_helper(&errors)
        ),
    }

    // (a) The look itself. Its message does not begin with `case 11`: integration case 46
    // tells a failure of the helper from a failure of the product by that beginning.
    expect_look(
        group,
        true,
        "the look of case 11 (a), the first thread of the program has ended and another runs",
    );

    // (b) Once the last thread has ended, the answer turns to no. `empty` comes before
    // `ended`: on Linux `ended` is already true for a program whose first thread has ended
    // (K2), so there it shows nothing.
    let_go(&mut leader);
    empty(group);
    ended(group);
    collect(&mut leader);
}

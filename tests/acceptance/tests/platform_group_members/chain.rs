//! Case 10: a group that changes during the look (specification, B1 to B6, A3, N5 to N7;
//! finding F18 (b) of 120). A chain of 300 processes, each of which starts the next one in the
//! background and ends, is looked at over and over until its last process has ended.
//!
//! The chain is the one thing of this target that waits on no pipe of the test (Y4): it ends
//! by itself after 300 short processes, and at once when its script is gone.

use std::fs;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

use pero_acceptance::wait_for;
use pero_platform::{Pid, ProcessGroupError, process_group_has_members};

use crate::support::{collect, ended, expect_look, lines, must_start, over, pid_of};

/// The four lines of `chain.sh`: `$1` links are still to come, `$2` is the shell, and the last
/// argument only marks the process for `pgrep`.
const CHAIN: &str =
    "if [ \"$1\" -gt 0 ]; then\n  \"$2\" \"$0\" $(($1 - 1)) \"$2\" pero-017-chain &\nfi\nexit 0\n";

/// The leader waits for one line and then becomes the first process of the chain.
const LEADER: &str = "read line; exec \"$2\" \"$1\" 300 \"$2\" pero-017-chain";

/// The answers of steps (4) to (6), in the order in which they came.
struct Answers {
    group: Pid,
    yes: u64,
    unsettled: u64,
    no: u64,
}

impl Answers {
    /// Notes one answer and says whether it was `Ok(false)`.
    fn note(&mut self, answer: Result<bool, ProcessGroupError>) -> bool {
        match answer {
            Ok(true) => {
                // How to read a failure of this assertion (design review 1, F8).
                //
                // The chain has a member at every moment until its last process ends, and an
                // empty group gets no member (N7), so an `Ok(false)` that is followed by an
                // `Ok(true)` is a look that missed a member.
                //
                // On macOS the assertion is exact (N5): a failure is a fault of the product.
                //
                // On Linux `Ok(false)` is exact but for the narrow case of N6, and the links
                // of this chain are orphans, the very shape of that case: a member starts a
                // child after the read of `/proc` has passed the place of the child, and is
                // collected before the read reaches its own place. That needs the id counter
                // of the machine to wrap around within the 300 links, during one look. It
                // cannot happen on a fresh runner whose largest id is 4 194 304, so a failure
                // on the runner is a fault of the product. On a host whose largest id is
                // 32 768 it is estimated below one run in 300; there one rerun tells the two
                // apart, as for any test that fails once (CLAUDE.md, “Tests”).
                assert_eq!(
                    self.no, 0,
                    "case 10: process group {} gave Ok(true) after {} times Ok(false) (before them {} times Ok(true), {} times Unsettled): a look missed a member of the chain",
                    self.group, self.no, self.yes, self.unsettled
                );
                self.yes += 1;
                false
            }
            Ok(false) => {
                self.no += 1;
                true
            }
            Err(ProcessGroupError::Unsettled { .. }) => {
                self.unsettled += 1;
                false
            }
            Err(error) => panic!(
                "case 10: process_group_has_members({}) failed: {error:?}",
                self.group
            ),
        }
    }
}

/// Case 10: no look misses a member of a chain in which each process starts the next and ends.
#[test]
fn case_10_no_look_misses_a_member_of_a_chain_of_short_processes() {
    let folder = match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("case 10: no temporary folder: {error}"),
    };
    let chain = folder.path().join("chain.sh");
    if let Err(error) = fs::write(&chain, CHAIN) {
        panic!("case 10: cannot write {}: {error}", chain.display());
    }

    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(LEADER)
        .arg("pero-017-leader")
        .arg(&chain)
        .arg("sh")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0);
    let mut leader = must_start(&mut command);
    let group = pid_of(&leader);

    // (1) The leader waits for its line.
    expect_look(group, true, "case 10 (1), the leader waits for its line");

    // (2) Every process of the chain holds the writing end of the output, so the output is
    // over when the last one has ended.
    let mut output = lines(&mut leader);

    // (3) The line that starts the chain. The chain reads nothing from this pipe.
    let Some(mut input) = leader.stdin.take() else {
        panic!("case 10: the standard input of the leader is no pipe");
    };
    if let Err(error) = input.write_all(b"go\n") {
        panic!("case 10: cannot write the line that starts the chain: {error}");
    }
    drop(input);

    let mut answers = Answers {
        group,
        yes: 0,
        unsettled: 0,
        no: 0,
    };

    // (4) Look over and over until the chain has ended. One probe makes at most 200 calls.
    wait_for("the end of the chain of case 10", || {
        for _ in 0..200 {
            if over(&mut output) {
                return Some(());
            }
            answers.note(process_group_has_members(group));
        }
        None
    });

    // (5) The last process of the chain has let go of the output; it may take a moment more
    // until the system no longer shows it as a member.
    wait_for(
        "the group of the chain of case 10 to have no member",
        || answers.note(process_group_has_members(group)).then_some(()),
    );

    // (6) An empty group stays empty.
    for _ in 0..100 {
        answers.note(process_group_has_members(group));
    }

    // Shown only when the test fails, or with `--nocapture`.
    println!(
        "case 10: Ok(true) {} times, Unsettled {} times, Ok(false) {} times",
        answers.yes, answers.unsettled, answers.no
    );

    // (7) The leader became the first process of the chain and ended long ago.
    ended(group);
    collect(&mut leader);
    expect_look(
        group,
        false,
        "case 10 (7), the chain has ended and the leader is collected",
    );
}

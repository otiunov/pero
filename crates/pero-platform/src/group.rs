//! Whether a process group still has members: the rule of one look, which is the same on both
//! systems, and the error of the question. How a system lists and describes processes is in
//! `src/sys/`; this file knows no system.

use std::collections::HashSet;
use std::path::PathBuf;

use crate::process::Pid;
use crate::sys;

/// The largest number of lists that one look takes.
const MAX_LISTS: u32 = 16;

/// What one examination of one process says about it and the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Membership {
    /// The process is of the group and has not ended.
    Member,
    /// The system described the process with another group, or hides it. It is never part of
    /// the answer.
    #[allow(
        dead_code,
        reason = "only the Linux reading finds a process outside: the list of macOS holds only processes of the group"
    )]
    Outside,
    /// The process was of the group, or may have been, and is no member now.
    Gone,
}

/// Whether the process group with this id has a member that has not ended.
///
/// One look at the system: `Ok(true)` when a member was seen during the call, `Ok(false)` when
/// none was found, and an error when the system could not tell. An error never means "no".
/// The function only reads: it sends no signal and changes nothing.
///
/// A process that has ended and only waits to be collected by its parent is no member, and
/// that holds for the leader of the group too: a group whose only process is an ended leader
/// that its parent holds has no member. A program whose first thread has ended while another
/// of its threads runs is a member.
///
/// The answer is a look at one moment: a member that was seen may have ended since, and
/// nothing is remembered between calls.
///
/// The call is synchronous and blocks for as long as the system takes to answer. On macOS
/// that is one list of the group. On Linux it reads one small file for every process of the
/// machine, so the function is for a look that is taken a few times while one step is
/// stopped: it is not for a daemon and not for a timer of an idle process.
pub fn process_group_has_members(group: Pid) -> Result<bool, ProcessGroupError> {
    look_at_group(
        group,
        |first| sys::list_group(group, first),
        |pid| sys::examine_group_process(pid, group),
    )
}

/// Why the system could not tell whether a process group has members.
#[derive(Debug, thiserror::Error)]
pub enum ProcessGroupError {
    /// Linux: a file or a folder of `/proc` cannot be read.
    #[error("cannot read {} to look at process group {group}", path.display())]
    Read {
        /// The group that was asked for.
        group: Pid,
        /// The file or the folder that could not be read.
        path: PathBuf,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// Linux: a file of `/proc` does not hold what is expected.
    #[error("cannot parse {} to look at process group {group}", path.display())]
    Malformed {
        /// The group that was asked for.
        group: Pid,
        /// The file with the unexpected content.
        path: PathBuf,
    },
    /// Linux: `/proc` is not the list of the processes that the caller lives among.
    #[error(
        "cannot look at process group {group}: {} does not show the calling process",
        path.display()
    )]
    Foreign {
        /// The group that was asked for.
        group: Pid,
        /// The link that names another process than the caller.
        path: PathBuf,
    },
    /// macOS: the system refused to list the group or to describe a process of it.
    #[error("the system cannot describe process group {group}")]
    Os {
        /// The group that was asked for.
        group: Pid,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The processes kept changing for as many lists as a look takes at most.
    #[error(
        "cannot tell whether process group {group} has members: the processes kept changing during {lists} lists"
    )]
    Unsettled {
        /// The group that was asked for.
        group: Pid,
        /// The number of lists that the look took.
        lists: u32,
    },
}

/// One look at `group` with the two steps of a system: `list` gives the process ids of one
/// round and is told whether it is the first list of this look, and `examine` describes one
/// process. A look that does not settle within the bound is the error `Unsettled`.
pub(crate) fn look_at_group(
    group: Pid,
    mut list: impl FnMut(bool) -> Result<Vec<Pid>, ProcessGroupError>,
    examine: impl FnMut(Pid) -> Result<Membership, ProcessGroupError>,
) -> Result<bool, ProcessGroupError> {
    let mut first = true;
    let answer = look(
        MAX_LISTS,
        || {
            let ids = list(first);
            first = false;
            ids
        },
        examine,
    )?;
    answer.ok_or(ProcessGroupError::Unsettled {
        group,
        lists: MAX_LISTS,
    })
}

/// The rule of one look: rounds of "list, then examine", at most `max_lists` of them.
///
/// `Some(true)` at the first member, `Some(false)` after a round that calls for no other, and
/// `None` when round number `max_lists` still called for another. An error of either step
/// ends the look with that error at once.
fn look<E>(
    max_lists: u32,
    mut list: impl FnMut() -> Result<Vec<Pid>, E>,
    mut examine: impl FnMut(Pid) -> Result<Membership, E>,
) -> Result<Option<bool>, E> {
    // Both sets live for this one call only.
    // The ids that were found outside: they are not examined again.
    let mut outside: HashSet<Pid> = HashSet::new();
    // The ids that were found gone: they are examined again in every round that lists them,
    // and they asked for another round only the first time.
    let mut gone: HashSet<Pid> = HashSet::new();

    for _ in 0..max_lists {
        let ids = list()?;
        let mut another_round = false;
        for id in ids {
            if outside.contains(&id) {
                continue;
            }
            match examine(id)? {
                Membership::Member => return Ok(Some(true)),
                Membership::Outside => {
                    gone.remove(&id);
                    outside.insert(id);
                }
                Membership::Gone => {
                    // `insert` says whether this is the first time the id is found gone.
                    if gone.insert(id) {
                        another_round = true;
                    }
                }
            }
        }
        if !another_round {
            return Ok(Some(false));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use super::Membership::{Gone, Member, Outside};
    use super::*;

    const A: u32 = 11;
    const B: u32 = 22;
    const C: u32 = 33;
    /// The answers of an id that is gone at every examination.
    const ALWAYS_GONE: &[Option<Membership>] = &[Some(Gone)];

    fn pid(raw: u32) -> Pid {
        Pid::new(raw).unwrap()
    }

    fn group() -> Pid {
        pid(4242)
    }

    fn scripted_error(text: &str) -> ProcessGroupError {
        ProcessGroupError::Os {
            group: group(),
            source: std::io::Error::other(text.to_owned()),
        }
    }

    /// A scripted system. List number k is entry k of `lists`, and the last entry is given
    /// again for every later list; `None` is a list that fails. The classes of an id are the
    /// answers of its examinations in their order, and the last one is given again for every
    /// later examination; `None` is an examination that fails. Every call is noted.
    struct Script {
        lists: Vec<Option<Vec<u32>>>,
        classes: HashMap<u32, Vec<Option<Membership>>>,
        listed: RefCell<u32>,
        firsts: RefCell<Vec<bool>>,
        examined: RefCell<Vec<u32>>,
    }

    impl Script {
        fn new(lists: &[Option<&[u32]>], classes: &[(u32, &[Option<Membership>])]) -> Script {
            Script {
                lists: lists.iter().map(|list| list.map(<[u32]>::to_vec)).collect(),
                classes: classes
                    .iter()
                    .map(|(id, answers)| (*id, answers.to_vec()))
                    .collect(),
                listed: RefCell::new(0),
                firsts: RefCell::new(Vec::new()),
                examined: RefCell::new(Vec::new()),
            }
        }

        fn list(&self, first: bool) -> Result<Vec<Pid>, ProcessGroupError> {
            let number = *self.listed.borrow();
            *self.listed.borrow_mut() = number + 1;
            self.firsts.borrow_mut().push(first);
            let index = usize::try_from(number).unwrap().min(self.lists.len() - 1);
            match &self.lists[index] {
                Some(ids) => Ok(ids.iter().map(|raw| pid(*raw)).collect()),
                None => Err(scripted_error("scripted list failure")),
            }
        }

        fn examine(&self, id: Pid) -> Result<Membership, ProcessGroupError> {
            let earlier = self
                .examined
                .borrow()
                .iter()
                .filter(|raw| **raw == id.get())
                .count();
            self.examined.borrow_mut().push(id.get());
            let answers = &self.classes[&id.get()];
            match answers[earlier.min(answers.len() - 1)] {
                Some(class) => Ok(class),
                None => Err(scripted_error("scripted examination failure")),
            }
        }

        /// The look through the public mapping.
        fn look(&self) -> Result<bool, ProcessGroupError> {
            look_at_group(group(), |first| self.list(first), |id| self.examine(id))
        }

        fn lists(&self) -> u32 {
            *self.listed.borrow()
        }

        fn examined(&self) -> Vec<u32> {
            self.examined.borrow().clone()
        }
    }

    fn assert_scripted_error(result: Result<bool, ProcessGroupError>, text: &str) {
        match result {
            Err(ProcessGroupError::Os {
                group: failed,
                source,
            }) => {
                assert_eq!(failed, group());
                assert_eq!(source.to_string(), text);
            }
            other => panic!("expected the scripted error {text:?}, got {other:?}"),
        }
    }

    // Test case 15.
    #[test]
    fn case_15_an_empty_list_is_no_member_after_one_list() {
        let script = Script::new(&[Some(&[])], &[]);
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 1);
        assert_eq!(script.examined(), Vec::<u32>::new());
    }

    // Test case 16.
    #[test]
    fn case_16_only_processes_outside_are_no_member_after_one_list() {
        let script = Script::new(
            &[Some(&[A, B])],
            &[(A, &[Some(Outside)]), (B, &[Some(Outside)])],
        );
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 1);
        assert_eq!(script.examined(), vec![A, B]);
    }

    // Test case 17.
    #[test]
    fn case_17_the_first_member_ends_the_look() {
        let script = Script::new(
            &[Some(&[A, B, C])],
            &[
                (A, &[Some(Outside)]),
                (B, &[Some(Member)]),
                (C, &[Some(Gone)]),
            ],
        );
        assert!(matches!(script.look(), Ok(true)));
        assert_eq!(script.lists(), 1);
        assert_eq!(script.examined(), vec![A, B]);
    }

    // Test case 18: the ended leader that the caller holds.
    #[test]
    fn case_18_a_process_that_stays_gone_takes_two_lists_and_no_third() {
        let script = Script::new(&[Some(&[A])], &[(A, &[Some(Gone)])]);
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 2);
        assert_eq!(script.examined(), vec![A, A]);
    }

    // Test case 19: the member that started a child and ended before it was examined.
    #[test]
    fn case_19_a_gone_process_brings_the_list_that_shows_its_child() {
        let script = Script::new(
            &[Some(&[A]), Some(&[A, B])],
            &[(A, &[Some(Gone)]), (B, &[Some(Member)])],
        );
        assert!(matches!(script.look(), Ok(true)));
        assert_eq!(script.lists(), 2);
        assert_eq!(script.examined(), vec![A, A, B]);
    }

    // Test case 20.
    #[test]
    fn case_20_a_round_with_a_new_gone_process_is_followed_by_another() {
        let script = Script::new(
            &[Some(&[A]), Some(&[B, A]), Some(&[A, B])],
            &[(A, &[Some(Gone)]), (B, &[Some(Gone)])],
        );
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 3);
        assert_eq!(script.examined(), vec![A, B, A, A, B]);
    }

    // Test case 21 (a).
    #[test]
    fn case_21_a_look_that_does_not_settle_in_sixteen_lists_is_unsettled() {
        let ids: Vec<Vec<u32>> = (1..=40).map(|number| vec![number]).collect();
        let lists: Vec<Option<&[u32]>> = ids.iter().map(|list| Some(list.as_slice())).collect();
        let classes: Vec<(u32, &[Option<Membership>])> =
            (1..=40).map(|number| (number, ALWAYS_GONE)).collect();
        let script = Script::new(&lists, &classes);
        match script.look() {
            Err(ProcessGroupError::Unsettled {
                group: failed,
                lists,
            }) => {
                assert_eq!(failed, pid(4242));
                assert_eq!(lists, 16);
            }
            other => panic!("expected Unsettled, got {other:?}"),
        }
        assert_eq!(script.lists(), 16);
        assert_eq!(script.examined(), (1..=16).collect::<Vec<u32>>());
    }

    // Test case 21 (b): the bound is not reached one list too early.
    #[test]
    fn case_21_the_sixteenth_list_may_still_settle_the_look() {
        let mut ids: Vec<Vec<u32>> = (1..=15).map(|number| vec![number]).collect();
        ids.push(vec![15]);
        let lists: Vec<Option<&[u32]>> = ids.iter().map(|list| Some(list.as_slice())).collect();
        let classes: Vec<(u32, &[Option<Membership>])> =
            (1..=15).map(|number| (number, ALWAYS_GONE)).collect();
        let script = Script::new(&lists, &classes);
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 16);
        let mut expected: Vec<u32> = (1..=15).collect();
        expected.push(15);
        assert_eq!(script.examined(), expected);
        assert_eq!(script.examined().len(), 16);
    }

    // Test case 48: a group that the system could not show for an instant, or a member that
    // got the id of a process that had ended.
    #[test]
    fn case_48_a_process_that_was_gone_and_is_a_member_at_the_next_list_is_seen() {
        let script = Script::new(&[Some(&[A])], &[(A, &[Some(Gone), Some(Member)])]);
        assert!(matches!(script.look(), Ok(true)));
        assert_eq!(script.lists(), 2);
        assert_eq!(script.examined(), vec![A, A]);
    }

    // Test case 49 (a).
    #[test]
    fn case_49_a_process_that_was_gone_and_is_outside_asks_for_nothing() {
        let script = Script::new(&[Some(&[A])], &[(A, &[Some(Gone), Some(Outside)])]);
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 2);
        assert_eq!(script.examined(), vec![A, A]);
    }

    // Test case 49 (b).
    #[test]
    fn case_49_a_process_that_was_gone_and_is_outside_is_not_examined_a_third_time() {
        let script = Script::new(
            &[Some(&[A]), Some(&[A, B])],
            &[(A, &[Some(Gone), Some(Outside)]), (B, &[Some(Gone)])],
        );
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 3);
        assert_eq!(script.examined(), vec![A, A, B, B]);
    }

    // Test case 50.
    #[test]
    fn case_50_a_process_outside_is_examined_once_in_a_look() {
        let script = Script::new(
            &[Some(&[A, B])],
            &[(A, &[Some(Outside)]), (B, &[Some(Gone)])],
        );
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 2);
        assert_eq!(script.examined(), vec![A, B, B]);
    }

    // Test case 22 (a).
    #[test]
    fn case_22_a_list_that_fails_is_that_error() {
        let script = Script::new(&[None], &[]);
        assert_scripted_error(script.look(), "scripted list failure");
        assert_eq!(script.lists(), 1);
        assert_eq!(script.examined(), Vec::<u32>::new());
    }

    // Test case 22 (b).
    #[test]
    fn case_22_an_examination_that_fails_is_that_error() {
        let script = Script::new(&[Some(&[A, B])], &[(A, &[None]), (B, &[Some(Outside)])]);
        assert_scripted_error(script.look(), "scripted examination failure");
        assert_eq!(script.lists(), 1);
        assert_eq!(script.examined(), vec![A]);
    }

    // Test case 22 (c).
    #[test]
    fn case_22_a_second_list_that_fails_is_that_error() {
        let script = Script::new(&[Some(&[A]), None], &[(A, &[Some(Gone)])]);
        assert_scripted_error(script.look(), "scripted list failure");
        assert_eq!(script.lists(), 2);
        assert_eq!(script.examined(), vec![A]);
    }

    // An examination that fails at the second look at an id is an error too, and not "none".
    #[test]
    fn a_second_examination_that_fails_is_that_error() {
        let script = Script::new(&[Some(&[A])], &[(A, &[Some(Gone), None])]);
        assert_scripted_error(script.look(), "scripted examination failure");
        assert_eq!(script.lists(), 2);
        assert_eq!(script.examined(), vec![A, A]);
    }

    // LX1 rests on this: only the first list of a look is told that it is the first.
    #[test]
    fn only_the_first_list_of_a_look_is_told_that_it_is_the_first() {
        let script = Script::new(
            &[Some(&[A]), Some(&[B, A]), Some(&[A, B])],
            &[(A, &[Some(Gone)]), (B, &[Some(Gone)])],
        );
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(*script.firsts.borrow(), vec![true, false, false]);
    }

    // An id that a list holds twice is gone for the first time only once.
    #[test]
    fn an_id_that_is_listed_twice_asks_for_another_round_once() {
        let script = Script::new(&[Some(&[A, A])], &[(A, &[Some(Gone)])]);
        assert!(matches!(script.look(), Ok(false)));
        assert_eq!(script.lists(), 2);
        assert_eq!(script.examined(), vec![A, A, A, A]);
    }

    #[test]
    fn the_rule_takes_the_bound_it_is_given() {
        let never_listed: Result<Option<bool>, ()> = look(0, || Ok(vec![pid(A)]), |_| Ok(Member));
        assert_eq!(never_listed, Ok(None));
        let mut lists = 0;
        let unsettled: Result<Option<bool>, ()> = look(
            3,
            || {
                lists += 1;
                Ok(vec![pid(lists)])
            },
            |_| Ok(Gone),
        );
        assert_eq!(unsettled, Ok(None));
        assert_eq!(lists, 3);
    }

    // G3.
    #[test]
    fn the_error_is_an_error_that_can_cross_threads() {
        fn is_error<E: std::error::Error + Send + Sync + 'static>() {}
        is_error::<ProcessGroupError>();
    }
}

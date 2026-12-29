//! The two parts of the macOS reading of a process group that decide: what follows from one
//! call that lists the group, and the class of one process that was described. Plain values
//! in, plain values out, with no foreign call, so the tests run on Linux too. The calls
//! themselves are in `macos.rs`.

use std::io;

use crate::group::Membership;
use crate::process::Pid;

/// The status that the system gives a process that has ended and is not collected. The
/// module of the system asserts at compile time that this is the constant of the system.
pub(super) const STATUS_ENDED: u32 = 5;

/// The first list buffer, in entries.
const LIST_ENTRIES_START: usize = 64;
/// The largest list buffer, in entries. A buffer of this size that is full is a failure.
const LIST_ENTRIES_MAX: usize = 131_072;
/// The size of one entry of the list buffer, in bytes: the system writes ids of 32 bits.
const LIST_ENTRY_BYTES: usize = size_of::<i32>();

/// The length in bytes of a list buffer of this many entries, as the list call takes it.
/// `None` when the number does not fit the type of that argument.
fn list_buffer_bytes(entries: usize) -> Option<i32> {
    let bytes = entries.checked_mul(LIST_ENTRY_BYTES)?;
    i32::try_from(bytes).ok()
}

/// The buffer of one list call: entries of 32 bits, all zero when it is made, together with
/// its length in bytes. The two cannot disagree: this file alone makes the value, the length
/// in bytes is computed from the number of entries at that one place, and nothing changes
/// either afterwards.
#[derive(Debug)]
pub(super) struct ListBuffer {
    entries: Vec<i32>,
    bytes: i32,
}

impl ListBuffer {
    /// A buffer of this many entries, all zero. `None` when its length in bytes does not fit
    /// the argument of the list call.
    fn zeroed(entries: usize) -> Option<ListBuffer> {
        let bytes = list_buffer_bytes(entries)?;
        Some(ListBuffer {
            entries: vec![0; entries],
            bytes,
        })
    }

    /// The entries, for the call to write. The slice cannot change the length of the buffer.
    pub(super) fn entries_mut(&mut self) -> &mut [i32] {
        &mut self.entries
    }

    /// The length of the whole buffer in bytes, which is what the list call is given.
    pub(super) fn bytes(&self) -> i32 {
        self.bytes
    }
}

/// What one list call answered: its return value, and `errno` as it was directly after the
/// call, having been 0 directly before it.
#[derive(Debug, Clone, Copy)]
pub(super) struct ListCall {
    pub(super) returned: i32,
    pub(super) errno: i32,
}

/// What follows from one list call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AfterList {
    /// The list is the first entries of the buffer, this many. It is less than the buffer has.
    Done(usize),
    /// The buffer is full, so the list may be cut: ask again with this many entries.
    Larger(usize),
    /// The call failed with this error number.
    Failed(i32),
    /// The largest buffer is full too.
    TooLarge,
}

/// Decides what follows from one list call, from its return value, which is a number of ids
/// and not of bytes, from `errno`, and from the number of entries of the buffer it was given.
///
/// The call reports every failure of the system as 0, which is also its answer for an empty
/// group, so only `errno` tells the two apart. A full buffer is never taken for the whole
/// list.
pub(super) fn after_list(returned: i32, errno: i32, entries: usize) -> AfterList {
    if returned < 0 {
        return AfterList::Failed(errno);
    }
    if returned == 0 {
        return if errno == 0 {
            AfterList::Done(0)
        } else {
            AfterList::Failed(errno)
        };
    }
    match usize::try_from(returned) {
        Ok(count) if count < entries => AfterList::Done(count),
        _ if entries >= LIST_ENTRIES_MAX => AfterList::TooLarge,
        _ => AfterList::Larger(entries.saturating_mul(2)),
    }
}

/// The process ids that a group list holds, in the order of the buffer.
///
/// `fill` makes one list call with the buffer it is given. The first buffer has 64 entries;
/// while a buffer comes back full, the call is made again with a new buffer of twice the
/// size, up to 131 072 entries. Of the entries, those from 1 to 2 147 483 647 are ids; any
/// other entry is skipped.
pub(super) fn list_ids(mut fill: impl FnMut(&mut ListBuffer) -> ListCall) -> io::Result<Vec<Pid>> {
    let too_many = || {
        io::Error::other(format!(
            "the system lists {LIST_ENTRIES_MAX} processes or more for the group"
        ))
    };
    let mut entries = LIST_ENTRIES_START;
    loop {
        // The buffer is made before the call, and so before `errno` is cleared.
        let mut buffer = ListBuffer::zeroed(entries).ok_or_else(too_many)?;
        let call = fill(&mut buffer);
        match after_list(call.returned, call.errno, entries) {
            AfterList::Done(count) => {
                // No more entries are read than the buffer has, whatever the count says.
                return Ok(buffer
                    .entries
                    .iter()
                    .take(count)
                    .filter_map(|entry| u32::try_from(*entry).ok())
                    .filter_map(|raw| Pid::new(raw).ok())
                    .collect());
            }
            AfterList::Larger(next) => entries = next,
            AfterList::Failed(errno) => return Err(io::Error::from_raw_os_error(errno)),
            AfterList::TooLarge => return Err(too_many()),
        }
    }
}

/// The class of one process that the group list held, from what the call that describes it
/// answered: its return value, the size of the structure in bytes, the group and the status
/// of the description, and `errno` as it was directly after the call. The description counts
/// only when the return value is the size of the structure; `errno` only when the return
/// value is 0 or less.
pub(super) fn class_of(
    returned: i32,
    structure_bytes: usize,
    group_of_process: u32,
    status: u32,
    errno: i32,
    group: u32,
) -> io::Result<Membership> {
    if returned <= 0 {
        return match errno {
            // The process has ended and is not collected, or it is gone.
            libc::ESRCH => Ok(Membership::Gone),
            // The system lists the process for the group and refuses to describe it.
            libc::EPERM => Ok(Membership::Member),
            other => Err(io::Error::from_raw_os_error(other)),
        };
    }
    if usize::try_from(returned).ok() != Some(structure_bytes) {
        return Err(io::Error::other(format!(
            "the system wrote {returned} of {structure_bytes} bytes"
        )));
    }
    if group_of_process != group {
        // It was listed for the group and has left it.
        return Ok(Membership::Gone);
    }
    if status == STATUS_ENDED {
        return Ok(Membership::Gone);
    }
    Ok(Membership::Member)
}

#[cfg(test)]
mod tests {
    use super::Membership::{Gone, Member};
    use super::*;

    const G: u32 = 4242;
    const SIZE: usize = 64;

    // The unit of the size that the list call is given: bytes, four for every entry.
    #[test]
    fn the_length_of_the_list_buffer_is_counted_in_bytes() {
        assert_eq!(LIST_ENTRY_BYTES, 4);
        assert_eq!(list_buffer_bytes(0), Some(0));
        assert_eq!(list_buffer_bytes(1), Some(4));
        assert_eq!(list_buffer_bytes(64), Some(256));
        assert_eq!(list_buffer_bytes(128), Some(512));
        assert_eq!(list_buffer_bytes(LIST_ENTRIES_MAX), Some(524_288));
        // The largest length that fits the argument, and the first that does not.
        assert_eq!(list_buffer_bytes(536_870_911), Some(2_147_483_644));
        assert_eq!(list_buffer_bytes(536_870_912), None);
        assert_eq!(list_buffer_bytes(usize::MAX), None);
    }

    #[test]
    fn a_list_buffer_is_zeroed_and_knows_its_length_in_bytes() {
        for entries in [0, 1, 64, 128, 4096, LIST_ENTRIES_MAX] {
            let mut buffer = ListBuffer::zeroed(entries).unwrap();
            assert_eq!(buffer.entries_mut().len(), entries);
            assert!(buffer.entries_mut().iter().all(|entry| *entry == 0));
            assert_eq!(usize::try_from(buffer.bytes()).unwrap(), entries * 4);
            assert_eq!(
                usize::try_from(buffer.bytes()).unwrap(),
                size_of_val(buffer.entries_mut())
            );
        }
        assert!(ListBuffer::zeroed(536_870_912).is_none());
    }

    // Test case 29.
    #[test]
    fn case_29_the_class_of_a_described_process() {
        let size = i32::try_from(SIZE).unwrap();

        // (a) Every status but the one of an ended process is a member.
        for status in [1, 2, 3, 4] {
            let class = class_of(size, SIZE, G, status, 0, G).unwrap();
            assert_eq!(class, Member, "status {status}");
        }
        // (b) Ended and not collected.
        assert_eq!(class_of(size, SIZE, G, 5, 0, G).unwrap(), Gone);
        assert_eq!(class_of(size, SIZE, G, STATUS_ENDED, 0, G).unwrap(), Gone);
        // (c) Listed for the group and described with another: gone, whatever the status.
        assert_eq!(class_of(size, SIZE, 77, 2, 0, G).unwrap(), Gone);
        assert_eq!(class_of(size, SIZE, 77, 5, 0, G).unwrap(), Gone);

        // A stale `errno` plays no part when the process was described.
        assert_eq!(class_of(size, SIZE, G, 2, libc::ESRCH, G).unwrap(), Member);
        assert_eq!(class_of(size, SIZE, G, 2, libc::EINVAL, G).unwrap(), Member);

        for returned in [0, -1] {
            // What the buffer holds plays no part when nothing was written: it is given here
            // as a running member of the group.
            // (d)
            assert_eq!(
                class_of(returned, SIZE, G, 2, libc::ESRCH, G).unwrap(),
                Gone,
                "returned {returned}"
            );
            // (e)
            assert_eq!(
                class_of(returned, SIZE, G, 5, libc::EPERM, G).unwrap(),
                Member,
                "returned {returned}"
            );
            assert_eq!(
                class_of(returned, SIZE, 0, 0, libc::EPERM, G).unwrap(),
                Member,
                "returned {returned}"
            );
            // (f)
            let error = class_of(returned, SIZE, G, 2, libc::EINVAL, G).unwrap_err();
            assert_eq!(
                error.raw_os_error(),
                Some(libc::EINVAL),
                "returned {returned}"
            );
            // No error number at all is an error too.
            assert!(class_of(returned, SIZE, G, 2, 0, G).is_err());
        }

        // (g) to (j) A return value that is not the size is no description, whatever the
        // buffer holds and whatever `errno` is.
        for returned in [63, 65, 128, 1, i32::MAX] {
            for errno in [0, libc::ESRCH, libc::EPERM] {
                let error = class_of(returned, SIZE, G, 2, errno, G).unwrap_err();
                assert_eq!(error.raw_os_error(), None, "returned {returned}");
                let text = error.to_string();
                assert!(text.contains(&returned.to_string()), "{text}");
                assert!(text.contains("64"), "{text}");
            }
        }
    }

    // Test case 30.
    #[test]
    fn case_30_what_follows_from_one_list_call() {
        // (a)
        assert_eq!(after_list(0, 0, 64), AfterList::Done(0));
        // (b)
        assert_eq!(after_list(0, 12, 64), AfterList::Failed(12));
        // (c)
        assert_eq!(after_list(-1, 1, 64), AfterList::Failed(1));
        // (d)
        assert_eq!(after_list(5, 0, 64), AfterList::Done(5));
        assert_eq!(after_list(63, 0, 64), AfterList::Done(63));
        // (e) and (f) The buffer may be cut.
        assert_eq!(after_list(64, 0, 64), AfterList::Larger(128));
        assert_eq!(after_list(70, 0, 64), AfterList::Larger(128));
        assert_eq!(after_list(i32::MAX, 0, 64), AfterList::Larger(128));

        // A list that was written counts whatever `errno` holds: only a return value of 0
        // or less is a failure.
        assert_eq!(after_list(5, 12, 64), AfterList::Done(5));
        // The largest buffer: one entry short of full is a list, full is a failure.
        assert_eq!(
            after_list(131_071, 0, LIST_ENTRIES_MAX),
            AfterList::Done(131_071)
        );
        assert_eq!(
            after_list(131_072, 0, LIST_ENTRIES_MAX),
            AfterList::TooLarge
        );
        assert_eq!(after_list(65_536, 0, 65_536), AfterList::Larger(131_072));
    }

    /// A scripted list call: it notes the number of entries of every buffer it is given, and
    /// checks that the buffer is all zero and that its length in bytes is four for every entry.
    fn noting<'a>(
        sizes: &'a mut Vec<usize>,
        mut answer: impl FnMut(&mut [i32]) -> ListCall + 'a,
    ) -> impl FnMut(&mut ListBuffer) -> ListCall + 'a {
        move |buffer| {
            let bytes = usize::try_from(buffer.bytes()).unwrap();
            let entries = buffer.entries_mut();
            assert!(entries.iter().all(|entry| *entry == 0));
            assert_eq!(bytes, entries.len() * 4);
            sizes.push(entries.len());
            answer(entries)
        }
    }

    fn raw_ids(ids: &[Pid]) -> Vec<u32> {
        ids.iter().map(|id| id.get()).collect()
    }

    // Test case 31.
    #[test]
    fn case_31_the_list_buffer_grows_while_it_comes_back_full() {
        // (a)
        let mut sizes = Vec::new();
        let ids = list_ids(noting(&mut sizes, |entries| {
            entries[..5].copy_from_slice(&[9, 8, 7, 6, 5]);
            ListCall {
                returned: 5,
                errno: 0,
            }
        }))
        .unwrap();
        assert_eq!(raw_ids(&ids), vec![9, 8, 7, 6, 5]);
        assert_eq!(sizes, vec![64]);

        // (b) The first buffer comes back full, the second holds 70 ids.
        let mut sizes = Vec::new();
        let ids = list_ids(noting(&mut sizes, |entries| {
            if entries.len() == 64 {
                for (entry, id) in entries.iter_mut().zip(1001..) {
                    *entry = id;
                }
                ListCall {
                    returned: 64,
                    errno: 0,
                }
            } else {
                for (entry, id) in entries.iter_mut().zip(1..=70) {
                    *entry = id;
                }
                ListCall {
                    returned: 70,
                    errno: 0,
                }
            }
        }))
        .unwrap();
        assert_eq!(raw_ids(&ids), (1..=70).collect::<Vec<u32>>());
        assert_eq!(sizes, vec![64, 128]);

        // (c) Every buffer comes back full.
        let mut sizes = Vec::new();
        let error = list_ids(noting(&mut sizes, |entries| {
            entries.fill(7);
            ListCall {
                returned: i32::try_from(entries.len()).unwrap(),
                errno: 0,
            }
        }))
        .unwrap_err();
        assert_eq!(error.raw_os_error(), None);
        assert!(error.to_string().contains("131072"), "{error}");
        assert_eq!(sizes.len(), 12);
        assert_eq!(sizes.first(), Some(&64));
        assert_eq!(sizes.last(), Some(&131_072));
        assert!(sizes.windows(2).all(|pair| pair[1] == pair[0] * 2));

        // (d) Entries that are no ids are skipped.
        let mut sizes = Vec::new();
        let ids = list_ids(noting(&mut sizes, |entries| {
            entries[..4].copy_from_slice(&[9, 0, -3, 8]);
            ListCall {
                returned: 4,
                errno: 0,
            }
        }))
        .unwrap();
        assert_eq!(raw_ids(&ids), vec![9, 8]);

        // (e) The call fails, in both ways the library has.
        for returned in [0, -1] {
            let mut sizes = Vec::new();
            let error = list_ids(noting(&mut sizes, |_| ListCall {
                returned,
                errno: 12,
            }))
            .unwrap_err();
            assert_eq!(error.raw_os_error(), Some(12));
            assert_eq!(sizes, vec![64]);
        }
    }

    #[test]
    fn an_empty_group_is_an_empty_list_after_one_call() {
        let mut sizes = Vec::new();
        let ids = list_ids(noting(&mut sizes, |_| ListCall {
            returned: 0,
            errno: 0,
        }))
        .unwrap();
        assert!(ids.is_empty());
        assert_eq!(sizes, vec![64]);
    }

    // Only as many entries are read as the call reported, also when the buffer holds more.
    #[test]
    fn entries_beyond_the_reported_number_are_not_read() {
        let mut sizes = Vec::new();
        let ids = list_ids(noting(&mut sizes, |entries| {
            entries.fill(7);
            entries[0] = 9;
            entries[1] = i32::MAX;
            ListCall {
                returned: 2,
                errno: 0,
            }
        }))
        .unwrap();
        assert_eq!(raw_ids(&ids), vec![9, 2_147_483_647]);
    }

    // A list of exactly 64 ids is read in the second round and not taken from the full buffer.
    #[test]
    fn a_full_buffer_is_never_taken_for_the_whole_list() {
        let mut sizes = Vec::new();
        let ids = list_ids(noting(&mut sizes, |entries| {
            for (entry, id) in entries.iter_mut().zip(1..=64) {
                *entry = id;
            }
            ListCall {
                returned: 64,
                errno: 0,
            }
        }))
        .unwrap();
        assert_eq!(ids.len(), 64);
        assert_eq!(sizes, vec![64, 128]);
    }
}

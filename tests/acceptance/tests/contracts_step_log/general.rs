//! Cases 55 and 56: no function panics, and the traits of the types (specification, G1, G2).

use std::collections::HashSet;
use std::error::Error;
use std::fmt::Debug;
use std::hash::Hash;

use pero_contracts::Timestamp;
use pero_contracts::step_log::{
    LogDecodeError, LogEncodeError, LogEntry, LogGap, LogHeader, LogHeaderError, LogLine, LogMap,
    LogPosition, LogPositionError, LogStream,
};

use crate::support::pos;

/// The inputs of the list “Case 55”.
fn inputs() -> Vec<Vec<u8>> {
    let mut inputs: Vec<Vec<u8>> = vec![
        Vec::new(),
        vec![0x00],
        vec![0x00; 29],
        vec![b' '; 29],
        vec![b'\n'; 29],
        vec![0xff; 29],
        vec![0xff; 16413],
        vec![b'9'; 16413],
        vec![b'a'; 100_000],
        "é".repeat(8300).into_bytes(),
        b"2026-12-10T03:00:02.500Z gap bytes=99999999999999999999999999999999 lines=1".to_vec(),
        b"pero-log 99999999999999999999999999999999999999999\n".to_vec(),
        b"pero-log 1 gap=99999999999999999999999999999999999999999\n".to_vec(),
        format!("pero-log 1 gap={}\n", "9".repeat(100_000)).into_bytes(),
        format!("pero-log {}\n", "1".repeat(100_000)).into_bytes(),
    ];
    for byte in 0..=u8::MAX {
        inputs.push(vec![byte]);

        let mut line = b"2026-12-10T03:00:02.500Z out x".to_vec();
        line.push(byte);
        inputs.push(line);

        let mut header = b"pero-log 1".to_vec();
        header.push(byte);
        inputs.push(header);
    }
    assert_eq!(inputs.len(), 15 + 3 * 256);
    inputs
}

#[test]
fn case_55_no_function_panics_whatever_it_is_given() {
    // The test does not look at the values: every call has to return.
    for input in inputs() {
        let _ = LogEntry::decode(&input);
        let _ = LogHeader::decode(&input);
        let _ = String::from_utf8_lossy(&input).parse::<LogPosition>();
    }

    let values = [0, 1, 45, 131, u64::MAX / 2, u64::MAX - 1, u64::MAX];
    let mut calls = 0_u32;
    for header_len in [0, 1, 11, usize::MAX] {
        for at in [0, 1, 45, u64::MAX - 1, u64::MAX] {
            for size in [1, 86, u64::MAX - 1, u64::MAX] {
                let note = LogGap {
                    at: Timestamp::MAX,
                    bytes: size,
                    lines: size,
                };
                let maps = [
                    LogMap::without_gap(header_len),
                    LogMap::with_gap(header_len, pos(at), &note),
                ];
                for map in maps {
                    for value in values {
                        let _ = map.offset_of(pos(value));
                        let _ = map.position_of(value);
                        calls += 2;
                    }
                }
            }
        }
    }
    assert_eq!(calls, 4 * 5 * 4 * 2 * 7 * 2);
}

fn plain_data<T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static>() {}
fn copied<T: Copy>() {}
fn hashed<T: Hash>() {}
fn ordered<T: Ord>() {}
fn with_a_default<T: Default>() {}
fn an_error<T: Error + Clone + PartialEq + Eq + Send + Sync + 'static>() {}

#[test]
fn case_56_the_types_have_the_traits_of_the_specification() {
    plain_data::<LogStream>();
    plain_data::<LogPosition>();
    plain_data::<LogLine>();
    plain_data::<LogGap>();
    plain_data::<LogEntry>();
    plain_data::<LogHeader>();
    plain_data::<LogMap>();

    copied::<LogStream>();
    copied::<LogPosition>();
    copied::<LogGap>();
    copied::<LogHeader>();
    copied::<LogMap>();

    hashed::<LogStream>();
    hashed::<LogPosition>();

    ordered::<LogPosition>();

    with_a_default::<LogPosition>();
    with_a_default::<LogHeader>();

    an_error::<LogPositionError>();
    an_error::<LogEncodeError>();
    an_error::<LogDecodeError>();
    an_error::<LogHeaderError>();

    let set: HashSet<LogPosition> = HashSet::from([pos(1), pos(1), pos(2)]);
    assert_eq!(set.len(), 2);
}

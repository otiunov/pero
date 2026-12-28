//! Case 1: the names and the constants of the module (specification, sections 4 and 5.2).

use pero_contracts::step_log::{
    LINE_PREFIX_LEN, LOG_FORMAT, LogDecodeError, LogEncodeError, LogEntry, LogGap, LogHeader,
    LogHeaderError, LogLine, LogMap, LogPosition, LogPositionError, LogStream, MAX_GAP_LEN,
    MAX_HEADER_LEN, MAX_LINE_LEN, MAX_TEXT_LEN, encode_line,
};
use pero_contracts::{FormatVersion, Timestamp};

/// Compiles only when `T` is a type that the import above brought in.
fn is_a_type<T>() {}

/// The signature of `encode_line` (specification, section 5.6).
type EncodeLine = fn(&mut Vec<u8>, Timestamp, LogStream, bool, &str) -> Result<(), LogEncodeError>;

#[test]
fn case_01_the_module_exports_its_names_and_its_constants() {
    is_a_type::<LogStream>();
    is_a_type::<LogPosition>();
    is_a_type::<LogPositionError>();
    is_a_type::<LogLine>();
    is_a_type::<LogGap>();
    is_a_type::<LogEntry>();
    is_a_type::<LogEncodeError>();
    is_a_type::<LogDecodeError>();
    is_a_type::<LogHeader>();
    is_a_type::<LogHeaderError>();
    is_a_type::<LogMap>();

    let _function: EncodeLine = encode_line;

    let format: FormatVersion = LOG_FORMAT;
    assert_eq!(format, FormatVersion::V1);

    let lengths: [usize; 5] = [
        LINE_PREFIX_LEN,
        MAX_TEXT_LEN,
        MAX_LINE_LEN,
        MAX_HEADER_LEN,
        MAX_GAP_LEN,
    ];
    assert_eq!(lengths, [29, 16384, 16413, 36, 83]);

    let longest_line = LINE_PREFIX_LEN + MAX_TEXT_LEN;
    assert_eq!(MAX_LINE_LEN, longest_line);
}

//! Cases 35 to 39: positions and offsets (specification, M1 to M5).
//!
//! A pair `(45, 63)` in a table means that the function gives 63 for 45.

use pero_contracts::step_log::{LogMap, LogPosition};

use crate::support::{g3_note, g4_note, note, pos};

/// The map of the file E3: a header of 18 bytes and the note of g3 at the position 45.
fn map_of_e3() -> LogMap {
    LogMap::with_gap(18, pos(45), &g3_note())
}

/// The map of the file E4: a header of 18 bytes and the note of g4 at the position 45.
fn map_of_e4() -> LogMap {
    LogMap::with_gap(18, pos(45), &g4_note())
}

fn assert_offsets(map: &LogMap, table: &[(u64, u64)]) {
    for (position, offset) in table {
        assert_eq!(
            map.offset_of(pos(*position)),
            *offset,
            "offset_of({position})"
        );
    }
}

fn assert_positions(map: &LogMap, table: &[(u64, u64)]) {
    for (offset, position) in table {
        assert_eq!(
            map.position_of(*offset),
            pos(*position),
            "position_of({offset})"
        );
    }
}

#[test]
fn case_35_without_a_note_the_header_length_is_the_whole_difference() {
    let map = LogMap::without_gap(11);
    let table: [(u64, u64); 6] = [
        (0, 11),
        (1, 12),
        (45, 56),
        (97, 108),
        (131, 142),
        (1000, 1011),
    ];
    for (position, offset) in table {
        assert_eq!(
            map.offset_of(pos(position)),
            offset,
            "offset_of({position})"
        );
        assert_eq!(
            map.position_of(offset),
            pos(position),
            "position_of({offset})"
        );
    }

    for offset in [0, 1, 10, 11] {
        assert_eq!(
            map.position_of(offset),
            LogPosition::START,
            "position_of({offset})"
        );
    }

    let map = LogMap::without_gap(0);
    assert_eq!(map.offset_of(pos(5)), 5);
    assert_eq!(map.position_of(5), pos(5));
}

#[test]
fn case_36_with_a_note_the_dropped_middle_maps_to_the_note() {
    let map = map_of_e3();

    assert_offsets(
        &map,
        &[
            (0, 18),
            (1, 19),
            (44, 62),
            (45, 63),
            (46, 63),
            (97, 63),
            (130, 63),
            (131, 109),
            (132, 110),
            (176, 154),
            (214, 192),
            (244, 222),
            (245, 223),
        ],
    );

    assert_positions(
        &map,
        &[
            (0, 0),
            (17, 0),
            (18, 0),
            (19, 1),
            (62, 44),
            (63, 45),
            (64, 45),
            (108, 45),
            (109, 131),
            (110, 132),
            (154, 176),
            (192, 214),
            (222, 244),
            (223, 245),
        ],
    );
}

#[test]
fn case_37_the_length_of_the_note_follows_from_its_two_numbers_only() {
    let map = map_of_e4();
    assert_offsets(
        &map,
        &[
            (45, 63),
            (175, 63),
            (176, 110),
            (214, 148),
            (244, 178),
            (277, 211),
        ],
    );
    assert_positions(
        &map,
        &[
            (63, 45),
            (109, 45),
            (110, 176),
            (148, 214),
            (178, 244),
            (211, 277),
        ],
    );

    let map = LogMap::with_gap(18, pos(45), &note("2026-12-10T03:07:40Z", 1, 1));
    assert_eq!(map.offset_of(pos(46)), 108);
    assert_eq!(map.position_of(107), pos(45));
    assert_eq!(map.position_of(108), pos(46));

    let map = LogMap::with_gap(17, pos(0), &note("2026-12-10T03:07:40Z", 5000, 100));
    assert_eq!(map.offset_of(pos(0)), 17);
    assert_eq!(map.offset_of(pos(4999)), 17);
    assert_eq!(map.offset_of(pos(5000)), 67);
    assert_eq!(map.position_of(17), pos(0));
    assert_eq!(map.position_of(67), pos(5000));

    // The time of the note plays no part.
    let at_another_time = LogMap::with_gap(18, pos(45), &note("1970-01-01T00:00:00Z", 86, 2));
    assert_eq!(at_another_time, map_of_e3());
    assert_ne!(LogMap::without_gap(18), map_of_e3());
    assert_ne!(LogMap::without_gap(18), at_another_time);
}

#[test]
fn case_38_sums_saturate_and_differences_stop_at_zero() {
    let map = LogMap::without_gap(11);
    assert_eq!(map.offset_of(pos(u64::MAX - 11)), u64::MAX);
    assert_eq!(map.offset_of(pos(u64::MAX - 10)), u64::MAX);
    assert_eq!(map.offset_of(pos(u64::MAX)), u64::MAX);
    assert_eq!(map.position_of(u64::MAX), pos(u64::MAX - 11));

    assert_eq!(
        LogMap::without_gap(usize::MAX).position_of(5),
        LogPosition::START
    );

    let map = map_of_e3();
    assert_eq!(map.offset_of(pos(u64::MAX)), u64::MAX - 22);
    assert_eq!(map.position_of(u64::MAX), pos(u64::MAX));
    assert_eq!(map.position_of(u64::MAX - 22), pos(u64::MAX));
    assert_eq!(map.position_of(u64::MAX - 23), pos(u64::MAX - 1));

    let largest_note = note("2026-12-10T03:07:40Z", u64::MAX, u64::MAX);
    let map = LogMap::with_gap(18, pos(u64::MAX), &largest_note);
    assert_eq!(map.offset_of(pos(0)), 18);
    assert_eq!(map.offset_of(pos(u64::MAX)), u64::MAX);
    assert_eq!(map.position_of(u64::MAX), pos(u64::MAX - 18));
    assert_eq!(map.position_of(0), LogPosition::START);
}

#[test]
fn case_39_the_two_functions_undo_each_other_and_never_decrease() {
    let map = map_of_e3();

    for position in 0..=400_u64 {
        // The positions 46 to 130 are inside the dropped middle.
        let expected = if (46..131).contains(&position) {
            45
        } else {
            position
        };
        assert_eq!(
            map.position_of(map.offset_of(pos(position))),
            pos(expected),
            "position_of(offset_of({position}))"
        );
    }

    for offset in 18..=400_u64 {
        // The offsets 64 to 108 are inside the line of the note.
        let expected = if (64..109).contains(&offset) {
            63
        } else {
            offset
        };
        assert_eq!(
            map.offset_of(map.position_of(offset)),
            expected,
            "offset_of(position_of({offset}))"
        );
    }

    for value in 0..=399_u64 {
        assert!(
            map.offset_of(pos(value)) <= map.offset_of(pos(value + 1)),
            "offset_of decreases after {value}"
        );
        assert!(
            map.position_of(value) <= map.position_of(value + 1),
            "position_of decreases after {value}"
        );
    }

    let map = LogMap::without_gap(11);
    for position in 0..=400_u64 {
        assert_eq!(
            map.position_of(map.offset_of(pos(position))),
            pos(position),
            "without a note, position_of(offset_of({position}))"
        );
    }
}

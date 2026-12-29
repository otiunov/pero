//! Cases 28 to 34: the last entries of a log, a request without `after` (specification, TL1
//! to TL6, PO1; 013, B14).

use crate::support::{
    Expected, RequestExt, Scene, e1, e2, e2_items, e3, e3_items, e4, e5, e6, e7, entries, file_e2,
    file_e3, file_e4, file_frag, file_many, file_wide, g3, g4, m_items, not_a_position, req, w,
    w_items, want,
};

#[test]
fn case_28_the_limit_of_entries_takes_the_last_entries() {
    let scene = Scene::one(&file_e2());

    scene.expect(
        "case 28, limit 2",
        &req().limit(2),
        &want(entries![e4@131, e5@176], 214),
    );
    scene.expect(
        "case 28, limit 1",
        &req().limit(1),
        &want(entries![e5@176], 214),
    );
    scene.expect(
        "case 28, limit 5000",
        &req().limit(5000),
        &want(e2_items(), 214),
    );
}

#[test]
fn case_29_the_limit_of_bytes_takes_the_last_entries_that_fit() {
    let scene = Scene::one(&file_e2());

    scene.expect(
        "case 29, 82 bytes",
        &req().max_bytes(82),
        &want(entries![e5@176], 214),
    );
    scene.expect(
        "case 29, 83 bytes",
        &req().max_bytes(83),
        &want(entries![e4@131, e5@176], 214),
    );
    scene.expect(
        "case 29, 1 byte",
        &req().max_bytes(1),
        &want(entries![e5@176], 214),
    );
}

#[test]
fn case_30_the_note_is_an_entry_of_the_tail_with_the_position_that_the_header_names() {
    let scene = Scene::one(&file_e3());

    scene.expect("case 30, no limit", &req(), &want(e3_items(), 244));
    scene.expect(
        "case 30, limit 3",
        &req().limit(3),
        &want(entries![e4@131, e5@176, e6@214], 244),
    );
    scene.expect(
        "case 30, limit 4",
        &req().limit(4),
        &want(entries![g3@45, e4@131, e5@176, e6@214], 244),
    );
    scene.expect(
        "case 30, 113 bytes",
        &req().max_bytes(113),
        &want(entries![e4@131, e5@176, e6@214], 244),
    );
    scene.expect(
        "case 30, 159 bytes",
        &req().max_bytes(159),
        &want(entries![g3@45, e4@131, e5@176, e6@214], 244),
    );
}

#[test]
fn case_31_the_entries_after_a_note_carry_the_positions_of_the_whole_log() {
    let scene = Scene::one(&file_e4());

    scene.expect(
        "case 31",
        &req(),
        &want(entries![e1@0, g4@45, e5@176, e6@214, e7@244], 277),
    );
}

#[test]
fn case_32_the_fragment_is_in_no_answer_and_moves_no_position() {
    for ended in [false, true] {
        let scene = Scene::of(ended, &file_frag());
        let label = format!("case 32, ended {ended}");

        scene.expect(
            &label,
            &req(),
            &want(entries![e1@0, e2@45, e3@97], 131).ended(ended),
        );
        scene.expect(
            &label,
            &req().attempt(1).after(131),
            &want(Vec::new(), 131).ended(ended),
        );
        scene.expect_refused(
            &label,
            &req().attempt(1).after(132),
            &not_a_position(scene.log(1), 132),
        );
    }
}

#[test]
fn case_33_the_default_and_the_largest_limits_of_a_tail() {
    let scene = Scene::one(&file_many());

    // 200 entries, `m(1300)@45500` to `m(1499)@52465`.
    let default = m_items(1300, 1499);
    assert_eq!(default.len(), 200);
    assert_eq!(default[0].position.get(), 45_500);
    assert_eq!(default[199].position.get(), 52_465);
    scene.expect(
        "case 33, the default limits",
        &req(),
        &want(default, 52_500),
    );

    // 1 000 entries from `m(500)@17500` on, twice.
    let largest = m_items(500, 1499);
    assert_eq!(largest.len(), 1000);
    assert_eq!(largest[0].position.get(), 17_500);
    scene.expect(
        "case 33, limit 5000",
        &req().limit(5000),
        &want(largest.clone(), 52_500),
    );
    scene.expect(
        "case 33, limit 1000",
        &req().limit(1000),
        &want(largest, 52_500),
    );

    // 10 entries from `m(1490)@52150` on.
    let ten = m_items(1490, 1499);
    assert_eq!(ten[0].position.get(), 52_150);
    scene.expect(
        "case 33, 350 bytes",
        &req().max_bytes(350),
        &want(ten, 52_500),
    );

    // 9 entries from `m(1491)@52185` on.
    let nine = m_items(1491, 1499);
    assert_eq!(nine[0].position.get(), 52_185);
    scene.expect(
        "case 33, 349 bytes",
        &req().max_bytes(349),
        &want(nine, 52_500),
    );
}

#[test]
fn case_34_the_longest_entries_against_the_limit_of_bytes() {
    let scene = Scene::one(&file_wide());

    // Every row: the request, the number of entries and the position of the first one.
    let rows = [
        ("the default limits", req(), 15, 82_070),
        ("1 byte", req().max_bytes(1), 1, 311_866),
        ("5000000 bytes", req().max_bytes(5_000_000), 20, 0),
        ("32828 bytes", req().max_bytes(32_828), 2, 295_452),
        ("32827 bytes", req().max_bytes(32_827), 1, 311_866),
    ];
    for (name, request, count, first) in rows {
        let items = w_items(20 - count, 19);
        assert_eq!(items.len() as u64, count);
        assert_eq!(items[0].position.get(), first);
        assert!(items.iter().all(|item| item.entry == w()));
        scene.expect(&format!("case 34, {name}"), &request, &want(items, 328_280));
    }
}

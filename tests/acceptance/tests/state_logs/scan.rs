//! Cases 58 to 62: logs above the bound of the scan, with the constant `LOG_SCAN_LIMIT`
//! (specification, SC1 to SC4, TL1, TL2, TL5, FW4, FW5, SR2, SR5, BD1, decision D8).
//!
//! Each of the cases 58 to 61 writes `BIG` once, 72 000 011 bytes, into its own temporary
//! folder and makes all its calls on that file. Case 62 makes two sparse files with
//! `File::set_len`. These reads leave out the comparison of the trees, as the test cases say.

use pero_contracts::api::RunLogRequest;
use pero_state::LOG_SCAN_LIMIT;

use crate::support::{
    BIG_LINES, Expected, RequestExt, SCAN, Said, Scene, b_items, not_a_position, req, said, want,
};

/// The request for the attempt 1 from this position on.
fn from(position: u64) -> RunLogRequest {
    req().attempt(1).after(position)
}

#[test]
fn case_58_the_tail_of_a_log_above_the_bound_is_its_last_entries() {
    let scene = Scene::one_big();
    assert_eq!(LOG_SCAN_LIMIT, SCAN);
    assert_eq!(BIG_LINES, 72_000);

    // 200 entries, `b(71800)@71800000` to `b(71999)@71999000`.
    let default = b_items(71_800, 71_999);
    assert_eq!(default.len(), 200);
    assert_eq!(default[0].position.get(), 71_800_000);
    assert_eq!(default[199].position.get(), 71_999_000);
    scene.expect(
        "case 58, the default limits",
        &req(),
        &want(default, 72_000_000),
    );

    // 1 000 entries from `b(71000)@71000000` on.
    let largest = b_items(71_000, 71_999);
    assert_eq!(largest.len(), 1000);
    assert_eq!(largest[0].position.get(), 71_000_000);
    scene.expect(
        "case 58, the largest limits",
        &req().limit(1000).max_bytes(1_048_576),
        &want(largest, 72_000_000),
    );
}

#[test]
fn case_59_a_search_from_the_start_is_cut_at_the_bound_and_goes_on_from_next() {
    let scene = Scene::one_big();

    // The last line whose line feed is within the scan is `b(67107)`.
    scene.expect(
        "case 59, the last line of the scan",
        &from(0).search("row 67107 "),
        &want(b_items(67_107, 67_107), 67_108_000).more().cut(),
    );
    // The first line outside the scan: a cut read with no entry.
    scene.expect(
        "case 59, the first line beyond the scan",
        &from(0).search("row 67108 "),
        &want(Vec::new(), 67_108_000).more().cut(),
    );
    // From the `next` of the cut read the search finds it, and reaches the end.
    scene.expect(
        "case 59, from the next of the cut read",
        &from(67_108_000).search("row 67108 "),
        &want(b_items(67_108, 67_108), 72_000_000),
    );
    // The text lies across the end of the 112th piece of the scan: `row` ends that piece
    // and the space before the number begins the next one (SR2).
    scene.expect(
        "case 59, a text across the end of a piece",
        &from(0).search("row 07340 "),
        &want(b_items(7340, 7340), 67_108_000).more().cut(),
    );
}

#[test]
fn case_60_a_search_from_the_end_is_cut_when_the_scan_runs_out_before_the_start() {
    let scene = Scene::one_big();

    // The line of `b(4891)` starts before the scan: it is not looked at.
    scene.expect(
        "case 60, the line before the scan",
        &req().search("row 04891 "),
        &want(Vec::new(), 72_000_000).cut(),
    );
    // The first line within the scan.
    scene.expect(
        "case 60, the first line of the scan",
        &req().search("row 04892 "),
        &want(b_items(4892, 4892), 72_000_000).cut(),
    );
    // The limit refuses an entry before the scan runs out: nothing is cut.
    scene.expect(
        "case 60, a search that the limit ends",
        &req().search("row 7199").limit(3),
        &want(b_items(71_997, 71_999), 72_000_000),
    );
    // The text lies across the start of the 13th piece from the end (SR2).
    scene.expect(
        "case 60, a text across the end of a piece",
        &req().search("row 71148 "),
        &want(b_items(71_148, 71_148), 72_000_000).cut(),
    );
}

#[test]
fn case_61_a_read_forwards_is_cut_only_when_the_scan_ends_before_the_file() {
    let scene = Scene::one_big();

    // The scan ends 136 bytes before the file does: the last line is outside it.
    scene.expect(
        "case 61, a scan that ends before the file",
        &from(4_891_000).search("zzz"),
        &want(Vec::new(), 71_999_000).more().cut(),
    );
    // One line later the scan reaches the end of the file.
    scene.expect(
        "case 61, a scan that reaches the end of the file",
        &from(4_892_000).search("zzz"),
        &want(Vec::new(), 72_000_000),
    );
    scene.expect(
        "case 61, from the end of the log",
        &from(72_000_000),
        &want(Vec::new(), 72_000_000),
    );
    scene.expect_refused(
        "case 61, a position inside a line",
        &from(500),
        &not_a_position(scene.log(1), 500),
    );
}

#[test]
fn case_62_the_bound_without_a_line_feed() {
    // (a) The file has exactly the header and the bytes of one scan: it is never cut and
    // never refused, and it is a log without entries.
    let scene = Scene::one_zeros(0);
    scene.expect("case 62 (a), the tail", &req(), &want(Vec::new(), 0));
    scene.expect("case 62 (a), after 0", &from(0), &want(Vec::new(), 0));

    // (b) One byte more: the scan holds no line feed and is not the whole of what was to be
    // read.
    let scene = Scene::one_zeros(1);
    let path = scene.log(1);
    let no_line_end = Said::NoLineEnd { path: path.clone() };
    for (name, request) in [("the tail", req()), ("after 0", from(0))] {
        let error = scene.refused(&request);
        assert_eq!(said(&error), no_line_end, "case 62 (b), {name}");
        assert_eq!(
            error.to_string(),
            format!("the step log {path} has 67108864 bytes without a line feed"),
            "case 62 (b), {name}"
        );
    }
    scene.expect_refused(
        "case 62 (b), after 1",
        &from(1),
        &not_a_position(path.clone(), 1),
    );
}

//! The cases 44 and 45: the two rules as functions, and the constants.

use pero_contracts::Duration;
use pero_contracts::state::Attempt;
use pero_engine::{LOST_ROOM, WATCH_POLL, lost_after, restart_after_loss, waits_until_lost};

use crate::kit::{exit_attempt, lost_attempt};

#[test]
fn case_44_restart_after_loss() {
    // `L` ended with the reason `lost`, `F` with the reason `exit_code`.
    let l = || lost_attempt(1, 0, 5);
    let f = || exit_attempt(1, 0, 5, 1);
    // `earlier`, `safe_to_restart`, `certain`, and the answer.
    let rows: [(Vec<Attempt>, bool, bool, bool); 9] = [
        (vec![], true, true, true),
        (vec![], false, true, false),
        (vec![], true, false, false),
        (vec![], false, false, false),
        (vec![f()], true, true, true),
        (vec![l()], true, true, false),
        (vec![l(), f()], true, true, true),
        (vec![f(), l()], true, true, false),
        (vec![l()], false, true, false),
    ];
    for (row, (earlier, safe_to_restart, certain, answer)) in rows.into_iter().enumerate() {
        assert_eq!(
            restart_after_loss(&earlier, safe_to_restart, certain),
            answer,
            "the row {}",
            row + 1
        );
    }
}

#[test]
fn case_45_lost_after_and_waits_until_lost_and_the_constants() {
    assert_eq!(WATCH_POLL, Duration::from_secs(2));
    assert_eq!(LOST_ROOM, Duration::from_secs(5));

    // `timeout`, `grace`, `lost_after` and `waits_until_lost`; the times in seconds.
    let rows: [(u64, u64, u64, u64); 6] = [
        (60, 60, 126, 63),
        (0, 0, 6, 3),
        (1, 0, 7, 4),
        (10, 4, 20, 10),
        (u64::MAX, 60, u64::MAX, 9_223_372_036_854_775_808),
        (u64::MAX - 3, 0, u64::MAX, 9_223_372_036_854_775_808),
    ];
    for (timeout, grace, lost, waits) in rows {
        let (timeout, grace) = (Duration::from_secs(timeout), Duration::from_secs(grace));
        assert_eq!(
            lost_after(timeout, grace),
            Duration::from_secs(lost),
            "lost_after({timeout}, {grace})"
        );
        assert_eq!(
            waits_until_lost(timeout, grace),
            waits,
            "waits_until_lost({timeout}, {grace})"
        );
    }
}

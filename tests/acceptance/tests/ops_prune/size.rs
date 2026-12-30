//! Cases 44 to 51 and 111: the size rule (specification, OZ1 to OZ8, D3, D11, D12).
//!
//! These cases compare the space on disk, so every file of a run that they weigh is synced.
//! They need a file system that reports the blocks of a file once the file is synced; where
//! the size of the data root differs between two readings of the test, the case fails and
//! says so (`Tmp::size`, `Layout::big`).

use std::io::{self, Write};

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_ops::{KeptCounts, PruneContext, PruneSettings};
use pero_state::{PruneStore, RunRemoval, TreeSize};

use crate::support::{
    Cleaned, MIB, Proof, SWEPT0, Tmp, address, assert_above_one_byte, assert_weight, at, before,
    by_age_line, by_size_line, count_lines, exists, head_and, is_folder, kept, line_at, lines_of,
    now, r, ready, rn, rr, sum, weight, weight_below,
};

/// The start of the cases 44 to 46: four finished runs of a megabyte each, the oldest first.
fn four_big(tmp: &Tmp) {
    for day in [96, 97, 98, 99] {
        tmp.big(&r(day));
    }
}

#[test]
fn case_44_the_size_rule_removes_the_oldest_runs_until_the_estimate_is_within_the_rule() {
    let tmp = Tmp::new();
    four_big(&tmp);
    let b = tmp.size();
    let w = sum(weight(&tmp.dir(&r(96))), weight(&tmp.dir(&r(97))));
    let seen = tmp.seen();

    let settings = tmp.rules(None, None, Some(2_621_440));
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&r(96)), &tmp.dir(&r(97))],
        "the cleanup",
    );
    let by_size = report.by_size.unwrap();
    assert_eq!(by_size.limit, 2_621_440);
    assert_weight(by_size.before, b, "the size before");
    assert_eq!(by_size.before.on_disk, b.on_disk);
    assert_eq!((by_size.visited, by_size.runs), (2, 2));
    assert_weight(by_size.freed, w, "what the size rule freed");
    assert_eq!(
        by_size.after,
        by_size.before.on_disk - by_size.freed.on_disk
    );
    assert!(by_size.after <= 2_621_440, "{by_size:?}");
    assert!(by_size.met);
    assert!(!by_size.yielded);
    assert_eq!(by_size.kept, KeptCounts::default());
    assert_eq!(report.by_age, None);
    assert!(report.is_complete());

    assert_eq!(
        lines,
        head_and(
            &settings,
            &[
                SWEPT0.to_owned(),
                format!(
                    "by size: limit=2621440 before={} visited=2 runs=2 freed={} after={} \
                     met=yes active=0 unfinished=0 blocked=0 unusable=0",
                    by_size.before.on_disk, by_size.freed.on_disk, by_size.after
                ),
                format!("freed: {} bytes", by_size.freed.on_disk),
            ]
        )
    );
    assert_eq!(
        lines.get(1).map(String::as_str),
        Some("rules: keep_logs=none keep_runs=none max_size_bytes=2621440")
    );
}

#[test]
fn case_45_a_size_within_the_rule_removes_nothing() {
    // On a fresh start for each: a rule that nothing reaches, and the size itself.
    for exact in [false, true] {
        let tmp = Tmp::new();
        four_big(&tmp);
        let b = tmp.size();
        let limit = if exact { b.on_disk } else { u64::MAX };
        let seen = tmp.seen();

        let settings = tmp.rules(None, None, Some(limit));
        let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();

        tmp.assert_unchanged(&seen, "a cleanup with a size within the rule");
        let by_size = report.by_size.unwrap();
        assert_eq!((by_size.visited, by_size.runs), (0, 0), "{by_size:?}");
        assert_eq!(by_size.before.on_disk, b.on_disk);
        assert_eq!(by_size.after, by_size.before.on_disk);
        assert!(by_size.met);
        assert_eq!(by_size.freed, TreeSize::default());
    }
}

#[test]
fn case_46_one_byte_above_the_rule_removes_one_run() {
    let tmp = Tmp::new();
    four_big(&tmp);
    let b = tmp.size();
    let seen = tmp.seen();

    let settings = tmp.rules(None, None, Some(b.on_disk - 1));
    let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(&seen, &[&tmp.dir(&r(96))], "the cleanup");
    let by_size = report.by_size.unwrap();
    assert_eq!((by_size.visited, by_size.runs), (1, 1));
    assert!(by_size.met);
}

#[test]
fn case_47_a_rule_that_cannot_be_met_removes_every_finished_run_and_is_a_failure() {
    let tmp = Tmp::new();
    tmp.big_active(&r(0));
    tmp.big(&r(1));
    tmp.big(&r(2));
    let seen = tmp.seen();

    let settings = tmp.rules(None, None, Some(1));
    let (report, text, lines) = tmp.clean(&settings, &tmp.ctx()).incomplete();

    assert_eq!(text, "the cleanup is not complete: the size rule is not met");
    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&r(1)), &tmp.dir(&r(2))],
        "the cleanup",
    );
    assert!(is_folder(&tmp.dir(&r(0))));
    let by_size = report.by_size.unwrap();
    assert_eq!((by_size.visited, by_size.runs), (3, 2));
    assert!(!by_size.met);
    assert!(!by_size.yielded);
    assert!(by_size.after >= MIB, "{by_size:?}");
    assert_eq!(by_size.kept, kept(1, 0, 0, 0));
    assert_eq!(report.failed, 0);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    assert!(!report.is_complete());

    let by_size_at = line_at(&lines, "by size:");
    assert_eq!(lines.get(by_size_at), Some(&by_size_line(&by_size)));
    assert!(
        lines
            .get(by_size_at)
            .is_some_and(|line| line.contains(" met=no ")),
        "{lines:#?}"
    );
    assert_eq!(count_lines(&lines, "failures:"), 0, "{lines:#?}");
    assert_eq!(
        lines.last(),
        Some(&format!("freed: {} bytes", report.freed_bytes()))
    );
}

#[test]
fn case_48_the_size_is_taken_after_the_time_rules_have_worked() {
    let tmp = Tmp::new();
    tmp.big(&r(0));
    tmp.big(&r(98));
    tmp.big(&r(99));
    let w0 = weight(&tmp.dir(&r(0)));
    let seen = tmp.seen();

    let settings = tmp.rules(None, Some("90d"), Some(u64::MAX));
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(&seen, &[&tmp.dir(&r(0))], "the cleanup");
    let by_age = report.by_age.unwrap();
    assert_eq!(by_age.runs, 1);
    let by_size = report.by_size.unwrap();
    // The size was taken after the time rule had worked: it is the size as it is now.
    assert_weight(
        by_size.before,
        weight_below(&tmp.runs()),
        "the size before",
    );
    assert_eq!(by_size.visited, 0);
    assert!(by_size.met);
    assert_weight(report.freed(), w0, "everything that was freed");

    let by_age_at = line_at(&lines, "by age:");
    let by_size_at = line_at(&lines, "by size:");
    assert!(by_age_at < by_size_at, "{lines:#?}");
    assert_eq!(lines.get(by_age_at), Some(&by_age_line(&by_age)));
    assert_eq!(lines.get(by_size_at), Some(&by_size_line(&by_size)));
}

#[test]
fn case_49_a_run_that_both_passes_keep_is_counted_by_both_and_noted_once() {
    let tmp = Tmp::new();
    let young = at(before(now(), 10 * 60), 0);
    tmp.hand(&rn(0, 0), RunStatus::Running);
    tmp.sync_run(&rn(0, 0));
    tmp.newer(&rn(0, 1));
    tmp.sync_run(&rn(0, 1));
    tmp.big(&rn(0, 2));
    tmp.empty(&young);
    // The case needs a size that stays above 1 byte when the one finished run is gone.
    assert_above_one_byte(
        weight_below(&tmp.runs())
            .on_disk
            .saturating_sub(weight(&tmp.dir(&rn(0, 2))).on_disk),
    );
    let seen = tmp.seen();

    let settings = tmp.rules(Some("30d"), None, Some(1));
    let (report, _, lines) = tmp.clean(&settings, &tmp.ctx()).incomplete();

    tmp.assert_gone(&seen, &[&tmp.dir(&rn(0, 2))], "the cleanup");
    let by_age = report.by_age.unwrap();
    assert_eq!(by_age.visited, 3);
    assert_eq!(by_age.kept, kept(0, 1, 1, 0));
    let by_size = report.by_size.unwrap();
    assert_eq!((by_size.visited, by_size.runs), (4, 1));
    assert!(!by_size.met);
    assert_eq!(by_size.kept, kept(0, 1, 1, 1));

    // Three runs are noted, each once.
    let noted: Vec<_> = report.noted.iter().map(|kept| kept.run.clone()).collect();
    assert_eq!(noted, vec![rn(0, 0), rn(0, 1), young.clone()]);

    // Exactly three `kept:` lines: two before the line `by age:`, one between it and the
    // line `by size:`.
    let by_age_at = line_at(&lines, "by age:");
    let by_size_at = line_at(&lines, "by size:");
    let kept_at: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with("kept: "))
        .map(|(place, _)| place)
        .collect();
    let &[first, second, third] = kept_at.as_slice() else {
        panic!("not exactly three `kept:` lines: {lines:#?}");
    };
    assert!(first < second && second < by_age_at, "{lines:#?}");
    assert!(by_age_at < third && third < by_size_at, "{lines:#?}");
    let named = |place: usize, run: &RunRef| {
        lines
            .get(place)
            .is_some_and(|line| line.starts_with(&format!("kept: {}: ", address(run))))
    };
    assert!(named(first, &rn(0, 0)), "{lines:#?}");
    assert!(named(second, &rn(0, 1)), "{lines:#?}");
    assert!(named(third, &young), "{lines:#?}");
}

#[test]
fn case_50_the_size_rule_removes_a_run_folder_without_a_usable_run_state() {
    let tmp = Tmp::new();
    tmp.empty(&rn(0, 0));
    tmp.damaged(&rn(0, 1));
    tmp.big(&rn(0, 2));
    let seen = tmp.seen();

    let settings = tmp.rules(None, None, Some(65_536));
    let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(
        &seen,
        &[
            &tmp.dir(&rn(0, 0)),
            &tmp.dir(&rn(0, 1)),
            &tmp.dir(&rn(0, 2)),
        ],
        "the cleanup",
    );
    let by_size = report.by_size.unwrap();
    assert_eq!(by_size.runs, 3);
    assert!(by_size.met);
}

#[test]
fn case_51_the_oldest_run_goes_first_whatever_its_space_and_its_workflow() {
    let tmp = Tmp::new();
    let oldest = rr("sandbox", "nightly", 97);
    tmp.big(&oldest);
    tmp.big(&rr("team", "portal-export", 98));
    tmp.big(&rr("alpha", "zeta", 99));
    let b = tmp.size();
    let seen = tmp.seen();

    let settings = tmp.rules(None, None, Some(b.on_disk - 1));
    let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(&seen, &[&tmp.dir(&oldest)], "the cleanup");
    assert_eq!(report.by_size.unwrap().runs, 1);
}

/// The meddling writer of case 111: it keeps the lines like every other writer and, when it
/// is handed the line that begins with `trigger`, removes one run once, through a store over
/// the data root of the test, before it returns. That is the removal of a second cleanup.
struct Meddling<'a> {
    tmp: &'a Tmp,
    trigger: String,
    run: RunRef,
    done: bool,
    out: Vec<u8>,
    /// How much of `out` has been looked at for whole lines.
    looked: usize,
}

impl Meddling<'_> {
    /// Looks at the lines that are whole since the last look, and acts at the trigger.
    fn look(&mut self) {
        while let Some(length) = self
            .out
            .get(self.looked..)
            .and_then(|rest| rest.iter().position(|byte| *byte == b'\n'))
        {
            let line = self.out.get(self.looked..self.looked + length);
            let triggered =
                line.is_some_and(|line| line.starts_with(self.trigger.as_bytes()));
            self.looked += length + 1;
            if triggered && !self.done {
                self.done = true;
                // OT1: the test removes below its data root only through `FileStore` over that
                // data root, which `Tmp::store` builds after its check.
                let removal = ready(self.tmp.store().remove_run(&self.run, now()));
                assert!(
                    matches!(removal, Ok(RunRemoval::Removed { .. })),
                    "the removal of the second cleanup gave {removal:?}"
                );
            }
        }
    }
}

impl Write for Meddling<'_> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.out.extend_from_slice(buffer);
        self.look();
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn case_111_a_size_pass_that_meets_a_run_that_is_gone_leaves_the_rule_to_the_other_cleanup() {
    let tmp = Tmp::new();
    tmp.hand(&rn(0, 0), RunStatus::Running);
    tmp.sync_run(&rn(0, 0));
    tmp.big(&rn(0, 1));
    tmp.big(&rn(0, 2));
    tmp.big(&rn(0, 3));
    let b = tmp.size();

    let settings: PruneSettings = tmp.rules(None, None, Some(b.on_disk - 1));
    let context: PruneContext = tmp.ctx();
    let mut writer = Meddling {
        tmp: &tmp,
        trigger: format!("kept: {}", address(&rn(0, 0))),
        run: rn(0, 1),
        done: false,
        out: Vec::new(),
        looked: 0,
    };
    let result = tmp.prune_into(Proof::Inside, &settings, &context, &mut writer);
    assert!(
        writer.done,
        "the line that begins with {:?} was not written: {:?}",
        writer.trigger,
        lines_of(&writer.out)
    );
    let cleaned = Cleaned {
        result,
        lines: lines_of(&writer.out),
    };
    let (report, text, lines) = cleaned.incomplete();

    assert_eq!(
        text,
        "the cleanup is not complete: the size rule was left to another cleanup"
    );
    // The run that the other cleanup removed is gone; a build without OZ7 removes
    // `DIR(r(0, 2))` as well, a megabyte more than the rule asks.
    assert!(!exists(&tmp.dir(&rn(0, 1))));
    assert!(is_folder(&tmp.dir(&rn(0, 2))));
    assert!(is_folder(&tmp.dir(&rn(0, 3))));
    assert!(is_folder(&tmp.dir(&rn(0, 0))));
    let by_size = report.by_size.unwrap();
    assert_eq!(by_size.before.on_disk, b.on_disk);
    assert_eq!((by_size.visited, by_size.runs), (2, 0));
    assert!(by_size.yielded);
    assert!(!by_size.met);
    assert_eq!(by_size.after, by_size.before.on_disk);
    assert_eq!(by_size.kept, kept(0, 1, 0, 0));
    assert_eq!(by_size.freed, TreeSize::default());
    assert_eq!(report.failed, 0);

    let yielded = format!(
        "yielded: {}: gone since it was listed; the size rule is left to the cleanup that \
         removes at the same time",
        address(&rn(0, 1))
    );
    assert_eq!(
        yielded,
        "yielded: team/portal-export/2026-12-10T03-01-00Z_0000: gone since it was listed; the \
         size rule is left to the cleanup that removes at the same time"
    );
    let yielded_at = line_at(&lines, "yielded: ");
    assert_eq!(lines.get(yielded_at), Some(&yielded));
    let by_size_at = line_at(&lines, "by size:");
    assert!(yielded_at < by_size_at, "{lines:#?}");
    assert_eq!(lines.get(by_size_at), Some(&by_size_line(&by_size)));
}

//! The specification, section 6.6, “Workflow files”: the files `DOC-1` to `DOC-13`, the file
//! `ORDER-S` and the texts of the cut, with the faults that `validate` returns for each, as
//! `Display` texts in order.

/// One row of the table of the files. The file is `F(top, "")`, where `top` is written as the
/// Rust string literal of the table. The comment above a row is what the table says beside
/// the file or beside “none”.
pub struct Doc {
    pub label: &'static str,
    pub top: &'static str,
    /// The faults of the file in order; “none” is the empty list.
    pub faults: &'static [&'static str],
}

/// The 13 rows. In `DOC-12` the file holds a vertical bar after `cron:`.
pub const DOCS: &[Doc] = &[
    // the `schedule` block of the example of the concept without the fields of catch-up
    Doc {
        label: "DOC-1",
        top: "schedule: {cron: \"0 3 * * *\", timezone: Europe/Warsaw, enabled: true}\n",
        faults: &[],
    },
    // none: no zone is written, so none is looked up
    Doc {
        label: "DOC-2",
        top: "schedule: {cron: \"*/15 * * * *\"}\n",
        faults: &[],
    },
    Doc {
        label: "DOC-3",
        top: "schedule: {cron: 0 3 * * *, timezone: UTC}\n",
        faults: &[],
    },
    Doc {
        label: "DOC-4",
        top: "schedule: {cron: \"0 3 * * *\", timezone: europe/warsaw}\n",
        faults: &[],
    },
    // a tab between the first two fields
    Doc {
        label: "DOC-5",
        top: "schedule: {cron: \"0\\t3 * * *\"}\n",
        faults: &[],
    },
    Doc {
        label: "DOC-6",
        top: "schedule: {cron: not a cron, timezone: Nowhere/None}\n",
        faults: &[
            r#"schedule.cron is not valid: the cron expression "not a cron" must have 5 fields (minute, hour, day of month, month, day of week) and has 3"#,
            r#"schedule.timezone is not valid: the time zone "Nowhere/None" is not in the time zone database of the system"#,
        ],
    },
    Doc {
        label: "DOC-7",
        top: "schedule: {cron: \"0 3 * * 7\", enabled: false}\n",
        faults: &[
            r#"schedule.cron is not valid: the cron expression "0 3 * * 7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)"#,
        ],
    },
    Doc {
        label: "DOC-8",
        top: "schedule: {cron: \"0 3 * * *\", timezone: \"+02:00\"}\n",
        faults: &[
            r#"schedule.timezone is not valid: the time zone "+02:00" is not in the time zone database of the system"#,
        ],
    },
    Doc {
        label: "DOC-9",
        top: "schedule: {cron: \"\", timezone: \"\"}\n",
        faults: &[
            r#"schedule.cron is not valid: the cron expression "" must have 5 fields (minute, hour, day of month, month, day of week) and has 0"#,
            r#"schedule.timezone is not valid: the time zone "" is not in the time zone database of the system"#,
        ],
    },
    // which the reader gives as the texts `5` and `7`
    Doc {
        label: "DOC-10",
        top: "schedule: {cron: 5, timezone: 7}\n",
        faults: &[
            r#"schedule.cron is not valid: the cron expression "5" must have 5 fields (minute, hour, day of month, month, day of week) and has 1"#,
            r#"schedule.timezone is not valid: the time zone "7" is not in the time zone database of the system"#,
        ],
    },
    // a NUL in the expression and U+2028 in the zone
    Doc {
        label: "DOC-11",
        top: "schedule: {cron: \"a\\0b 1 2 3 4\", timezone: \"x\\u2028y\"}\n",
        faults: &[
            r#"schedule.cron is not valid: the cron expression "a\0b 1 2 3 4" has "a\0b" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
            r#"schedule.timezone is not valid: the time zone "x\u{2028}y" is not in the time zone database of the system"#,
        ],
    },
    // a block text, which ends with a line break
    Doc {
        label: "DOC-12",
        top: "schedule:\n  cron: |\n    0 3 * * *\n",
        faults: &[
            r#"schedule.cron is not valid: the cron expression "0 3 * * *\n" has "*\n" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
        ],
    },
    Doc {
        label: "DOC-13",
        top: "schedule: {cron: \"0 0 30 2 *\"}\n",
        faults: &[
            r#"schedule.cron is not valid: the cron expression "0 0 30 2 *" names no date that exists, so it would never run"#,
        ],
    },
];

/// `ORDER-S`: the place of the two faults among the faults of 101.
pub const ORDER_S: &str = r#"format: 1
name: w
vars: [A, A]
params:
  p: {type: choice, default: x}
schedule: {cron: "0 0 30 2 *", timezone: Mars/Olympus}
defaults: {timeout: 0s}
steps:
  - id: a
    run: echo
    needs: [b]
"#;

/// The faults of `ORDER-S`, in order.
pub const ORDER_S_FAULTS: &[&str] = &[
    "vars names the variable A more than once",
    "the parameter p has the type choice and no choices",
    r#"schedule.cron is not valid: the cron expression "0 0 30 2 *" names no date that exists, so it would never run"#,
    r#"schedule.timezone is not valid: the time zone "Mars/Olympus" is not in the time zone database of the system"#,
    "defaults.timeout is 0s, and a timeout is at least 1s",
    "a: needs names b, and the workflow has no step with that id",
];

/// `SCHED`: the line of the files of the cut. It has no line break at its end.
pub const SCHED: &str = r#"schedule: {cron: "61 * * * *", timezone: Mars/Olympus}"#;

/// The fault of `schedule.cron` of `SCHED`.
pub const SCHED_CRON: &str = r#"schedule.cron is not valid: the cron expression "61 * * * *" has "61" in the minute field, which takes 0 to 59"#;

/// The fault of `schedule.timezone` of `SCHED`.
pub const SCHED_ZONE: &str = r#"schedule.timezone is not valid: the time zone "Mars/Olympus" is not in the time zone database of the system"#;

/// The entry that stands for the faults that were cut.
pub const TOO_MANY: &str = "more than 100 faults were found, and only the first 100 are listed";

/// The fault of the default timeout of `CUT-B(n)`, which `CUT-B(98)` cuts.
pub const ZERO_DEFAULT: &str = "defaults.timeout is 0s, and a timeout is at least 1s";

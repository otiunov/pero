//! The specification, section 6.5, “Fire times: single calls”: the 75 rows, in its order and
//! with its labels. Each row is one call on the timetable of the expression in the zone, and
//! its result. The comment above a row is the column “Note”.

use self::Call::{LastAtOrBefore, LastInterval, NextAfter};
use self::Outcome::{At, FromTo, Nothing};

/// The column “Call”: the function and its argument.
pub enum Call {
    NextAfter(&'static str),
    LastAtOrBefore(&'static str),
    LastInterval(&'static str),
}

/// The column “Result”.
pub enum Outcome {
    /// A moment: the result of `next_after` or of `last_at_or_before`.
    At(&'static str),
    /// An interval, written with its `start()` and its `end()`: the result of `last_interval`.
    FromTo(&'static str, &'static str),
    /// `None`.
    Nothing,
}

/// One row of the table.
pub struct Point {
    pub label: &'static str,
    pub zone: &'static str,
    pub cron: &'static str,
    pub call: Call,
    pub result: Outcome,
}

/// The 75 rows.
pub const POINTS: &[Point] = &[
    // one millisecond before a fire time
    Point {
        label: "PT1",
        zone: "UTC",
        cron: "0 3 * * *",
        call: NextAfter("2026-12-25T02:59:59.999Z"),
        result: At("2026-12-25T03:00:00.000Z"),
    },
    // at a fire time: strictly after
    Point {
        label: "PT2",
        zone: "UTC",
        cron: "0 3 * * *",
        call: NextAfter("2026-12-25T03:00:00.000Z"),
        result: At("2026-12-26T03:00:00.000Z"),
    },
    Point {
        label: "PT3",
        zone: "UTC",
        cron: "0 3 * * *",
        call: NextAfter("2026-12-25T03:00:00.001Z"),
        result: At("2026-12-26T03:00:00.000Z"),
    },
    // at a fire time: itself
    Point {
        label: "PT4",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastAtOrBefore("2026-12-25T03:00:00.000Z"),
        result: At("2026-12-25T03:00:00.000Z"),
    },
    Point {
        label: "PT5",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastAtOrBefore("2026-12-25T02:59:59.999Z"),
        result: At("2026-12-24T03:00:00.000Z"),
    },
    Point {
        label: "PT6",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastAtOrBefore("2026-12-25T03:00:00.999Z"),
        result: At("2026-12-25T03:00:00.000Z"),
    },
    // the interval of the run that fires at this moment
    Point {
        label: "PT7",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastInterval("2026-12-25T03:00:00.000Z"),
        result: FromTo("2026-12-24T03:00:00.000Z", "2026-12-25T03:00:00.000Z"),
    },
    Point {
        label: "PT8",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastInterval("2026-12-25T02:59:59.999Z"),
        result: FromTo("2026-12-23T03:00:00.000Z", "2026-12-24T03:00:00.000Z"),
    },
    // the interval of a manual run in the afternoon
    Point {
        label: "PT9",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastInterval("2026-12-25T17:45:12.345Z"),
        result: FromTo("2026-12-24T03:00:00.000Z", "2026-12-25T03:00:00.000Z"),
    },
    Point {
        label: "PT10",
        zone: "UTC",
        cron: "*/15 * * * *",
        call: NextAfter("2026-12-25T03:07:30.500Z"),
        result: At("2026-12-25T03:15:00.000Z"),
    },
    Point {
        label: "PT11",
        zone: "UTC",
        cron: "*/15 * * * *",
        call: LastAtOrBefore("2026-12-25T03:07:30.500Z"),
        result: At("2026-12-25T03:00:00.000Z"),
    },
    Point {
        label: "PT12",
        zone: "UTC",
        cron: "*/15 * * * *",
        call: LastInterval("2026-12-25T03:07:30.500Z"),
        result: FromTo("2026-12-25T02:45:00.000Z", "2026-12-25T03:00:00.000Z"),
    },
    // eight years ahead
    Point {
        label: "PT13",
        zone: "UTC",
        cron: "0 0 29 2 *",
        call: NextAfter("2096-02-29T00:00:00.000Z"),
        result: At("2104-02-29T00:00:00.000Z"),
    },
    // almost eight years back
    Point {
        label: "PT14",
        zone: "UTC",
        cron: "0 0 29 2 *",
        call: LastAtOrBefore("2103-12-31T23:59:59.999Z"),
        result: At("2096-02-29T00:00:00.000Z"),
    },
    // an interval of eight years
    Point {
        label: "PT15",
        zone: "UTC",
        cron: "0 0 29 2 *",
        call: LastInterval("2104-02-29T00:00:00.000Z"),
        result: FromTo("2096-02-29T00:00:00.000Z", "2104-02-29T00:00:00.000Z"),
    },
    // just before the gap
    Point {
        label: "PT16",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: NextAfter("2024-03-31T00:59:59.999Z"),
        result: At("2024-03-31T01:00:00.000Z"),
    },
    // at the first moment after the gap, which is the fire time
    Point {
        label: "PT17",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: NextAfter("2024-03-31T01:00:00.000Z"),
        result: At("2024-04-01T00:00:00.000Z"),
    },
    Point {
        label: "PT18",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: LastAtOrBefore("2024-03-31T00:59:59.999Z"),
        result: At("2024-03-30T01:00:00.000Z"),
    },
    Point {
        label: "PT19",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: LastAtOrBefore("2024-03-31T01:00:00.000Z"),
        result: At("2024-03-31T01:00:00.000Z"),
    },
    // 24 hours
    Point {
        label: "PT20",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: LastInterval("2024-03-31T01:00:00.000Z"),
        result: FromTo("2024-03-30T01:00:00.000Z", "2024-03-31T01:00:00.000Z"),
    },
    // 23 hours
    Point {
        label: "PT21",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: LastInterval("2024-04-01T00:00:00.000Z"),
        result: FromTo("2024-03-31T01:00:00.000Z", "2024-04-01T00:00:00.000Z"),
    },
    // at the first 03:00: the second 03:00 is no fire time
    Point {
        label: "PT22",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: NextAfter("2024-10-27T00:00:00.000Z"),
        result: At("2024-10-28T01:00:00.000Z"),
    },
    Point {
        label: "PT23",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: NextAfter("2024-10-27T00:59:59.999Z"),
        result: At("2024-10-28T01:00:00.000Z"),
    },
    // at the second 03:00
    Point {
        label: "PT24",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: LastAtOrBefore("2024-10-27T01:00:00.000Z"),
        result: At("2024-10-27T00:00:00.000Z"),
    },
    // in the second pass
    Point {
        label: "PT25",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: LastAtOrBefore("2024-10-27T01:30:00.000Z"),
        result: At("2024-10-27T00:00:00.000Z"),
    },
    // 24 hours
    Point {
        label: "PT26",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: LastInterval("2024-10-27T00:00:00.000Z"),
        result: FromTo("2024-10-26T00:00:00.000Z", "2024-10-27T00:00:00.000Z"),
    },
    // 25 hours
    Point {
        label: "PT27",
        zone: "Europe/Kyiv",
        cron: "0 3 * * *",
        call: LastInterval("2024-10-28T01:00:00.000Z"),
        result: FromTo("2024-10-27T00:00:00.000Z", "2024-10-28T01:00:00.000Z"),
    },
    // in the first pass, after 01:30
    Point {
        label: "PT28",
        zone: "America/New_York",
        cron: "30 1 * * *",
        call: NextAfter("2024-11-03T05:45:00.000Z"),
        result: At("2024-11-04T06:30:00.000Z"),
    },
    // in the second pass, before the second 01:30
    Point {
        label: "PT29",
        zone: "America/New_York",
        cron: "30 1 * * *",
        call: NextAfter("2024-11-03T06:15:00.000Z"),
        result: At("2024-11-04T06:30:00.000Z"),
    },
    // at the second 01:30
    Point {
        label: "PT30",
        zone: "America/New_York",
        cron: "30 1 * * *",
        call: LastAtOrBefore("2024-11-03T06:30:00.000Z"),
        result: At("2024-11-03T05:30:00.000Z"),
    },
    // in the second pass
    Point {
        label: "PT31",
        zone: "America/New_York",
        cron: "30 1 * * *",
        call: LastAtOrBefore("2024-11-03T06:10:00.000Z"),
        result: At("2024-11-03T05:30:00.000Z"),
    },
    Point {
        label: "PT32",
        zone: "America/New_York",
        cron: "30 1 * * *",
        call: LastInterval("2024-11-03T06:45:00.000Z"),
        result: FromTo("2024-11-02T05:30:00.000Z", "2024-11-03T05:30:00.000Z"),
    },
    // round the clock: the second 01:30 is a fire time
    Point {
        label: "PT33",
        zone: "America/New_York",
        cron: "30 * * * *",
        call: NextAfter("2024-11-03T05:30:00.000Z"),
        result: At("2024-11-03T06:30:00.000Z"),
    },
    Point {
        label: "PT34",
        zone: "America/New_York",
        cron: "30 * * * *",
        call: LastAtOrBefore("2024-11-03T06:29:59.999Z"),
        result: At("2024-11-03T05:30:00.000Z"),
    },
    Point {
        label: "PT35",
        zone: "America/New_York",
        cron: "30 * * * *",
        call: LastAtOrBefore("2024-11-03T06:30:00.000Z"),
        result: At("2024-11-03T06:30:00.000Z"),
    },
    // between the two 01:30
    Point {
        label: "PT36",
        zone: "America/New_York",
        cron: "30 * * * *",
        call: LastInterval("2024-11-03T06:30:00.000Z"),
        result: FromTo("2024-11-03T05:30:00.000Z", "2024-11-03T06:30:00.000Z"),
    },
    // 02:30 does not exist: the next is 03:30
    Point {
        label: "PT37",
        zone: "America/New_York",
        cron: "30 * * * *",
        call: NextAfter("2024-03-10T06:30:00.000Z"),
        result: At("2024-03-10T07:30:00.000Z"),
    },
    Point {
        label: "PT38",
        zone: "America/New_York",
        cron: "30 * * * *",
        call: LastAtOrBefore("2024-03-10T07:29:59.999Z"),
        result: At("2024-03-10T06:30:00.000Z"),
    },
    Point {
        label: "PT39",
        zone: "America/New_York",
        cron: "30 * * * *",
        call: LastInterval("2024-03-10T07:30:00.000Z"),
        result: FromTo("2024-03-10T06:30:00.000Z", "2024-03-10T07:30:00.000Z"),
    },
    // every minute of 01:00 to 01:59, at the start of the second pass
    Point {
        label: "PT40",
        zone: "America/New_York",
        cron: "* 1 * * *",
        call: NextAfter("2024-11-03T06:00:00.000Z"),
        result: At("2024-11-04T06:00:00.000Z"),
    },
    Point {
        label: "PT41",
        zone: "America/New_York",
        cron: "* 1 * * *",
        call: LastAtOrBefore("2024-11-03T06:30:00.000Z"),
        result: At("2024-11-03T05:59:00.000Z"),
    },
    Point {
        label: "PT42",
        zone: "America/New_York",
        cron: "0 2 * * *",
        call: NextAfter("2024-03-10T06:59:59.999Z"),
        result: At("2024-03-10T07:00:00.000Z"),
    },
    // the run of 02:00, which does not exist, fired at this moment
    Point {
        label: "PT43",
        zone: "America/New_York",
        cron: "0 2 * * *",
        call: LastAtOrBefore("2024-03-10T07:00:00.000Z"),
        result: At("2024-03-10T07:00:00.000Z"),
    },
    // at the first 01:45
    Point {
        label: "PT44",
        zone: "Australia/Lord_Howe",
        cron: "45 1 * * *",
        call: NextAfter("2024-04-06T14:45:00.000Z"),
        result: At("2024-04-07T15:15:00.000Z"),
    },
    // at the second 01:45
    Point {
        label: "PT45",
        zone: "Australia/Lord_Howe",
        cron: "45 1 * * *",
        call: LastAtOrBefore("2024-04-06T15:15:00.000Z"),
        result: At("2024-04-06T14:45:00.000Z"),
    },
    // 23 hours 45 minutes
    Point {
        label: "PT46",
        zone: "Australia/Lord_Howe",
        cron: "15 2 * * *",
        call: LastInterval("2024-10-05T15:30:00.000Z"),
        result: FromTo("2024-10-04T15:45:00.000Z", "2024-10-05T15:30:00.000Z"),
    },
    Point {
        label: "PT47",
        zone: "Pacific/Apia",
        cron: "0 12 30 * *",
        call: LastAtOrBefore("2011-12-30T10:00:00.000Z"),
        result: At("2011-12-30T10:00:00.000Z"),
    },
    Point {
        label: "PT48",
        zone: "Pacific/Apia",
        cron: "0 12 30 * *",
        call: LastAtOrBefore("2011-12-30T09:59:59.999Z"),
        result: At("2011-11-30T22:00:00.000Z"),
    },
    Point {
        label: "PT49",
        zone: "Pacific/Apia",
        cron: "0 12 30 * *",
        call: LastInterval("2011-12-30T10:00:00.000Z"),
        result: FromTo("2011-11-30T22:00:00.000Z", "2011-12-30T10:00:00.000Z"),
    },
    // 12 hours
    Point {
        label: "PT50",
        zone: "Pacific/Apia",
        cron: "0 12 * * *",
        call: LastInterval("2011-12-30T22:00:00.000Z"),
        result: FromTo("2011-12-30T10:00:00.000Z", "2011-12-30T22:00:00.000Z"),
    },
    Point {
        label: "PT51",
        zone: "Asia/Kolkata",
        cron: "0 3 * * *",
        call: LastInterval("2024-03-31T00:00:00.000Z"),
        result: FromTo("2024-03-29T21:30:00.000Z", "2024-03-30T21:30:00.000Z"),
    },
    // the sentence of the concept: the run of 03:00 on the 10th gets the interval from 03:00 on the 9th
    Point {
        label: "PT52",
        zone: "Europe/Warsaw",
        cron: "0 3 * * *",
        call: LastInterval("2024-12-10T02:00:00.000Z"),
        result: FromTo("2024-12-09T02:00:00.000Z", "2024-12-10T02:00:00.000Z"),
    },
    // the same schedule on the day of the change to summer time: 23 hours
    Point {
        label: "PT53",
        zone: "Europe/Warsaw",
        cron: "0 3 * * *",
        call: LastInterval("2024-03-31T01:00:00.000Z"),
        result: FromTo("2024-03-30T02:00:00.000Z", "2024-03-31T01:00:00.000Z"),
    },
    // and on the day of the change to winter time: 25 hours
    Point {
        label: "PT54",
        zone: "Europe/Warsaw",
        cron: "0 3 * * *",
        call: LastInterval("2024-10-27T02:00:00.000Z"),
        result: FromTo("2024-10-26T01:00:00.000Z", "2024-10-27T02:00:00.000Z"),
    },
    // 02:30 does not exist on 31 March: the first moment after the gap
    Point {
        label: "PT55",
        zone: "Europe/Warsaw",
        cron: "30 2 * * *",
        call: NextAfter("2024-03-31T00:30:00.000Z"),
        result: At("2024-03-31T01:00:00.000Z"),
    },
    // at the second 02:30: the fire time is the first
    Point {
        label: "PT56",
        zone: "Europe/Warsaw",
        cron: "30 2 * * *",
        call: LastAtOrBefore("2024-10-27T01:30:00.000Z"),
        result: At("2024-10-27T00:30:00.000Z"),
    },
    Point {
        label: "PT57",
        zone: "UTC",
        cron: "0 0 * * *",
        call: NextAfter("1970-01-01T00:00:00.000Z"),
        result: At("1970-01-02T00:00:00.000Z"),
    },
    // the first moment of the range is a fire time
    Point {
        label: "PT58",
        zone: "UTC",
        cron: "0 0 * * *",
        call: LastAtOrBefore("1970-01-01T00:00:00.000Z"),
        result: At("1970-01-01T00:00:00.000Z"),
    },
    // no fire time before it
    Point {
        label: "PT59",
        zone: "UTC",
        cron: "0 0 * * *",
        call: LastInterval("1970-01-01T00:00:00.000Z"),
        result: Nothing,
    },
    Point {
        label: "PT60",
        zone: "UTC",
        cron: "0 0 * * *",
        call: LastInterval("1970-01-02T00:00:00.000Z"),
        result: FromTo("1970-01-01T00:00:00.000Z", "1970-01-02T00:00:00.000Z"),
    },
    Point {
        label: "PT61",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastAtOrBefore("1970-01-01T02:59:59.999Z"),
        result: Nothing,
    },
    Point {
        label: "PT62",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastAtOrBefore("1970-01-01T03:00:00.000Z"),
        result: At("1970-01-01T03:00:00.000Z"),
    },
    // one fire time only
    Point {
        label: "PT63",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastInterval("1970-01-01T12:00:00.000Z"),
        result: Nothing,
    },
    Point {
        label: "PT64",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastInterval("1970-01-02T03:00:00.000Z"),
        result: FromTo("1970-01-01T03:00:00.000Z", "1970-01-02T03:00:00.000Z"),
    },
    // 02:00 of 1 January 1970 in Kolkata is 20:30 UTC of the day before, which is before the range
    Point {
        label: "PT65",
        zone: "Asia/Kolkata",
        cron: "0 2 * * *",
        call: LastAtOrBefore("1970-01-01T12:00:00.000Z"),
        result: Nothing,
    },
    Point {
        label: "PT66",
        zone: "Asia/Kolkata",
        cron: "0 2 * * *",
        call: NextAfter("1970-01-01T00:00:00.000Z"),
        result: At("1970-01-01T20:30:00.000Z"),
    },
    // `Timetable::end()` is a fire time
    Point {
        label: "PT67",
        zone: "UTC",
        cron: "0 0 1 1 *",
        call: NextAfter("3999-12-31T23:59:59.999Z"),
        result: At("4000-01-01T00:00:00.000Z"),
    },
    Point {
        label: "PT68",
        zone: "UTC",
        cron: "0 0 1 1 *",
        call: NextAfter("4000-01-01T00:00:00.000Z"),
        result: Nothing,
    },
    // `Timestamp::MAX`
    Point {
        label: "PT69",
        zone: "UTC",
        cron: "0 0 1 1 *",
        call: NextAfter("9998-12-31T23:59:59.999Z"),
        result: Nothing,
    },
    Point {
        label: "PT70",
        zone: "UTC",
        cron: "0 0 1 1 *",
        call: LastAtOrBefore("9998-12-31T23:59:59.999Z"),
        result: At("4000-01-01T00:00:00.000Z"),
    },
    Point {
        label: "PT71",
        zone: "UTC",
        cron: "0 0 1 1 *",
        call: LastAtOrBefore("4000-01-01T00:00:00.000Z"),
        result: At("4000-01-01T00:00:00.000Z"),
    },
    Point {
        label: "PT72",
        zone: "UTC",
        cron: "0 0 1 1 *",
        call: LastInterval("9998-12-31T23:59:59.999Z"),
        result: FromTo("3999-01-01T00:00:00.000Z", "4000-01-01T00:00:00.000Z"),
    },
    // 03:00 of 4000-01-01 is after the end
    Point {
        label: "PT73",
        zone: "UTC",
        cron: "0 3 * * *",
        call: NextAfter("3999-12-31T03:00:00.000Z"),
        result: Nothing,
    },
    Point {
        label: "PT74",
        zone: "UTC",
        cron: "0 3 * * *",
        call: LastAtOrBefore("9998-12-31T23:59:59.999Z"),
        result: At("3999-12-31T03:00:00.000Z"),
    },
    // 29 February 4000 is after the end
    Point {
        label: "PT75",
        zone: "UTC",
        cron: "0 0 29 2 *",
        call: NextAfter("3996-02-29T00:00:00.000Z"),
        result: Nothing,
    },
];

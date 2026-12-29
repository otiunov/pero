//! The specification, section 6.2, “Texts that are refused”: the table, row for row and in its
//! order. A text is written as the Rust string literal of the table, the variant with the
//! fields of the table, and the `Display` text as it is printed there. The last eleven rows
//! show the order of E1.

use pero_workflow::CronField::{self, DayOfMonth, DayOfWeek, Hour, Minute, Month};

use self::Fault::{Backwards, Entry, FieldCount, NoDate, OutOfRange, Step};

/// The second column: the variant of `CronError` and its fields besides `cron`, which is the
/// text of the row.
pub enum Fault {
    FieldCount {
        found: usize,
    },
    Entry {
        field: CronField,
        entry: &'static str,
    },
    OutOfRange {
        field: CronField,
        value: &'static str,
    },
    Backwards {
        field: CronField,
        entry: &'static str,
    },
    Step {
        field: CronField,
        entry: &'static str,
    },
    NoDate,
}

/// One row of the table.
pub struct Refused {
    pub text: &'static str,
    pub fault: Fault,
    pub display: &'static str,
}

/// The 82 rows. Not formatted, so that the second column stays on one line, as the table
/// writes it.
#[rustfmt::skip]
pub const REFUSED: &[Refused] = &[
    Refused {
        text: "",
        fault: FieldCount { found: 0 },
        display: r#"the cron expression "" must have 5 fields (minute, hour, day of month, month, day of week) and has 0"#,
    },
    Refused {
        text: "   ",
        fault: FieldCount { found: 0 },
        display: r#"the cron expression "   " must have 5 fields (minute, hour, day of month, month, day of week) and has 0"#,
    },
    Refused {
        text: "0 3 * *",
        fault: FieldCount { found: 4 },
        display: r#"the cron expression "0 3 * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 4"#,
    },
    Refused {
        text: "0 0 3 * * *",
        fault: FieldCount { found: 6 },
        display: r#"the cron expression "0 0 3 * * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 6"#,
    },
    Refused {
        text: "0 0 3 * * * 2027",
        fault: FieldCount { found: 7 },
        display: r#"the cron expression "0 0 3 * * * 2027" must have 5 fields (minute, hour, day of month, month, day of week) and has 7"#,
    },
    Refused {
        text: "@daily",
        fault: FieldCount { found: 1 },
        display: r#"the cron expression "@daily" must have 5 fields (minute, hour, day of month, month, day of week) and has 1"#,
    },
    Refused {
        text: "@hourly",
        fault: FieldCount { found: 1 },
        display: r#"the cron expression "@hourly" must have 5 fields (minute, hour, day of month, month, day of week) and has 1"#,
    },
    Refused {
        text: "@reboot",
        fault: FieldCount { found: 1 },
        display: r#"the cron expression "@reboot" must have 5 fields (minute, hour, day of month, month, day of week) and has 1"#,
    },
    Refused {
        text: "TZ=UTC 0 3 * * *",
        fault: FieldCount { found: 6 },
        display: r#"the cron expression "TZ=UTC 0 3 * * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 6"#,
    },
    Refused {
        text: "0\u{a0}3 * * *",
        fault: FieldCount { found: 4 },
        display: r#"the cron expression "0\u{a0}3 * * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 4"#,
    },
    Refused {
        text: "0 3 * * MON",
        fault: Entry { field: DayOfWeek, entry: "MON" },
        display: r#"the cron expression "0 3 * * MON" has "MON" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 * * mon-fri",
        fault: Entry { field: DayOfWeek, entry: "mon-fri" },
        display: r#"the cron expression "0 3 * * mon-fri" has "mon-fri" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 * JAN *",
        fault: Entry { field: Month, entry: "JAN" },
        display: r#"the cron expression "0 3 * JAN *" has "JAN" in the month field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 ? * *",
        fault: Entry { field: DayOfMonth, entry: "?" },
        display: r#"the cron expression "0 3 ? * *" has "?" in the day of month field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 * * ?",
        fault: Entry { field: DayOfWeek, entry: "?" },
        display: r#"the cron expression "0 3 * * ?" has "?" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 L * *",
        fault: Entry { field: DayOfMonth, entry: "L" },
        display: r#"the cron expression "0 3 L * *" has "L" in the day of month field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 15W * *",
        fault: Entry { field: DayOfMonth, entry: "15W" },
        display: r#"the cron expression "0 3 15W * *" has "15W" in the day of month field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 * * 1#2",
        fault: Entry { field: DayOfWeek, entry: "1#2" },
        display: r#"the cron expression "0 3 * * 1#2" has "1#2" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 * * 5L",
        fault: Entry { field: DayOfWeek, entry: "5L" },
        display: r#"the cron expression "0 3 * * 5L" has "5L" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 1 * +1",
        fault: Entry { field: DayOfWeek, entry: "+1" },
        display: r#"the cron expression "0 3 1 * +1" has "+1" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "H * * * *",
        fault: Entry { field: Minute, entry: "H" },
        display: r#"the cron expression "H * * * *" has "H" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "*,5 * * * *",
        fault: Entry { field: Minute, entry: "*" },
        display: r#"the cron expression "*,5 * * * *" has "*" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "5,* * * * *",
        fault: Entry { field: Minute, entry: "*" },
        display: r#"the cron expression "5,* * * * *" has "*" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "*/15,7 * * * *",
        fault: Entry { field: Minute, entry: "*/15" },
        display: r#"the cron expression "*/15,7 * * * *" has "*/15" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "5/10 * * * *",
        fault: Entry { field: Minute, entry: "5/10" },
        display: r#"the cron expression "5/10 * * * *" has "5/10" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "/10 * * * *",
        fault: Entry { field: Minute, entry: "/10" },
        display: r#"the cron expression "/10 * * * *" has "/10" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "*/ * * * *",
        fault: Entry { field: Minute, entry: "*/" },
        display: r#"the cron expression "*/ * * * *" has "*/" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "1-5/ * * * *",
        fault: Entry { field: Minute, entry: "1-5/" },
        display: r#"the cron expression "1-5/ * * * *" has "1-5/" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "*/x * * * *",
        fault: Entry { field: Minute, entry: "*/x" },
        display: r#"the cron expression "*/x * * * *" has "*/x" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "*/5/2 * * * *",
        fault: Entry { field: Minute, entry: "*/5/2" },
        display: r#"the cron expression "*/5/2 * * * *" has "*/5/2" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "** * * * *",
        fault: Entry { field: Minute, entry: "**" },
        display: r#"the cron expression "** * * * *" has "**" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "-1 * * * *",
        fault: Entry { field: Minute, entry: "-1" },
        display: r#"the cron expression "-1 * * * *" has "-1" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "1- * * * *",
        fault: Entry { field: Minute, entry: "1-" },
        display: r#"the cron expression "1- * * * *" has "1-" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "1-2-3 * * * *",
        fault: Entry { field: Minute, entry: "1-2-3" },
        display: r#"the cron expression "1-2-3 * * * *" has "1-2-3" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "1,,2 * * * *",
        fault: Entry { field: Minute, entry: "" },
        display: r#"the cron expression "1,,2 * * * *" has "" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "1, * * * *",
        fault: Entry { field: Minute, entry: "" },
        display: r#"the cron expression "1, * * * *" has "" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: ",1 * * * *",
        fault: Entry { field: Minute, entry: "" },
        display: r#"the cron expression ",1 * * * *" has "" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "+5 * * * *",
        fault: Entry { field: Minute, entry: "+5" },
        display: r#"the cron expression "+5 * * * *" has "+5" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0x10 * * * *",
        fault: Entry { field: Minute, entry: "0x10" },
        display: r#"the cron expression "0x10 * * * *" has "0x10" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "1.5 * * * *",
        fault: Entry { field: Minute, entry: "1.5" },
        display: r#"the cron expression "1.5 * * * *" has "1.5" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "٣ * * * *",
        fault: Entry { field: Minute, entry: "٣" },
        display: r#"the cron expression "٣ * * * *" has "٣" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 * * *\n",
        fault: Entry { field: DayOfWeek, entry: "*\n" },
        display: r#"the cron expression "0 3 * * *\n" has "*\n" in the day of week field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "0 3 * * 7",
        fault: OutOfRange { field: DayOfWeek, value: "7" },
        display: r#"the cron expression "0 3 * * 7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)"#,
    },
    Refused {
        text: "0 3 * * 1-7",
        fault: OutOfRange { field: DayOfWeek, value: "7" },
        display: r#"the cron expression "0 3 * * 1-7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)"#,
    },
    Refused {
        text: "0 3 * * 0,7",
        fault: OutOfRange { field: DayOfWeek, value: "7" },
        display: r#"the cron expression "0 3 * * 0,7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)"#,
    },
    Refused {
        text: "60 * * * *",
        fault: OutOfRange { field: Minute, value: "60" },
        display: r#"the cron expression "60 * * * *" has "60" in the minute field, which takes 0 to 59"#,
    },
    Refused {
        text: "0 24 * * *",
        fault: OutOfRange { field: Hour, value: "24" },
        display: r#"the cron expression "0 24 * * *" has "24" in the hour field, which takes 0 to 23"#,
    },
    Refused {
        text: "0 0 0 * *",
        fault: OutOfRange { field: DayOfMonth, value: "0" },
        display: r#"the cron expression "0 0 0 * *" has "0" in the day of month field, which takes 1 to 31"#,
    },
    Refused {
        text: "0 0 32 * *",
        fault: OutOfRange { field: DayOfMonth, value: "32" },
        display: r#"the cron expression "0 0 32 * *" has "32" in the day of month field, which takes 1 to 31"#,
    },
    Refused {
        text: "0 0 1 0 *",
        fault: OutOfRange { field: Month, value: "0" },
        display: r#"the cron expression "0 0 1 0 *" has "0" in the month field, which takes 1 to 12"#,
    },
    Refused {
        text: "0 0 1 13 *",
        fault: OutOfRange { field: Month, value: "13" },
        display: r#"the cron expression "0 0 1 13 *" has "13" in the month field, which takes 1 to 12"#,
    },
    Refused {
        text: "0 0 1 1 8",
        fault: OutOfRange { field: DayOfWeek, value: "8" },
        display: r#"the cron expression "0 0 1 1 8" has "8" in the day of week field, which takes 0 to 6 (0 is Sunday)"#,
    },
    Refused {
        text: "99999999999999999999999 * * * *",
        fault: OutOfRange { field: Minute, value: "99999999999999999999999" },
        display: r#"the cron expression "99999999999999999999999 * * * *" has "99999999999999999999999" in the minute field, which takes 0 to 59"#,
    },
    Refused {
        text: "30-10 * * * *",
        fault: Backwards { field: Minute, entry: "30-10" },
        display: r#"the cron expression "30-10 * * * *" has the range "30-10" in the minute field, which ends before it starts"#,
    },
    Refused {
        text: "0 22-2 * * *",
        fault: Backwards { field: Hour, entry: "22-2" },
        display: r#"the cron expression "0 22-2 * * *" has the range "22-2" in the hour field, which ends before it starts"#,
    },
    Refused {
        text: "0 0 * * 5-1",
        fault: Backwards { field: DayOfWeek, entry: "5-1" },
        display: r#"the cron expression "0 0 * * 5-1" has the range "5-1" in the day of week field, which ends before it starts"#,
    },
    Refused {
        text: "*/0 * * * *",
        fault: Step { field: Minute, entry: "*/0" },
        display: r#"the cron expression "*/0 * * * *" has "*/0" in the minute field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "*/60 * * * *",
        fault: Step { field: Minute, entry: "*/60" },
        display: r#"the cron expression "*/60 * * * *" has "*/60" in the minute field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "*/90 * * * *",
        fault: Step { field: Minute, entry: "*/90" },
        display: r#"the cron expression "*/90 * * * *" has "*/90" in the minute field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "0-10/11 * * * *",
        fault: Step { field: Minute, entry: "0-10/11" },
        display: r#"the cron expression "0-10/11 * * * *" has "0-10/11" in the minute field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "5-5/1 * * * *",
        fault: Step { field: Minute, entry: "5-5/1" },
        display: r#"the cron expression "5-5/1 * * * *" has "5-5/1" in the minute field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "0 */24 * * *",
        fault: Step { field: Hour, entry: "*/24" },
        display: r#"the cron expression "0 */24 * * *" has "*/24" in the hour field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "0 0 */31 * *",
        fault: Step { field: DayOfMonth, entry: "*/31" },
        display: r#"the cron expression "0 0 */31 * *" has "*/31" in the day of month field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "0 0 1 */12 *",
        fault: Step { field: Month, entry: "*/12" },
        display: r#"the cron expression "0 0 1 */12 *" has "*/12" in the month field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "0 0 * * */7",
        fault: Step { field: DayOfWeek, entry: "*/7" },
        display: r#"the cron expression "0 0 * * */7" has "*/7" in the day of week field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "0 0 * * 1-5/99999999999999999999999",
        fault: Step { field: DayOfWeek, entry: "1-5/99999999999999999999999" },
        display: r#"the cron expression "0 0 * * 1-5/99999999999999999999999" has "1-5/99999999999999999999999" in the day of week field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "0 0 30 2 *",
        fault: NoDate,
        display: r#"the cron expression "0 0 30 2 *" names no date that exists, so it would never run"#,
    },
    Refused {
        text: "0 0 31 2 *",
        fault: NoDate,
        display: r#"the cron expression "0 0 31 2 *" names no date that exists, so it would never run"#,
    },
    Refused {
        text: "0 0 30-31 2 *",
        fault: NoDate,
        display: r#"the cron expression "0 0 30-31 2 *" names no date that exists, so it would never run"#,
    },
    Refused {
        text: "0 0 31 4,6,9,11 *",
        fault: NoDate,
        display: r#"the cron expression "0 0 31 4,6,9,11 *" names no date that exists, so it would never run"#,
    },
    Refused {
        text: "0 0 31 2,4 *",
        fault: NoDate,
        display: r#"the cron expression "0 0 31 2,4 *" names no date that exists, so it would never run"#,
    },
    Refused {
        text: "60 24 * *",
        fault: FieldCount { found: 4 },
        display: r#"the cron expression "60 24 * *" must have 5 fields (minute, hour, day of month, month, day of week) and has 4"#,
    },
    Refused {
        text: "60 24 * * *",
        fault: OutOfRange { field: Minute, value: "60" },
        display: r#"the cron expression "60 24 * * *" has "60" in the minute field, which takes 0 to 59"#,
    },
    Refused {
        text: "0 x 60 * *",
        fault: Entry { field: Hour, entry: "x" },
        display: r#"the cron expression "0 x 60 * *" has "x" in the hour field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "5-1/0 * * * *",
        fault: Backwards { field: Minute, entry: "5-1/0" },
        display: r#"the cron expression "5-1/0 * * * *" has the range "5-1/0" in the minute field, which ends before it starts"#,
    },
    Refused {
        text: "70-80 * * * *",
        fault: OutOfRange { field: Minute, value: "70" },
        display: r#"the cron expression "70-80 * * * *" has "70" in the minute field, which takes 0 to 59"#,
    },
    Refused {
        text: "80-70 * * * *",
        fault: OutOfRange { field: Minute, value: "80" },
        display: r#"the cron expression "80-70 * * * *" has "80" in the minute field, which takes 0 to 59"#,
    },
    Refused {
        text: "1-70/0 * * * *",
        fault: OutOfRange { field: Minute, value: "70" },
        display: r#"the cron expression "1-70/0 * * * *" has "70" in the minute field, which takes 0 to 59"#,
    },
    Refused {
        text: "0 0 30 2 7",
        fault: OutOfRange { field: DayOfWeek, value: "7" },
        display: r#"the cron expression "0 0 30 2 7" has "7" in the day of week field, which takes 0 to 6 (0 is Sunday)"#,
    },
    Refused {
        text: "*/0 0 30 2 *",
        fault: Step { field: Minute, entry: "*/0" },
        display: r#"the cron expression "*/0 0 30 2 *" has "*/0" in the minute field, whose step is 0 or larger than the distance between the ends of its range"#,
    },
    Refused {
        text: "a,60 * * * *",
        fault: Entry { field: Minute, entry: "a" },
        display: r#"the cron expression "a,60 * * * *" has "a" in the minute field, which is not a number, a range such as 1-5 or a stepped range such as 0-30/10; only a whole field may be * or a step such as */15"#,
    },
    Refused {
        text: "60,a * * * *",
        fault: OutOfRange { field: Minute, value: "60" },
        display: r#"the cron expression "60,a * * * *" has "60" in the minute field, which takes 0 to 59"#,
    },
];

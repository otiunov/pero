//! The table of the reloads of `test-cases.md`, rows 1 to 57, and the one runner that reads it.
//!
//! A row is written here as the table writes it: its start, what the space `team` lacks, its
//! folder, the expected entries in the order of the answer, and the state afterwards. The rows
//! 1 to 51 are the 46 kind B cases with a start and files of their own that the task owes
//! (016, cases 174 to 201, 203 and 204; 023, cases 205 to 220); the column “Owed” names the
//! case. The rows 52 to 57 are cases of this task alone.
//!
//! `run` runs one row by the six steps of the test cases, with its folders built forward or
//! backward. `rows.rs` runs each row forward, as one test; `more.rs` runs each backward and
//! adds the three more actions of the cases 58 to 60.

use pero_api::stub::Seed;
use pero_contracts::api::{ReloadOutcome, ReloadedFile};

use crate::expect::{
    Expected, Word, accepted, also, assert_files, assert_words, fs_at, fu_at, gone, kept, l1,
    layer_2, moved, new, rejected, removed,
};
use crate::seeds::{
    Cell, Lacks, Order, Plan, Records, eu_on, none, s1, s2, s3, s5, s6, s7, s9, team_on,
    with_records,
};
use crate::support::{Answer, BOB, Started, assert_no_files, space, space_of, start};
use crate::values::{E1, N2, N3, N4, R1, R2, X};

// ---------------------------------------------------------------------------------------
// A row
// ---------------------------------------------------------------------------------------

/// A start of the table, as the kind B cases define them.
#[derive(Debug, Clone, Copy)]
pub enum Start {
    None,
    S1,
    S2,
    S3,
    S5,
    S6,
    S7,
    S9,
}

impl Start {
    fn records(self) -> Records {
        match self {
            Start::None => none(),
            Start::S1 => s1(),
            Start::S2 => s2(),
            Start::S3 => s3(),
            Start::S5 => s5(),
            Start::S6 => s6(),
            Start::S7 => s7(),
            Start::S9 => s9(),
        }
    }
}

/// Where a space of a row starts: at a start, or “after row n”.
#[derive(Debug, Clone, Copy)]
pub enum Begin {
    At(Start),
    After(usize),
}

/// The word of the findings of a `rejected` entry.
#[derive(Debug, Clone)]
pub enum Finds {
    L1,
    F,
    FU,
    FS,
    Also(Vec<&'static str>),
}

/// An expected entry as the table writes it.
#[derive(Debug, Clone)]
pub enum Entry {
    Accepted(&'static str, &'static str, u32),
    Removed(&'static str, &'static str, u32),
    Rejected(&'static str, Option<&'static str>, Option<u32>, Finds),
}

/// The column “State afterwards”, for one space.
#[derive(Debug, Clone)]
pub enum State {
    Unchanged,
    Words(Vec<Word>),
}

/// One space of a row.
#[derive(Debug, Clone)]
pub struct Side {
    pub space: &'static str,
    pub begin: Begin,
    pub plan: Plan,
    pub state: State,
}

/// One row of the table.
#[derive(Debug, Clone)]
pub struct Row {
    pub number: usize,
    /// The kind B case that the row is, and `–` for a case of this task alone.
    pub owed: &'static str,
    pub lacks: Lacks,
    pub team: Side,
    /// The space `team-eu` of a row that names two spaces.
    pub eu: Option<Side>,
    pub entries: Vec<Entry>,
}

impl Row {
    /// The spaces of the row.
    pub fn sides(&self) -> Vec<&Side> {
        std::iter::once(&self.team).chain(&self.eu).collect()
    }

    /// The row in a failure message.
    pub fn label(&self) -> String {
        match self.owed {
            "–" => format!("row {}", self.number),
            owed => format!("row {} (kind B case {owed})", self.number),
        }
    }

    /// `ROW` of the row, with its folders built in this order.
    fn seed(&self, order: Order) -> Seed {
        let mut seed = team_on(Seed::new(), self.lacks);
        if self.eu.is_some() {
            seed = eu_on(seed);
        }
        for side in self.sides() {
            let Begin::At(start) = side.begin else {
                panic!(
                    "{} starts after another row and has no seed of its own",
                    self.label()
                );
            };
            seed = with_records(seed, &start.records())
                .folder(&space(side.space), side.plan.build(order));
        }
        seed
    }

    /// Step 3: `reload(user, team)`, and in a row that names two spaces `reload(user)`.
    pub fn reload(&self, started: &Started, uid: u32) -> Answer {
        match self.eu {
            Some(_) => started.reload(uid, None),
            None => started.reload(uid, Some("team")),
        }
    }

    /// The side whose folder holds this path.
    fn side_of(&self, file: &str) -> &Side {
        match (&self.eu, space_of(file)) {
            (Some(eu), "team-eu") => eu,
            _ => &self.team,
        }
    }

    /// The text that the folder of the row has at the path of an entry.
    fn text_at(&self, file: &'static str) -> &'static str {
        match self.side_of(file).plan.text_at(file) {
            Some(text) => text,
            None => panic!("{}: its folder has no file at {file}", self.label()),
        }
    }

    /// An entry of the row with the word of its findings worked out: `F` asks the stub for
    /// its report now, so this is called right before the reload (step 2).
    fn expected(&self, what: &str, entry: &Entry, started: &Started) -> Expected {
        match entry {
            Entry::Accepted(file, name, version) => accepted(file, name, *version),
            Entry::Removed(file, name, version) => removed(file, name, *version),
            Entry::Rejected(file, name, version, finds) => {
                let want = match finds {
                    Finds::L1 => l1(self.text_at(file).as_bytes()),
                    Finds::F => {
                        let Some(lacked) = self.lacks.name() else {
                            panic!("{what}: an entry with F, and the space lacks nothing");
                        };
                        layer_2(what, started, file, self.text_at(file), lacked)
                    }
                    Finds::FU => fu_at(file),
                    Finds::FS => fs_at(file),
                    Finds::Also(files) => also(files),
                };
                rejected(file, *name, *version, want)
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// The runner
// ---------------------------------------------------------------------------------------

/// A row that was run: the stub after its reload, and the entries of the answer.
pub struct Ran {
    pub row: Row,
    pub started: Started,
    pub files: Vec<ReloadedFile>,
}

/// The row with this number.
pub fn row_of(rows: &[Row], number: usize) -> &Row {
    let row = &rows[number - 1];
    assert_eq!(
        row.number, number,
        "the table is not in the order of its rows"
    );
    row
}

/// Runs one row by the six steps of the test cases, with its folders built in this order, and
/// makes every check of the row.
pub fn run(number: usize, order: Order) -> Ran {
    let rows = rows();
    let row = row_of(&rows, number);
    let what = format!("{}, its folders built {order:?}", row.label());

    // 1. `start(ROW)` of the row. A row that starts after row n runs the steps 1 and 3 of row
    //    n first, without the checks of that row, and then puts its own folder in place.
    let started = match row.team.begin {
        Begin::At(_) => start(row.seed(order)),
        Begin::After(earlier) => {
            let earlier = row_of(&rows, earlier);
            assert_eq!(
                earlier.lacks, row.lacks,
                "{what}: the column “Lacks” is that of the row it starts after"
            );
            assert!(row.eu.is_none() && earlier.eu.is_none(), "{what}");
            let started = start(earlier.seed(order));
            earlier.reload(&started, BOB);
            started.set_folder("team", row.team.plan.build(order));
            started
        }
    };

    // 2. The snapshot, and for every expected entry with `F` the report of `check`.
    let before = started.snapshot();
    let expected: Vec<Expected> = row
        .entries
        .iter()
        .map(|entry| row.expected(&what, entry, &started))
        .collect();

    // 3. The reload, by `bob`. The clock stands at `T1`.
    let answer = row.reload(&started, BOB);

    // 4. The entries.
    let files = if expected.is_empty() {
        assert_no_files(&what, &answer);
        Vec::new()
    } else {
        assert_files(&what, &answer, &expected)
    };

    // 5. The state afterwards, for each space of the row.
    let sides = row.sides();
    if sides
        .iter()
        .all(|side| matches!(side.state, State::Unchanged))
    {
        started.assert_state(&what, &before);
    } else {
        for side in &sides {
            match &side.state {
                State::Words(words) => assert_words(&what, &started, &before, side.space, words),
                // One space of a row whose other space changed (rows 29 and 51): the whole
                // snapshot cannot equal the one before, so the space is read as F4 says.
                // Every workflow of its start is kept, and it has no other.
                State::Unchanged => {
                    let Begin::At(start) = side.begin else {
                        panic!("{what}: a row of two spaces starts at a start");
                    };
                    let words: Vec<Word> = start
                        .records()
                        .iter()
                        .map(|(record, _)| kept(record.workflow.as_str()))
                        .collect();
                    assert_words(&what, &started, &before, side.space, &words);
                }
            }
        }
    }

    // 6. A reload changes no folder (RL15).
    for side in &sides {
        assert_eq!(
            started.folder(side.space),
            Some(side.plan.build(order)),
            "{what}: the folder of {} after the reload",
            side.space
        );
    }

    Ran {
        row: row.clone(),
        started,
        files,
    }
}

// ---------------------------------------------------------------------------------------
// The table
// ---------------------------------------------------------------------------------------

use Finds::{F, FS, FU, L1};
use Lacks::{Bucket, Key, Nothing};
use Start::{S1, S2, S3, S5, S6, S7, S9};

/// `path = TEXT`.
fn t(text: &'static str) -> Cell {
    Cell::Text(text)
}

/// `path = U`.
const U: Cell = Cell::U;

/// The folder of `team`, at `S`, with these paths; none is “no file”.
fn folder(items: &[(&'static str, Cell)]) -> Plan {
    Plan {
        folder: "S",
        items: items.to_vec(),
        cannot_be_read: false,
    }
}

/// The folder of `team-eu`, at `EU`, with these paths.
fn eu_folder(items: &[(&'static str, Cell)]) -> Plan {
    Plan {
        folder: "EU",
        items: items.to_vec(),
        cannot_be_read: false,
    }
}

/// “cannot be read: `FS`”, for the folder of `team`.
fn unread() -> Plan {
    Plan {
        folder: "S",
        items: Vec::new(),
        cannot_be_read: true,
    }
}

fn acc(file: &'static str, name: &'static str, version: u32) -> Entry {
    Entry::Accepted(file, name, version)
}

fn rem(file: &'static str, name: &'static str, version: u32) -> Entry {
    Entry::Removed(file, name, version)
}

/// `rejected(file, workflow, version; findings)`.
fn rej(file: &'static str, name: &'static str, version: u32, finds: Finds) -> Entry {
    Entry::Rejected(file, Some(name), Some(version), finds)
}

/// `rejected(file, workflow, –; findings)`.
fn rej_new(file: &'static str, name: &'static str, finds: Finds) -> Entry {
    Entry::Rejected(file, Some(name), None, finds)
}

/// `rejected(file, –, –; findings)`.
fn rej_bare(file: &'static str, finds: Finds) -> Entry {
    Entry::Rejected(file, None, None, finds)
}

fn alsos(files: &[&'static str]) -> Finds {
    Finds::Also(files.to_vec())
}

const UNCHANGED: State = State::Unchanged;

fn words(list: &[Word]) -> State {
    State::Words(list.to_vec())
}

/// A row of one space.
fn row(
    number: usize,
    owed: &'static str,
    begin: Begin,
    lacks: Lacks,
    plan: Plan,
    entries: Vec<Entry>,
    state: State,
) -> Row {
    Row {
        number,
        owed,
        lacks,
        team: Side {
            space: "team",
            begin,
            plan,
            state,
        },
        eu: None,
        entries,
    }
}

/// A row that names two spaces, which lacks nothing: each space with its start, its folder
/// and its state.
fn two(
    number: usize,
    owed: &'static str,
    team: (Start, Plan, State),
    eu: (Start, Plan, State),
    entries: Vec<Entry>,
) -> Row {
    let side = |space, (start, plan, state): (Start, Plan, State)| Side {
        space,
        begin: Begin::At(start),
        plan,
        state,
    };
    Row {
        number,
        owed,
        lacks: Nothing,
        team: side("team", team),
        eu: Some(side("team-eu", eu)),
        entries,
    }
}

fn at(start: Start) -> Begin {
    Begin::At(start)
}

fn after(number: usize) -> Begin {
    Begin::After(number)
}

const NIGHTLY: &str = "P/pero/nightly.yaml";
const EU_NIGHTLY: &str = "EU/main/pero/nightly.yaml";

/// The rows 1 to 57, in their order.
#[rustfmt::skip]
pub fn rows() -> Vec<Row> {
    vec![
        row(1, "174", at(S1), Nothing,
            folder(&[(NIGHTLY, t(N2))]),
            vec![],
            UNCHANGED),
        row(2, "175", at(S1), Nothing,
            folder(&[(NIGHTLY, t(N3))]),
            vec![acc(NIGHTLY, "nightly", 3)],
            words(&[new("nightly", 3, N3, NIGHTLY)])),
        row(3, "176", at(S1), Bucket,
            folder(&[(NIGHTLY, t(N3))]),
            vec![rej(NIGHTLY, "nightly", 2, F)],
            UNCHANGED),
        row(4, "177", at(S1), Nothing,
            folder(&[(NIGHTLY, t(X)), ("Q/pero/invoices.yaml", t(X))]),
            vec![rej_bare("Q/pero/invoices.yaml", L1), rej(NIGHTLY, "nightly", 2, L1)],
            UNCHANGED),
        row(5, "178", at(S1), Nothing,
            folder(&[]),
            vec![rem(NIGHTLY, "nightly", 2)],
            words(&[gone("nightly")])),
        row(6, "179", at(S1), Nothing,
            folder(&[(NIGHTLY, t(N3)), ("P/pero/nightly-copy.yaml", t(N4))]),
            vec![
                rej("P/pero/nightly-copy.yaml", "nightly", 2, alsos(&[NIGHTLY])),
                rej(NIGHTLY, "nightly", 2, alsos(&["P/pero/nightly-copy.yaml"])),
            ],
            UNCHANGED),
        row(7, "180", at(S1), Nothing,
            folder(&[(NIGHTLY, t(N2)), ("Q/pero/nightly.yaml", t(N2))]),
            vec![
                rej("Q/pero/nightly.yaml", "nightly", 2, alsos(&[NIGHTLY])),
                rej(NIGHTLY, "nightly", 2, alsos(&["Q/pero/nightly.yaml"])),
            ],
            UNCHANGED),
        row(8, "181", at(S1), Key,
            folder(&[
                (NIGHTLY, t(N2)),
                ("P/pero/a.yaml", t(R1)),
                ("P/pero/b.yaml", t(R1)),
                ("Q/pero/a.yaml", t(R2)),
            ]),
            vec![
                rej_new("Q/pero/a.yaml", "report", alsos(&["P/pero/a.yaml", "P/pero/b.yaml"])),
                rej_new("P/pero/a.yaml", "report", alsos(&["Q/pero/a.yaml", "P/pero/b.yaml"])),
                rej_new("P/pero/b.yaml", "report", alsos(&["Q/pero/a.yaml", "P/pero/a.yaml"])),
            ],
            UNCHANGED),
        row(9, "182", at(S1), Nothing,
            folder(&[(NIGHTLY, t(N3)), ("P/pero/nightly-copy.yaml", t(X))]),
            vec![rej_bare("P/pero/nightly-copy.yaml", L1), acc(NIGHTLY, "nightly", 3)],
            words(&[new("nightly", 3, N3, NIGHTLY)])),
        row(10, "183", at(S1), Nothing,
            folder(&[("P/pero/night.yaml", t(N2))]),
            vec![],
            words(&[moved("nightly", "P/pero/night.yaml")])),
        row(11, "184", at(S1), Nothing,
            folder(&[("Q/pero/nightly.yaml", t(N2))]),
            vec![],
            words(&[moved("nightly", "Q/pero/nightly.yaml")])),
        row(12, "185", at(S1), Bucket,
            folder(&[("Q/pero/nightly.yaml", t(N2))]),
            vec![rej("Q/pero/nightly.yaml", "nightly", 2, F)],
            UNCHANGED),
        row(13, "186", at(S1), Nothing,
            folder(&[("Q/pero/night.yaml", t(N3))]),
            vec![acc("Q/pero/night.yaml", "nightly", 3)],
            words(&[new("nightly", 3, N3, "Q/pero/night.yaml")])),
        row(14, "187", at(S1), Bucket,
            folder(&[("P/pero/night.yaml", t(N3))]),
            vec![rej("P/pero/night.yaml", "nightly", 2, F)],
            UNCHANGED),
        row(15, "188", at(S1), Nothing,
            folder(&[("P/pero/night.yaml", t(X))]),
            vec![rej_bare("P/pero/night.yaml", L1), rem(NIGHTLY, "nightly", 2)],
            words(&[gone("nightly")])),
        row(16, "189", at(S1), Nothing,
            folder(&[("P/pero/a.yaml", t(N3)), ("Q/pero/b.yaml", t(N2))]),
            vec![
                rej("Q/pero/b.yaml", "nightly", 2, alsos(&["P/pero/a.yaml"])),
                rej("P/pero/a.yaml", "nightly", 2, alsos(&["Q/pero/b.yaml"])),
            ],
            UNCHANGED),
        row(17, "190", at(S1), Nothing,
            folder(&[(NIGHTLY, t(R1))]),
            vec![acc(NIGHTLY, "report", 1), rem(NIGHTLY, "nightly", 2)],
            words(&[gone("nightly"), new("report", 1, R1, NIGHTLY)])),
        row(18, "191", at(S1), Key,
            folder(&[(NIGHTLY, t(R1))]),
            vec![rej_new(NIGHTLY, "report", F)],
            UNCHANGED),
        row(19, "192", at(S1), Nothing,
            folder(&[(NIGHTLY, t(X)), ("Q/pero/nightly.yaml", t(N3))]),
            vec![acc("Q/pero/nightly.yaml", "nightly", 3), rej_bare(NIGHTLY, L1)],
            words(&[new("nightly", 3, N3, "Q/pero/nightly.yaml")])),
        row(20, "193", at(S2), Nothing,
            folder(&[(NIGHTLY, t(R2)), ("P/pero/report.yaml", t(R1))]),
            vec![
                rej(NIGHTLY, "report", 5, alsos(&["P/pero/report.yaml"])),
                rej("P/pero/report.yaml", "report", 5, alsos(&[NIGHTLY])),
            ],
            UNCHANGED),
        row(21, "194", at(S2), Nothing,
            folder(&[(NIGHTLY, t(R1)), ("P/pero/report.yaml", t(N2))]),
            vec![],
            words(&[moved("nightly", "P/pero/report.yaml"), moved("report", NIGHTLY)])),
        row(22, "195", at(S2), Nothing,
            folder(&[(NIGHTLY, t(R1))]),
            vec![rem(NIGHTLY, "nightly", 2)],
            words(&[gone("nightly"), moved("report", NIGHTLY)])),
        row(23, "196", at(S1), Nothing,
            folder(&[(NIGHTLY, t(E1)), ("Q/pero/a.yaml", t(N3)), ("Q/pero/b.yaml", t(N4))]),
            vec![
                rej("Q/pero/a.yaml", "nightly", 2, alsos(&["Q/pero/b.yaml"])),
                rej("Q/pero/b.yaml", "nightly", 2, alsos(&["Q/pero/a.yaml"])),
                acc(NIGHTLY, "report-eu", 1),
            ],
            words(&[kept("nightly"), new("report-eu", 1, E1, NIGHTLY)])),
        row(24, "197", at(S3), Nothing,
            folder(&[(NIGHTLY, t(X))]),
            vec![rej_bare(NIGHTLY, L1)],
            UNCHANGED),
        row(25, "198", at(S3), Nothing,
            folder(&[]),
            vec![rem(NIGHTLY, "nightly", 2), rem(NIGHTLY, "report-eu", 1)],
            words(&[gone("nightly"), gone("report-eu")])),
        row(26, "199", at(S3), Nothing,
            folder(&[(NIGHTLY, t(E1))]),
            vec![rem(NIGHTLY, "nightly", 2)],
            words(&[gone("nightly"), kept("report-eu")])),
        row(27, "200", at(S1), Nothing,
            folder(&[(NIGHTLY, t(N2)), ("Q/pero/report.yaml", t(R1))]),
            vec![acc("Q/pero/report.yaml", "report", 1)],
            words(&[kept("nightly"), new("report", 1, R1, "Q/pero/report.yaml")])),
        row(28, "201", at(S1), Key,
            folder(&[(NIGHTLY, t(N2)), ("Q/pero/report.yaml", t(R1))]),
            vec![rej_new("Q/pero/report.yaml", "report", F)],
            UNCHANGED),
        two(29, "203",
            (Start::None, folder(&[(NIGHTLY, t(N3)), ("P/pero/copy.yaml", t(N4))]), UNCHANGED),
            (Start::None, eu_folder(&[(EU_NIGHTLY, t(N2))]),
                words(&[new("nightly", 1, N2, EU_NIGHTLY)])),
            vec![
                rej_new("P/pero/copy.yaml", "nightly", alsos(&[NIGHTLY])),
                rej_new(NIGHTLY, "nightly", alsos(&["P/pero/copy.yaml"])),
                acc(EU_NIGHTLY, "nightly", 1),
            ]),
        row(30, "204 (a)", at(S2), Bucket,
            folder(&[(NIGHTLY, t(R1)), ("Q/pero/x.yaml", t(N3))]),
            vec![rej("Q/pero/x.yaml", "nightly", 2, F)],
            words(&[kept("nightly"), moved("report", NIGHTLY)])),
        row(31, "204 (b)", after(30), Bucket,
            folder(&[(NIGHTLY, t(X))]),
            vec![rej_bare(NIGHTLY, L1)],
            UNCHANGED),
        row(32, "204 (c)", after(30), Bucket,
            folder(&[(NIGHTLY, t(R1))]),
            vec![rem(NIGHTLY, "nightly", 2)],
            words(&[gone("nightly"), kept("report")])),
        row(33, "205", at(S1), Nothing,
            folder(&[(NIGHTLY, U)]),
            vec![rej(NIGHTLY, "nightly", 2, FU)],
            UNCHANGED),
        row(34, "206", at(S1), Nothing,
            folder(&[("Q/pero/nightly.yaml", t(N3)), (NIGHTLY, U)]),
            vec![acc("Q/pero/nightly.yaml", "nightly", 3), rej_bare(NIGHTLY, FU)],
            words(&[new("nightly", 3, N3, "Q/pero/nightly.yaml")])),
        row(35, "207", at(S1), Bucket,
            folder(&[("Q/pero/nightly.yaml", t(N3)), (NIGHTLY, U)]),
            vec![rej("Q/pero/nightly.yaml", "nightly", 2, F), rej(NIGHTLY, "nightly", 2, FU)],
            UNCHANGED),
        row(36, "208", at(S1), Nothing,
            folder(&[("P/pero/night.yaml", U)]),
            vec![rej_bare("P/pero/night.yaml", FU), rem(NIGHTLY, "nightly", 2)],
            words(&[gone("nightly")])),
        row(37, "209", at(S1), Nothing,
            folder(&[(NIGHTLY, t(N3)), ("P/pero/other.yaml", U)]),
            vec![acc(NIGHTLY, "nightly", 3), rej_bare("P/pero/other.yaml", FU)],
            words(&[new("nightly", 3, N3, NIGHTLY)])),
        row(38, "210", at(S3), Nothing,
            folder(&[(NIGHTLY, U)]),
            vec![rej_bare(NIGHTLY, FU)],
            UNCHANGED),
        row(39, "211", at(S1), Nothing,
            folder(&[("P/pero", U)]),
            vec![rej_bare("P/pero", FU)],
            UNCHANGED),
        row(40, "212", at(S1), Nothing,
            folder(&[(NIGHTLY, t(N2)), ("Q/pero", U)]),
            vec![rej_bare("Q/pero", FU)],
            UNCHANGED),
        row(41, "213", at(S5), Nothing,
            folder(&[("P/pero", U)]),
            vec![rem("Q/pero/report.yaml", "report", 5), rej_bare("P/pero", FU)],
            words(&[kept("nightly"), gone("report")])),
        row(42, "214", at(S6), Nothing,
            folder(&[("P", U)]),
            vec![rej_bare("P", FU), rem("P2/pero/report.yaml", "report", 5)],
            words(&[kept("nightly"), gone("report")])),
        row(43, "215", at(S1), Nothing,
            folder(&[("Q/pero/nightly.yaml", t(N3)), ("P/pero", U)]),
            vec![acc("Q/pero/nightly.yaml", "nightly", 3), rej_bare("P/pero", FU)],
            words(&[new("nightly", 3, N3, "Q/pero/nightly.yaml")])),
        row(44, "216", at(S1), Nothing,
            folder(&[("Q/pero/nightly.yaml", t(N2)), ("P/pero", U)]),
            vec![rej_bare("P/pero", FU)],
            words(&[moved("nightly", "Q/pero/nightly.yaml")])),
        row(45, "217, first", at(S2), Nothing,
            folder(&[("P/pero", U)]),
            vec![rej_bare("P/pero", FU)],
            UNCHANGED),
        row(46, "217, second", after(45), Nothing,
            folder(&[(NIGHTLY, t(N2))]),
            vec![rem("P/pero/report.yaml", "report", 5)],
            words(&[kept("nightly"), gone("report")])),
        row(47, "218, start 1", at(S2), Nothing,
            unread(),
            vec![rej_bare("S", FS)],
            UNCHANGED),
        row(48, "218, start 2", at(Start::None), Nothing,
            unread(),
            vec![rej_bare("S", FS)],
            UNCHANGED),
        row(49, "218, start 3", at(S7), Nothing,
            unread(),
            vec![rej_bare("S", FS)],
            UNCHANGED),
        row(50, "219", after(47), Nothing,
            folder(&[(NIGHTLY, t(N2))]),
            vec![rem("P/pero/report.yaml", "report", 5)],
            words(&[kept("nightly"), gone("report")])),
        two(51, "220",
            (S1, unread(), UNCHANGED),
            (Start::None, eu_folder(&[(EU_NIGHTLY, t(N2))]),
                words(&[new("nightly", 1, N2, EU_NIGHTLY)])),
            vec![rej_bare("S", FS), acc(EU_NIGHTLY, "nightly", 1)]),
        row(52, "–", after(43), Nothing,
            folder(&[(NIGHTLY, t(N2)), ("Q/pero/nightly.yaml", t(N3))]),
            vec![
                rej("Q/pero/nightly.yaml", "nightly", 3, alsos(&[NIGHTLY])),
                rej(NIGHTLY, "nightly", 3, alsos(&["Q/pero/nightly.yaml"])),
            ],
            UNCHANGED),
        two(53, "–",
            (S6, folder(&[("P", U)]), words(&[kept("nightly"), gone("report")])),
            (Start::None, eu_folder(&[(EU_NIGHTLY, t(N2))]),
                words(&[new("nightly", 1, N2, EU_NIGHTLY)])),
            vec![
                rej_bare("P", FU),
                rem("P2/pero/report.yaml", "report", 5),
                acc(EU_NIGHTLY, "nightly", 1),
            ]),
        row(54, "–", at(S1), Bucket,
            folder(&[(NIGHTLY, t(N2))]),
            vec![],
            UNCHANGED),
        row(55, "–", at(S9), Nothing,
            folder(&[(NIGHTLY, t(N2))]),
            vec![],
            words(&[moved("nightly", NIGHTLY)])),
        row(56, "–", at(S9), Bucket,
            folder(&[(NIGHTLY, t(N2))]),
            vec![rej(NIGHTLY, "nightly", 2, F)],
            UNCHANGED),
        row(57, "–", at(Start::None), Nothing,
            folder(&[("S/pero/nightly.yaml", t(N2))]),
            vec![acc("S/pero/nightly.yaml", "nightly", 1)],
            words(&[new("nightly", 1, N2, "S/pero/nightly.yaml")])),
    ]
}

/// The entries of an answer whose outcome is `rejected`, in their order.
pub fn rejected_of(files: &[ReloadedFile]) -> Vec<ReloadedFile> {
    files
        .iter()
        .filter(|file| file.outcome == ReloadOutcome::Rejected)
        .cloned()
        .collect()
}

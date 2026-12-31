//! The seeds of `test-cases.md`: the starts of the kind B cases, `ROW`, `GOOD`, `BARE`,
//! `ACCESS` and `PLAIN`, and a folder as a case writes it, which is built by its calls in
//! their order or in the opposite order.
//!
//! Every seed is built through the functions of the seed, never as a literal.

use pero_api::stub::{FolderSeed, Seed};
use pero_contracts::FormatVersion;
use pero_contracts::api::{AccessLevel, ManagedBy};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor};

use crate::support::{
    A, ALICE, BOB, CAROL, DAVE, ERIN, OLD, S, fs, fu, hash, path, rec, secret, space, t0, t1, var,
    workflow,
};
use crate::values::{E1, N2, N3, R1};

/// The records of a seed, each with its text.
pub type Records = Vec<(AcceptedWorkflow, String)>;

// ---------------------------------------------------------------------------------------
// A folder as a case writes it
// ---------------------------------------------------------------------------------------

/// The order in which the calls of a folder are made: *forward*, as the case writes them, or
/// *backward*, in the opposite order (assumption A8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Forward,
    Backward,
}

/// What a case writes after a path of a folder.
#[derive(Debug, Clone, Copy)]
pub enum Cell {
    /// `path = TEXT`: `.file(path, TEXT)`.
    Text(&'static str),
    /// `path = U`: `.unreadable(path, FU(path))`.
    U,
}

/// The folder of one space as a row of the table writes it. A path is written as in the test
/// cases (`P/pero/x.yaml`).
#[derive(Debug, Clone)]
pub struct Plan {
    /// The folder of the space: `S` or `EU`.
    pub folder: &'static str,
    /// The paths in the order of the case. None is “no file”.
    pub items: Vec<(&'static str, Cell)>,
    /// “cannot be read: `FS`”: `.cannot_be_read(FS(folder))`.
    pub cannot_be_read: bool,
}

/// One call of the builder of a folder.
enum Call {
    File(String, &'static str),
    Unreadable(String),
    CannotBeRead,
}

impl Plan {
    /// The folder, built by the calls of the case in this order.
    pub fn build(&self, order: Order) -> FolderSeed {
        let folder = path(self.folder);
        let mut calls: Vec<Call> = self
            .items
            .iter()
            .map(|&(written, cell)| match cell {
                Cell::Text(text) => Call::File(path(written), text),
                Cell::U => Call::Unreadable(path(written)),
            })
            .collect();
        if self.cannot_be_read {
            calls.push(Call::CannotBeRead);
        }
        if order == Order::Backward {
            calls.reverse();
        }
        calls
            .into_iter()
            .fold(FolderSeed::new(folder.clone()), |seed, call| match call {
                Call::File(full, text) => seed.file(full, text),
                Call::Unreadable(full) => {
                    let messages = fu(&full);
                    seed.unreadable(full, messages)
                }
                Call::CannotBeRead => seed.cannot_be_read(fs(&folder)),
            })
    }

    /// The text that the folder has at this path, written as the case writes it.
    pub fn text_at(&self, written: &str) -> Option<&'static str> {
        self.items.iter().find_map(|&(at, cell)| match cell {
            Cell::Text(text) if at == written => Some(text),
            _ => None,
        })
    }

    /// The files of the folder: each path as the case writes it, with its text.
    pub fn files(&self) -> Vec<(&'static str, &'static str)> {
        self.items
            .iter()
            .filter_map(|&(at, cell)| match cell {
                Cell::Text(text) => Some((at, text)),
                Cell::U => None,
            })
            .collect()
    }

    /// Whether the folder has an unreadable path.
    pub fn has_unreadable(&self) -> bool {
        self.items.iter().any(|(_, cell)| matches!(cell, Cell::U))
    }
}

// ---------------------------------------------------------------------------------------
// The starts of the kind B cases
// ---------------------------------------------------------------------------------------

/// The record of S1: `nightly` at version 2 with `N2`, by `alice` at `T0`, from
/// `P/pero/nightly.yaml`.
pub fn s1_record() -> AcceptedWorkflow {
    rec(
        "team",
        "nightly",
        2,
        N2,
        t0(),
        "alice",
        "P/pero/nightly.yaml",
    )
}

fn one(record: AcceptedWorkflow, text: &str) -> (AcceptedWorkflow, String) {
    (record, text.to_owned())
}

/// The record of `report` of S2, S5 and S6: version 5 with `R1`, by `alice` at `T0`, from this
/// file.
fn report_from(file: &str) -> (AcceptedWorkflow, String) {
    one(rec("team", "report", 5, R1, t0(), "alice", file), R1)
}

/// The start “none”: no workflow.
pub fn none() -> Records {
    Vec::new()
}

/// S1.
pub fn s1() -> Records {
    vec![one(s1_record(), N2)]
}

/// S2: S1, and `report` from `P/pero/report.yaml`.
pub fn s2() -> Records {
    vec![one(s1_record(), N2), report_from("P/pero/report.yaml")]
}

/// S3: S1, and `report-eu` at version 1 with `E1`, by `bob` at `T1`, from the file of
/// `nightly`: two records with one `source_file`, the state that kind B case 196 ends in.
pub fn s3() -> Records {
    vec![
        one(s1_record(), N2),
        one(
            rec(
                "team",
                "report-eu",
                1,
                E1,
                t1(),
                "bob",
                "P/pero/nightly.yaml",
            ),
            E1,
        ),
    ]
}

/// S5: S1, and `report` from `Q/pero/report.yaml`.
pub fn s5() -> Records {
    vec![one(s1_record(), N2), report_from("Q/pero/report.yaml")]
}

/// S6: S1, and `report` from `P2/pero/report.yaml`.
pub fn s6() -> Records {
    vec![one(s1_record(), N2), report_from("P2/pero/report.yaml")]
}

/// S7: `nightly` as in S1, with a file and a root outside `S`.
pub fn s7() -> Records {
    vec![one(
        rec(
            "team",
            "nightly",
            2,
            N2,
            t0(),
            "alice",
            "OLD/pero/nightly.yaml",
        ),
        N2,
    )]
}

/// S9: S1 with `source_root` set to `Some(OLD)`: the file of the record is
/// `P/pero/nightly.yaml`, and its root is another one.
pub fn s9() -> Records {
    let mut record = s1_record();
    record.source_root = Some(OLD.to_owned());
    vec![one(record, N2)]
}

// ---------------------------------------------------------------------------------------
// ROW, GOOD and BARE
// ---------------------------------------------------------------------------------------

/// What the space `team` lacks of its variable and its secret: the column “Lacks”.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lacks {
    Nothing,
    Bucket,
    Key,
}

impl Lacks {
    /// The name that the space lacks.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Lacks::Nothing => None,
            Lacks::Bucket => Some("NIGHTLY_BUCKET"),
            Lacks::Key => Some("REPORT_KEY"),
        }
    }
}

/// The three users of `ROW` as members of this space, which is managed through its folder.
fn members(seed: Seed, space_name: &str) -> Seed {
    let s = space(space_name);
    seed.space(&s, ManagedBy::Folder)
        .grant(&s, "alice", AccessLevel::Member)
        .grant(&s, "bob", AccessLevel::Member)
        .grant(&s, "carol", AccessLevel::Member)
}

/// The calls of `ROW` without its records and its folder, made on this seed: the users
/// `alice`, `bob` and `carol`, no administrator, the space `team` with the three as members,
/// and in `team` the own variable `NIGHTLY_BUCKET` and the own secret `REPORT_KEY`, each
/// unless the space lacks it.
pub fn team_on(seed: Seed, lacks: Lacks) -> Seed {
    let team = space("team");
    let mut seed = members(
        seed.user(ALICE, "alice")
            .user(BOB, "bob")
            .user(CAROL, "carol"),
        "team",
    );
    if lacks != Lacks::Bucket {
        seed = seed.var(&team, var("NIGHTLY_BUCKET"), "nightly-exports");
    }
    if lacks != Lacks::Key {
        seed = seed.secret(&team, secret("REPORT_KEY"));
    }
    seed
}

/// What a row that names two spaces adds: the space `team-eu`, managed through its folder,
/// with the parent `team`, the same three members, an own variable `NIGHTLY_BUCKET` and an own
/// secret `REPORT_KEY`.
pub fn eu_on(seed: Seed) -> Seed {
    let (team, eu) = (space("team"), space("team-eu"));
    members(seed, "team-eu")
        .parent(&eu, &team)
        .var(&eu, var("NIGHTLY_BUCKET"), "nightly-exports")
        .secret(&eu, secret("REPORT_KEY"))
}

/// The seed with these records and their texts.
pub fn with_records(seed: Seed, records: &Records) -> Seed {
    records.iter().fold(seed, |seed, (record, text)| {
        seed.workflow(record.clone(), text.clone())
    })
}

/// `ROW` for one space: `team` with what it lacks, the records of a start, and this folder.
pub fn row_seed(lacks: Lacks, records: &Records, folder: FolderSeed) -> Seed {
    with_records(team_on(Seed::new(), lacks), records).folder(&space("team"), folder)
}

/// `BARE`: `ROW` with no workflow and without the call of `folder`.
pub fn bare() -> Seed {
    team_on(Seed::new(), Lacks::Nothing)
}

/// `F1`, the folder of `GOOD`: `FolderSeed::new(S).file(P/pero/nightly.yaml, N2)`.
pub fn good_folder() -> FolderSeed {
    FolderSeed::new(S).file(path("P/pero/nightly.yaml"), N2)
}

/// `GOOD`: `ROW` of row 1, which is S1 and the folder `F1`.
pub fn good() -> Seed {
    row_seed(Lacks::Nothing, &s1(), good_folder())
}

// ---------------------------------------------------------------------------------------
// ACCESS and PLAIN
// ---------------------------------------------------------------------------------------

/// `AR`, the record of `report` in `sandbox` of `ACCESS`: accepted through an apply, so it
/// has no `source_file`.
pub fn ar() -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space("sandbox"),
        workflow: workflow("report"),
        version: 4,
        hash: hash(R1),
        accepted_at: t0(),
        accepted_by: Actor::User {
            name: "bob".to_owned(),
        },
        through: AcceptedThrough::Apply,
        source_root: None,
        source_file: None,
    }
}

/// The folder of `team` in `ACCESS`: a reload of `team` accepts version 3 of `nightly`.
pub fn access_team_folder() -> FolderSeed {
    FolderSeed::new(S).file(path("P/pero/nightly.yaml"), N3)
}

/// The folder of `archive` in `ACCESS`: a reload of `archive` accepts version 1 of `report`,
/// whose root is the folder of the space itself.
pub fn access_archive_folder() -> FolderSeed {
    FolderSeed::new(A).file(path("A/pero/report.yaml"), R1)
}

/// `ACCESS` built without its two calls of `folder` (case 71).
pub fn access_without_folders() -> Seed {
    use AccessLevel::{Member, Reader};

    let (team, archive, sandbox) = (space("team"), space("archive"), space("sandbox"));
    Seed::new()
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .user(DAVE, "dave")
        .user(ERIN, "erin")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .grant(&team, "alice", Member)
        .grant(&team, "bob", Member)
        .grant(&team, "erin", Reader)
        .var(&team, var("NIGHTLY_BUCKET"), "nightly-exports")
        .secret(&team, secret("REPORT_KEY"))
        .space(&archive, ManagedBy::Folder)
        .grant(&archive, "bob", Reader)
        .grant(&archive, "erin", Reader)
        .secret(&archive, secret("REPORT_KEY"))
        .space(&sandbox, ManagedBy::Api)
        .parent(&sandbox, &team)
        .grant(&sandbox, "bob", Member)
        .workflow(s1_record(), N2)
        .workflow(ar(), R1)
}

/// The two calls of `folder` of `ACCESS`, made on this seed.
pub fn access_folders(seed: Seed) -> Seed {
    seed.folder(&space("team"), access_team_folder())
        .folder(&space("archive"), access_archive_folder())
}

/// `ACCESS`, for the cases 61 to 65, 71 and 75.
pub fn access() -> Seed {
    access_folders(access_without_folders())
}

/// `AW0`, the record of `nightly` in `team` of `PLAIN`: the record of S1 with `source_root`
/// and `source_file` set to `None`, the form that the records of the seeds of 154 have.
pub fn aw0() -> AcceptedWorkflow {
    let mut record = s1_record();
    record.source_root = None;
    record.source_file = None;
    record
}

/// `PLAIN` with this record of `nightly` in `team`: the users `alice` and `carol`, with
/// `carol` as an administrator; the spaces `team` and `archive`, managed through their
/// folders, and `sandbox`, API-managed; `alice` as a member of `team`; and no call of `folder`.
pub fn plain_with(record: AcceptedWorkflow) -> Seed {
    let (team, archive, sandbox) = (space("team"), space("archive"), space("sandbox"));
    Seed::new()
        .user(ALICE, "alice")
        .user(CAROL, "carol")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .space(&archive, ManagedBy::Folder)
        .space(&sandbox, ManagedBy::Api)
        .grant(&team, "alice", AccessLevel::Member)
        .workflow(record, N2)
}

/// `PLAIN`, for the cases 66 and 81.
pub fn plain() -> Seed {
    plain_with(aw0())
}

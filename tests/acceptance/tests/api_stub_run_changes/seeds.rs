//! The section “Seeds” of `test-cases.md`: `BASE` of 154, the seed `CH` with its three more
//! workflows, the runs of the seeds, and the runs that the commands create, as the cases
//! expect them in the snapshot.
//!
//! Every seed is built through the functions of the seed and of the builders, never as a
//! literal of a state document. The records and the paused state are read from JSON texts.
//! A seed that fills the addresses of a start is built from `RUN_ID_TRIES` through
//! `support::tries`; its value stands nowhere.
//!
//! No run of this file is of the list that ends 151, RS10: every finished run has an
//! `ended_at` and no other run has one; every `started_at` is in the second of its run id;
//! every state is for a step that the copy has; the attempts of a step are numbered from 1;
//! and every parameter is declared by the copy.

use pero_api::stub::{AttemptSeed, RunSeed, Seed, StepSeed};
use pero_contracts::api::{AccessLevel, ManagedBy, RunRef};
use pero_contracts::state::{FailureReason, RunRequestKind, RunStatus, StepStatus};
use pero_contracts::workflow::ParamValue;
use pero_contracts::{ContentHash, Interval, RunId};

use crate::support::{
    ALICE, BOB, CAROL, DAVE, ERIN, addr, addr_of, at, id, iv, load, paused, pool, record, secret,
    space, step, t, tries, ts, var,
};
use crate::values::{
    AA, AS, AW, H_YP, H_YT, H_YW, I_N2, I_N5, I_RR2, I0, I1, LATE, PP, YM2, YM2A, YM2B, YM2C, YM3,
    YML, YP, YT, YW,
};

// ---------------------------------------------------------------------------------------
// The seeds without runs
// ---------------------------------------------------------------------------------------

/// `API` of the test cases.
pub const API: &str = "https://portal.example/api";

/// `BASE` of the test cases: the seed of that name of 154, call for call.
pub fn base() -> Seed {
    use AccessLevel::{Member, Reader};
    use ManagedBy::{Api, Folder};

    let (team, sandbox, archive, system) = (
        space("team"),
        space("sandbox"),
        space("archive"),
        space("system"),
    );
    Seed::new()
        .version("0.1.0")
        .steps(load(8, 3, 2))
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .user(DAVE, "dave")
        .user(ERIN, "erin")
        .administrator("carol")
        .space(&team, Folder)
        .timezone(&team, "Europe/Warsaw")
        .grant(&team, "alice", Member)
        .grant(&team, "bob", Reader)
        .var(&team, var("PORTAL_API_URL"), "https://portal.example/api")
        .var(&team, var("BUCKET"), "exports")
        .secret(&team, secret("PORTAL_TOKEN"))
        .secret(&team, secret("S3_KEY"))
        .pool(&team, pool("browsers"), load(2, 2, 1))
        .pool(&team, pool("db"), load(4, 0, 0))
        .space(&sandbox, Api)
        .parent(&sandbox, &team)
        .schedules_on(&sandbox, false)
        .grant(&sandbox, "bob", Member)
        .grant(&sandbox, "erin", Reader)
        .var(&sandbox, var("BUCKET"), "scratch")
        .var(&sandbox, var("NOTE"), "")
        .secret(&sandbox, secret("REPORT_KEY"))
        .space(&archive, Folder)
        .grant(&archive, "bob", Member)
        .space(&system, Api)
        .workflow(record(AW), YML)
        .paused(paused(PP))
        .workflow(record(AA), YM2)
        .workflow(record(AS), YM3)
}

/// `REC(name, text)` of the test cases: the record of the first version of a workflow of
/// `sandbox`. The hash is the one that the test cases write for the text, and the text must
/// have it: a text that was copied wrongly fails here.
#[track_caller]
fn rec(name: &str, text: &str, hash: &str) -> pero_contracts::state::AcceptedWorkflow {
    assert_eq!(
        ContentHash::of(text.as_bytes()).to_string(),
        hash,
        "the text of {name} has not the hash that the test cases give for it"
    );
    record(&format!(
        r#"{{"format":1,"space":"sandbox","workflow":"{name}","version":1,"hash":"{hash}","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{{"kind":"user","name":"bob"}},"through":"apply"}}"#
    ))
}

/// `CH` of the test cases: `BASE` with `typed`, `wide` and `pair` in `sandbox`.
pub fn ch() -> Seed {
    base()
        .workflow(rec("typed", YT, H_YT), YT)
        .workflow(rec("wide", YW, H_YW), YW)
        .workflow(rec("pair", YP, H_YP), YP)
}

/// `SV(run)` of the test cases: the run with the variables of `sandbox`.
pub fn sv(run: RunSeed) -> RunSeed {
    run.var("BUCKET", "scratch")
        .var("NOTE", "")
        .var("PORTAL_API_URL", API)
}

/// `TV(run)` of the test cases: the run with the variables of `team`.
pub fn tv(run: RunSeed) -> RunSeed {
    run.var("BUCKET", "exports").var("PORTAL_API_URL", API)
}

/// `OLD` of the test cases.
pub fn old() -> Interval {
    iv("2026-12-04T00:00:00.000Z", "2026-12-05T00:00:00.000Z")
}

/// `DAY` of the test cases.
pub fn day() -> Interval {
    iv("2026-12-23T02:00:00.000Z", "2026-12-24T02:00:00.000Z")
}

/// A text as the value of a parameter.
pub fn text(value: &str) -> ParamValue {
    ParamValue::String(value.to_owned())
}

/// A whole number as the value of a parameter.
pub fn number(value: u32) -> ParamValue {
    ParamValue::Number(value.into())
}

// ---------------------------------------------------------------------------------------
// The runs of the seeds
// ---------------------------------------------------------------------------------------

/// `B` of the test cases.
pub fn b() -> RunRef {
    addr("sandbox", "adhoc-report", "2026-12-05T00-00-00Z_base")
}

/// `R_B` of the test cases: a failed run of the version 2 of `adhoc-report`.
pub fn r_b() -> RunSeed {
    RunSeed::new(&b(), 2, YM2A, RunStatus::Failed, old())
        .manual("bob")
        .ended_at(ts("2026-12-05T00:05:00.000Z"))
        .step(
            StepSeed::new(step("report"), StepStatus::Failed).attempt(
                AttemptSeed::new(1, ts("2026-12-05T00:00:01.000Z"))
                    .ended_at(ts("2026-12-05T00:04:59.000Z"))
                    .exit_code(3)
                    .reason(FailureReason::ExitCode),
            ),
        )
}

/// `C` of the test cases.
pub fn c() -> RunRef {
    addr("sandbox", "adhoc-report", "2026-12-06T00-00-00Z_twos")
}

/// `R_C` of the test cases: its copy has the step `publish`, which the accepted version has
/// not.
pub fn r_c() -> RunSeed {
    RunSeed::new(&c(), 2, YM2C, RunStatus::Success, old())
        .manual("bob")
        .ended_at(ts("2026-12-06T00:05:00.000Z"))
}

/// `L` of the test cases.
pub fn l() -> RunRef {
    addr("sandbox", "adhoc-report", "2026-12-24T22-00-00Z_lost")
}

/// `R_L` of the test cases: a run that needs attention.
pub fn r_l() -> RunSeed {
    RunSeed::new(&l(), 3, YM2, RunStatus::NeedsAttention, old())
        .manual("bob")
        .step(
            StepSeed::new(step("report"), StepStatus::Lost).attempt(
                AttemptSeed::new(1, ts("2026-12-24T22:00:01.000Z"))
                    .ended_at(ts("2026-12-24T22:10:00.000Z"))
                    .reason(FailureReason::Lost),
            ),
        )
}

/// `P` of the test cases.
pub fn p() -> RunRef {
    addr("team", "portal-export", "2026-12-25T02-00-00Z_runs")
}

/// `R_P` of the test cases: a running run that the schedule started.
pub fn r_p() -> RunSeed {
    tv(RunSeed::new(
        &p(),
        7,
        YML,
        RunStatus::Running,
        iv("2026-12-24T02:00:00.000Z", "2026-12-25T02:00:00.000Z"),
    )
    .default_param("full_refresh", ParamValue::Bool(false))
    .default_param("region", text("eu")))
    .step(
        StepSeed::new(step("fetch"), StepStatus::Running)
            .attempt(AttemptSeed::new(1, ts("2026-12-25T02:00:01.000Z"))),
    )
}

/// `F` of the test cases.
pub fn f() -> RunRef {
    addr("team", "portal-export", "2026-12-24T09-30-00Z_b0b0")
}

/// `R_F` of the test cases: a failed run of `portal-export`.
pub fn r_f() -> RunSeed {
    tv(RunSeed::new(&f(), 7, YML, RunStatus::Failed, day())
        .manual("alice")
        .ended_at(ts("2026-12-24T09:41:30.000Z"))
        .default_param("full_refresh", ParamValue::Bool(false))
        .given_param("region", text("us")))
}

/// `E` of the test cases.
pub fn e() -> RunRef {
    addr("sandbox", "adhoc-report", "2026-12-07T00-00-00Z_gone")
}

/// `R_E` of the test cases: a cancelled run, which has its cancel request.
pub fn r_e() -> RunSeed {
    RunSeed::new(&e(), 3, YM2, RunStatus::Cancelled, old())
        .manual("bob")
        .ended_at(ts("2026-12-07T00:01:00.000Z"))
        .request(
            RunRequestKind::Cancel,
            "bob",
            ts("2026-12-07T00:00:30.000Z"),
        )
}

/// `DEAD` of the test cases: an address that is seeded as unusable.
pub fn dead() -> RunRef {
    addr("sandbox", "wide", "2026-12-20T00-00-09Z_dead")
}

/// `NONE` of the test cases: an address that no seed has.
pub fn none() -> RunRef {
    addr("sandbox", "wide", "2026-12-10T00-00-00Z_none")
}

/// The six statuses, in the order of `ST(k)`.
pub const STATUSES: [RunStatus; 6] = [
    RunStatus::Queued,
    RunStatus::Running,
    RunStatus::NeedsAttention,
    RunStatus::Success,
    RunStatus::Failed,
    RunStatus::Cancelled,
];

/// `ST(k)` of the test cases, for `k` of 0 to 5: a run of `wide` in each of the six statuses.
#[track_caller]
pub fn st(k: usize) -> RunSeed {
    let Some(status) = STATUSES.get(k).copied() else {
        panic!("ST({k}) is no run of the test cases");
    };
    let run = RunSeed::new(
        &addr("sandbox", "wide", &format!("2026-12-20T00-00-0{k}Z_stat")),
        1,
        YW,
        status,
        old(),
    )
    .manual("bob");
    if status.is_finished() {
        run.ended_at(ts("2026-12-20T01:00:00.000Z"))
    } else {
        run
    }
}

/// `SIX` of the test cases: `CH` with the six runs of `wide` and the unusable address `DEAD`.
pub fn six() -> Seed {
    (0..STATUSES.len())
        .fold(ch(), |seed, k| seed.run(st(k)))
        .unusable_run(&dead())
}

/// `ALL` of the test cases: `SIX` with `R_B`.
pub fn all() -> Seed {
    six().run(r_b())
}

/// `RS` of the test cases.
pub fn rs() -> Seed {
    ch().run(r_b()).run(r_c())
}

/// `RQ` of the test cases.
pub fn rq() -> Seed {
    ch().run(r_l()).run(r_p()).run(r_e())
}

/// `U(w, k, status)` of the test cases: a run of a workflow of `sandbox` that takes a place,
/// or that has ended.
#[track_caller]
pub fn u(workflow_name: &str, k: u8, status: RunStatus) -> RunSeed {
    assert!(k <= 9, "U(w, k, status) is written for one digit");
    let text = match workflow_name {
        "adhoc-report" => YM2,
        "wide" => YW,
        "pair" => YP,
        other => panic!("U({other}, …) is no run of the test cases"),
    };
    let run = RunSeed::new(
        &addr(
            "sandbox",
            workflow_name,
            &format!("2026-12-25T02-00-0{k}Z_busy"),
        ),
        1,
        text,
        status,
        old(),
    )
    .manual("bob");
    if status.is_finished() {
        run.ended_at(ts("2026-12-25T02:30:00.000Z"))
    } else {
        run
    }
}

/// The address of `X(k)`: `sandbox/adhoc-report` at the run id of the clock `T(0)` and the
/// entropy `k`.
pub fn x_ref(k: u32) -> RunRef {
    addr_of("sandbox", "adhoc-report", RunId::new(t(0), k))
}

/// `X(k)` of the test cases: a finished run at the id of the entropy `k`.
pub fn x(k: u32) -> RunSeed {
    RunSeed::new(&x_ref(k), 3, YM2, RunStatus::Success, old())
        .manual("bob")
        .ended_at(ts("2026-12-25T03:00:00.000Z"))
}

/// A seed with `.run(X(k))` for every `k` of this range.
pub fn with_x(seed: Seed, range: std::ops::Range<u32>) -> Seed {
    range.fold(seed, |seed, k| seed.run(x(k)))
}

/// A seed with `.unusable_run(&X(k).run_ref())` for every `k` of this range.
pub fn with_marks(seed: Seed, range: std::ops::Range<u32>) -> Seed {
    range.fold(seed, |seed, k| seed.unusable_run(&x_ref(k)))
}

/// `full` of case 11: `CH` with `.run(X(k))` for every `k` below `RUN_ID_TRIES`.
pub fn full() -> Seed {
    with_x(ch(), 0..tries())
}

// ---------------------------------------------------------------------------------------
// The runs that the commands create
// ---------------------------------------------------------------------------------------

/// `N1(i)` of the test cases: the run that a start of `adhoc-report` by `bob` creates at
/// `T(0)`, at the run id `i`.
pub fn n1_at(run_id: RunId) -> RunSeed {
    sv(RunSeed::new(
        &addr_of("sandbox", "adhoc-report", run_id),
        3,
        YM2,
        RunStatus::Queued,
        at(t(0)),
    )
    .manual("bob"))
}

/// `N1` of the test cases: `N1(I0)`.
pub fn n1() -> RunSeed {
    n1_at(id(I0))
}

/// `N2` of the test cases: the run of case 7, whose clock has milliseconds.
pub fn n2() -> RunSeed {
    let late = ts(LATE);
    tv(RunSeed::new(
        &addr("team", "portal-export", I_N2),
        7,
        YML,
        RunStatus::Queued,
        at(late),
    )
    .manual("alice")
    .started_at(late)
    .default_param("full_refresh", ParamValue::Bool(false))
    .given_param("region", text("us")))
}

/// `N3` of the test cases: a run of `system`, which has no variable.
pub fn n3() -> RunSeed {
    RunSeed::new(
        &addr("system", "prune", I1),
        1,
        YM3,
        RunStatus::Queued,
        at(t(0)),
    )
    .manual("carol")
}

/// `N4` and `N4D` without their parameters.
fn n4_start() -> RunSeed {
    RunSeed::new(
        &addr("sandbox", "typed", I0),
        1,
        YT,
        RunStatus::Queued,
        at(t(0)),
    )
    .manual("bob")
}

/// `N4` of the test cases: both parameters were given.
pub fn n4() -> RunSeed {
    sv(n4_start()
        .given_param("count", number(250))
        .given_param("label", text("plain")))
}

/// `N4D` of the test cases: both parameters have their defaults.
pub fn n4d() -> RunSeed {
    sv(n4_start()
        .default_param("count", number(10))
        .default_param("label", text("plain")))
}

/// `N5` of the test cases: a run of the version 4 of `adhoc-report`, created at `T(100)`.
pub fn n5() -> RunSeed {
    sv(RunSeed::new(
        &addr("sandbox", "adhoc-report", I_N5),
        4,
        YM2B,
        RunStatus::Queued,
        at(t(100)),
    )
    .manual("bob"))
}

/// `RR` of the test cases: the rerun of `B` by `carol`.
pub fn rr() -> RunSeed {
    sv(RunSeed::new(
        &addr("sandbox", "adhoc-report", I0),
        3,
        YM2,
        RunStatus::Queued,
        old(),
    )
    .rerun("carol", &b().run_id, &step("report"), 2))
}

/// `RR2` of the test cases: the rerun of `RR` by `bob`, at `T(9)`.
pub fn rr2() -> RunSeed {
    sv(RunSeed::new(
        &addr("sandbox", "adhoc-report", I_RR2),
        3,
        YM2,
        RunStatus::Queued,
        old(),
    )
    .rerun("bob", &id(I0), &step("report"), 3))
}

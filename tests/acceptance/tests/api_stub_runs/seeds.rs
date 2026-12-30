//! The section “Seeds” of `test-cases.md`: the addresses, the intervals, the nine runs, the
//! runs that case 12 puts in place, the lines with their families, and the seed of case 58.
//!
//! Every seed is built through the functions of the seed and of the builders, never as a
//! literal of a state document. A seed that is meant to lead to a cut answer, or to stay clear
//! of one, is built from `RUN_LIST_SLACK` through `support::slack`; its value stands nowhere.
//!
//! No run of this file is of the list that ends RS10 of the specification: every finished run
//! has an `ended_at` and no other run has one; every `started_at` is in the second of its run
//! id; every state is for a step or a hook command that the copy has; the attempts of a step
//! are numbered from 1; `not_run`, `reused_from` and `retry_at` stand beside the status that
//! they go with; and every parameter is declared by the copy. `unread` and `misnamed` are
//! runs that `Stub::new` and `set_run` must refuse.

use pero_api::stub::{AttemptSeed, RunSeed, Seed, StepSeed};
use pero_contracts::api::{AccessLevel, ManagedBy, RunRef};
use pero_contracts::state::{FailureReason, NotRunReason, RunRequestKind, RunStatus, StepStatus};
use pero_contracts::workflow::ParamValue;
use pero_contracts::{Duration, Interval, RunId, Timestamp};

use crate::support::{
    ALICE, BOB, CAROL, DAVE, ERIN, Listed, addr, addr_of, id, iv, key, load, paused, pool, record,
    secret, slack, space, step, ts, var,
};
use crate::values::{
    AA, AS, AW, DAILY_HEAD, DAILY_TAIL, ONE_HEAD, ONE_TAIL, PP, UNREAD, YM2, YM2A, YM2C, YM3, YML,
    YMN,
};

// ---------------------------------------------------------------------------------------
// The addresses and the intervals
// ---------------------------------------------------------------------------------------

/// `E` of the test cases: the run id that four runs share.
pub const E: &str = "2026-12-05T00-00-00Z_0000";
/// `N1` of the test cases, as its text: the run that `R_XR` is based on. No seed holds it.
pub const N1: &str = "2026-12-24T02-00-00Z_n1gh";
/// `API` of the test cases.
pub const API: &str = "https://portal.example/api";
/// `LINUX` of the test cases: the first part of the start of a process.
pub const LINUX: &str = "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51";

/// `N1` of the test cases.
pub fn n1() -> RunId {
    id(N1)
}

pub fn xr() -> RunRef {
    addr("team", "nightly-sync", "2026-12-25T02-59-58Z_cccc")
}

pub fn q1() -> RunRef {
    addr("sandbox", "adhoc-report", "2026-12-25T02-59-30Z_zzzz")
}

pub fn s1() -> RunRef {
    addr("system", "prune", "2026-12-25T02-30-00Z_sys1")
}

pub fn pb() -> RunRef {
    addr("team", "portal-export", "2026-12-24T09-30-00Z_b0b0")
}

pub fn pa() -> RunRef {
    addr("team", "portal-export", "2026-12-09T02-00-01Z_aaaa")
}

pub fn e1() -> RunRef {
    addr("sandbox", "adhoc-report", E)
}

pub fn e2() -> RunRef {
    addr("sandbox", "zeta-wf", E)
}

pub fn e3() -> RunRef {
    addr("team", "alpha-wf", E)
}

pub fn e4() -> RunRef {
    addr("team", "old-import", E)
}

/// `DEAD` of the test cases: an address that is seeded as unusable.
pub fn dead() -> RunRef {
    addr("team", "portal-export", "2026-12-20T00-00-00Z_dead")
}

/// `NONE` of the test cases: an address that no seed has.
pub fn none() -> RunRef {
    addr("team", "portal-export", "2026-12-10T00-00-00Z_none")
}

/// `NEW` of the test cases: the address of the run that case 12 adds.
pub fn new_address() -> RunRef {
    addr("team", "portal-export", "2026-12-25T03-00-05Z_new1")
}

/// The nine addresses of `RUNS`, in the list order.
pub fn nine() -> [RunRef; 9] {
    [xr(), q1(), s1(), pb(), pa(), e1(), e2(), e3(), e4()]
}

pub fn first() -> Interval {
    iv("2026-12-08T02:00:00.000Z", "2026-12-09T02:00:00.000Z")
}

pub fn day() -> Interval {
    iv("2026-12-23T02:00:00.000Z", "2026-12-24T02:00:00.000Z")
}

pub fn sys() -> Interval {
    iv("2026-12-24T02:30:00.000Z", "2026-12-25T02:30:00.000Z")
}

pub fn old() -> Interval {
    iv("2026-12-04T00:00:00.000Z", "2026-12-05T00:00:00.000Z")
}

pub fn now_q() -> Interval {
    iv("2026-12-25T02:59:30.000Z", "2026-12-25T02:59:30.000Z")
}

pub fn now_e() -> Interval {
    iv("2026-12-05T00:00:00.000Z", "2026-12-05T00:00:00.000Z")
}

/// `DAILY(name)` of the test cases.
pub fn daily(name: &str) -> String {
    format!("{DAILY_HEAD}{name}{DAILY_TAIL}")
}

/// `ONE(name)` of the test cases.
pub fn one(name: &str) -> String {
    format!("{ONE_HEAD}{name}{ONE_TAIL}")
}

/// `ok(from, to)` of the test cases: a first attempt that ended with the exit code 0.
pub fn ok(from: &str, to: &str) -> AttemptSeed {
    AttemptSeed::new(1, ts(from)).ended_at(ts(to)).exit_code(0)
}

/// A text as the value of a parameter.
pub fn text(value: &str) -> ParamValue {
    ParamValue::String(value.to_owned())
}

// ---------------------------------------------------------------------------------------
// The nine runs
// ---------------------------------------------------------------------------------------

/// When the cancel request of `R_XR` was accepted.
pub const XR_CANCEL_AT: &str = "2026-12-25T02:59:59.000Z";
/// When the resume request of `R_XR` was accepted.
pub const XR_RESUME_AT: &str = "2026-12-25T02:59:59.500Z";
/// `started_at` of `R_XR`.
pub const XR_STARTED_AT: &str = "2026-12-25T02:59:58.250Z";

/// The state of the step `fetch` of `R_XR`.
pub fn xr_fetch() -> StepSeed {
    StepSeed::new(step("fetch"), StepStatus::Reused).reused_from(&n1())
}

/// The only attempt of the step `transform` of `R_XR`.
pub fn xr_attempt() -> AttemptSeed {
    AttemptSeed::new(1, ts("2026-12-25T02:59:58.500Z"))
        .ended_at(ts("2026-12-25T02:59:59.250Z"))
        .signal(9)
        .reason(FailureReason::Signal)
        .detail("killed by the signal 9")
        .process(5151, format!("{LINUX}:9000001"))
}

/// The state of the step `transform` of `R_XR`, without its attempt.
pub fn xr_transform_start(retry_at: &str) -> StepSeed {
    StepSeed::new(step("transform"), StepStatus::WaitingForRetry)
        .retry_at(ts(retry_at))
        .invocation(
            "uv run transform.py",
            "/srv/pero/apps",
            "etl-1",
            &[("PERO_PARAM_REGION", "us"), ("PERO_RUN_ATTEMPT", "2")],
        )
}

/// The state of the step `transform` of `R_XR`.
pub fn xr_transform() -> StepSeed {
    xr_transform_start("2026-12-25T03:00:59.250Z").attempt(xr_attempt())
}

/// `R_XR` without its requests and its steps.
pub fn xr_start() -> RunSeed {
    RunSeed::new(&xr(), 4, YMN, RunStatus::Running, day())
        .rerun("alice", &n1(), &step("transform"), 2)
        .started_at(ts(XR_STARTED_AT))
        .default_param("full_refresh", ParamValue::Bool(false))
        .given_param("region", text("us"))
        .var("BUCKET", "exports")
}

/// `R_XR` of the test cases. It holds every member of the two views at once and is not a
/// state that a daemon leaves: a resume request after a cancel request in a run that is
/// `running`. The stub compares none of it (RS10), and FS4 is why it is seeded. It has no
/// state for the step `load` and none for the hook.
pub fn r_xr() -> RunSeed {
    xr_start()
        .request(RunRequestKind::Cancel, "alice", ts(XR_CANCEL_AT))
        .request(RunRequestKind::Resume, "carol", ts(XR_RESUME_AT))
        .step(xr_fetch())
        .step(xr_transform())
}

pub fn r_q1() -> RunSeed {
    RunSeed::new(&q1(), 3, YM2, RunStatus::Queued, now_q())
        .manual("bob")
        .var("BUCKET", "scratch")
        .var("NOTE", "")
        .var("PORTAL_API_URL", API)
}

pub fn r_s1() -> RunSeed {
    RunSeed::new(&s1(), 1, YM3, RunStatus::Running, sys()).step(
        StepSeed::new(step("prune"), StepStatus::Running)
            .attempt(AttemptSeed::new(1, ts("2026-12-25T02:30:01.000Z"))),
    )
}

pub fn r_pb() -> RunSeed {
    RunSeed::new(&pb(), 7, YML, RunStatus::Failed, day())
        .manual("alice")
        .started_at(ts("2026-12-24T09:30:00.100Z"))
        .ended_at(ts("2026-12-24T09:41:30.000Z"))
        .default_param("full_refresh", ParamValue::Bool(false))
        .given_param("region", text("us"))
        .var("BUCKET", "exports")
        .var("PORTAL_API_URL", API)
        .step(
            StepSeed::new(step("fetch"), StepStatus::Failed).attempt(
                AttemptSeed::new(1, ts("2026-12-24T09:30:01.000Z"))
                    .ended_at(ts("2026-12-24T09:40:01.000Z"))
                    .signal(15)
                    .reason(FailureReason::Timeout)
                    .detail("the step ran longer than its timeout of 10m"),
            ),
        )
        .step(
            StepSeed::new(step("load"), StepStatus::NotRun).not_run(NotRunReason::StepFailed {
                step: step("fetch"),
            }),
        )
        .step(
            StepSeed::new(key("on_failure.0"), StepStatus::Success)
                .attempt(ok("2026-12-24T09:40:02.000Z", "2026-12-24T09:41:29.000Z")),
        )
}

/// `R_PA` without its steps.
pub fn pa_start() -> RunSeed {
    RunSeed::new(&pa(), 7, YML, RunStatus::Failed, first())
        .started_at(ts("2026-12-09T02:00:01.250Z"))
        .ended_at(ts("2026-12-09T02:04:10.000Z"))
        .default_param("full_refresh", ParamValue::Bool(false))
        .default_param("region", text("eu"))
        .var("BUCKET", "old-exports")
        .var("PORTAL_API_URL", API)
}

/// The state of the step `fetch` of `R_PA`.
pub fn pa_fetch() -> StepSeed {
    StepSeed::new(step("fetch"), StepStatus::Success)
        .invocation(
            "uv run fetch.py",
            "/srv/pero/apps/tasks/portal",
            "etl-1",
            &[
                ("PATH", "/usr/local/bin:/usr/bin:/bin"),
                ("PERO_RUN_ID", "2026-12-09T02-00-01Z_aaaa"),
            ],
        )
        .attempt(
            ok("2026-12-09T02:00:02.000Z", "2026-12-09T02:02:00.000Z")
                .process(4242, format!("{LINUX}:8412345")),
        )
}

/// The state of the step `load` of `R_PA`.
pub fn pa_load() -> StepSeed {
    StepSeed::new(step("load"), StepStatus::Failed).attempt(
        AttemptSeed::new(1, ts("2026-12-09T02:02:01.000Z"))
            .ended_at(ts("2026-12-09T02:04:05.000Z"))
            .exit_code(3)
            .reason(FailureReason::ExitCode),
    )
}

/// The state of the command of the hook of `R_PA`.
pub fn pa_hook() -> StepSeed {
    StepSeed::new(key("on_failure.0"), StepStatus::Success)
        .attempt(ok("2026-12-09T02:04:06.000Z", "2026-12-09T02:04:09.500Z"))
}

pub fn r_pa() -> RunSeed {
    pa_start().step(pa_fetch()).step(pa_load()).step(pa_hook())
}

pub fn r_e1() -> RunSeed {
    RunSeed::new(&e1(), 2, YM2A, RunStatus::Success, now_e())
        .manual("bob")
        .ended_at(ts("2026-12-05T00:05:00.000Z"))
        .step(
            StepSeed::new(step("report"), StepStatus::Success)
                .attempt(ok("2026-12-05T00:00:01.000Z", "2026-12-05T00:04:59.000Z")),
        )
}

pub fn r_e2() -> RunSeed {
    RunSeed::new(&e2(), 1, one("zeta-wf"), RunStatus::Cancelled, now_e())
        .manual("bob")
        .ended_at(ts("2026-12-05T00:01:00.000Z"))
        .request(
            RunRequestKind::Cancel,
            "bob",
            ts("2026-12-05T00:00:30.000Z"),
        )
        .step(
            StepSeed::new(step("only"), StepStatus::Failed).attempt(
                AttemptSeed::new(1, ts("2026-12-05T00:00:01.000Z"))
                    .ended_at(ts("2026-12-05T00:00:31.000Z"))
                    .signal(15)
                    .reason(FailureReason::Stopped),
            ),
        )
}

pub fn r_e3() -> RunSeed {
    RunSeed::new(
        &e3(),
        1,
        daily("alpha-wf"),
        RunStatus::NeedsAttention,
        old(),
    )
    .step(
        StepSeed::new(step("only"), StepStatus::Lost).attempt(
            AttemptSeed::new(1, ts("2026-12-05T00:00:01.000Z"))
                .ended_at(ts("2026-12-05T00:10:00.000Z"))
                .reason(FailureReason::Lost)
                .process(777, format!("{LINUX}:1234")),
        ),
    )
}

pub fn r_e4() -> RunSeed {
    RunSeed::new(&e4(), 2, daily("old-import"), RunStatus::Success, old())
        .ended_at(ts("2026-12-05T00:02:00.000Z"))
        .step(
            StepSeed::new(step("only"), StepStatus::Success)
                .attempt(ok("2026-12-05T00:00:01.000Z", "2026-12-05T00:01:59.000Z")),
        )
}

/// The nine runs of `RUNS`, in the list order of their addresses.
pub fn nine_runs() -> [RunSeed; 9] {
    [
        r_xr(),
        r_q1(),
        r_s1(),
        r_pb(),
        r_pa(),
        r_e1(),
        r_e2(),
        r_e3(),
        r_e4(),
    ]
}

// ---------------------------------------------------------------------------------------
// The run `Q1` as a test moves it on, and the runs that case 12 puts in place
// ---------------------------------------------------------------------------------------

pub fn q1_run() -> RunSeed {
    r_q1().status(RunStatus::Running).step(
        StepSeed::new(step("report"), StepStatus::Running)
            .attempt(AttemptSeed::new(1, ts("2026-12-25T03:00:01.000Z"))),
    )
}

pub fn q1_done() -> RunSeed {
    q1_run()
        .status(RunStatus::Success)
        .ended_at(ts("2026-12-25T03:04:00.000Z"))
        .step(
            StepSeed::new(step("report"), StepStatus::Success)
                .attempt(ok("2026-12-25T03:00:01.000Z", "2026-12-25T03:03:59.000Z")),
        )
}

pub fn q1_c() -> RunSeed {
    RunSeed::new(&q1(), 4, YM2C, RunStatus::Queued, now_q()).manual("bob")
}

pub fn r_new() -> RunSeed {
    RunSeed::new(
        &new_address(),
        7,
        YML,
        RunStatus::Queued,
        iv("2026-12-24T02:00:00.000Z", "2026-12-25T02:00:00.000Z"),
    )
    .manual("alice")
}

pub fn r_dead() -> RunSeed {
    RunSeed::new(
        &dead(),
        7,
        YML,
        RunStatus::Success,
        iv("2026-12-18T02:00:00.000Z", "2026-12-19T02:00:00.000Z"),
    )
    .manual("alice")
    .ended_at(ts("2026-12-20T00:05:00.000Z"))
}

/// The run of case 12, step 7: a workflow that the seed does not know, in a space without
/// workflows.
pub fn r_ghost() -> RunSeed {
    RunSeed::new(
        &addr("archive", "ghost-wf", E),
        1,
        one("ghost-wf"),
        RunStatus::Queued,
        now_e(),
    )
    .manual("bob")
}

/// `G(space)` of the test cases: a sound run in the space that a case names.
pub fn g(space_name: &str) -> RunSeed {
    RunSeed::new(
        &addr(space_name, "portal-export", "2026-12-20T00-00-00Z_g001"),
        1,
        one("portal-export"),
        RunStatus::Queued,
        day(),
    )
    .manual("alice")
}

/// `unread(a)` of the test cases: a run whose copy does not read.
pub fn unread(address: &RunRef) -> RunSeed {
    RunSeed::new(address, 1, UNREAD, RunStatus::Queued, day())
}

/// `misnamed(a)` of the test cases: a run whose copy names `prune`. No address of a case that
/// uses it has that workflow.
pub fn misnamed(address: &RunRef) -> RunSeed {
    assert_ne!(address.workflow.as_str(), "prune");
    RunSeed::new(address, 1, YM3, RunStatus::Queued, day())
}

// ---------------------------------------------------------------------------------------
// The seeds
// ---------------------------------------------------------------------------------------

/// `EMPTY` of the test cases.
pub fn empty() -> Seed {
    Seed::new()
}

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

/// `RUNS` of the test cases: `BASE` with the nine runs.
pub fn runs() -> Listed {
    nine_runs()
        .into_iter()
        .fold(Listed::without_runs(base()), Listed::run)
}

/// `RUNS_U` of the test cases: `RUNS` with the unusable address `DEAD`.
pub fn runs_u() -> Listed {
    runs().unusable_run(&dead())
}

/// The runs of `RUNS` that a caller sees, in the list order: the table of “Seeds”.
pub fn seen_by(uid: u32) -> Vec<RunRef> {
    nine()
        .into_iter()
        .filter(|address| crate::support::sees(uid, address.space.as_str()))
        .collect()
}

/// The runs of `RUNS` that are not finished: `XR`, `Q1`, `S1` and `E3`.
pub fn unfinished() -> [RunRef; 4] {
    [xr(), q1(), s1(), e3()]
}

// ---------------------------------------------------------------------------------------
// The lines
// ---------------------------------------------------------------------------------------

/// `HIST` of the test cases.
pub fn hist() -> Seed {
    Seed::new()
        .user(ALICE, "alice")
        .user(CAROL, "carol")
        .administrator("carol")
        .space(&space("team"), ManagedBy::Folder)
        .grant(&space("team"), "alice", AccessLevel::Reader)
}

/// `Q` of the test cases minus this many seconds.
fn before(moment: &str, seconds: usize) -> Timestamp {
    let seconds = match u64::try_from(seconds) {
        Ok(seconds) => seconds,
        Err(error) => panic!("{seconds} seconds do not fit: {error}"),
    };
    match ts(moment).checked_sub(Duration::from_secs(seconds)) {
        Some(moment) => moment,
        None => panic!("{moment} minus {seconds} seconds is no timestamp"),
    }
}

/// `item(k)` of the test cases: `item(0)` is `…/2026-12-01T01-00-00Z_0000`, and `item(k + 1)`
/// follows `item(k)`.
pub fn item(k: usize) -> RunRef {
    addr_of(
        "team",
        "portal-export",
        RunId::new(before("2026-12-01T01:00:00.000Z", k), 0),
    )
}

/// `item(from)` to `item(to)`, both among them; no address when `to` is below `from`.
pub fn items(from: usize, to: usize) -> Vec<RunRef> {
    (from..=to).map(item).collect()
}

/// `LINE_IV` of the test cases.
pub fn line_iv() -> Interval {
    iv("2026-11-30T00:00:00.000Z", "2026-12-01T00:00:00.000Z")
}

/// The status that a mark of a line stands for; `None` for `u`, an unusable address.
pub fn status_of(mark: char) -> Option<RunStatus> {
    match mark {
        'u' => None,
        'q' => Some(RunStatus::Queued),
        'a' => Some(RunStatus::Running),
        'n' => Some(RunStatus::NeedsAttention),
        'r' => Some(RunStatus::Success),
        'f' => Some(RunStatus::Failed),
        'c' => Some(RunStatus::Cancelled),
        other => panic!("{other} is no mark of a line"),
    }
}

/// `LINE(marks)` of the test cases: `HIST`, and for the mark number `k` of the text, counted
/// from 0, an unusable address or a run at `item(k)`.
pub fn line(marks: &str) -> Listed {
    marks
        .chars()
        .enumerate()
        .fold(Listed::without_runs(hist()), |seed, (k, mark)| {
            let Some(status) = status_of(mark) else {
                return seed.unusable_run(&item(k));
            };
            let run = RunSeed::new(&item(k), 1, daily("portal-export"), status, line_iv())
                .manual("alice");
            seed.run(if status.is_finished() {
                run.ended_at(ts("2026-12-01T02:00:00.000Z"))
            } else {
                run
            })
        })
}

/// `x×n` of the test cases: the mark written `n` times.
pub fn times(mark: char, n: usize) -> String {
    std::iter::repeat_n(mark, n).collect()
}

/// The items of a line that are runs, in the list order; with `active`, those that are not
/// finished.
pub fn runs_of_line(marks: &str, active: bool) -> Vec<RunRef> {
    marks
        .chars()
        .enumerate()
        .filter_map(|(k, mark)| {
            let status = status_of(mark)?;
            (!active || !status.is_finished()).then(|| item(k))
        })
        .collect()
}

/// The marks of `NONE(L)`: `u×(L+1+S)`, `r`.
pub fn none_marks(limit: usize) -> String {
    times('u', limit + 1 + slack()) + "r"
}

/// The marks of `AHEAD(L)`: `r×L`, `u×(S+1)`, `r`.
pub fn ahead_marks(limit: usize) -> String {
    times('r', limit) + &times('u', slack() + 1) + "r"
}

/// The marks of `LAST(L)`, `L` ≥ 2: `r`, `u×(S+1)`, `r×(L-1)`, `r`.
pub fn last_marks(limit: usize) -> String {
    assert!(limit >= 2);
    "r".to_owned() + &times('u', slack() + 1) + &times('r', limit - 1) + "r"
}

/// The marks of `PARTIAL(L)`, `L` ≥ 2: `r`, `u×(L+S)`, `r`.
pub fn partial_marks(limit: usize) -> String {
    assert!(limit >= 2);
    "r".to_owned() + &times('u', limit + slack()) + "r"
}

/// The marks of `SLACK(L)`: `u×S`, `r×(L+1)`.
pub fn slack_marks(limit: usize) -> String {
    times('u', slack()) + &times('r', limit + 1)
}

/// The marks of `EDGE(L)`: `r×L`, `u×(S+1)`.
pub fn edge_marks(limit: usize) -> String {
    times('r', limit) + &times('u', slack() + 1)
}

/// The marks of `GONE(L)`: `r×L`, `u×(S+2)`.
pub fn gone_marks(limit: usize) -> String {
    times('r', limit) + &times('u', slack() + 2)
}

/// The marks of `ACT`: `rfcr`, `a`, `u×(S+2)`, `q`.
pub fn act_marks() -> String {
    "rfcr".to_owned() + "a" + &times('u', slack() + 2) + "q"
}

/// The marks of `QUIET`: `a`, `r×(S+5)`, `q`.
pub fn quiet_marks() -> String {
    "a".to_owned() + &times('r', slack() + 5) + "q"
}

/// `MANY` of the test cases: `LINE(r×501)`.
pub fn many() -> Listed {
    line(&times('r', 501))
}

/// The marks of `SIX`: one run in each of the six statuses.
pub const SIX_MARKS: &str = "qanrfc";

/// `SIX` of the test cases.
pub fn six() -> Listed {
    line(SIX_MARKS)
}

// ---------------------------------------------------------------------------------------
// The seed of case 58
// ---------------------------------------------------------------------------------------

/// `far(k)` of the test cases: an address of `system`, where only `carol` has a level.
/// `far(0)` is `system/prune/2026-12-25T00-00-00Z_0000`.
pub fn far(k: usize) -> RunRef {
    addr_of(
        "system",
        "prune",
        RunId::new(before("2026-12-25T00:00:00.000Z", k), 0),
    )
}

/// `near(k)` of the test cases: an address of `team`, in the workflow of `XR`.
/// `near(0)` is `team/nightly-sync/2026-12-15T00-00-00Z_0000`.
pub fn near(k: usize) -> RunRef {
    addr_of(
        "team",
        "nightly-sync",
        RunId::new(before("2026-12-15T00:00:00.000Z", k), 0),
    )
}

/// `OUT` of the test cases: `RUNS`, and `far(k)` unusable for `k` of 0 to `S`, and `near(k)`
/// unusable for `k` of 0 to `S + 1`. Its list order is `XR`, `Q1`, `S1`, `far(0)` to `far(S)`,
/// `PB`, `near(0)` to `near(S + 1)`, `PA`, `E1`, `E2`, `E3`, `E4`.
pub fn out() -> Listed {
    let with_far = (0..=slack()).fold(runs(), |seed, k| seed.unusable_run(&far(k)));
    (0..=slack() + 1).fold(with_far, |seed, k| seed.unusable_run(&near(k)))
}

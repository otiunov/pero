//! The texts of the section “Values” of `tasks/159-api-stub-run-changes/test-cases.md`, under
//! the names that the test cases use: the workflow files with their hashes, the five answers
//! that the document writes in full, and the formulas `NEW`, `DET`, `W`, `Q_R` and `Q_C` with
//! which it writes the others. The texts of 154, of 156 and of 151 are those of the frozen
//! values of those targets, byte for byte. A workflow file is the text itself, and every other
//! value is its JSON text on one line.
//!
//! No text of this file is a message of `spec.md`, 5.5, and none holds the value of
//! `RUN_ID_TRIES`.

use serde_json::Value;

// ---------------------------------------------------------------------------------------
// The workflow files
// ---------------------------------------------------------------------------------------

/// `YML`, a workflow file of 593 bytes: `portal-export`, with two parameters, a schedule, two
/// steps and a hook. Of 154, byte for byte.
pub const YML: &str = "format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `YM2`, a workflow file of 93 bytes: `adhoc-report`. Of 154, byte for byte.
pub const YM2: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// `YM3`, a workflow file of 149 bytes: `prune`. Of 154, byte for byte.
pub const YM3: &str = "format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n";

/// `YM2A`, 101 bytes: the text of `adhoc-report` before its version 3. Of 151, byte for byte.
pub const YM2A: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py --draft\n    timeout: 5m\n";

/// `YM2B`, 126 bytes: `adhoc-report` again, with other bytes. Of 156, byte for byte.
pub const YM2B: &str = "format: 1\nname: adhoc-report\ndescription: Second draft\nsteps:\n  - id: report\n    run: uv run report.py --wide\n    timeout: 5m\n";

/// `YM2C`, 172 bytes: `adhoc-report` with a second step, `publish`. Of 151, byte for byte.
pub const YM2C: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n  - id: publish\n    needs: [report]\n    run: uv run publish.py\n    timeout: 5m\n";

/// `YT`, 169 bytes: a workflow with a parameter of the type `number` and one of the type
/// `string`.
pub const YT: &str = "format: 1\nname: typed\nparams:\n  count:\n    type: number\n    default: 10\n  label:\n    type: string\n    default: \"plain\"\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

/// `YW`, 117 bytes: two runs at once, and a queue.
pub const YW: &str = "format: 1\nname: wide\nconcurrency: {max_runs: 2, on_overlap: queue}\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

/// `YP`, 116 bytes: two runs at once, and no queue.
pub const YP: &str = "format: 1\nname: pair\nconcurrency: {max_runs: 2, on_overlap: skip}\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

/// `H(YML)` of the test cases.
pub const H_YML: &str = "sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f";
/// `H(YM2)` of the test cases.
pub const H_YM2: &str = "sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f";
/// `H(YM3)` of the test cases.
pub const H_YM3: &str = "sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a";
/// `H(YM2B)` of the test cases.
pub const H_YM2B: &str = "sha256:10eaf678df0da8b445d9f3f07fb2994e6fe1324835d372a93036fc873cf23183";
/// `H(YT)` of the test cases.
pub const H_YT: &str = "sha256:c85ec947f0e71e826cd265b7da7ff796efefed8af1614ad6de6331752703cc19";
/// `H(YW)` of the test cases.
pub const H_YW: &str = "sha256:6236ca707323fb71d598fa5a8a18380f02d7b0639aaaa2ae8df477646cf7f423";
/// `H(YP)` of the test cases.
pub const H_YP: &str = "sha256:6591b8b3c4abc7869983a21959c9e8f16c875707a2375e499e59f0147429d692";

// ---------------------------------------------------------------------------------------
// The records and the paused state of `BASE`
// ---------------------------------------------------------------------------------------

/// `AW`, the record of `portal-export` in `team`, read as `state::AcceptedWorkflow`; its file
/// is `YML`. Of 154, byte for byte.
pub const AW: &str = r##"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"##;

/// `AA`, the record of `adhoc-report` in `sandbox`; its file is `YM2`. Of 154, byte for byte.
pub const AA: &str = r##"{"format":1,"space":"sandbox","workflow":"adhoc-report","version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}"##;

/// `AS`, the record of `prune` in `system`; its file is `YM3`. Of 154, byte for byte.
pub const AS: &str = r##"{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"##;

/// `PP`, the paused state of `portal-export` in `team`, read as `state::PausedState`. Of 154,
/// byte for byte.
pub const PP: &str = r##"{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}"##;

// ---------------------------------------------------------------------------------------
// The parts of the texts
// ---------------------------------------------------------------------------------------

/// `VS` of the test cases: the variables of `sandbox`.
pub const VS: &str =
    r##"{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"}"##;

/// `VT` of the test cases: the variables of `team`.
pub const VT: &str = r##"{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}"##;

/// No variable, no parameter: `{}`.
pub const NO_MEMBERS: &str = "{}";

/// No request, no overridden name: `[]`.
pub const NO_ITEMS: &str = "[]";

/// `ALICE` of the test cases, the JSON of the one who started a run.
pub const BY_ALICE: &str = r##"{"kind":"user","name":"alice"}"##;
/// `BOB` of the test cases.
pub const BY_BOB: &str = r##"{"kind":"user","name":"bob"}"##;
/// `CAROL` of the test cases.
pub const BY_CAROL: &str = r##"{"kind":"user","name":"carol"}"##;
/// `ME` of the test cases: the user of the test itself, in the cases on the socket.
pub const BY_ME: &str = r##"{"kind":"user","name":"me"}"##;

/// `LOST` of the test cases: the steps of `L` in an answer of `run_show`.
pub const LOST: &str = r##"[{"step":"report","needs":[],"status":"lost","attempts":[{"number":1,"started_at":"2026-12-24T22:00:01.000Z","ended_at":"2026-12-24T22:10:00.000Z","reason":"lost"}]}]"##;

/// The steps of a run of `portal-export` that a command created, in an answer of `run_show`:
/// the last argument of `D_N2`.
pub const PORTAL_WAITING: &str = r##"[{"step":"fetch","needs":[],"status":"waiting","attempts":[]},{"step":"load","needs":["fetch"],"status":"waiting","attempts":[]}]"##;

/// The steps of `P` in an answer of `run_show`: the last argument of `D_P_C`.
pub const PORTAL_RUNNING: &str = r##"[{"step":"fetch","needs":[],"status":"running","attempts":[{"number":1,"started_at":"2026-12-25T02:00:01.000Z"}]},{"step":"load","needs":["fetch"],"status":"waiting","attempts":[]}]"##;

/// `W(step)` of the test cases: the one step of a run without a state of a step.
pub fn waiting(step: &str) -> String {
    format!(r##"[{{"step":"{step}","needs":[],"status":"waiting","attempts":[]}}]"##)
}

/// `NEW(space, workflow, run_id, by, version, t)` of the test cases: the summary of a run that
/// `run_start` created at the moment `t`.
pub fn new_summary(
    space: &str,
    workflow: &str,
    run_id: &str,
    by: &str,
    version: u32,
    t: &str,
) -> String {
    format!(
        r##"{{"space":"{space}","workflow":"{workflow}","run_id":"{run_id}","status":"queued","started_at":"{t}","cancel_requested":false,"trigger":{{"kind":"manual"}},"started_by":{by},"interval":{{"start":"{t}","end":"{t}"}},"workflow_version":{version}}}"##
    )
}

/// `DET(S, hash, attempt, params, overridden, vars, requests, steps)` of the test cases: an
/// answer of `run_show`. The last five arguments of the formula are one list here, in its
/// order.
pub fn det(summary: &str, hash: &str, attempt: u32, rest: [&str; 5]) -> String {
    let [params, overridden, vars, requests, steps] = rest;
    format!(
        r##"{{"run":{summary},"workflow_hash":"{hash}","run_attempt":{attempt},"params":{params},"overridden":{overridden},"vars":{vars},"requests":{requests},"steps":{steps}}}"##
    )
}

/// `Q_R(by, t)` of the test cases: a resume request.
pub fn q_r(by: &str, t: &str) -> String {
    format!(r##"{{"kind":"resume","by":{by},"at":"{t}"}}"##)
}

/// `Q_C(by, t)` of the test cases: a cancel request.
pub fn q_c(by: &str, t: &str) -> String {
    format!(r##"{{"kind":"cancel","by":{by},"at":"{t}"}}"##)
}

/// `[a, b]`: the requests of an answer of `run_show`.
pub fn list_of(items: &[String]) -> String {
    format!("[{}]", items.join(","))
}

/// `{"run":S}`: the answer of each of the four commands.
pub fn run_of(summary: &str) -> String {
    format!(r##"{{"run":{summary}}}"##)
}

/// `{"runs":[S, …]}`: an answer of `run_list` that ends the list.
pub fn runs_of(summaries: &[&str]) -> String {
    format!(r##"{{"runs":[{}]}}"##, summaries.join(","))
}

/// “`S` with …” of the test cases: the JSON text with these members set to these JSON texts.
/// A member is named by its path, `trigger.based_on` for one inside another. Every path must
/// name a member that the text already has, so a misspelt name fails the test.
#[track_caller]
pub fn with(text: &str, changes: &[(&str, &str)]) -> String {
    let mut value: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => panic!("{text} is no JSON: {error}"),
    };
    for (path, new_text) in changes {
        let new_value: Value = match serde_json::from_str(new_text) {
            Ok(value) => value,
            Err(error) => panic!("{new_text} is no JSON: {error}"),
        };
        let mut place = &mut value;
        for member in path.split('.') {
            place = match place.get_mut(member) {
                Some(inner) => inner,
                None => panic!("{text} has no member {path}"),
            };
        }
        *place = new_value;
    }
    value.to_string()
}

/// A text as a JSON string: `"text"`.
pub fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}

// ---------------------------------------------------------------------------------------
// The answers that the document writes in full
// ---------------------------------------------------------------------------------------

/// `S_N1`, the summary of the run that a start of `adhoc-report` creates at `T(0)` with the
/// entropy 0.
pub const S_N1: &str = r##"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T03-00-00Z_0000","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"workflow_version":3}"##;

/// `D_N1`, the answer of `run_show` for that run.
pub const D_N1: &str = r##"{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T03-00-00Z_0000","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"workflow_version":3},"workflow_hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","run_attempt":1,"params":{},"overridden":[],"vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"report","needs":[],"status":"waiting","attempts":[]}]}"##;

/// `S_RR`, the summary of the rerun of `B`.
pub const S_RR: &str = r##"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T03-00-00Z_0000","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"rerun","based_on":"2026-12-05T00-00-00Z_base","from_step":"report"},"started_by":{"kind":"user","name":"carol"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":3}"##;

/// `S_L`, the summary of `L`.
pub const S_L: &str = r##"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-24T22-00-00Z_lost","status":"needs_attention","started_at":"2026-12-24T22:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":3}"##;

/// `S_P_C`, the summary of `P` after a cancel.
pub const S_P_C: &str = r##"{"space":"team","workflow":"portal-export","run_id":"2026-12-25T02-00-00Z_runs","status":"running","started_at":"2026-12-25T02:00:00.000Z","cancel_requested":true,"trigger":{"kind":"schedule","scheduled_for":"2026-12-25T02:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-24T02:00:00.000Z","end":"2026-12-25T02:00:00.000Z"},"workflow_version":7}"##;

// ---------------------------------------------------------------------------------------
// The answers that the document writes as formulas
// ---------------------------------------------------------------------------------------

/// `T(0)` of the test cases, as its text.
pub const T0: &str = "2026-12-25T03:00:00.000Z";
/// `LATE` of the test cases, as its text: the clock of case 7, which has milliseconds.
pub const LATE: &str = "2026-12-25T03:00:05.250Z";

/// `I0` of the test cases, as its text: the run id of the clock `T(0)` and the entropy 0.
pub const I0: &str = "2026-12-25T03-00-00Z_0000";
/// `I1` of the test cases: the entropy 1.
pub const I1: &str = "2026-12-25T03-00-00Z_0001";
/// `I2` of the test cases: the entropy 2.
pub const I2: &str = "2026-12-25T03-00-00Z_0002";
/// The run id of `N2`: the second of `LATE` and the entropy 942 734.
pub const I_N2: &str = "2026-12-25T03-00-05Z_k7f2";
/// The run id of `N5`: the clock `T(100)` and the entropy 0.
pub const I_N5: &str = "2026-12-25T03-01-40Z_0000";
/// The run id of `RR2`: the clock `T(9)` and the entropy 1.
pub const I_RR2: &str = "2026-12-25T03-00-09Z_0001";

/// `S_N1(i)` of the test cases: `S_N1` with the run id `i`.
pub fn s_n1_at(run_id: &str) -> String {
    with(S_N1, &[("run_id", &quoted(run_id))])
}

/// `S_N2` of the test cases.
pub fn s_n2() -> String {
    new_summary("team", "portal-export", I_N2, BY_ALICE, 7, LATE)
}

/// `D_N2` of the test cases.
pub fn d_n2() -> String {
    det(
        &s_n2(),
        H_YML,
        1,
        [
            r##"{"full_refresh":false,"region":"us"}"##,
            r##"["region"]"##,
            VT,
            NO_ITEMS,
            PORTAL_WAITING,
        ],
    )
}

/// `S_N3` of the test cases.
pub fn s_n3() -> String {
    new_summary("system", "prune", I1, BY_CAROL, 1, T0)
}

/// `D_N3` of the test cases: a context without variables.
pub fn d_n3() -> String {
    det(
        &s_n3(),
        H_YM3,
        1,
        [
            NO_MEMBERS,
            NO_ITEMS,
            NO_MEMBERS,
            NO_ITEMS,
            &waiting("prune"),
        ],
    )
}

/// `S_N4` of the test cases.
pub fn s_n4() -> String {
    new_summary("sandbox", "typed", I0, BY_BOB, 1, T0)
}

/// `D_N4` of the test cases: both parameters were given.
pub fn d_n4() -> String {
    det(
        &s_n4(),
        H_YT,
        1,
        [
            r##"{"count":250,"label":"plain"}"##,
            r##"["count","label"]"##,
            VS,
            NO_ITEMS,
            &waiting("only"),
        ],
    )
}

/// `D_N4D` of the test cases: both parameters have their defaults.
pub fn d_n4d() -> String {
    det(
        &s_n4(),
        H_YT,
        1,
        [
            r##"{"count":10,"label":"plain"}"##,
            NO_ITEMS,
            VS,
            NO_ITEMS,
            &waiting("only"),
        ],
    )
}

/// `S_N5` of the test cases.
pub fn s_n5() -> String {
    new_summary(
        "sandbox",
        "adhoc-report",
        I_N5,
        BY_BOB,
        4,
        "2026-12-25T03:01:40.000Z",
    )
}

/// `D_N5` of the test cases.
pub fn d_n5() -> String {
    det(
        &s_n5(),
        H_YM2B,
        1,
        [NO_MEMBERS, NO_ITEMS, VS, NO_ITEMS, &waiting("report")],
    )
}

/// `S_NEW(w, i)` of the test cases, for `w` of `wide` and `pair`.
pub fn s_new(workflow: &str, run_id: &str) -> String {
    new_summary("sandbox", workflow, run_id, BY_BOB, 1, T0)
}

/// `D_RR` of the test cases.
pub fn d_rr() -> String {
    det(
        S_RR,
        H_YM2,
        2,
        [NO_MEMBERS, NO_ITEMS, VS, NO_ITEMS, &waiting("report")],
    )
}

/// `S_RR2` of the test cases.
pub fn s_rr2() -> String {
    with(
        S_RR,
        &[
            ("run_id", &quoted(I_RR2)),
            ("started_at", &quoted("2026-12-25T03:00:09.000Z")),
            ("trigger.based_on", &quoted(I0)),
            ("started_by", BY_BOB),
        ],
    )
}

/// `D_RR2` of the test cases.
pub fn d_rr2() -> String {
    det(
        &s_rr2(),
        H_YM2,
        3,
        [NO_MEMBERS, NO_ITEMS, VS, NO_ITEMS, &waiting("report")],
    )
}

/// `S_RP` of the test cases: the summary of the rerun of `F`.
pub fn s_rp() -> String {
    with(
        S_RR,
        &[
            ("space", &quoted("team")),
            ("workflow", &quoted("portal-export")),
            ("trigger.based_on", &quoted("2026-12-24T09-30-00Z_b0b0")),
            ("trigger.from_step", &quoted("load")),
            ("started_by", BY_ALICE),
            (
                "interval",
                r##"{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"}"##,
            ),
            ("workflow_version", "7"),
        ],
    )
}

/// The summary of the rerun of `E`, of finding F6 of design review 1: `S_RR` but for the
/// base and the one who started it.
pub fn s_re() -> String {
    with(
        S_RR,
        &[
            ("trigger.based_on", &quoted("2026-12-07T00-00-00Z_gone")),
            ("started_by", BY_BOB),
        ],
    )
}

/// `D_L_R` of the test cases: `L` with a resume request.
pub fn d_l_r() -> String {
    det(
        S_L,
        H_YM2,
        1,
        [
            NO_MEMBERS,
            NO_ITEMS,
            NO_MEMBERS,
            &list_of(&[q_r(BY_BOB, "2026-12-25T03:00:07.000Z")]),
            LOST,
        ],
    )
}

/// `S_L_C` of the test cases.
pub fn s_l_c() -> String {
    with(S_L, &[("cancel_requested", "true")])
}

/// `D_L_CR` of the test cases: `L` with a cancel request and then a resume request.
pub fn d_l_cr() -> String {
    det(
        &s_l_c(),
        H_YM2,
        1,
        [
            NO_MEMBERS,
            NO_ITEMS,
            NO_MEMBERS,
            &list_of(&[
                q_c(BY_CAROL, "2026-12-25T03:00:09.000Z"),
                q_r(BY_BOB, "2026-12-25T03:00:11.000Z"),
            ]),
            LOST,
        ],
    )
}

/// `D_P_C` of the test cases: `P` with a cancel request.
pub fn d_p_c() -> String {
    det(
        S_P_C,
        H_YML,
        1,
        [
            r##"{"full_refresh":false,"region":"eu"}"##,
            NO_ITEMS,
            VT,
            &list_of(&[q_c(BY_ALICE, "2026-12-25T03:00:09.000Z")]),
            PORTAL_RUNNING,
        ],
    )
}

/// `S_N1_C` of the test cases.
pub fn s_n1_c() -> String {
    with(S_N1, &[("cancel_requested", "true")])
}

/// `D_N1_C` of the test cases: the created run with a cancel request.
pub fn d_n1_c() -> String {
    det(
        &s_n1_c(),
        H_YM2,
        1,
        [
            NO_MEMBERS,
            NO_ITEMS,
            VS,
            &list_of(&[q_c(BY_BOB, "2026-12-25T03:00:03.000Z")]),
            &waiting("report"),
        ],
    )
}

/// The status of `ST(k)`, as an answer writes it; `k` is 0 to 5.
#[track_caller]
pub fn status_text(k: u8) -> &'static str {
    match k {
        0 => "queued",
        1 => "running",
        2 => "needs_attention",
        3 => "success",
        4 => "failed",
        5 => "cancelled",
        other => panic!("ST({other}) is no run of the test cases"),
    }
}

/// `S_ST(k)` of the test cases, for `k` of 0 to 2: the summary of a run of `wide` that is
/// not finished.
#[track_caller]
pub fn s_st(k: u8) -> String {
    assert!(k <= 2, "S_ST(k) is written for k of 0 to 2");
    let status = status_text(k);
    format!(
        r##"{{"space":"sandbox","workflow":"wide","run_id":"2026-12-20T00-00-0{k}Z_stat","status":"{status}","started_at":"2026-12-20T00:00:0{k}.000Z","cancel_requested":false,"trigger":{{"kind":"manual"}},"started_by":{BY_BOB},"interval":{{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"}},"workflow_version":1}}"##
    )
}

/// `S_ST(k)_C` of the test cases.
#[track_caller]
pub fn s_st_c(k: u8) -> String {
    with(&s_st(k), &[("cancel_requested", "true")])
}

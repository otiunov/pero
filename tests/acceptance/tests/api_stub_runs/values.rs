//! The texts of the section “Values” of `tasks/151-api-runs/test-cases.md`, one constant for
//! each, under the name that the test cases use. A script copied them from that file, and the
//! texts of 154 and of 156 from the frozen values of those targets; none was typed by hand. A
//! workflow file is the text itself, and every other value is its JSON text on one line.
//!
//! No text of this file is the message of `spec.md`, 5.5, and none holds the value of
//! `RUN_LIST_SLACK`.

/// `YML`, a workflow file of 593 bytes with the hash `sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f`. Of 154, byte for byte.
pub const YML: &str = "format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `YM2`, a workflow file of 93 bytes with the hash `sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f`. Of 154, byte for byte.
pub const YM2: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// `YM3`, a workflow file of 149 bytes with the hash `sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a`. Of 154, byte for byte.
pub const YM3: &str = "format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n";

/// `AW`, the record of `portal-export` in `team`, read as `state::AcceptedWorkflow`; its file is `YML`. Of 154, byte for byte.
pub const AW: &str = r##"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"##;

/// `AA`, the record of `adhoc-report` in `sandbox`; its file is `YM2`. Of 154, byte for byte.
pub const AA: &str = r##"{"format":1,"space":"sandbox","workflow":"adhoc-report","version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}"##;

/// `AS`, the record of `prune` in `system`; its file is `YM3`. Of 154, byte for byte.
pub const AS: &str = r##"{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"##;

/// `PP`, a paused state of `portal-export` in `team`, read as `state::PausedState`. Of 154, byte for byte.
pub const PP: &str = r##"{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}"##;

/// `YM2B`, a workflow file of 126 bytes with the hash `sha256:10eaf678df0da8b445d9f3f07fb2994e6fe1324835d372a93036fc873cf23183`: `adhoc-report` again, with other bytes. It passes both layers in every space. Of 156, byte for byte.
pub const YM2B: &str = "format: 1\nname: adhoc-report\ndescription: Second draft\nsteps:\n  - id: report\n    run: uv run report.py --wide\n    timeout: 5m\n";

/// `YMN`, 481 bytes, `sha256:2ed0e6f9d8ef27eb0c0abaa8addec67f317dd513564c1ff242fd4e5088fb11ef`, as the JSON string that holds it
pub const YMN: &str = "format: 1\nname: nightly-sync\nparams:\n  full_refresh:\n    type: bool\n    default: false\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 2 * * *\"\n  timezone: UTC\ndefaults:\n  timeout: 10m\n  retries: {attempts: 3, delay: 1m}\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n  - id: transform\n    needs: [fetch]\n    run: uv run transform.py\n  - id: load\n    needs: [fetch, transform]\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `YM2A`, 101 bytes, `sha256:f5631c9d8dae264d28c11d1df4c00809698cf0210e4fb9b32518b894209ab924`: the text of `adhoc-report` before its version 3
pub const YM2A: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py --draft\n    timeout: 5m\n";

/// `YM2C`, 172 bytes, `sha256:9ca82295d49e35a26082f7e0a4125cf20e3403f3b29497ebe3fa74024697a51a`: `adhoc-report` with a second step
pub const YM2C: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n  - id: publish\n    needs: [report]\n    run: uv run publish.py\n    timeout: 5m\n";

/// `S_XR`, the summary of `XR`
pub const S_XR: &str = r##"{"space":"team","workflow":"nightly-sync","run_id":"2026-12-25T02-59-58Z_cccc","status":"running","started_at":"2026-12-25T02:59:58.250Z","cancel_requested":true,"trigger":{"kind":"rerun","based_on":"2026-12-24T02-00-00Z_n1gh","from_step":"transform"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"workflow_version":4}"##;

/// `S_Q1`, the summary of `Q1`
pub const S_Q1: &str = r##"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"queued","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3}"##;

/// `D_XR`, the detail of `XR`
pub const D_XR: &str = r##"{"run":{"space":"team","workflow":"nightly-sync","run_id":"2026-12-25T02-59-58Z_cccc","status":"running","started_at":"2026-12-25T02:59:58.250Z","cancel_requested":true,"trigger":{"kind":"rerun","based_on":"2026-12-24T02-00-00Z_n1gh","from_step":"transform"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"workflow_version":4},"workflow_hash":"sha256:2ed0e6f9d8ef27eb0c0abaa8addec67f317dd513564c1ff242fd4e5088fb11ef","run_attempt":2,"params":{"full_refresh":false,"region":"us"},"overridden":["region"],"vars":{"BUCKET":"exports"},"requests":[{"kind":"cancel","by":{"kind":"user","name":"alice"},"at":"2026-12-25T02:59:59.000Z"},{"kind":"resume","by":{"kind":"user","name":"carol"},"at":"2026-12-25T02:59:59.500Z"}],"steps":[{"step":"fetch","needs":[],"status":"reused","reused_from":"2026-12-24T02-00-00Z_n1gh","attempts":[]},{"step":"transform","needs":["fetch"],"status":"waiting_for_retry","retry_at":"2026-12-25T03:00:59.250Z","invocation":{"command":"uv run transform.py","workdir":"/srv/pero/apps","machine":"etl-1","env":{"PERO_PARAM_REGION":"us","PERO_RUN_ATTEMPT":"2"}},"attempts":[{"number":1,"started_at":"2026-12-25T02:59:58.500Z","ended_at":"2026-12-25T02:59:59.250Z","signal":9,"reason":"signal","detail":"killed by the signal 9","process":{"pid":5151,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:9000001"}}]},{"step":"load","needs":["fetch","transform"],"status":"waiting","attempts":[]}]}"##;

/// `D_Q1`, the detail of `Q1`
pub const D_Q1: &str = r##"{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"queued","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3},"workflow_hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","run_attempt":1,"params":{},"overridden":[],"vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"report","needs":[],"status":"waiting","attempts":[]}]}"##;

/// `S_S1`, the summary of `S1`
pub const S_S1: &str = r##"{"space":"system","workflow":"prune","run_id":"2026-12-25T02-30-00Z_sys1","status":"running","started_at":"2026-12-25T02:30:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-25T02:30:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-24T02:30:00.000Z","end":"2026-12-25T02:30:00.000Z"},"workflow_version":1}"##;

/// `S_PB`, the summary of `PB`
pub const S_PB: &str = r##"{"space":"team","workflow":"portal-export","run_id":"2026-12-24T09-30-00Z_b0b0","status":"failed","started_at":"2026-12-24T09:30:00.100Z","ended_at":"2026-12-24T09:41:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"workflow_version":7}"##;

/// `S_PA`, the summary of `PA`
pub const S_PA: &str = r##"{"space":"team","workflow":"portal-export","run_id":"2026-12-09T02-00-01Z_aaaa","status":"failed","started_at":"2026-12-09T02:00:01.250Z","ended_at":"2026-12-09T02:04:10.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-09T02:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-08T02:00:00.000Z","end":"2026-12-09T02:00:00.000Z"},"workflow_version":7}"##;

/// `S_E1`, the summary of `E1`
pub const S_E1: &str = r##"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:05:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-05T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":2}"##;

/// `S_E2`, the summary of `E2`
pub const S_E2: &str = r##"{"space":"sandbox","workflow":"zeta-wf","run_id":"2026-12-05T00-00-00Z_0000","status":"cancelled","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:01:00.000Z","cancel_requested":true,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-05T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1}"##;

/// `S_E3`, the summary of `E3`
pub const S_E3: &str = r##"{"space":"team","workflow":"alpha-wf","run_id":"2026-12-05T00-00-00Z_0000","status":"needs_attention","started_at":"2026-12-05T00:00:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1}"##;

/// `S_E4`, the summary of `E4`
pub const S_E4: &str = r##"{"space":"team","workflow":"old-import","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:02:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":2}"##;

/// `S_Q1_RUN`, the summary of `Q1_RUN`
pub const S_Q1_RUN: &str = r##"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"running","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3}"##;

/// `D_S1`, the detail of `S1`
pub const D_S1: &str = r##"{"run":{"space":"system","workflow":"prune","run_id":"2026-12-25T02-30-00Z_sys1","status":"running","started_at":"2026-12-25T02:30:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-25T02:30:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-24T02:30:00.000Z","end":"2026-12-25T02:30:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"prune","needs":[],"status":"running","attempts":[{"number":1,"started_at":"2026-12-25T02:30:01.000Z"}]}]}"##;

/// `D_PB`, the detail of `PB`
pub const D_PB: &str = r##"{"run":{"space":"team","workflow":"portal-export","run_id":"2026-12-24T09-30-00Z_b0b0","status":"failed","started_at":"2026-12-24T09:30:00.100Z","ended_at":"2026-12-24T09:41:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"workflow_version":7},"workflow_hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","run_attempt":1,"params":{"full_refresh":false,"region":"us"},"overridden":["region"],"vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"fetch","needs":[],"status":"failed","attempts":[{"number":1,"started_at":"2026-12-24T09:30:01.000Z","ended_at":"2026-12-24T09:40:01.000Z","signal":15,"reason":"timeout","detail":"the step ran longer than its timeout of 10m"}]},{"step":"load","needs":["fetch"],"status":"not_run","not_run":{"kind":"step_failed","step":"fetch"},"attempts":[]},{"step":"on_failure.0","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-24T09:40:02.000Z","ended_at":"2026-12-24T09:41:29.000Z","exit_code":0}]}]}"##;

/// `D_PA`, the detail of `PA`
pub const D_PA: &str = r##"{"run":{"space":"team","workflow":"portal-export","run_id":"2026-12-09T02-00-01Z_aaaa","status":"failed","started_at":"2026-12-09T02:00:01.250Z","ended_at":"2026-12-09T02:04:10.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-09T02:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-08T02:00:00.000Z","end":"2026-12-09T02:00:00.000Z"},"workflow_version":7},"workflow_hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","run_attempt":1,"params":{"full_refresh":false,"region":"eu"},"overridden":[],"vars":{"BUCKET":"old-exports","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"fetch","needs":[],"status":"success","invocation":{"command":"uv run fetch.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{"PATH":"/usr/local/bin:/usr/bin:/bin","PERO_RUN_ID":"2026-12-09T02-00-01Z_aaaa"}},"attempts":[{"number":1,"started_at":"2026-12-09T02:00:02.000Z","ended_at":"2026-12-09T02:02:00.000Z","exit_code":0,"process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}}]},{"step":"load","needs":["fetch"],"status":"failed","attempts":[{"number":1,"started_at":"2026-12-09T02:02:01.000Z","ended_at":"2026-12-09T02:04:05.000Z","exit_code":3,"reason":"exit_code"}]},{"step":"on_failure.0","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-09T02:04:06.000Z","ended_at":"2026-12-09T02:04:09.500Z","exit_code":0}]}]}"##;

/// `D_E1`, the detail of `E1`
pub const D_E1: &str = r##"{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:05:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-05T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":2},"workflow_hash":"sha256:f5631c9d8dae264d28c11d1df4c00809698cf0210e4fb9b32518b894209ab924","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"report","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:04:59.000Z","exit_code":0}]}]}"##;

/// `D_E2`, the detail of `E2`
pub const D_E2: &str = r##"{"run":{"space":"sandbox","workflow":"zeta-wf","run_id":"2026-12-05T00-00-00Z_0000","status":"cancelled","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:01:00.000Z","cancel_requested":true,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-05T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:deb283fca55e724a295342aff94c180c9fe5a761bae8942af9c88a331a52897e","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[{"kind":"cancel","by":{"kind":"user","name":"bob"},"at":"2026-12-05T00:00:30.000Z"}],"steps":[{"step":"only","needs":[],"status":"failed","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:00:31.000Z","signal":15,"reason":"stopped"}]}]}"##;

/// `D_E3`, the detail of `E3`
pub const D_E3: &str = r##"{"run":{"space":"team","workflow":"alpha-wf","run_id":"2026-12-05T00-00-00Z_0000","status":"needs_attention","started_at":"2026-12-05T00:00:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:e3226258804a7b9dbcd9e04de494fcbcbf00fa5e69d291b629a1b4aa13d8f20f","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"only","needs":[],"status":"lost","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:10:00.000Z","reason":"lost","process":{"pid":777,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:1234"}}]}]}"##;

/// `D_E4`, the detail of `E4`
pub const D_E4: &str = r##"{"run":{"space":"team","workflow":"old-import","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:02:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":2},"workflow_hash":"sha256:48506b46b95641ef4c9d2e9eefa3028c1ab01709c500871e2f8b09dc4f4569db","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"only","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:01:59.000Z","exit_code":0}]}]}"##;

/// `D_Q1_RUN`, the detail of `Q1_RUN`
pub const D_Q1_RUN: &str = r##"{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"running","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3},"workflow_hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","run_attempt":1,"params":{},"overridden":[],"vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"report","needs":[],"status":"running","attempts":[{"number":1,"started_at":"2026-12-25T03:00:01.000Z"}]}]}"##;

/// `D_Q1_DONE`, the detail of `Q1_DONE`
pub const D_Q1_DONE: &str = r##"{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"success","started_at":"2026-12-25T02:59:30.000Z","ended_at":"2026-12-25T03:04:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3},"workflow_hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","run_attempt":1,"params":{},"overridden":[],"vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"report","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-25T03:00:01.000Z","ended_at":"2026-12-25T03:03:59.000Z","exit_code":0}]}]}"##;

/// `D_Q1_C`, the detail of `Q1_C`
pub const D_Q1_C: &str = r##"{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"queued","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":4},"workflow_hash":"sha256:9ca82295d49e35a26082f7e0a4125cf20e3403f3b29497ebe3fa74024697a51a","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"report","needs":[],"status":"waiting","attempts":[]},{"step":"publish","needs":["report"],"status":"waiting","attempts":[]}]}"##;

/// `RS_XR`, the run state of `R_XR`, which is `json(R_XR.state())`
pub const RS_XR: &str = r##"{"format":1,"run_id":"2026-12-25T02-59-58Z_cccc","space":"team","workflow":"nightly-sync","status":"running","started_at":"2026-12-25T02:59:58.250Z","requests":[{"kind":"cancel","by":{"kind":"user","name":"alice"},"at":"2026-12-25T02:59:59.000Z"},{"kind":"resume","by":{"kind":"user","name":"carol"},"at":"2026-12-25T02:59:59.500Z"}]}"##;

/// `RC_XR`, the run context of `R_XR`, which is `json(R_XR.context())`
pub const RC_XR: &str = r##"{"format":1,"run_id":"2026-12-25T02-59-58Z_cccc","space":"team","workflow":"nightly-sync","workflow_version":4,"workflow_hash":"sha256:2ed0e6f9d8ef27eb0c0abaa8addec67f317dd513564c1ff242fd4e5088fb11ef","trigger":{"kind":"rerun","based_on":"2026-12-24T02-00-00Z_n1gh","from_step":"transform"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-25T02:59:58.250Z","interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"run_attempt":2,"params":{"full_refresh":false,"region":"us"},"overridden":["region"],"vars":{"BUCKET":"exports"}}"##;

/// `SS_XR`, the step states of `R_XR`, which is `json(&R_XR.step_states())`
pub const SS_XR: &str = r##"[{"format":1,"run_id":"2026-12-25T02-59-58Z_cccc","step":"fetch","status":"reused","reused_from":"2026-12-24T02-00-00Z_n1gh","attempts":[]},{"format":1,"run_id":"2026-12-25T02-59-58Z_cccc","step":"transform","status":"waiting_for_retry","retry_at":"2026-12-25T03:00:59.250Z","invocation":{"command":"uv run transform.py","workdir":"/srv/pero/apps","machine":"etl-1","env":{"PERO_PARAM_REGION":"us","PERO_RUN_ATTEMPT":"2"}},"attempts":[{"number":1,"started_at":"2026-12-25T02:59:58.500Z","ended_at":"2026-12-25T02:59:59.250Z","signal":9,"reason":"signal","detail":"killed by the signal 9","process":{"pid":5151,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:9000001"}}]}]"##;

/// `RS_S1`, the run state of `R_S1`, and of `RunSeed::new(&S1, 1, YM3, Running, SYS)`
pub const RS_S1: &str = r##"{"format":1,"run_id":"2026-12-25T02-30-00Z_sys1","space":"system","workflow":"prune","status":"running","started_at":"2026-12-25T02:30:00.000Z","requests":[]}"##;

/// `RC_S1`, the run context of `R_S1`, and of `RunSeed::new(&S1, 1, YM3, Running, SYS)`
pub const RC_S1: &str = r##"{"format":1,"run_id":"2026-12-25T02-30-00Z_sys1","space":"system","workflow":"prune","workflow_version":1,"workflow_hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","trigger":{"kind":"schedule","scheduled_for":"2026-12-25T02:30:00.000Z"},"started_by":{"kind":"daemon"},"started_at":"2026-12-25T02:30:00.000Z","interval":{"start":"2026-12-24T02:30:00.000Z","end":"2026-12-25T02:30:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}"##;

/// `RS_PB`, the run state of `R_PB`
pub const RS_PB: &str = r##"{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","space":"team","workflow":"portal-export","status":"failed","started_at":"2026-12-24T09:30:00.100Z","ended_at":"2026-12-24T09:41:30.000Z","requests":[]}"##;

/// `RC_PB`, the run context of `R_PB`
pub const RC_PB: &str = r##"{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-24T09:30:00.100Z","interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"run_attempt":1,"params":{"full_refresh":false,"region":"us"},"overridden":["region"],"vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}}"##;

/// `SS_PB`, the step states of `R_PB`
pub const SS_PB: &str = r##"[{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","step":"fetch","status":"failed","attempts":[{"number":1,"started_at":"2026-12-24T09:30:01.000Z","ended_at":"2026-12-24T09:40:01.000Z","signal":15,"reason":"timeout","detail":"the step ran longer than its timeout of 10m"}]},{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","step":"load","status":"not_run","not_run":{"kind":"step_failed","step":"fetch"},"attempts":[]},{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","step":"on_failure.0","status":"success","attempts":[{"number":1,"started_at":"2026-12-24T09:40:02.000Z","ended_at":"2026-12-24T09:41:29.000Z","exit_code":0}]}]"##;

/// `SS_PA`, the step states of `R_PA`
pub const SS_PA: &str = r##"[{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","step":"fetch","status":"success","invocation":{"command":"uv run fetch.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{"PATH":"/usr/local/bin:/usr/bin:/bin","PERO_RUN_ID":"2026-12-09T02-00-01Z_aaaa"}},"attempts":[{"number":1,"started_at":"2026-12-09T02:00:02.000Z","ended_at":"2026-12-09T02:02:00.000Z","exit_code":0,"process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}}]},{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","step":"load","status":"failed","attempts":[{"number":1,"started_at":"2026-12-09T02:02:01.000Z","ended_at":"2026-12-09T02:04:05.000Z","exit_code":3,"reason":"exit_code"}]},{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","step":"on_failure.0","status":"success","attempts":[{"number":1,"started_at":"2026-12-09T02:04:06.000Z","ended_at":"2026-12-09T02:04:09.500Z","exit_code":0}]}]"##;

/// `RS_NEW_PA`, the run state of `RunSeed::new(&PA, 7, YML, Failed, FIRST)`, with nothing set
pub const RS_NEW_PA: &str = r##"{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","space":"team","workflow":"portal-export","status":"failed","started_at":"2026-12-09T02:00:01.000Z","requests":[]}"##;

/// `RC_NEW_PA`, the run context of `RunSeed::new(&PA, 7, YML, Failed, FIRST)`, with nothing set
pub const RC_NEW_PA: &str = r##"{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","trigger":{"kind":"schedule","scheduled_for":"2026-12-09T02:00:00.000Z"},"started_by":{"kind":"daemon"},"started_at":"2026-12-09T02:00:01.000Z","interval":{"start":"2026-12-08T02:00:00.000Z","end":"2026-12-09T02:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}"##;

/// The two halves of `DAILY(name)`: the text before the name and the text after it.
/// `DAILY(alpha-wf)` has 121 bytes, `DAILY(old-import)` 123 and `DAILY(portal-export)` 126.
pub const DAILY_HEAD: &str = "format: 1\nname: ";
pub const DAILY_TAIL: &str = "\nschedule:\n  cron: \"0 0 * * *\"\n  timezone: UTC\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

/// The two halves of `ONE(name)`. `ONE(zeta-wf)` has 74 bytes and `ONE(ghost-wf)` 75.
pub const ONE_HEAD: &str = "format: 1\nname: ";
pub const ONE_TAIL: &str = "\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

/// `UNREAD`, a text that `pero_workflow::parse` refuses.
pub const UNREAD: &str = "format: 1\nname: portal-export\nsteps: [\n";

/// `ST_DAVE` of 154, the status of `BASE` for `dave`, as case 14 writes it.
pub const ST_DAVE: &str =
    r##"{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[]}"##;

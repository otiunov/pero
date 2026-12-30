//! The texts of the section “Values” of `test-cases.md`, one constant for each, under the name
//! that the test cases use. A script copied them from that file, and the seven values of 154
//! from `tests/acceptance/tests/api_stub/values.rs`; none was typed by hand. The script checked
//! every size and every hash that the test cases state. A workflow file is the text itself,
//! and every other value is its JSON text on one line.
//!
//! No text that a case expects to pass layer 1 names a time zone (specification, GE6). `YML`
//! names `Europe/Warsaw`: it is a file of the seed, which is read with `parse`, and no case
//! checks or applies it. `NOZONE` names a zone that no system has.

/// `YML`, a workflow file of 593 bytes with the hash `sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f`.
pub const YML: &str = "format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `YM2`, a workflow file of 93 bytes with the hash `sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f`.
pub const YM2: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// `YM3`, a workflow file of 149 bytes with the hash `sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a`.
pub const YM3: &str = "format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n";

/// `AW`, the record of `portal-export` in `team`, read as `state::AcceptedWorkflow`; its file is `YML`.
pub const AW: &str = r##"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"##;

/// `AA`, the record of `adhoc-report` in `sandbox`; its file is `YM2`.
pub const AA: &str = r##"{"format":1,"space":"sandbox","workflow":"adhoc-report","version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}"##;

/// `AS`, the record of `prune` in `system`; its file is `YM3`.
pub const AS: &str = r##"{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"##;

/// `PP`, a paused state of `portal-export` in `team`, read as `state::PausedState`.
pub const PP: &str = r##"{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}"##;

/// `NIGHTLY`, a workflow file of 471 bytes with the hash `sha256:10a48b72631efa620dc04b3f15cba9063e2334639f202c5f4d35997ac0aa0fc9`: the steps of the example file of 016 and no schedule. It passes layer 1, and in `sandbox`, with a source root, layer 2.
pub const NIGHTLY: &str = "format: 1\nname: nightly-load\ndescription: Loads the nightly export\nvars: [PORTAL_API_URL, BUCKET]\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    pool: browsers\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\n    secrets: [REPORT_KEY]\n    pool: db\n    probe: uv run load.py --check\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `YM2B`, a workflow file of 126 bytes with the hash `sha256:10eaf678df0da8b445d9f3f07fb2994e6fe1324835d372a93036fc873cf23183`: `adhoc-report` again, with other bytes. It passes both layers in every space.
pub const YM2B: &str = "format: 1\nname: adhoc-report\ndescription: Second draft\nsteps:\n  - id: report\n    run: uv run report.py --wide\n    timeout: 5m\n";

/// `YM3B`, a workflow file of 149 bytes with the hash `sha256:339499938842c2817d1de98da3147f24925fa28f1a82b9aba5d0056a4e6b6f59`: `prune` again, with other bytes.
pub const YM3B: &str = "format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"45 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 2h\n";

/// `LISTS`, a workflow file of 323 bytes with the hash `sha256:971347951a1793decf7ed3e28fdb3535547374bf47228b00567348ffd5729440`: two steps that are not in the order of their ids, and a command in each of the five lists, two in one of them.
pub const LISTS: &str = "format: 1\nname: lists\ndefaults:\n  timeout: 5m\nsteps:\n  - id: zeta\n    run: echo zeta\n  - id: alpha\n    run: echo alpha\non_success:\n  - run: echo done\non_failure:\n  - run: echo failed\n  - run: echo again\nalways:\n  - run: echo end\nnotify:\n  failed:\n    - run: echo notify failed\n  recovered:\n    - run: echo notify recovered\n";

/// `FAULTS`, a workflow file of 322 bytes with the hash `sha256:22f31433ae891e173de1b1d5420acceecce4e768a1f0c84a9c0b2e246cd4deee`: it passes layer 1. In `sandbox` the variable `REGION`, the secrets `GHOST_KEY` and `OTHER_KEY` and the pool `gpu` do not exist; the step `clean` names only what exists.
pub const FAULTS: &str = "format: 1\nname: env-faults\nvars: [BUCKET, REGION]\ndefaults:\n  timeout: 5m\nsteps:\n  - id: clean\n    run: echo clean\n    secrets: [REPORT_KEY]\n    pool: db\n  - id: fetch\n    workdir: ./fetcher\n    run: echo fetch\n    secrets: [PORTAL_TOKEN, GHOST_KEY]\n    pool: gpu\non_failure:\n  - run: echo failed\n    secrets: [OTHER_KEY]\n";

/// `UNREAD`, a workflow file of 92 bytes with the hash `sha256:e8fb467bb0f796ac2fcc2afeb442dc70a978e03e7ecca5ccf6c611b37e7d19f0`: a field that format 1 does not have, so the text does not read.
pub const UNREAD: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timout: 5m\n";

/// `INVALID`, a workflow file of 137 bytes with the hash `sha256:40c05a52aaa45c4e70e8ea831ff63c56038b524711dbcd817f7e9a915a2f2437`: it reads, and validation finds faults, each about a step.
pub const INVALID: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    needs: [ghost]\n    run: uv run report.py\n  - id: send\n    run: \"\"\n    timeout: 5m\n";

/// `NEVER`, a workflow file of 124 bytes with the hash `sha256:33922136055d15a337100d8ee38c9b271083e0885dbbd696a717ffe7f4536d4d`: a schedule that never fires, which is a fault since 102.
pub const NEVER: &str = "format: 1\nname: adhoc-report\nschedule:\n  cron: \"0 0 30 2 *\"\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// `NOZONE`, a workflow file of 148 bytes with the hash `sha256:8ec7fac8c3b5f9fe4d61896630920b20865ce099e01a867bf0b349e0afef0c07`: a zone that no system has, which is a fault since 102, with or without a time zone database.
pub const NOZONE: &str = "format: 1\nname: adhoc-report\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Mars/Olympus\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// `AF`, the record of `env-faults` in `sandbox`; its file is `FAULTS`.
pub const AF: &str = r##"{"format":1,"space":"sandbox","workflow":"env-faults","version":2,"hash":"sha256:22f31433ae891e173de1b1d5420acceecce4e768a1f0c84a9c0b2e246cd4deee","accepted_at":"2026-12-10T08:00:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply"}"##;

/// `AX`, the record of `adhoc-report` in `system`; its file is `YM2`.
pub const AX: &str = r##"{"format":1,"space":"system","workflow":"adhoc-report","version":57,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-11T09:00:00.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply","source_root":"/home/carol/reports"}"##;

/// `PA`, a paused state of `adhoc-report` in `sandbox`: a resume, in a space whose schedules are off.
pub const PA: &str = r##"{"format":1,"space":"sandbox","workflow":"adhoc-report","paused":false,"changed_at":"2026-12-10T09:45:00.000Z","changed_by":{"kind":"user","name":"carol"}}"##;

/// `PG`, a paused state of a workflow of `sandbox` that has no record.
pub const PG: &str = r##"{"format":1,"space":"sandbox","workflow":"ghost","paused":true,"changed_at":"2026-12-02T08:00:00.000Z","changed_by":{"kind":"user","name":"bob"}}"##;

/// `CREATED`, the answer of case 16.
pub const CREATED: &str = r##"{"space":"sandbox","workflow":"nightly-load","outcome":"created","accepted":{"version":1,"hash":"sha256:10a48b72631efa620dc04b3f15cba9063e2334639f202c5f4d35997ac0aa0fc9","accepted_at":"2026-12-25T03:01:40.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/portal"}}"##;

/// `REPLACED`, the answer of case 17.
pub const REPLACED: &str = r##"{"space":"sandbox","workflow":"adhoc-report","outcome":"replaced","accepted":{"version":4,"hash":"sha256:10eaf678df0da8b445d9f3f07fb2994e6fe1324835d372a93036fc873cf23183","accepted_at":"2026-12-25T03:01:40.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply"},"previous":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}"##;

/// `SAME`, the answer of case 18 (016, `Ex20`, the third value).
pub const SAME: &str = r##"{"space":"sandbox","workflow":"adhoc-report","outcome":"unchanged","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports-2"},"previous":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}"##;

/// `DELETED`, the answer of case 28 (016, `Ex21`).
pub const DELETED: &str = r##"{"space":"sandbox","workflow":"adhoc-report","deleted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}"##;

/// The two halves of `N_VAR` of case 11: the text before the name and the text after it.
pub const N_VAR: (&str, &str) = (
    "format: 1\nname: names\nvars: [",
    "]\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n",
);

/// The two halves of `N_SECRET` of case 11: the text before the name and the text after it.
pub const N_SECRET: (&str, &str) = (
    "format: 1\nname: names\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n    secrets: [",
    "]\n",
);

/// The two halves of `N_POOL` of case 11: the text before the name and the text after it.
pub const N_POOL: (&str, &str) = (
    "format: 1\nname: names\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n    pool: ",
    "\n",
);

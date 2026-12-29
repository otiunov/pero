//! The texts of the section “Values” of `test-cases.md`, one constant for each, under the name
//! that the test cases use. A script copied them from that file; none was typed by hand. A
//! workflow file is the text itself, and every other value is its JSON text on one line.

/// `YML`, a workflow file of 593 bytes with the hash `sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f`.
pub const YML: &str = "format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `YM2`, a workflow file of 93 bytes with the hash `sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f`.
pub const YM2: &str = "format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n";

/// `YM3`, a workflow file of 149 bytes with the hash `sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a`.
pub const YM3: &str = "format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n";

/// `YM4`, a workflow file of 227 bytes with the hash `sha256:0f3eb92e1fba61d31c13f4a238f09c54047c8522eccb1132661c8468cc53e482`.
pub const YM4: &str = "# Tidies the share: café → archive\nformat: 1\nname: tidy\ndescription: \"Räumt auf\"\nschedule:\n  cron: \"15 4 * * 1\"\n  enabled: false\nsteps:\n  - id: tidy\n    run: find /srv/share -mtime +30 -delete  # old files\n    timeout: 15m\n";

/// `AW`, the record of `portal-export` in `team`, read as `state::AcceptedWorkflow`; its file is `YML`.
pub const AW: &str = r##"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"##;

/// `AA`, the record of `adhoc-report` in `sandbox`; its file is `YM2`.
pub const AA: &str = r##"{"format":1,"space":"sandbox","workflow":"adhoc-report","version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}"##;

/// `AS`, the record of `prune` in `system`; its file is `YM3`.
pub const AS: &str = r##"{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"##;

/// `AT`, the record of `tidy` in `team`; its file is `YM4`.
pub const AT: &str = r##"{"format":1,"space":"team","workflow":"tidy","version":2,"hash":"sha256:0f3eb92e1fba61d31c13f4a238f09c54047c8522eccb1132661c8468cc53e482","accepted_at":"2026-12-12T07:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/ops","source_file":"/srv/pero/spaces/team/ops/pero/tidy.yaml"}"##;

/// `AAT`, the record of `adhoc-report` in `team`; its file is `YM2`.
pub const AAT: &str = r##"{"format":1,"space":"team","workflow":"adhoc-report","version":1,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-11T12:00:00.000Z","accepted_by":{"kind":"daemon"},"through":"reload","source_root":"/srv/pero/spaces/team/reports","source_file":"/srv/pero/spaces/team/reports/pero/adhoc-report.yaml"}"##;

/// `PP`, a paused state of `portal-export` in `team`, read as `state::PausedState`.
pub const PP: &str = r##"{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}"##;

/// `S_ADHOC`, the summary of `adhoc-report` in `sandbox` (016, `Ex15`, the second value).
pub const S_ADHOC: &str = r##"{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}}"##;

/// `S_PRUNE`, the summary of `prune` in `system` (016, `Ex15`, the third value).
pub const S_PRUNE: &str = r##"{"space":"system","workflow":"prune","description":"Deletes old runs and logs","accepted":{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"},"schedule":{"definition":{"cron":"30 2 * * *"},"paused":false,"active":true}}"##;

/// `S_ADHOC_TEAM`, the summary of `adhoc-report` in `team`.
pub const S_ADHOC_TEAM: &str = r##"{"space":"team","workflow":"adhoc-report","accepted":{"version":1,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-11T12:00:00.000Z","accepted_by":{"kind":"daemon"},"through":"reload","source_root":"/srv/pero/spaces/team/reports","source_file":"/srv/pero/spaces/team/reports/pero/adhoc-report.yaml"},"schedule":{"paused":false,"active":false}}"##;

/// `S_PORTAL`, the summary of `portal-export` in `team` (016, `Ex15`, the first value).
pub const S_PORTAL: &str = r##"{"space":"team","workflow":"portal-export","description":"Daily data export from the portal","accepted":{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"},"schedule":{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}}"##;

/// `S_TIDY`, the summary of `tidy` in `team`.
pub const S_TIDY: &str = r##"{"space":"team","workflow":"tidy","description":"Räumt auf","accepted":{"version":2,"hash":"sha256:0f3eb92e1fba61d31c13f4a238f09c54047c8522eccb1132661c8468cc53e482","accepted_at":"2026-12-12T07:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/ops","source_file":"/srv/pero/spaces/team/ops/pero/tidy.yaml"},"schedule":{"definition":{"cron":"15 4 * * 1","enabled":false},"paused":false,"active":false}}"##;

/// `D_PORTAL`, the detail of `portal-export` in `team` (016, `Ex16`, the first value, on one line).
pub const D_PORTAL: &str = r##"{"summary":{"space":"team","workflow":"portal-export","description":"Daily data export from the portal","accepted":{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"},"schedule":{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}},"definition":{"format":1,"name":"portal-export","description":"Daily data export from the portal","vars":["PORTAL_API_URL"],"params":{"full_refresh":{"type":"bool","default":false,"description":"Reload all data"},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}},"schedule":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"defaults":{"timeout":"10m"},"steps":[{"id":"fetch","workdir":"tasks/portal","run":"uv run fetch.py","secrets":["PORTAL_TOKEN"],"probe":"uv run fetch.py --check"},{"id":"load","needs":["fetch"],"workdir":"./loader","run":"uv run load.py"}],"on_failure":[{"run":"./quarantine_files.sh"}]},"yaml":"format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"}"##;

/// `D_ADHOC`, the detail of `adhoc-report` in `sandbox` (016, `Ex16`, the second value).
pub const D_ADHOC: &str = r##"{"summary":{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}},"definition":{"format":1,"name":"adhoc-report","steps":[{"id":"report","run":"uv run report.py","timeout":"5m"}]},"yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"}"##;

/// `D_PRUNE`, the detail of `prune` in `system`.
pub const D_PRUNE: &str = r##"{"summary":{"space":"system","workflow":"prune","description":"Deletes old runs and logs","accepted":{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"},"schedule":{"definition":{"cron":"30 2 * * *"},"paused":false,"active":true}},"definition":{"format":1,"name":"prune","description":"Deletes old runs and logs","schedule":{"cron":"30 2 * * *"},"steps":[{"id":"prune","run":"pero prune","timeout":"1h"}]},"yaml":"format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n"}"##;

/// `D_TIDY`, the detail of `tidy` in `team`.
pub const D_TIDY: &str = r##"{"summary":{"space":"team","workflow":"tidy","description":"Räumt auf","accepted":{"version":2,"hash":"sha256:0f3eb92e1fba61d31c13f4a238f09c54047c8522eccb1132661c8468cc53e482","accepted_at":"2026-12-12T07:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/ops","source_file":"/srv/pero/spaces/team/ops/pero/tidy.yaml"},"schedule":{"definition":{"cron":"15 4 * * 1","enabled":false},"paused":false,"active":false}},"definition":{"format":1,"name":"tidy","description":"Räumt auf","schedule":{"cron":"15 4 * * 1","enabled":false},"steps":[{"id":"tidy","run":"find /srv/share -mtime +30 -delete","timeout":"15m"}]},"yaml":"# Tidies the share: café → archive\nformat: 1\nname: tidy\ndescription: \"Räumt auf\"\nschedule:\n  cron: \"15 4 * * 1\"\n  enabled: false\nsteps:\n  - id: tidy\n    run: find /srv/share -mtime +30 -delete  # old files\n    timeout: 15m\n"}"##;

/// `ST_ALICE`, the status of BASE for `alice`.
pub const ST_ALICE: &str = r##"{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}}]}"##;

/// `ST_BOB`, the status of BASE for `bob` (016, `Ex22`, the first value, on one line).
pub const ST_BOB: &str = r##"{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[{"space":"archive","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}},{"space":"sandbox","level":"member","managed_by":"api","parent":"team","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}},{"space":"team","level":"reader","managed_by":"folder","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}}]}"##;

/// `ST_CAROL`, the status of BASE for `carol`.
pub const ST_CAROL: &str = r##"{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[{"space":"archive","level":"administrator","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}},{"space":"sandbox","level":"administrator","managed_by":"api","parent":"team","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}},{"space":"system","level":"administrator","managed_by":"api","timezone":"UTC","schedules_on":true,"pools":{}},{"space":"team","level":"administrator","managed_by":"folder","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}}]}"##;

/// `ST_DAVE`, the status of BASE for `dave`.
pub const ST_DAVE: &str =
    r##"{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[]}"##;

/// `ST_ERIN`, the status of BASE for `erin`.
pub const ST_ERIN: &str = r##"{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[{"space":"sandbox","level":"reader","managed_by":"api","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}}]}"##;

/// `ST_I_CAROL`, the status of INHERIT for `carol`.
pub const ST_I_CAROL: &str = r##"{"version":"2.0.0-rc.1","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"dev","level":"administrator","managed_by":"api","parent":"prod","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":1,"running":0,"waiting":0},"db":{"limit":2,"running":2,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":2}}},{"space":"lab","level":"administrator","managed_by":"api","parent":"prod","timezone":"America/New_York","schedules_on":true,"pools":{"browsers":{"limit":3,"running":1,"waiting":0},"db":{"limit":2,"running":2,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":2}}},{"space":"other","level":"administrator","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{"db":{"limit":4,"running":1,"waiting":0},"gpu":{"limit":1,"running":0,"waiting":2}}},{"space":"prod","level":"administrator","managed_by":"folder","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":3,"running":1,"waiting":0},"db":{"limit":2,"running":2,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":2}}}]}"##;

/// `ST_I_FRANK`, the status of INHERIT for `frank`.
pub const ST_I_FRANK: &str = r##"{"version":"2.0.0-rc.1","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"dev","level":"reader","managed_by":"api","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":1,"running":0,"waiting":0},"db":{"limit":2,"running":2,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":2}}}]}"##;

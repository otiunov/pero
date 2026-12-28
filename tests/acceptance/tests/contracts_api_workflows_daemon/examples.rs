//! The inputs and the examples of section 8 of the specification, as texts.
//!
//! This file was written by a script from `tasks/016-contracts-api-workflows-daemon/spec.md`,
//! so that every text is the one of the specification, byte for byte. A text that the
//! specification shows on several lines is what `serde_json::to_string_pretty` writes.

/// `YML`: the workflow file `portal-export`, 593 bytes.
pub const YML: &str = r#"format: 1
name: portal-export
description: Daily data export from the portal
vars: [PORTAL_API_URL]
params:
  full_refresh:
    type: bool
    default: false
    description: Reload all data
  region:
    type: choice
    choices: [eu, us]
    default: eu
schedule:
  cron: "0 3 * * *"
  timezone: Europe/Warsaw
defaults:
  timeout: 10m
steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    probe: uv run fetch.py --check
  - id: load
    needs: [fetch]
    workdir: ./loader
    run: uv run load.py
on_failure:
  - run: ./quarantine_files.sh
"#;

/// `YML` as the JSON string that holds it in a request or an answer.
pub const YML_JSON: &str = r#""format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n""#;

/// `YM2`: the workflow file `adhoc-report`, 93 bytes.
pub const YM2: &str = r#"format: 1
name: adhoc-report
steps:
  - id: report
    run: uv run report.py
    timeout: 5m
"#;

/// `YM2` as the JSON string that holds it in a request or an answer.
pub const YM2_JSON: &str = r#""format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n""#;

/// `YM3`: the workflow file `prune`, 149 bytes.
pub const YM3: &str = r#"format: 1
name: prune
description: Deletes old runs and logs
schedule:
  cron: "30 2 * * *"
steps:
  - id: prune
    run: pero prune
    timeout: 1h
"#;

/// `YM3` as the JSON string that holds it in a request or an answer.
pub const YM3_JSON: &str = r#""format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n""#;

/// `WF`: the workflow of `YML`, in its JSON form.
pub const WF: &str = r#"{"format":1,"name":"portal-export","description":"Daily data export from the portal","vars":["PORTAL_API_URL"],"params":{"full_refresh":{"type":"bool","default":false,"description":"Reload all data"},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}},"schedule":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"defaults":{"timeout":"10m"},"steps":[{"id":"fetch","workdir":"tasks/portal","run":"uv run fetch.py","secrets":["PORTAL_TOKEN"],"probe":"uv run fetch.py --check"},{"id":"load","needs":["fetch"],"workdir":"./loader","run":"uv run load.py"}],"on_failure":[{"run":"./quarantine_files.sh"}]}"#;

/// `WF2`: the workflow of `YM2`, in its JSON form.
pub const WF2: &str = r#"{"format":1,"name":"adhoc-report","steps":[{"id":"report","run":"uv run report.py","timeout":"5m"}]}"#;

/// `WF3`: the workflow of `YM3`, in its JSON form.
pub const WF3: &str = r#"{"format":1,"name":"prune","description":"Deletes old runs and logs","schedule":{"cron":"30 2 * * *"},"steps":[{"id":"prune","run":"pero prune","timeout":"1h"}]}"#;

/// `AW`: the record of a workflow that a reload accepted.
pub const AW: &str = r#"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"#;

/// `AA`: the record of a workflow that was applied.
pub const AA: &str = r#"{"format":1,"space":"sandbox","workflow":"adhoc-report","version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}"#;

/// `AS`: the record of the built-in workflow of the system space.
pub const AS: &str = r#"{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"#;

/// `PP`: a pause of `portal-export`, given by `carol`.
pub const PP: &str = r#"{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}"#;

/// `PR`: a resume of `adhoc-report`, given by `alice`.
pub const PR: &str = r#"{"format":1,"space":"sandbox","workflow":"adhoc-report","paused":false,"changed_at":"2026-12-11T08:00:00.000Z","changed_by":{"kind":"user","name":"alice"}}"#;

/// `V2`: an accepted version without a source root.
pub const V2: &str = r#"{"version":2,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","accepted_at":"2026-12-08T16:40:00.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply"}"#;

/// `V1`: an accepted version without a source root.
pub const V1: &str = r#"{"version":1,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-07T09:00:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply"}"#;

/// `Ex13`: the views of `AW`, of `AA`, of `AS`, and of `AW` without its `source_root`.
pub const EX13: [&str; 4] = [
    r#"{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"#,
    r#"{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}"#,
    r#"{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"#,
    r#"{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"#,
];

/// `Ex14`: the eight rows of the table, in their order.
pub const EX14: [&str; 8] = [
    r#"{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}"#,
    r#"{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":false,"changed":{"at":"2026-12-11T08:00:00.000Z","by":{"kind":"user","name":"alice"}},"active":true}"#,
    r#"{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":false,"active":true}"#,
    r#"{"definition":{"cron":"0 3 * * *","enabled":true},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}"#,
    r#"{"definition":{"cron":"0 3 * * *","enabled":false},"paused":false,"changed":{"at":"2026-12-11T08:00:00.000Z","by":{"kind":"user","name":"alice"}},"active":false}"#,
    r#"{"paused":false,"changed":{"at":"2026-12-11T08:00:00.000Z","by":{"kind":"user","name":"alice"}},"active":false}"#,
    r#"{"paused":false,"active":false}"#,
    r#"{"paused":true,"active":false}"#,
];

/// `Ex15`, the first summary, written pretty.
pub const EX15_1: &str = r#"{
  "space": "team",
  "workflow": "portal-export",
  "description": "Daily data export from the portal",
  "accepted": {
    "version": 7,
    "hash": "sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f",
    "accepted_at": "2026-12-08T14:00:00.000Z",
    "accepted_by": {
      "kind": "user",
      "name": "alice"
    },
    "through": "reload",
    "source_root": "/srv/pero/spaces/team/portal",
    "source_file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml"
  },
  "schedule": {
    "definition": {
      "cron": "0 3 * * *",
      "timezone": "Europe/Warsaw"
    },
    "paused": true,
    "changed": {
      "at": "2026-12-10T09:30:00.000Z",
      "by": {
        "kind": "user",
        "name": "carol"
      }
    },
    "active": false
  }
}"#;

/// `Ex15`, the second summary.
pub const EX15_2: &str = r#"{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}}"#;

/// `Ex15`, the third summary.
pub const EX15_3: &str = r#"{"space":"system","workflow":"prune","description":"Deletes old runs and logs","accepted":{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"},"schedule":{"definition":{"cron":"30 2 * * *"},"paused":false,"active":true}}"#;

/// `Ex15`, the fourth summary.
pub const EX15_4: &str = r#"{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":false,"changed":{"at":"2026-12-11T08:00:00.000Z","by":{"kind":"user","name":"alice"}},"active":false}}"#;

/// `Ex16`, the first detail, written pretty.
pub const EX16_1: &str = r#"{
  "summary": {
    "space": "team",
    "workflow": "portal-export",
    "description": "Daily data export from the portal",
    "accepted": {
      "version": 7,
      "hash": "sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f",
      "accepted_at": "2026-12-08T14:00:00.000Z",
      "accepted_by": {
        "kind": "user",
        "name": "alice"
      },
      "through": "reload",
      "source_root": "/srv/pero/spaces/team/portal",
      "source_file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml"
    },
    "schedule": {
      "definition": {
        "cron": "0 3 * * *",
        "timezone": "Europe/Warsaw"
      },
      "paused": true,
      "changed": {
        "at": "2026-12-10T09:30:00.000Z",
        "by": {
          "kind": "user",
          "name": "carol"
        }
      },
      "active": false
    }
  },
  "definition": {
    "format": 1,
    "name": "portal-export",
    "description": "Daily data export from the portal",
    "vars": [
      "PORTAL_API_URL"
    ],
    "params": {
      "full_refresh": {
        "type": "bool",
        "default": false,
        "description": "Reload all data"
      },
      "region": {
        "type": "choice",
        "choices": [
          "eu",
          "us"
        ],
        "default": "eu"
      }
    },
    "schedule": {
      "cron": "0 3 * * *",
      "timezone": "Europe/Warsaw"
    },
    "defaults": {
      "timeout": "10m"
    },
    "steps": [
      {
        "id": "fetch",
        "workdir": "tasks/portal",
        "run": "uv run fetch.py",
        "secrets": [
          "PORTAL_TOKEN"
        ],
        "probe": "uv run fetch.py --check"
      },
      {
        "id": "load",
        "needs": [
          "fetch"
        ],
        "workdir": "./loader",
        "run": "uv run load.py"
      }
    ],
    "on_failure": [
      {
        "run": "./quarantine_files.sh"
      }
    ]
  },
  "yaml": "format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"
}"#;

/// `Ex16`, the second detail.
pub const EX16_2: &str = r#"{"summary":{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}},"definition":{"format":1,"name":"adhoc-report","steps":[{"id":"report","run":"uv run report.py","timeout":"5m"}]},"yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"}"#;

/// `Ex17`: the two defaults and the two requests without members.
pub const EX17_EMPTY: &str = r#"{}"#;

/// `Ex17`: a request with the space `team`.
pub const EX17_SPACE: &str = r#"{"space":"team"}"#;

/// `Ex17`: a request with the space `team` and the workflow `portal-export`.
pub const EX17_WORKFLOW: &str = r#"{"space":"team","workflow":"portal-export"}"#;

/// `Ex17`: the delete request.
pub const EX17_DELETE: &str = r#"{"space":"sandbox","workflow":"adhoc-report"}"#;

/// `Ex17`: a check or an apply request with the space and the file only.
pub const EX17_FILE: &str = r#"{"space":"sandbox","yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"}"#;

/// `Ex17`: the check request with a `source_root`.
pub const EX17_CHECK_ROOT: &str = r#"{"space":"sandbox","yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n","source_root":"/home/bob/reports"}"#;

/// `Ex17`: the apply request with a `source_root` and a `base_version`.
pub const EX17_APPLY_FULL: &str = r#"{"space":"sandbox","yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n","source_root":"/home/bob/reports","base_version":2}"#;

/// `Ex18`: the answer of an empty list.
pub const EX18_EMPTY: &str = r#"{"workflows":[]}"#;

/// `Ex18`: the answer with the three summaries.
pub const EX18_THREE: &str = r#"{"workflows":[{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}},{"space":"system","workflow":"prune","description":"Deletes old runs and logs","accepted":{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"},"schedule":{"definition":{"cron":"30 2 * * *"},"paused":false,"active":true}},{"space":"team","workflow":"portal-export","description":"Daily data export from the portal","accepted":{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"},"schedule":{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}}]}"#;

/// `Ex19`, the first report, written pretty: nothing was found.
pub const EX19_1: &str = r#"{
  "layers": [
    "file",
    "environment",
    "probe"
  ],
  "findings": [],
  "commands": [
    {
      "step": "fetch",
      "workdir": "/srv/pero/apps/tasks/portal"
    },
    {
      "step": "load",
      "workdir": "/home/bob/portal/loader"
    },
    {
      "step": "on_failure.0",
      "workdir": "/srv/pero/apps"
    }
  ]
}"#;

/// `Ex19`, the second report, written pretty: three faults of the environment.
pub const EX19_2: &str = r#"{
  "layers": [
    "file",
    "environment"
  ],
  "findings": [
    {
      "layer": "environment",
      "message": "the space archive has no variable PORTAL_API_URL"
    },
    {
      "layer": "environment",
      "step": "fetch",
      "message": "the secret PORTAL_TOKEN is not defined in the space archive"
    },
    {
      "layer": "environment",
      "step": "load",
      "message": "the working directory ./loader does not exist under /home/bob/portal"
    }
  ],
  "commands": [
    {
      "step": "fetch",
      "workdir": "/srv/pero/apps/tasks/portal"
    },
    {
      "step": "load"
    },
    {
      "step": "on_failure.0",
      "workdir": "/srv/pero/apps"
    }
  ]
}"#;

/// `Ex19`, the third report: a fault of the syntax.
pub const EX19_3: &str = r#"{"layers":["file"],"findings":[{"layer":"file","message":"line 4, column 5: unknown field timout"}],"commands":[]}"#;

/// `Ex19`, the fourth report: a probe failed.
pub const EX19_4: &str = r#"{"layers":["file","environment","probe"],"findings":[{"layer":"probe","step":"fetch","message":"the probe ended with the exit code 3"}],"commands":[{"step":"fetch","workdir":"/srv/pero/apps/tasks/portal"},{"step":"load","workdir":"/home/bob/portal/loader"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}"#;

/// `Ex19`: the messages of `refusal()` of the second, the third and the fourth report.
pub const EX19_REFUSALS: [&str; 3] = [
    r#"the workflow file fails the preflight check, finding 1 of 3: the space archive has no variable PORTAL_API_URL"#,
    r#"the workflow file fails the preflight check, finding 1 of 1: line 4, column 5: unknown field timout"#,
    r#"the workflow file fails the preflight check, finding 1 of 1: fetch: the probe ended with the exit code 3"#,
];

/// `Ex19`: `Display` of the three findings of the second report.
pub const EX19_DISPLAY: [&str; 3] = [
    r#"the space archive has no variable PORTAL_API_URL"#,
    r#"fetch: the secret PORTAL_TOKEN is not defined in the space archive"#,
    r#"load: the working directory ./loader does not exist under /home/bob/portal"#,
];

/// `Ex20`, the first answer of apply, written pretty: `replaced`.
pub const EX20_1: &str = r#"{
  "space": "sandbox",
  "workflow": "adhoc-report",
  "outcome": "replaced",
  "accepted": {
    "version": 3,
    "hash": "sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f",
    "accepted_at": "2026-12-09T10:15:00.000Z",
    "accepted_by": {
      "kind": "user",
      "name": "bob"
    },
    "through": "apply",
    "source_root": "/home/bob/reports"
  },
  "previous": {
    "version": 2,
    "hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    "accepted_at": "2026-12-08T16:40:00.000Z",
    "accepted_by": {
      "kind": "user",
      "name": "carol"
    },
    "through": "apply"
  }
}"#;

/// `Ex20`, the second answer of apply: `created`.
pub const EX20_2: &str = r#"{"space":"sandbox","workflow":"adhoc-report","outcome":"created","accepted":{"version":1,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-07T09:00:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply"}}"#;

/// `Ex20`, the third answer of apply: `unchanged`.
pub const EX20_3: &str = r#"{"space":"sandbox","workflow":"adhoc-report","outcome":"unchanged","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports-2"},"previous":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}"#;

/// `Ex21`: the answer of delete.
pub const EX21: &str = r#"{"space":"sandbox","workflow":"adhoc-report","deleted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}"#;

/// `Ex22`, the first status, written pretty.
pub const EX22_1: &str = r#"{
  "version": "0.1.0",
  "steps": {
    "limit": 8,
    "running": 3,
    "waiting": 2
  },
  "spaces": [
    {
      "space": "archive",
      "level": "member",
      "managed_by": "folder",
      "timezone": "UTC",
      "schedules_on": true,
      "pools": {}
    },
    {
      "space": "sandbox",
      "level": "member",
      "managed_by": "api",
      "parent": "team",
      "timezone": "Europe/Warsaw",
      "schedules_on": false,
      "pools": {
        "browsers": {
          "limit": 2,
          "running": 2,
          "waiting": 1
        },
        "db": {
          "limit": 4,
          "running": 0,
          "waiting": 0
        }
      }
    },
    {
      "space": "team",
      "level": "reader",
      "managed_by": "folder",
      "timezone": "Europe/Warsaw",
      "schedules_on": true,
      "pools": {
        "browsers": {
          "limit": 2,
          "running": 2,
          "waiting": 1
        },
        "db": {
          "limit": 4,
          "running": 0,
          "waiting": 0
        }
      }
    }
  ]
}"#;

/// `Ex22`, the second status: a caller with a level in no space.
pub const EX22_2: &str =
    r#"{"version":"0.1.0","steps":{"limit":8,"running":0,"waiting":0},"spaces":[]}"#;

/// `Ex23`, the first answer of reload, written pretty.
pub const EX23_1: &str = r#"{
  "files": [
    {
      "space": "archive",
      "file": "/srv/pero/spaces/archive/pero/old-export.yaml",
      "workflow": "old-export",
      "outcome": "removed",
      "version": 4,
      "findings": []
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/billing/pero/invoices.yaml",
      "outcome": "rejected",
      "findings": [
        {
          "layer": "file",
          "message": "line 4, column 5: unknown field timout"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "rejected",
      "version": 2,
      "findings": [
        {
          "layer": "environment",
          "step": "scrape",
          "message": "the pool gpu is not defined in the space team"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml",
      "workflow": "portal-export",
      "outcome": "accepted",
      "version": 8,
      "findings": []
    }
  ]
}"#;

/// `Ex23`, the second answer of reload: no file.
pub const EX23_2: &str = r#"{"files":[]}"#;

/// `Ex24`: secret names with two names and with none, space variables with two variables
/// and with none.
pub const EX24: [&str; 4] = [
    r#"{"space":"team","secrets":["PORTAL_TOKEN","S3_KEY"]}"#,
    r#"{"space":"team","secrets":[]}"#,
    r#"{"space":"team","vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}}"#,
    r#"{"space":"team","vars":{}}"#,
];

/// `Ex26`: the body of a refused apply.
pub const EX26: &str = r#"{"error":{"code":"invalid","message":"the workflow file fails the preflight check, finding 1 of 1: line 4, column 5: unknown field timout"}}"#;

/// `Ex27`: an answer of reload when files and names are not one to one, written pretty.
pub const EX27: &str = r#"{
  "files": [
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/billing/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "rejected",
      "version": 2,
      "findings": [
        {
          "layer": "environment",
          "message": "the workflow nightly is also defined in /srv/pero/spaces/team/portal/pero/nightly.yaml"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "rejected",
      "version": 2,
      "findings": [
        {
          "layer": "environment",
          "message": "the workflow nightly is also defined in /srv/pero/spaces/team/billing/pero/nightly.yaml"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml",
      "workflow": "portal-export-eu",
      "outcome": "accepted",
      "version": 1,
      "findings": []
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml",
      "workflow": "portal-export",
      "outcome": "removed",
      "version": 7,
      "findings": []
    }
  ]
}"#;

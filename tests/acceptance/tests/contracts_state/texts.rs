//! The texts of the examples E1 to E9 and C1 to C20, copied from section 7 of the
//! specification.
//!
//! Each of E1 to E9 is the whole output of `to_json`, with the one line feed at the end.
//! Each of C1 to C20 is one line: what `serde_json::to_string` gives for the value.

/// E1, a `RunContext`.
pub const E1: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "workflow_version": 7,
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "trigger": {
    "kind": "schedule",
    "scheduled_for": "2026-12-10T03:00:00.000Z"
  },
  "started_by": {
    "kind": "daemon"
  },
  "started_at": "2026-12-10T03:00:02.417Z",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "run_attempt": 1,
  "params": {
    "full_refresh": false,
    "limit": 250,
    "region": "eu"
  },
  "overridden": [
    "limit",
    "region"
  ],
  "vars": {
    "BUCKET": "exports",
    "PORTAL_API_URL": "https://portal.example/api"
  }
}
"#;

/// E2, a `RunState`.
pub const E2: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "status": "cancelled",
  "started_at": "2026-12-10T03:00:02.417Z",
  "ended_at": "2026-12-10T03:07:11.000Z",
  "requests": [
    {
      "kind": "cancel",
      "by": {
        "kind": "user",
        "name": "alice"
      },
      "at": "2026-12-10T03:06:10.000Z"
    }
  ]
}
"#;

/// E3, a `StepState` with the key `StepKey::Step` of `fetch`.
pub const E3: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "status": "waiting_for_retry",
  "retry_at": "2026-12-10T03:01:05.250Z",
  "invocation": {
    "command": "uv run fetch.py",
    "workdir": "/srv/pero/apps/tasks/portal",
    "machine": "etl-1",
    "env": {
      "PATH": "/usr/local/bin:/usr/bin:/bin",
      "PERO_RUN_ID": "2026-12-10T03-00-02Z_k7f2"
    }
  },
  "attempts": [
    {
      "number": 1,
      "started_at": "2026-12-10T03:00:03.000Z",
      "ended_at": "2026-12-10T03:00:35.250Z",
      "exit_code": 2,
      "reason": "exit_code",
      "process": {
        "pid": 4242,
        "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"
      }
    }
  ]
}
"#;

/// E4, a `StepResult`.
pub const E4: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "attempt": 2,
  "started_at": "2026-12-10T03:01:05.300Z",
  "ended_at": "2026-12-10T03:11:06.000Z",
  "exit": {
    "kind": "signaled",
    "signal": 15
  },
  "stop": "timeout"
}
"#;

/// E5, an `ActiveRunMarker`.
pub const E5: &str = r#"{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "run_id": "2026-12-10T03-00-02Z_k7f2"
}
"#;

/// E6, a `LastInterval`.
pub const E6: &str = r#"{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  }
}
"#;

/// E7, a `PausedState`.
pub const E7: &str = r#"{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "paused": true,
  "changed_at": "2026-12-10T09:30:00.000Z",
  "changed_by": {
    "kind": "user",
    "name": "alice"
  }
}
"#;

/// E8, an `AcceptedWorkflow`.
pub const E8: &str = r#"{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "version": 7,
  "hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "accepted_at": "2026-12-08T14:00:00.000Z",
  "accepted_by": {
    "kind": "daemon"
  },
  "through": "reload",
  "source_root": "/srv/pero/spaces/team/portal",
  "source_file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml"
}
"#;

/// E9, an `AuditRecord`, in the space `sandbox`.
pub const E9: &str = r#"{
  "format": 1,
  "at": "2026-12-08T14:00:00.000Z",
  "by": {
    "kind": "user",
    "name": "alice"
  },
  "space": "sandbox",
  "workflow": "portal-export",
  "event": {
    "kind": "workflow_accepted",
    "version": 3,
    "hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    "through": "apply"
  }
}
"#;

/// C1, a `RunState` that is queued.
pub const C1: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"queued","started_at":"2026-12-10T03:00:02.417Z","requests":[]}"#;

/// C2, a `RunContext` of a rerun, with no parameters and no variables.
pub const C2: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"transform"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":2,"params":{},"overridden":[],"vars":{}}"#;

/// C3, a `RunContext` of a manual run.
pub const C3: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}"#;

/// C4, a `StepState` that waits.
pub const C4: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"waiting","attempts":[]}"#;

/// C5, a `StepState` not run after a failed step.
pub const C5: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"not_run","not_run":{"kind":"step_failed","step":"fetch"},"attempts":[]}"#;

/// C6, a `StepState` not run after a cancel.
pub const C6: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"not_run","not_run":{"kind":"cancelled"},"attempts":[]}"#;

/// C7, a `StepState` that is reused.
pub const C7: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"reused","reused_from":"2026-12-09T03-00-01Z_ab12","attempts":[]}"#;

/// C8, a `StepState` of the first command of the failure hook, with a lost attempt and a
/// successful one.
pub const C8: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"on_failure.0","status":"success","invocation":{"command":"./quarantine_files.sh","workdir":"/srv/pero/apps/hooks","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","ended_at":"2026-12-10T03:15:00.000Z","reason":"lost","detail":"the process is gone and left no result","process":{"pid":5001,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484045"}},{"number":2,"started_at":"2026-12-10T03:15:01.000Z","ended_at":"2026-12-10T03:15:02.000Z","exit_code":0,"process":{"pid":5002,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8502145"}}]}"#;

/// C9, a `StepState` that runs.
pub const C9: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"running","invocation":{"command":"uv run publish.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","process":{"pid":5003,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484051"}}]}"#;

/// C10, a `StepResult` of a command that exited with 0.
pub const C10: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":0}}"#;

/// C11, a `StepResult` of a command that could not be started.
pub const C11: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:03.000Z","exit":{"kind":"not_started","error":"No such file or directory (os error 2)"}}"#;

/// C12, a `StepResult` of the second command of the failed notification, stopped on request.
pub const C12: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"notify_failed.1","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":143},"stop":"requested"}"#;

/// C13, a `PausedState` after a resume.
pub const C13: &str = r#"{"format":1,"space":"team","workflow":"portal-export","paused":false,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"alice"}}"#;

/// C14, an `AcceptedWorkflow` of a built-in definition.
pub const C14: &str = r#"{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}"#;

/// C15, an `AcceptedWorkflow` that was applied.
pub const C15: &str = r#"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"apply","source_root":"/home/alice/src/portal"}"#;

/// C16, an `AuditRecord` of a scheduled run.
pub const C16: &str = r#"{"format":1,"at":"2026-12-08T14:00:00.000Z","by":{"kind":"daemon"},"space":"sandbox","workflow":"portal-export","event":{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2","trigger":{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"}}}"#;

/// C17, an `AuditRecord` of a rerun.
pub const C17: &str = r#"{"format":1,"at":"2026-12-08T14:00:00.000Z","by":{"kind":"user","name":"alice"},"space":"sandbox","workflow":"portal-export","event":{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2","trigger":{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"transform"}}}"#;

/// C18, an `AuditRecord` of a deleted workflow.
pub const C18: &str = r#"{"format":1,"at":"2026-12-08T14:00:00.000Z","by":{"kind":"user","name":"alice"},"space":"sandbox","workflow":"portal-export","event":{"kind":"workflow_deleted","version":3}}"#;

/// C19, a `RunState` that runs again after a resume.
pub const C19: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"running","started_at":"2026-12-10T03:00:02.417Z","requests":[{"kind":"resume","by":{"kind":"user","name":"alice"},"at":"2026-12-10T03:06:10.000Z"}]}"#;

/// C20, a `StepState` that failed on its timeout: the one attempt was ended by a signal
/// and has no `exit_code`.
pub const C20: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"failed","invocation":{"command":"uv run publish.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","ended_at":"2026-12-10T03:23:00.500Z","signal":9,"reason":"timeout","detail":"the timeout of 10m passed","process":{"pid":5003,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484051"}}]}"#;

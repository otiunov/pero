//! The values of the examples E1, C3, X1, X2 and X3 (specification, section 6), and the lists
//! of values and texts that the test cases name under “Words”.
//!
//! The target has one complete `RunContext` struct literal, in `e1`. Every other context is
//! built from it with `..` (specification, section 14).

use std::collections::{BTreeMap, BTreeSet};

use pero_contracts::state::{Actor, RunContext, Trigger};
use pero_contracts::{ContentHash, FormatVersion, Interval, SpaceName, WorkflowName};
use serde_json::{Value, json};

use crate::support::ts;
use crate::values::{T3, X1_ROOT, X2_ROOT};

/// E1 of 012: a scheduled run of the workflow `portal-export` in the space `team`, with three
/// parameters and two variables, and without a source root.
pub fn e1() -> RunContext {
    let mut params: BTreeMap<String, Value> = BTreeMap::new();
    params.insert("full_refresh".to_string(), json!(false));
    params.insert("limit".to_string(), json!(250));
    params.insert("region".to_string(), json!("eu"));

    let mut overridden: BTreeSet<String> = BTreeSet::new();
    overridden.insert("limit".to_string());
    overridden.insert("region".to_string());

    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    vars.insert("BUCKET".to_string(), "exports".to_string());
    vars.insert(
        "PORTAL_API_URL".to_string(),
        "https://portal.example/api".to_string(),
    );

    RunContext {
        format: FormatVersion::V1,
        run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
        space: SpaceName::new("team").unwrap(),
        workflow: WorkflowName::new("portal-export").unwrap(),
        workflow_version: 7,
        workflow_hash: ContentHash::of(b"abc"),
        trigger: Trigger::Schedule {
            scheduled_for: ts("2026-12-10T03:00:00Z"),
        },
        started_by: Actor::Daemon,
        started_at: ts("2026-12-10T03:00:02.417Z"),
        interval: day(),
        run_attempt: 1,
        params,
        overridden,
        vars,
        source_root: None,
    }
}

/// The interval of the examples.
pub fn day() -> Interval {
    Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap()
}

/// X1: E1 with the source root of a folder-managed space.
pub fn x1() -> RunContext {
    RunContext {
        source_root: Some(X1_ROOT.to_string()),
        ..e1()
    }
}

/// C3 of 012: a manual run by `alice` with no parameters and no variables, and without a
/// source root.
pub fn c3() -> RunContext {
    RunContext {
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_string(),
        },
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        ..e1()
    }
}

/// C3 with this source root.
pub fn c3_with(root: &str) -> RunContext {
    RunContext {
        source_root: Some(root.to_string()),
        ..c3()
    }
}

/// X2: C3 with the clone path that an apply sent.
pub fn x2() -> RunContext {
    c3_with(X2_ROOT)
}

/// X3: C3 with the text T3 for the source root.
pub fn x3() -> RunContext {
    c3_with(T3)
}

/// “The nine values” of the test cases: what R5 refuses for the member.
pub fn nine_values() -> Vec<Value> {
    vec![
        json!(5),
        json!(0),
        json!(1.5),
        json!(true),
        json!(false),
        json!(["/srv/pero/spaces/team/portal"]),
        json!([]),
        json!({}),
        json!({"path": "/srv/pero/spaces/team/portal"}),
    ]
}

/// “The ten texts” of the test cases: what R4 takes for the member as it is.
pub fn ten_texts() -> Vec<String> {
    vec![
        String::new(),
        " ".to_string(),
        "portal".to_string(),
        "./portal".to_string(),
        "/".to_string(),
        "/srv/pero/spaces/team/portal/".to_string(),
        " /srv ".to_string(),
        "\u{0}".to_string(),
        "null".to_string(),
        format!("/{}", "a".repeat(100_000)),
    ]
}

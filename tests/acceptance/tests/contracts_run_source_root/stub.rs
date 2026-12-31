//! Case 29: the context of a `RunSeed` of the stub of `pero-api` has no source root
//! (specification, B1).
//!
//! The seeds are built only through the functions of the builders of 151, never as a literal
//! of a state document. The lines that the contexts are written in are 151’s and are not
//! fixed here: the case holds that none of them has the member.

use pero_api::stub::{RunSeed, StepSeed};
use pero_contracts::api::RunRef;
use pero_contracts::state::{RunRequestKind, RunStatus, StepStatus};
use pero_contracts::workflow::ParamValue;
use pero_contracts::{RunId, StepId};

use crate::examples::{c3, day};
use crate::support::{line, ts};
use crate::values::{MEMBER, YAML};

/// The address of the run of C3.
fn address() -> RunRef {
    let c3 = c3();
    RunRef {
        space: c3.space,
        workflow: c3.workflow,
        run_id: c3.run_id,
    }
}

/// `seed` of the case: a running run of the workflow of section 6, version 7, with the
/// interval of C3.
fn seed() -> RunSeed {
    RunSeed::new(&address(), 7, YAML, RunStatus::Running, day())
}

/// The step `fetch`.
fn fetch() -> StepId {
    StepId::new("fetch").unwrap()
}

#[test]
fn case_29_the_context_of_a_seed_has_no_source_root() {
    let new = seed();

    let built = seed()
        .status(RunStatus::Failed)
        .started_at(ts("2026-12-10T03:00:02.417Z"))
        .ended_at(ts("2026-12-10T03:05:00Z"))
        .manual("alice")
        .default_param("limit", ParamValue::Number(250.into()))
        .given_param("region", ParamValue::String("eu".to_string()))
        .var("BUCKET", "exports")
        .request(RunRequestKind::Cancel, "alice", ts("2026-12-10T03:04:00Z"))
        .step(StepSeed::new(fetch(), StepStatus::Waiting));

    let based_on: RunId = "2026-12-09T03-00-02Z_abcd".parse().unwrap();
    let from_step = fetch();
    let rerun = seed().rerun("alice", &based_on, &from_step, 2);

    // The functions were called on the seeds that the case reads: each context is that of
    // the run of C3, and the two built seeds differ from the new one.
    assert_ne!(built.context(), new.context());
    assert_ne!(rerun.context(), new.context());
    assert_eq!(rerun.context().run_attempt, 2);

    let seeds = [
        ("the new seed", &new),
        ("the seed after the nine functions of the builder", &built),
        ("the seed after rerun", &rerun),
    ];
    let mut read = 0;
    for (name, seed) in seeds {
        let context = seed.context();
        assert_eq!(context.run_id, c3().run_id, "{name}");
        assert_eq!(context.source_root, None, "{name}");

        let written = line(name, context);
        assert!(written.starts_with(r#"{"format":1,"#), "{name}: {written}");
        assert!(!written.contains(MEMBER), "{name}: {written}");
        read += 1;
    }
    assert_eq!(read, 3);
}
